NAME: git-policy-cli-a-commit-refused-for-its-admission-record-carries-the-operating-systems-answer
KIND: fix
ISSUES: 6289
TITLE: The journal line of a commit whose admission record cannot be written names the error the write met
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/service/service_busy.rs :: Ok(Decision::Lost(_)) | Err(_) => admission.unavailable.push(id.clone()),
QUOTE: package/git-policy/cli/src/native/service/service_server_landing_one_group.rs :: "the request {id} could not be admitted to its group (the record of the landing thread cannot be written), so it is answered with a failure and not landed"
QUOTE: AGENTS.md :: Every `catch (error)` uses its binding: log the caught value (even expected) or rethrow.
QUOTE: doc/troubleshooting/git-policy-cli-a-slow-side-reference-write-failed-a-held-commit.md :: So 177 s is that read plus the 127 s write, and the answer that was sent was wrong about the commit, which is the owner's rule "Commits should never fail".
QUOTE: package/git-policy/cli/src/native/service/service_busy.rs :: /// one that cannot be decided is not landed on a
QUOTE: package/git-policy/cli/SPEC.md :: with the write named in the error and the log and restart commands as the way out.
QUOTE: package/git-policy/cli/SPEC.md :: and a request that cannot be admitted is answered with a failure and not landed.
QUOTE: AGENTS.md :: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
REPORT: the line before and after, read from a real run of the control and not only from the format string; each control red and then green, with its output quoted; where the error was dropped and how it now reaches the line; whether the person's message lets them act once the line is true, as an observation; the question for the owner about landing anyway, with the lines that decide it today; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`. A `git commit` through it is not
served by Git alone: the wrapper sends the change to a commit service that runs for that worktree, and the service takes
the request into a landing group before anything lands.
A request is admitted by writing a record in the journal's group folder, which stands under the wrapper's state folder
(`~/.local/state/monochromatic-git-policy-cli/service/<instance>/busy`, or the same below an absolute `XDG_STATE_HOME`).

That record settles one race: a request its client withdrew while the service was stuck in a write is not landed.
So a request whose record cannot be written is answered with a failure and is not landed.

On 2026-11-12 the disk under the state folder was full while the file system the repository lives on had 559G free, and a
commit of three documentation files to `main` was refused this way.
The issue's evidence is the journal line for it:

```text
monochromatic-git-policy-cli-service: the request eba84070-6ae5-45e9-99ae-1c50cf782bf7 could not be admitted to its
group (the record of the landing thread cannot be written), so it is answered with a failure and not landed
at_ms=1794517571324
```

The person read "The commit service could not finish this commit, so it was not made." and, in the issue's own words,
the journal line "carries no OS error, so the cause had to be worked out from the source and from `df`".
`ENOSPC` is the issue's inference from `df` and the write path; the journal does not rule out another write failure,
which is the defect: the one record that could say what the write met drops it.

What `main` holds today, in three pieces:

- `package/git-policy/cli/src/native/service/service_busy.rs:345`, the line the error disappears through:

  ```text
  Ok(Decision::Lost(_)) | Err(_) => admission.unavailable.push(id.clone()),
  ```

  `decide` (the same file) returns the `std::io::Error` the record's write gave, and `GroupAdmission`
  (`service/service_busy_answers_and_name_checks.rs:69`) carries `dropped` and `unavailable` as `Vec<String>`, so the
  error has nowhere to go after this line.
- `package/git-policy/cli/src/native/service/service_server_landing_one_group.rs:117`, the journal line, which names the
  request and no cause.
- `package/git-policy/cli/src/native/landing/service_messages.rs:325`, `ClientFailure::Unavailable`, the person's
  sentence: it sends them to the service's log, which today has nothing more to say than it already did.

`AGENTS.md` rule `LG2` is the rule this breaks: "Every `catch (error)` uses its binding: log the caught value (even
expected) or rethrow."

`SPEC.md` says what the project wants of this refusal, at lines 13604 to 13608:
"and a request that cannot be admitted is answered with a failure and not landed."
and, of the same state, "with the write named in the error and the log and restart commands as the way out."
That second sentence is written about a commit queued behind the withdrawal's own write; it is the shape the project
already asked for, and the journal line is where a person goes to learn what the error was.

