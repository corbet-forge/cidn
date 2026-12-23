//! Every notice renders the text the shell queue prints: `expected.tsv` is what the shell's own `say` and `status` functions
//! print for the texts of the queue's scripts under fixed synthetic values (the check that the scripts still say that lives with them).
use cidn::{Notice, Reason};
use std::collections::BTreeMap;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn s(x: &str) -> String {
    x.to_owned()
}

fn list(x: &[&str]) -> Vec<String> {
    x.iter().map(|i| s(i)).collect()
}

fn unit(n: usize, pattern: &str) -> String {
    pattern.repeat(n)
}

/// The sample of every row of expected.tsv: the values the shell side renders it with.
fn samples() -> Vec<(&'static str, Notice)> {
    let batch = "queue-batch/1001-3";
    let ab = list(&["example-a", "example-b"]);
    vec![
        ("status_not_set", Notice::StatusNotSet { sha: s(SHA) }),
        (
            "rejected_conflict",
            Notice::Rejected {
                entry: s("example-entry"),
                reason: Reason::Conflict,
            },
        ),
        (
            "rejected_signed",
            Notice::Rejected {
                entry: s("example-entry"),
                reason: Reason::SignedPaths {
                    paths: s("secrets/example-a secrets/example-b"),
                },
            },
        ),
        (
            "rejected_red",
            Notice::Rejected {
                entry: s("example-entry"),
                reason: Reason::Red {
                    workflows: s("ci.yml render.yml"),
                },
            },
        ),
        (
            "rejected_generator",
            Notice::Rejected {
                entry: s("example-entry"),
                reason: Reason::Generator {
                    error: s("error: example of the generator"),
                },
            },
        ),
        (
            "in_batch",
            Notice::InBatch {
                batch_ref: s(batch),
            },
        ),
        ("landed", Notice::Landed),
        (
            "gave_up",
            Notice::GaveUp {
                red: s("ci.yml:check-a ci.yml:check-b"),
                run: 1001,
            },
        ),
        (
            "gave_up_long_ascii",
            Notice::GaveUp {
                red: unit(20, "abcdefghij"),
                run: 1001,
            },
        ),
        (
            "gave_up_multibyte",
            Notice::GaveUp {
                red: unit(30, "äöüß日本語"),
                run: 1001,
            },
        ),
        ("handover_failed", Notice::HandoverFailed { run: 1001 }),
        (
            "queue_ref_gone",
            Notice::QueueRefGone {
                entry: s("example-entry"),
            },
        ),
        ("nothing_to_land_status", Notice::NothingToLand),
        (
            "nothing_to_land_log",
            Notice::NothingToLandLog {
                entry: s("example-entry"),
            },
        ),
        (
            "reject_refused_status",
            Notice::RejectRefused {
                reason: s("conflicts with main"),
            },
        ),
        (
            "reject_refused_log",
            Notice::RejectRefusedLog {
                entry: s("example-entry"),
                reason: s("conflicts with main"),
            },
        ),
        (
            "conflict_regenerated",
            Notice::ConflictRegenerated {
                entry: s("example-entry"),
                paths: list(&["gen/a.json", "gen/b.json"]),
            },
        ),
        ("regen_failed", Notice::RegenerationFailed),
        ("generated_fresh", Notice::GeneratedFresh { seconds: 42 }),
        ("regen_touched_signed", Notice::RegenerationTouchedSigned),
        (
            "regenerated",
            Notice::Regenerated {
                changed: list(&["gen/a.json", "gen/b.json"]),
                seconds: 42,
            },
        ),
        ("regen_commit_failed", Notice::RegenerationCommitFailed),
        (
            "cancelled_run",
            Notice::CancelledRun {
                run_id: 77,
                batch_ref: s(batch),
            },
        ),
        (
            "cancel_run_failed",
            Notice::CancelRunFailed {
                run_id: 77,
                batch_ref: s(batch),
            },
        ),
        (
            "cancelled_orphan_moved",
            Notice::CancelledOrphan {
                run_id: 78,
                branch: s("hold/example/topic"),
                tip: Some(s("89abcdef0123456789abcdef0123456789abcdef")),
            },
        ),
        (
            "cancelled_orphan_deleted",
            Notice::CancelledOrphan {
                run_id: 78,
                branch: s("hold/example/topic"),
                tip: None,
            },
        ),
        (
            "cancel_orphan_failed",
            Notice::CancelOrphanFailed {
                run_id: 78,
                branch: s("hold/example/topic"),
            },
        ),
        ("gating_job_failed", Notice::GatingJobFailed { sha: s(SHA) }),
        ("ci_stalled", Notice::CiStalled { sha: s(SHA) }),
        (
            "follow_up_run",
            Notice::FollowUpRun {
                red: s("ci.yml:check-a"),
                attempt: 2,
            },
        ),
        ("follow_up_dispatch_failed", Notice::FollowUpDispatchFailed),
        (
            "failed_twice",
            Notice::FailedTwice {
                red: s("ci.yml:check-a ci.yml:check-b"),
            },
        ),
        (
            "main_red_no_follow_up",
            Notice::MainRedNoFollowUp {
                red: s("ci.yml:check-a"),
            },
        ),
        (
            "gave_up_main_red",
            Notice::GaveUpMainRed {
                red: s("ci.yml:check-a ci.yml:check-b"),
                run: 1001,
            },
        ),
        (
            "fresh_run_dispatched",
            Notice::FreshRunDispatched {
                entries: ab.clone(),
            },
        ),
        ("fresh_run_dispatch_failed", Notice::FreshRunDispatchFailed),
        (
            "own_ci_red",
            Notice::OwnCiRed {
                entries: ab.clone(),
            },
        ),
        (
            "batch_made",
            Notice::BatchMade {
                batch_ref: s(batch),
                entries: ab.clone(),
                sha: s(SHA),
            },
        ),
        (
            "tree_already_green",
            Notice::TreeAlreadyGreen {
                tree: unit(40, "a"),
                verdict_ref: unit(40, "b"),
            },
        ),
        (
            "dispatch_failed",
            Notice::DispatchFailed {
                workflow: s("ci.yml"),
                batch_ref: s(batch),
            },
        ),
        (
            "shadow_dispatch_failed",
            Notice::ShadowDispatchFailed {
                workflow: s("verify.yml"),
                batch_ref: s(batch),
            },
        ),
        (
            "batch_landed",
            Notice::BatchLanded {
                sha: s(SHA),
                entries: ab.clone(),
            },
        ),
        ("main_moved", Notice::MainMoved),
        ("lander_refused", Notice::LanderRefused { exit: 4 }),
        (
            "ci_timed_out",
            Notice::CiTimedOut {
                sha: s(SHA),
                seconds: 3600,
            },
        ),
        ("transient_red", Notice::TransientRed { sha: s(SHA) }),
        (
            "main_red",
            Notice::MainRed {
                short: s("abc1234"),
                entries: ab,
            },
        ),
        ("bisecting", Notice::Bisecting { count: 3 }),
        (
            "pruned_stale_batch",
            Notice::PrunedStaleBatch {
                batch_ref: s("queue-batch/1001-2"),
                committed: s("2026-12-17T21:33:20+01:00"),
            },
        ),
        (
            "prune_failed",
            Notice::PruneFailed {
                batch_ref: s("queue-batch/1001-2"),
            },
        ),
        ("another_run_working", Notice::AnotherRunWorking),
        ("stale_lock_removed", Notice::StaleLockRemoved { run: 1000 }),
        ("queue_empty", Notice::QueueEmpty),
        (
            "runner_fault_rerun",
            Notice::RunnerFaultRerun {
                workflow: s("fleet.yml"),
                run_id: 10545150,
            },
        ),
        (
            "runner_fault_rerun_refused",
            Notice::RunnerFaultRerunRefused {
                workflow: s("fleet.yml"),
                run_id: 10545150,
            },
        ),
        (
            "runner_fault_exhausted",
            Notice::RunnerFaultExhausted {
                times: 2,
                names: list(&["fleet:fleet", "history:history"]),
            },
        ),
        ("round_cap", Notice::RoundCap),
        (
            "hold_budget",
            Notice::HoldBudget {
                held: 10000,
                budget: 9000,
                waiting: 3,
            },
        ),
    ]
}

