//! The notices of the push queue, as typed values.
//!
//! The queue tells people and agents what happened to their ref through one channel: a commit status of context `queue` on the
//! ref's tip (`pending`, `success` or `failure`, with a description) and, for the run's log, lines that start with `queue: `.
//! A waiting tool reads the rejection and a worker reads the description to learn why, so the words are an interface.
//! [`Notice`] holds every one of them, with the values that go into it, and renders them; a [`Sink`] says them
//! ([`ForgeStatusSink`] through the forge; with the feature `testing`, `MemorySink` keeps them for a test).
//!
//! The texts are those of the shell queue it was extracted from, byte for byte. `tests/expected.tsv` holds what the shell's
//! own functions print for a fixed set of synthetic values, and the tests of this crate compare every `Notice` with it. The
//! check that the shell still says that lives with the shell, next to its scripts.
mod notice;
mod sink;

pub use cidf::StatusState;
pub use notice::{
    Notice, Reason, Status, CONTEXT, GAVE_UP_RED_CHARS, GENERATOR_ERROR_CHARS, LINE_PREFIX,
};
#[cfg(feature = "testing")]
pub use sink::MemorySink;
pub use sink::{announce, Error, ForgeStatusSink, Sink};
