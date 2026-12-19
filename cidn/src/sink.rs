use crate::notice::{Notice, Status, CONTEXT};
use cidf::{Api, NewStatus, RepoId};
use std::io::Write;

/// Where notices go: a commit status to a forge, a line to the run's log.
pub trait Sink {
    /// Set `status` on the commit `sha`.
    fn set_status(&self, sha: &str, status: &Status) -> cidf::Result<()>;
    /// Say one line (without its line end).
    fn say(&self, line: &str);
}

/// What [`announce`] refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The notice sets a commit status and no commit was given.
    NoCommit,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoCommit => {
                f.write_str("the notice sets a commit status and no commit was given")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Say a notice the way the shell queue does: its line first (if it has one), then its status on `sha` (if it has one).
/// A status the forge does not take is not an error: it is said ([`Notice::StatusNotSet`]) and the queue goes on, as the
/// shell's `status` does. `sha` is only read by a notice that sets a status.
pub fn announce(sink: &dyn Sink, notice: &Notice, sha: Option<&str>) -> Result<(), Error> {
    let status = notice.status();
    if status.is_some() && sha.is_none() {
        return Err(Error::NoCommit);
    }
    if let Some(line) = notice.line() {
        sink.say(&line);
    }
    if let (Some(status), Some(sha)) = (status, sha) {
        if sink.set_status(sha, &status).is_err() {
            let line = Notice::StatusNotSet {
                sha: sha.to_owned(),
            }
            .line();
            sink.say(&line.unwrap_or_default());
        }
    }
    Ok(())
}

/// Statuses through a forge (the context is `queue`), lines to standard output.
pub struct ForgeStatusSink {
    api: Box<dyn Api>,
    repo: RepoId,
}

impl ForgeStatusSink {
    pub fn new(api: Box<dyn Api>, repo: RepoId) -> Self {
        Self { api, repo }
    }
}

impl Sink for ForgeStatusSink {
    fn set_status(&self, sha: &str, status: &Status) -> cidf::Result<()> {
        self.api
            .set_status(
                &self.repo,
                sha,
                &NewStatus {
                    state: status.state,
                    context: CONTEXT.to_owned(),
                    description: status.description.clone(),
                    target_url: status.target_url.clone(),
                },
            )
            .map(|_| ())
    }

    fn say(&self, line: &str) {
        // like `echo`: a closed output is not a reason to stop the queue
        let _ = writeln!(std::io::stdout(), "{line}");
    }
}

/// A sink that keeps what it is told, for a program's tests (feature `testing`).
#[cfg(feature = "testing")]
#[derive(Default)]
pub struct MemorySink {
    statuses: std::sync::Mutex<Vec<(String, Status)>>,
    lines: std::sync::Mutex<Vec<String>>,
    refuse: std::sync::atomic::AtomicBool,
}

#[cfg(feature = "testing")]
impl MemorySink {
    pub fn new() -> Self {
        Self::default()
    }

    /// From now on every status is refused (as a forge that answers an error).
    pub fn refuse_statuses(&self) {
        self.refuse.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// The statuses taken, in order, with the commit each went to.
    pub fn statuses(&self) -> Vec<(String, Status)> {
        self.statuses
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// The lines said, in order.
    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[cfg(feature = "testing")]
impl Sink for MemorySink {
    fn set_status(&self, sha: &str, status: &Status) -> cidf::Result<()> {
        if self.refuse.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(cidf::Error::Transport {
                kind: cidf::TransportKind::Other,
                detail: "refused on purpose".to_owned(),
            });
        }
        self.statuses
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((sha.to_owned(), status.clone()));
        Ok(())
    }

    fn say(&self, line: &str) {
        self.lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(line.to_owned());
    }
}