struct Row {
    state: String,
    description: String,
    line: String,
    payload: String,
}

fn expected() -> BTreeMap<String, Row> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/expected.tsv"))
        .unwrap();
    text.lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "a row of expected.tsv has five columns: {l}");
            (
                f[0].to_owned(),
                Row {
                    state: f[1].to_owned(),
                    description: f[2].to_owned(),
                    line: f[3].to_owned(),
                    payload: f[4].to_owned(),
                },
            )
        })
        .collect()
}

#[test]
fn every_notice_renders_what_the_shell_prints() {
    let expected = expected();
    let samples = samples();
    for (name, notice) in &samples {
        let row = expected
            .get(*name)
            .unwrap_or_else(|| panic!("no row {name} in expected.tsv"));
        match notice.status() {
            Some(status) => {
                assert_eq!(status.state.as_str(), row.state, "{name}: state");
                assert_eq!(status.description, row.description, "{name}: description");
                assert_eq!(
                    status.target_url, None,
                    "{name}: the shell never sets an address"
                );
            }
            None => {
                assert_eq!(row.state, "-", "{name}: the shell sets a status");
                assert_eq!(row.description, "-", "{name}: the shell sets a status");
            }
        }
        match notice.line() {
            Some(line) => assert_eq!(line, row.line, "{name}: line"),
            None => assert_eq!(row.line, "-", "{name}: the shell says a line"),
        }
        assert_eq!(
            row.payload == "-",
            notice.status().is_none(),
            "{name}: payload"
        );
    }
}

