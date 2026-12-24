# cidn

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

The notice letter of the forge family `cid`: what a push queue says about a change, as typed values.

A push queue tells the people and agents who push to it what happened to their change through one channel: a commit
status of context `queue` on the tip of the change (`pending`, `success` or `failure`, with a description) and, for the
log of the run, lines that start with `queue: `. Other tools read these words (a waiting tool reads the rejection, a
person reads the description to learn why), so a changed word is a changed interface. This letter gives the words one
home.

The notices that tell the owner the factory needs a person are not this letter's, and it sends nothing of its own for
them. The dispatcher writes gauges about that (`cida status --textfile`); alert rules over them belong to
[cidm](https://git.corbet.ch/corbet-forge/cidm), which declares none yet.

| Package | Kind | What |
|---|---|---|
| [`cidn`](cidn/) | library | `Notice` (one variant per notice, with the values that go into it), `Notice::status()` and `Notice::line()`, the `Sink` trait, `announce`, `ForgeStatusSink` (through [cidf](https://git.corbet.ch/corbet-forge/cidf)) and `MemorySink` (for tests) |

```rust
use cidn::{announce, ForgeStatusSink, Notice, Reason};

// `sink` is a ForgeStatusSink built over a cidf client; `sha` is the tip of the queue entry
announce(&sink, &Notice::Rejected { entry: "my-change".into(), reason: Reason::Conflict }, Some(sha))?;
// says:  queue: REJECTED queue/my-change: conflicts with main or an earlier queue entry: rebase onto main and push again
// sets:  failure on `sha`, context queue, "rejected: conflicts with main or an earlier queue entry: rebase onto main and push again"
```

## How the texts are proven

The texts come from a shell queue and are the same, byte for byte.

* `cidn/tests/expected.tsv` holds, for every notice, what the shell's own `say` and `status` functions print (and the JSON
  payload its `status` would post) under fixed synthetic values.
* `cargo test` renders every `Notice` and compares it with that file, and posts every status through a fake forge
  (`cidf::testing::FakeForgejo`) and compares the body with the shell's payload.
* The other half, that the shell still says what the file says, is a test that lives with the shell's scripts: it reads
  every `say`, `status` and `reject` call of the scripts, requires each text and state, and renders them with the scripts'
  own functions into the same file. When a text of the shell changes on purpose, that file and the matching `Notice` change
  in one step.

## The `testing` feature

`MemorySink` (a sink that keeps what it is told) is behind the feature `testing`, like cidf's `FakeForgejo`; this crate's
own tests switch it on.

## Two things that look odd and are on purpose

* A list of paths in a "conflict only on generated files" line ends in a space before the closing bracket
  (`(a.json b.json ); regenerated`): the shell turns newlines into spaces and leaves the last one.
* The red jobs of a "queue stopped" status are cut to 150 characters, counted as characters and not bytes. The
  generator's error in a rejection is cut to 300 characters, counted the same way.

CI is declared once, in `.ci/ccid.toml`.
Releases are declared in `.ci/release.toml` and cut on demand through `cidr` as a forge-only release (`v<version>`, source archive `cidn-<version>-src.tar.gz`, no external registry).

## Licence

LGPL-3.0-only WITH LGPL-3.0-linking-exception (see `LICENSE` and `LICENSES/`).