The project's rule this refusal went against is the owner's, quoted in
`doc/troubleshooting/git-policy-cli-a-slow-side-reference-write-failed-a-held-commit.md`:
"So 177 s is that read plus the 127 s write, and the answer that was sent was wrong about the commit, which is the
owner's rule "Commits should never fail"."
That record is about a different failure of the same service and says what the project wants of it.

## Your task

One thing: what the record of this refusal says.
The journal line for a request whose admission record cannot be written names the error the write returned, by the
name the operating system gives it and by its text, so that a person who runs
`journalctl --user --unit 'monochromatic-git-policy-cli@*.service'` can tell a full file system from a permission, a
read-only mount, a quota or a missing folder.

How it is done is yours to choose among the shapes the code allows; these are the kinds of shape, not requirements:

- carry the `std::io::Error` from `begin_group` to the line, beside the request id it belongs to, and print the error's
  kind and text in the line at `service_server_landing_one_group.rs:117`;
- log at the place the write fails, on the request's own path, and leave the group's summary line as it is.

Each shape either reaches the line the round's own control reads or it does not; choose one that does.

Two things are not yours:

- **The person's sentence.** Changing `ClientFailure::Unavailable`'s text means changing what the service protocol
  carries, which the issue does not ask for. Say in your report whether the person's sentence as it stands lets them act
  once the journal line is true, and leave the sentence alone.
- **Whether such a request should be landed anyway.** The issue offers this as a second direction and picks no
  resolution. The code says what the project decided, at `service_busy.rs:323`, in the doc of `begin_group`: a request
  that cannot be decided is not landed on a decision that was not made, because the record exists to settle the
  withdrawal race. Build nothing for it, and put the question to the owner in your report with the lines that decide it
  today and what a landed request would lose.

Rule `DGT` of `AGENTS.md` governs any line you change for a person to read:
"name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained
implementation terms; length is unconstrained."
A journal line is a record and not a person's message, but the same plainness applies: a kind and a text from the
operating system are what a person acts on.

Whatever you learn that outlasts this round (the classes of failure the state folder can meet, and why the record is
written where it is) goes into the module doc beside the code, or into `doc/troubleshooting/` when it is about the
machine rather than the code, because the round's scratch expires a day after its last change.

## What the build has to meet

**A control that fails for the reason the issue names.** The write must fail in a fixture, and the control must read the
journal line that the failure produced. The package's own means for that are in the suite already: the busy folder's
tests (`package/git-policy/cli/src/native/service/service_busy_tests.rs`), the words of a stuck write
(`service_busy_words_of_a_stuck_write.rs`) and the landing's hung-write controls
(`package/git-policy/cli/src/native/landing/service_land_hung_write_tests.rs`). Read them and use the one that makes a
write fail without a full disk: a `busy` folder that is a file, a journal folder that cannot be entered, a folder whose
mode refuses the write.

**Shown red first.** Rule `GFP` of `AGENTS.md`: "A guard test proves nothing until shown to fail:" commit the control,
take the guarded line out, run it, restore, and quote both runs in the report. A control that passes before the change
proves nothing about the line.

**What a person sees afterwards.** The journal line, whole, naming the request and the error's kind and text. Quote the
line from the control's own run, not the format string.

**What does not change.** The group's ids, the withdrawal race, and what is landed. Nothing about the record's path or
its contents moves.

**How this package's code and tests are written**: `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
and `.agents/skills/dum-dum-non-ts/SKILL.md`; read both before your first change. The guide's own sections that bind this
work are "Show that a guard works", "Every wait has a deadline", "Format with the root `rustfmt.toml` before each commit"
and "Run the whole `source_guard` module before you report".

**Run these once, after your last change**, through `mise` from the worktree:

- `mise run //package/git-policy/cli:native:check`
- `mise run //package/git-policy/cli:native:clippy`, and the feature variant of it if you touch a line behind a feature
  name
- `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints for each module you touched>`,
  once per module, and say each run's `test result` line
- the whole `source_guard` module, as the guide's section names it, since this is Rust under `src/native/`
- `cargo fmt` in the crate before each commit, and `cargo fmt --check` printing nothing at the end

The whole container gate is not yours to run.

## What the report must say

Everything the `REPORT` line above lists, each claim marked with what it rests on (a real run, the producer's source, or
a stand-in), and the report marked unapproved and non-final.
