use cidf::http::{Http, Method, Request, Response};
use cidf::testing::FakeForgejo;
use cidf::{connect, Forge, Kind, RepoId, Token};
use cidn::{
    announce, Error, ForgeStatusSink, MemorySink, Notice, Reason, Sink, Status, StatusState,
};
use std::sync::Arc;

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// The fake forge records every request; it has no route for a commit status, so this answers that one write as the
/// forge does (201 with the status) after the fake has logged it.
struct Accepting(Arc<FakeForgejo>);

impl Http for Accepting {
    fn send(&self, request: &Request) -> cidf::Result<Response> {
        let seen = self.0.send(request);
        if request.method == Method::Post && request.url.contains("/statuses/") {
            let body: serde_json::Value =
                serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).unwrap();
            let answered = serde_json::json!({
                "status": body["state"], "context": body["context"], "description": body["description"],
                "target_url": body["target_url"], "created_at": "2026-12-19T00:00:00Z"
            });
            return Ok(Response {
                status: 201,
                headers: vec![],
                body: answered.to_string().into_bytes(),
                url: request.url.clone(),
            });
        }
        seen
    }
}

fn sink(fake: &Arc<FakeForgejo>) -> ForgeStatusSink {
    let forge = Forge::new(Kind::Forgejo, FakeForgejo::BASE).unwrap();
    let api = connect(
        forge,
        Arc::new(Accepting(fake.clone())),
        Some(Token::new("example-token")),
    );
    ForgeStatusSink::new(api, RepoId::new("example-org", "example-repo"))
}

/// The expected payloads are what the shell's own `status` function posted, canonical (`jq -S -c`): tests/expected.tsv.
fn payload_of(variant: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/expected.tsv"))
        .unwrap();
    let row = text
        .lines()
        .find(|l| l.split('\t').next() == Some(variant))
        .unwrap();
    serde_json::from_str(row.split('\t').nth(4).unwrap()).unwrap()
}

fn posted(fake: &FakeForgejo) -> Vec<(String, serde_json::Value)> {
    fake.writes()
        .into_iter()
        .map(|w| (w.path, w.body.unwrap()))
        .collect()
}

#[test]
fn the_body_posted_is_the_payload_of_the_shell() {
    let fake = Arc::new(FakeForgejo::new());
    let sink = sink(&fake);
    let cases: Vec<(&str, Notice)> = vec![
        ("landed", Notice::Landed),
        (
            "in_batch",
            Notice::InBatch {
                batch_ref: "queue-batch/1001-3".into(),
            },
        ),
        ("handover_failed", Notice::HandoverFailed { run: 1001 }),
        (
            "gave_up_multibyte",
            Notice::GaveUp {
                red: "äöüß日本語".repeat(30),
                run: 1001,
            },
        ),
        (
            "rejected_conflict",
            Notice::Rejected {
                entry: "example-entry".into(),
                reason: Reason::Conflict,
            },
        ),
    ];
    for (variant, notice) in &cases {
        announce(&sink, notice, Some(SHA)).unwrap();
        let (path, body) = posted(&fake).pop().unwrap();
        assert_eq!(
            path,
            format!("/repos/example-org/example-repo/statuses/{SHA}")
        );
        // The shell leaves `target_url` out when it has no address; cidf's `set_status` always writes the key, empty. That
        // is the one difference, and it is exactly that: remove the empty key and the bodies are equal.
        let mut body = body;
        assert_eq!(body["target_url"], "", "{variant}");
        body.as_object_mut().unwrap().remove("target_url");
        assert_eq!(body, payload_of(variant), "{variant}");
    }
}

#[test]
fn an_address_goes_through_unchanged() {
    let fake = Arc::new(FakeForgejo::new());
    let sink = sink(&fake);
    let status = Status {
        state: StatusState::Success,
        description: "landed on main".into(),
        target_url: Some("https://forge.example/example/runs/1".into()),
    };
    sink.set_status(SHA, &status).unwrap();
    let (_, body) = posted(&fake).pop().unwrap();
    assert_eq!(body, payload_of("status_with_url"));
}

