use cidf::StatusState;

/// The context of every commit status the queue sets.
pub const CONTEXT: &str = "queue";
/// What every log line starts with.
pub const LINE_PREFIX: &str = "queue: ";
/// The most characters of the red jobs a "gave up" status carries.
pub const GAVE_UP_RED_CHARS: usize = 150;
/// The most characters of the generator's error a "the generator failed" rejection carries.
pub const GENERATOR_ERROR_CHARS: usize = 300;

/// A commit status to set on the tip of a queue entry (the context is [`CONTEXT`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub state: StatusState,
    pub description: String,
    /// Only when there is one: the shell queue never passes one, and its payload then has no `target_url`.
    pub target_url: Option<String>,
}

/// Why an entry was taken out of the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The entry does not merge with main or with an entry before it.
    Conflict,
    /// The entry changes signed paths and is not a fast-forward of the batch. `paths` is the configured list, as it was
    /// given (space separated).
    SignedPaths { paths: String },
    /// The full CI of the batch made of this entry alone is red. `workflows` is the configured list, as it was given
    /// (space separated).
    Red { workflows: String },
    /// The generator of the committed generated files failed and the entry, one that changes the names, was alone in its
    /// batch. `error` is one line of the generator's output; the text carries its first [`GENERATOR_ERROR_CHARS`]
    /// characters (counted as in [`Notice::GaveUp`]).
    Generator { error: String },
}

impl Reason {
    pub fn text(&self) -> String {
        match self {
            Reason::Conflict => {
                "conflicts with main or an earlier queue entry: rebase onto main and push again".to_owned()
            }
            Reason::SignedPaths { paths } => format!(
                "changes signed paths ({paths}) and is not a fast-forward of the batch: rebase onto main, sign, and push again (the queue never rewrites or merges a signed change)"
            ),
            Reason::Red { workflows } => {
                format!("the full ci of the batch with this ref alone is red ({workflows})")
            }
            Reason::Generator { error } => format!(
                "the generator failed on this names entry: {}",
                cut_chars(error, GENERATOR_ERROR_CHARS)
            ),
        }
    }
}