#[test]
fn the_samples_and_the_table_list_the_same_notices() {
    let expected = expected();
    let mut ours: Vec<&str> = samples().iter().map(|(n, _)| *n).collect();
    ours.sort_unstable();
    // `status_with_url` is a synthetic row of the sink test
    let theirs: Vec<&str> = expected
        .keys()
        .map(String::as_str)
        .filter(|k| *k != "status_with_url")
        .collect();
    assert_eq!(ours, theirs);
}

/// The variants of `Notice`, read from its source: a variant added there and not sampled here fails this test.
fn variants_in_source() -> std::collections::BTreeSet<String> {
    let src =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/notice.rs")).unwrap();
    let body = src
        .split("pub enum Notice {")
        .nth(1)
        .expect("the enum Notice is in src/notice.rs");
    let body = body.split("\n}\n").next().unwrap();
    body.lines()
        // a variant starts at four spaces of indentation with a capital letter; its fields are deeper, comments start with `/` or `#`
        .filter(|l| {
            l.starts_with("    ") && l.chars().nth(4).is_some_and(|c| c.is_ascii_uppercase())
        })
        .map(|l| {
            l.trim()
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn every_variant_has_a_sample() {
    let sampled: std::collections::BTreeSet<String> = samples()
        .iter()
        .map(|(_, n)| {
            format!("{n:?}")
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(variants_in_source(), sampled);
    assert!(
        sampled.len() > 40,
        "the source reading found the variants: {}",
        sampled.len()
    );
}

#[test]
fn a_tip_that_is_empty_is_a_deleted_branch() {
    let moved_to_nothing = Notice::CancelledOrphan {
        run_id: 1,
        branch: s("b"),
        tip: Some(String::new()),
    };
    let deleted = Notice::CancelledOrphan {
        run_id: 1,
        branch: s("b"),
        tip: None,
    };
    assert_eq!(moved_to_nothing.line(), deleted.line());
}

#[test]
fn the_long_red_is_cut_to_150_characters_not_bytes() {
    let long = Notice::GaveUp {
        red: unit(30, "äöüß日本語"),
        run: 1,
    }
    .status()
    .unwrap()
    .description;
    let red = long
        .strip_prefix("queue stopped after 2 attempts, red: ")
        .unwrap()
        .strip_suffix(" (run 1)")
        .unwrap();
    assert_eq!(red.chars().count(), 150);
    assert!(red.len() > 150, "multibyte: more bytes than characters");
    // a red of exactly 150 characters and of one less are not cut
    for n in [149usize, 150] {
        let d = Notice::GaveUp {
            red: "r".repeat(n),
            run: 1,
        }
        .status()
        .unwrap()
        .description;
        assert!(d.contains(&format!("red: {} (run", "r".repeat(n))));
    }
    assert_eq!(
        Notice::GaveUp {
            red: String::new(),
            run: 1
        }
        .status()
        .unwrap()
        .description,
        "queue stopped after 2 attempts, red:  (run 1)"
    );
}

#[test]
fn the_long_generator_error_is_cut_to_300_characters_not_bytes() {
    let rejected = |error: String| Notice::Rejected {
        entry: s("example-entry"),
        reason: Reason::Generator { error },
    };
    // 420 characters of 2 and 3 bytes each; the first 300 are 42 whole patterns and 6 characters of the next
    let long = rejected(unit(60, "äöüß日本語"));
    let cut = unit(42, "äöüß日本語") + "äöüß日本";
    assert_eq!(cut.chars().count(), 300);
    let why = format!("the generator failed on this names entry: {cut}");
    assert_eq!(
        long.status().unwrap().description,
        format!("rejected: {why}")
    );
    assert_eq!(
        long.line().unwrap(),
        format!("queue: REJECTED queue/example-entry: {why}")
    );
    // an error of exactly 300 characters and of one less are not cut, one of 301 is
    for (n, kept) in [(299usize, 299usize), (300, 300), (301, 300)] {
        assert_eq!(
            rejected("é".repeat(n)).status().unwrap().description,
            format!(
                "rejected: the generator failed on this names entry: {}",
                "é".repeat(kept)
            )
        );
    }
}