#[test]
fn a_status_the_forge_refuses_is_said_and_not_fatal() {
    // the forge answers 500 below this path: the shell's `status` says "could not set the status of <sha>" and goes on
    let fake = Arc::new(FakeForgejo::new());
    fake.failing("/repos/example-org/example-repo/statuses", 500);
    let forge = Forge::new(Kind::Forgejo, FakeForgejo::BASE).unwrap();
    let refusing = ForgeStatusSink::new(
        connect(forge, fake.clone(), Some(Token::new("t"))),
        RepoId::new("example-org", "example-repo"),
    );
    assert!(refusing
        .set_status(SHA, &Notice::Landed.status().unwrap())
        .is_err());
    assert_eq!(fake.writes().len(), 1, "the forge was asked once");
    // `announce` turns the refusal into the line, whatever the sink
    let memory = MemorySink::new();
    memory.refuse_statuses();
    announce(&memory, &Notice::Landed, Some(SHA)).unwrap();
    assert_eq!(
        memory.lines(),
        vec![format!("queue: could not set the status of {SHA}")]
    );
    assert!(memory.statuses().is_empty());
}

#[test]
fn a_commit_that_is_not_a_full_id_is_refused_before_the_forge_is_asked() {
    let fake = Arc::new(FakeForgejo::new());
    let sink = sink(&fake);
    assert!(sink
        .set_status("main", &Notice::Landed.status().unwrap())
        .is_err());
    assert!(sink
        .set_status("", &Notice::Landed.status().unwrap())
        .is_err());
    assert!(fake.requests().is_empty());
}

#[test]
fn rejected_says_its_line_first_and_then_sets_its_status() {
    let memory = MemorySink::new();
    let notice = Notice::Rejected {
        entry: "example-entry".into(),
        reason: Reason::Conflict,
    };
    announce(&memory, &notice, Some(SHA)).unwrap();
    assert_eq!(
        memory.lines(),
        vec!["queue: REJECTED queue/example-entry: conflicts with main or an earlier queue entry: rebase onto main and push again"]
    );
    let statuses = memory.statuses();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].0, SHA);
    assert_eq!(statuses[0].1.state, StatusState::Failure);
}

#[test]
fn a_notice_without_a_status_needs_no_commit_and_one_with_a_status_does() {
    let memory = MemorySink::new();
    announce(&memory, &Notice::QueueEmpty, None).unwrap();
    assert_eq!(memory.lines(), vec!["queue: the queue is empty"]);
    assert_eq!(
        announce(&memory, &Notice::Landed, None),
        Err(Error::NoCommit)
    );
    assert_eq!(
        memory.lines().len(),
        1,
        "nothing is said when the notice is refused"
    );
    assert!(memory.statuses().is_empty());
}

#[test]
fn a_status_notice_has_no_line_and_a_line_notice_no_status() {
    let memory = MemorySink::new();
    announce(&memory, &Notice::Landed, Some(SHA)).unwrap();
    assert!(memory.lines().is_empty());
    announce(&memory, &Notice::MainMoved, None).unwrap();
    assert_eq!(memory.statuses().len(), 1);
    assert_eq!(memory.lines().len(), 1);
}

#[test]
fn the_fake_forge_is_never_asked_for_anything_but_the_status() {
    let fake = Arc::new(FakeForgejo::new());
    announce(
        &sink(&fake),
        &Notice::InBatch {
            batch_ref: "queue-batch/1-1".into(),
        },
        Some(SHA),
    )
    .unwrap();
    assert_eq!(fake.requests().len(), 1);
}

#[test]
fn the_refusal_reads_as_a_sentence() {
    assert_eq!(
        Error::NoCommit.to_string(),
        "the notice sets a commit status and no commit was given"
    );
}