/// Everything the queue says. An `entry` is the name of a queue entry, the part of its ref after `queue/`; a `batch_ref`
/// or `branch` is a full ref name. Lists are rendered the way the shell joins them: one space between the items, except
/// where a variant says otherwise.
///
/// A notice has a [`status`](Notice::status), a [`line`](Notice::line), or both ([`Notice::Rejected`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    // ---- the commit statuses (and the lines that go with them) ----
    /// The entry was taken out of the queue (renamed to `queue-rejected/`). Line and status; the line comes first.
    Rejected {
        entry: String,
        reason: Reason,
    },
    /// Status `pending`: the entry is part of this batch.
    InBatch {
        batch_ref: String,
    },
    /// Status `success`: the entry is on main.
    Landed,
    /// Status `failure`: the queue stopped for good with the entry waiting. `red` is the red jobs, cut to
    /// [`GAVE_UP_RED_CHARS`] characters when said (a character is a Unicode scalar value, which is what bash counts in a
    /// UTF-8 locale).
    GaveUp {
        red: String,
        run: u64,
    },
    /// Status `pending`: the run ended at its time budget and could not start the next one.
    HandoverFailed {
        run: u64,
    },

    /// Status `success`: the entry adds nothing to main, so nothing lands for it.
    NothingToLand,
    /// Status `failure`: the forge refused the rename to `queue-rejected/`, so the entry stays queued.
    /// `reason` is the rejection reason text, as the shell's `reject` is given it.
    RejectRefused {
        reason: String,
    },

    // ---- log lines only ----
    /// A queue ref vanished between the listing and its use; the entry is skipped.
    QueueRefGone {
        entry: String,
    },
    /// The entry adds nothing to main: said, then dropped (see [`Notice::NothingToLand`] for its status).
    NothingToLandLog {
        entry: String,
    },
    /// The forge refused the rename to `queue-rejected/`, so the entry stays queued, said.
    /// `reason` is the rejection reason text, as the shell's `reject` is given it.
    RejectRefusedLog {
        entry: String,
        reason: String,
    },

    // ---- log lines only ----
    /// A status could not be set (said by the sink when the forge refuses one, see [`crate::announce`]).
    StatusNotSet {
        sha: String,
    },
    /// A merge conflicted only on generated files and was completed with them regenerated. `paths` are rendered each
    /// followed by a space, as the shell's `tr '\n' ' '` leaves them (so the list ends in a space).
    ConflictRegenerated {
        entry: String,
        paths: Vec<String>,
    },
    RegenerationFailed,
    /// `seconds` is the time the check took.
    GeneratedFresh {
        seconds: i64,
    },
    RegenerationTouchedSigned,
    /// `changed` and the like are rendered each followed by a space (see [`Notice::ConflictRegenerated`]).
    Regenerated {
        changed: Vec<String>,
        seconds: i64,
    },
    RegenerationCommitFailed,
    /// A run of the batch ref was cancelled, its verdict being red already.
    CancelledRun {
        run_id: u64,
        batch_ref: String,
    },
    CancelRunFailed {
        run_id: u64,
        batch_ref: String,
    },
    /// A run of a ref that moved (`tip` is its new tip) or was deleted (`tip` is `None`) was cancelled.
    CancelledOrphan {
        run_id: u64,
        branch: String,
        tip: Option<String>,
    },
    CancelOrphanFailed {
        run_id: u64,
        branch: String,
    },
    GatingJobFailed {
        sha: String,
    },
    CiStalled {
        sha: String,
    },
    /// The same refs failed again on the same main: one follow-up run, `attempt` being the number of that run.
    FollowUpRun {
        red: String,
        attempt: u32,
    },
    FollowUpDispatchFailed,
    FailedTwice {
        red: String,
    },
    /// The same refs on the same main failed with main red too: the same sources are not run again.
    MainRedNoFollowUp {
        red: String,
    },
    /// Status `failure`: the queue stopped with the entry waiting and main red too. `red` is cut as in
    /// [`Notice::GaveUp`].
    GaveUpMainRed {
        red: String,
        run: u64,
    },
    /// A fresh queue run was dispatched for these entries (joined by a space).
    FreshRunDispatched {
        entries: Vec<String>,
    },
    FreshRunDispatchFailed,
    /// Entries whose own CI is red on their tip go each alone after the batch (joined by a space).
    OwnCiRed {
        entries: Vec<String>,
    },
    BatchMade {
        batch_ref: String,
        entries: Vec<String>,
        sha: String,
    },
    /// A tree was checked green before: no CI run. `verdict_ref` is the commit that carries the green runs.
    TreeAlreadyGreen {
        tree: String,
        verdict_ref: String,
    },
    DispatchFailed {
        workflow: String,
        batch_ref: String,
    },
    ShadowDispatchFailed {
        workflow: String,
        batch_ref: String,
    },
    /// The batch is on main (the entries joined by a space). Not the status [`Notice::Landed`].
    BatchLanded {
        sha: String,
        entries: Vec<String>,
    },
    MainMoved,
    /// The lander refused with this exit code.
    LanderRefused {
        exit: i32,
    },
    /// The CI did not answer within `seconds` (the configured wait).
    CiTimedOut {
        sha: String,
        seconds: u64,
    },
    TransientRed {
        sha: String,
    },
    /// Main itself is red; `short` is the abbreviated commit id of main's tip.
    MainRed {
        short: String,
        entries: Vec<String>,
    },
    Bisecting {
        count: usize,
    },
    /// A stale batch ref was removed; `committed` is the commit's time as `date -Is` writes it (ISO 8601, seconds, the
    /// machine's zone): the zone is the caller's to know, so the value arrives formatted.
    PrunedStaleBatch {
        batch_ref: String,
        committed: String,
    },
    PruneFailed {
        batch_ref: String,
    },
    AnotherRunWorking,
    // ---- runner faults: a job that did not run is no verdict ----
    /// A job of a run did not run (the runner's fault): the queue re-runs the workflow's run `run_id`.
    RunnerFaultRerun {
        workflow: String,
        run_id: u64,
    },
    /// The forge refused that re-run; the refs stay queued.
    RunnerFaultRerunRefused {
        workflow: String,
        run_id: u64,
    },
    /// The jobs `names` (each `job:name`, joined by a space) still did not run after `times` runs in all (the first run
    /// and its re-runs); the refs stay queued, never bisected, never rejected.
    RunnerFaultExhausted {
        times: u32,
        names: Vec<String>,
    },
    // ---- the lock (the queue lock) ----
    StaleLockRemoved {
        run: u64,
    },
    QueueEmpty,
    RoundCap,
    /// The holder worked `held` seconds of its `budget` and hands `waiting` entries to a fresh run.
    HoldBudget {
        held: i64,
        budget: u64,
        waiting: usize,
    },
}

/// The first `max` characters of `text` (what bash's `${text:0:max}` gives in a UTF-8 locale; in the C locale bash counts
/// bytes and could cut inside a character, which is not intended).
fn cut_chars(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

fn words(items: &[String]) -> String {
    items.join(" ")
}

/// Each item followed by one space: the shell turns a list of lines into words with `tr '\n' ' '`, which leaves the last
/// one a trailing space too.
fn spaced(items: &[String]) -> String {
    items.iter().map(|i| format!("{i} ")).collect()
}

impl Notice {
    /// The commit status this notice sets, if it is one.
    pub fn status(&self) -> Option<Status> {
        let (state, description) = match self {
            Notice::Rejected { reason, .. } => (StatusState::Failure, format!("rejected: {}", reason.text())),
            Notice::InBatch { batch_ref } => (StatusState::Pending, format!("in batch {batch_ref}")),
            Notice::Landed => (StatusState::Success, "landed on main".to_owned()),
            Notice::GaveUp { red, run } => (
                StatusState::Failure,
                format!(
                    "queue stopped after 2 attempts, red: {} (run {run})",
                    cut_chars(red, GAVE_UP_RED_CHARS)
                ),
            ),
            Notice::GaveUpMainRed { red, run } => (
                StatusState::Failure,
                format!(
                    "queue stopped, main is red too and is not run again, red: {} (run {run})",
                    cut_chars(red, GAVE_UP_RED_CHARS)
                ),
            ),
            Notice::HandoverFailed { run } => (
                StatusState::Pending,
                format!(
                    "queue run {run} ended at its time budget and could not start the next one: the next push to queue/** starts it"
                ),
            ),
            Notice::NothingToLand => (StatusState::Success, "nothing to land: main already holds it".to_owned()),
            Notice::RejectRefused { reason } => (
                StatusState::Failure,
                format!(
                    "not rejected, the forge refused the rename to queue-rejected, the ref stays queued: {reason}"
                ),
            ),
            _ => return None,
        };
        Some(Status {
            state,
            description,
            target_url: None,
        })
    }

    /// The log line this notice is, if it is one (without a line end).
    pub fn line(&self) -> Option<String> {
        let text = match self {
            Notice::Rejected { entry, reason } => format!("REJECTED queue/{entry}: {}", reason.text()),
            Notice::InBatch { .. }
            | Notice::Landed
            | Notice::GaveUp { .. }
            | Notice::GaveUpMainRed { .. }
            | Notice::HandoverFailed { .. }
            | Notice::NothingToLand
            | Notice::RejectRefused { .. } => return None,
            Notice::QueueRefGone { entry } => {
                format!("queue/{entry}: gone meanwhile (deleted by its lane), skipped")
            }
            Notice::NothingToLandLog { entry } => {
                format!("queue/{entry}: nothing to land, main already holds it")
            }
            Notice::RejectRefusedLog { entry, reason } => format!(
                "could not reject queue/{entry}: the forge refused the rename to queue-rejected, so it stays queued ({reason})"
            ),
            Notice::StatusNotSet { sha } => format!("could not set the status of {sha}"),
            Notice::ConflictRegenerated { entry, paths } => format!(
                "queue/{entry}: conflict only on generated files ({}); regenerated",
                spaced(paths)
            ),
            Notice::RegenerationFailed => {
                "regeneration after the merges failed: the batch stays as merged".to_owned()
            }
            Notice::GeneratedFresh { seconds } => {
                format!("generated files fresh after the merges ({seconds} s)")
            }
            Notice::RegenerationTouchedSigned => {
                "regeneration touched signed paths: skipped, the batch stays as merged".to_owned()
            }
            Notice::Regenerated { changed, seconds } => format!(
                "generated files regenerated after merging ({}) in {seconds} s",
                spaced(changed)
            ),
            Notice::RegenerationCommitFailed => {
                "regeneration commit failed: the batch stays as merged".to_owned()
            }
            Notice::CancelledRun { run_id, batch_ref } => {
                format!("cancelled run {run_id} of {batch_ref} (its verdict is red already)")
            }
            Notice::CancelRunFailed { run_id, batch_ref } => {
                format!("could not cancel run {run_id} of {batch_ref} (it ends by itself)")
            }
            Notice::CancelledOrphan { run_id, branch, tip } => {
                let what = match tip {
                    Some(tip) if !tip.is_empty() => format!("moved to {tip}"),
                    _ => "deleted".to_owned(),
                };
                format!("cancelled run {run_id} of {branch} ({what})")
            }
            Notice::CancelOrphanFailed { run_id, branch } => {
                format!("could not cancel run {run_id} of {branch} (it ends by itself)")
            }
            Notice::GatingJobFailed { sha } => {
                format!("a gating job on {sha} failed: red without waiting for the rest of the run")
            }
            Notice::CiStalled { sha } => {
                format!("ci of {sha} is stalled: a job failed and nothing runs or waits (red)")
            }
            Notice::FollowUpRun { red, attempt } => format!(
                "the same refs on the same main failed (red: {red}): one follow-up run, attempt {attempt}"
            ),
            Notice::FollowUpDispatchFailed => {
                "could not dispatch the follow-up; the next push starts a run".to_owned()
            }
            Notice::FailedTwice { red } => {
                format!("failed twice (red: {red}); stopped, the refs stay queued: the next push starts a run")
            }
            Notice::MainRedNoFollowUp { red } => format!(
                "main is red too (red: {red}): no follow-up run; stopped, the refs stay queued: the next push starts a run"
            ),
            Notice::FreshRunDispatched { entries } => {
                format!("dispatched a fresh queue run for: {}", words(entries))
            }
            Notice::FreshRunDispatchFailed => {
                "could not dispatch a fresh queue run; the next push starts one".to_owned()
            }
            Notice::OwnCiRed { entries } => {
                format!("own ci red on the tip, each alone after the batch: {}", words(entries))
            }
            Notice::BatchMade { batch_ref, entries, sha } => {
                format!("batch {batch_ref}: {} -> {sha}", words(entries))
            }
            Notice::TreeAlreadyGreen { tree, verdict_ref } => {
                format!("tree {tree} was checked green at {verdict_ref}: no ci run")
            }
            Notice::DispatchFailed { workflow, batch_ref } => {
                format!("could not dispatch {workflow} on {batch_ref}")
            }
            Notice::ShadowDispatchFailed { workflow, batch_ref } => format!(
                "shadow workflow {workflow} could not be dispatched on {batch_ref} (ignored: it never gates)"
            ),
            Notice::BatchLanded { sha, entries } => format!("LANDED {sha} ({})", words(entries)),
            Notice::MainMoved => "main moved while the batch ran: again on the new main".to_owned(),
            Notice::LanderRefused { exit } => format!("the lander refused (exit {exit}); the refs stay queued"),
            Notice::CiTimedOut { sha, seconds } => {
                format!("ci of {sha} did not answer in {seconds}s; the refs stay queued")
            }
            Notice::TransientRed { sha } => format!(
                "the red of {sha} is a forge connection reset in a job's fetch step, not a verdict: the same batch again, once"
            ),
            Notice::MainRed { short, entries } => {
                format!("main itself is red (its ci run on {short}): {} stays queued", words(entries))
            }
            Notice::Bisecting { count } => format!("red: bisecting {count} refs"),
            Notice::PrunedStaleBatch { batch_ref, committed } => {
                format!("pruned the stale batch ref {batch_ref} (commit {committed})")
            }
            Notice::PruneFailed { batch_ref } => {
                format!("could not prune the stale batch ref {batch_ref} (ignored)")
            }
            Notice::AnotherRunWorking => {
                "another queue run is working; this one ends (it takes the refs that arrive meanwhile)".to_owned()
            }
            Notice::RunnerFaultRerun { workflow, run_id } => {
                format!("runner fault, not a verdict: re-running {workflow} {run_id}")
            }
            Notice::RunnerFaultRerunRefused { workflow, run_id } => {
                format!("could not re-run {workflow} {run_id} (the forge refused); the refs stay queued")
            }
            Notice::RunnerFaultExhausted { times, names } => format!(
                "did not run {times} times: runner fault ({}); the refs stay queued",
                words(names)
            ),
            Notice::StaleLockRemoved { run } => format!("removing the stale lock of run {run}"),
            Notice::QueueEmpty => "the queue is empty".to_owned(),
            Notice::RoundCap => "50 rounds in one run: handing the waiting refs to a fresh run".to_owned(),
            Notice::HoldBudget { held, budget, waiting } => format!(
                "this run has held the queue for {held} s (budget {budget} s): handing {waiting} waiting ref(s) to a fresh run"
            ),
        };
        Some(format!("{LINE_PREFIX}{text}"))
    }
}
