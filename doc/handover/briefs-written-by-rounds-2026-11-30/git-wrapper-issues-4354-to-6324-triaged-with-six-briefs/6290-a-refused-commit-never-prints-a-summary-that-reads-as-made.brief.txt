NAME: git-policy-cli-a-refused-commit-never-prints-a-summary-that-reads-as-made
KIND: fix
ISSUES: 6290
TITLE: A commit the commit service refuses prints no line that reads as a commit that was made, and its refusal says what stands
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/SPEC.md :: Consequently a commit that real Git builds prints Git's own summary (`[<branch> <name>] <subject>` and the change lines) from the scratch repository, and the wrapper prints no summary of its own for it.
QUOTE: package/git-policy/cli/SPEC.md :: A commit that Git builds again because the branch moved prints Git's summary for each build, so the line of a build that did not land can precede the line of the commit that did.
QUOTE: package/git-policy/cli/SPEC.md :: a commit's plain failure ends with "Nothing in the repository changed.", which is true of the commit and false of the merge that staged the files before it; the wrapper's line after it is the last word, and it is the true one.
QUOTE: package/git-policy/cli/SPEC.md :: Owner decision (2026-11-03), verbatim: "Add a wrapper note (Recommended)".
QUOTE: package/git-policy/cli/src/native/landing/service_messages_what_a_failure_gives_a_person.rs :: pub const NOTHING_CHANGED: &str = "Nothing in the repository changed.";
QUOTE: package/git-policy/cli/src/native/landing/service_scratch_ref_of_a_dropped_batch.rs :: so each keeps the commit the reference holds on `refs/cli-git/kept/<seq>`
QUOTE: package/git-policy/cli/src/native/commit/commit_preparation.rs :: This step runs with the terminal attached and no watch, so no other record knows it
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
REPORT: which step prints the summary before the service answers, shown by a control and not by reading alone; the terminal lines before and after your change, whole, for a commit the service refuses; which mechanism you built and what the other would have cost; that a landed commit's output and `--quiet` are unchanged; each control red and then green; the question for the owner if the project's records decide neither mechanism; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`, and `git commit` is one of the
commands it serves itself rather than handing to Git.
A commit takes one of two routes:

- the wrapper builds the commit itself, and the wrapper prints the one summary line for it
  (`package/git-policy/cli/src/native/landing/landed_summary.rs`), once the branch has moved;
- real Git builds the commit in a scratch repository, and Git prints its own summary, with the diffstat and the
  `create mode` lines native `git commit` prints.

Both routes land the commit through the commit service that runs for the worktree, so a commit can be built and then
refused by the service before any branch names it.

On 2026-11-12 a `git commit --message … -- <three paths>` on `main` exited 1 and printed, in the issue's own words, the
whole output below (the block is copied from the issue, not from a repository file). The `[main a9d4453ba4]` line and
the diffstat under it come first, and the refusal comes after:

```text
[main a9d4453ba4] docs(troubleshooting): Optique 1.4 short-option scoping cost, and the reply draft now answers both of the maintainer's asks
 2 files changed, 432 insertions(+), 20 deletions(-)
 create mode 100644 doc/troubleshooting/optique-1-4-short-option-scoping-slows-every-option-probe.md
The commit service could not finish this commit, so it was not made. Run the commit again; if it fails again, look at the service's log with `journalctl --user --unit 'monochromatic-git-policy-cli@*.service'`. Nothing in the repository changed.
```

`git log` showed `main` unmoved, and the commit object the summary named was in the object store
(`git cat-file -t a9d4453ba4` answered `commit`).
The issue states its own reading of that: "No branch names it, so the sentence is true of every reference; it is not of
the store." Its own "What would fix it" section offers two directions and picks neither: hold the summary until the
service answers "landed", or have the refusal say that the lines before it describe a commit that was built and then set
aside, and name its hash so it can be recovered. And its "What is not established" says which step prints the summary
before the service answers was never traced.

What `main` holds today, and what each piece decides:

- A commit real Git builds prints Git's own summary, by design: "Consequently a commit that real Git builds prints Git's
  own summary (`[<branch> <name>] <subject>` and the change lines) from the scratch repository, and the wrapper prints no
  summary of its own for it." (`SPEC.md:21463`). The build step is
  `package/git-policy/cli/src/native/landing/service_native.rs:220` (`build_with_git`), and the step's own comment says
  "This step runs with the terminal attached and no watch, so no other record knows it"
  (`package/git-policy/cli/src/native/commit/commit_preparation.rs:277`). A step with the terminal attached writes its
  summary while it runs, which is before the request reaches the service.
- The project has already decided what a build that did not land says, for one cause of not landing, at `SPEC.md:21470`:

  ```text
  A commit that Git builds again because the branch moved prints Git's summary for each build,
  so the line of a build that did not land can precede the line of the commit that did.
  ```

  The owner's answer of that day stands at `SPEC.md:21472` to `21474`, and is the note the wrapper adds:

  ```text
  Owner decision (2026-11-03),
  verbatim:
  "Add a wrapper note (Recommended)".
  ```

  Its mechanism is one wrapper line on standard error naming every build that did not land and the commit that did.
  Nothing equivalent exists for a landing the service refuses.
- The refusal's own sentence is the same as every other failure's: `ClientFailure::Unavailable`
  (`package/git-policy/cli/src/native/landing/service_messages.rs:325`) ends "The commit service could not finish this
  commit, so it was not made." with `NOTHING_CHANGED`, and `NOTHING_CHANGED` is
  `pub const NOTHING_CHANGED: &str = "Nothing in the repository changed.";`
  (`landing/service_messages_what_a_failure_gives_a_person.rs:73`).
  `SPEC.md` already states the limit of that sentence for another case, and the project's rule that the wrapper's own line
  after a failing step is the true one: "a commit's plain failure ends with "Nothing in the repository changed.", which is
  true of the commit and false of the merge that staged the files before it; the wrapper's line after it is the last
  word, and it is the true one." (`SPEC.md:23364`).
- A commit nothing names is not necessarily lost: a batch that will not land keeps its commit on
  `refs/cli-git/kept/<seq>`, whose module doc says "so each keeps the commit the reference holds on
  `refs/cli-git/kept/<seq>`"
  (`package/git-policy/cli/src/native/landing/service_scratch_ref_of_a_dropped_batch.rs`).

## Your task

One thing: what a person reads from a commit the service refused.
No line a refused commit prints reads as a commit that was made, and the refusal's own words say what does stand: that the
commit was built and that no branch names it, and where a person can find it.

The issue states the defect and leaves the mechanism open, so this round's first work is the trace the issue did not do:
find, with a control, which step prints the summary line before the service answers. The code above points at the route
where Git builds the commit with the terminal attached, and the commit in the issue's output carries a diffstat and a
`create mode` line, which only Git writes; a control must show the order all the same, and the report must say which step
it was.

Then weigh these two mechanisms against the project's records and build the one they allow, or, where they decide
neither, build the one that leaves the fewest sentences untrue and put the other to the owner in your report. Both are
shapes this brief suggests, not decisions the project has made:

- **Read the build's output after the service answers.** A step that writes its summary just before the landing is asked
  could have that output held and written once the answer is known, with the refusal written first when there is one. The
  cost is that Git's own output stops being live during the build, and `SPEC.md:21463` states that Git's output stays
  untouched: weigh that sentence before choosing this.
- **Make the refusal true.** Keep the order, and have `ClientFailure::Unavailable` stop claiming that nothing in the
  repository changed when a commit object was built: the refusal names the built commit's hash and says no branch names
  it, and says which way a person can land it or read it. The cost is that the sentence stops being one text for every
  refusal of that kind, which the protocol's `FailureCode::Unavailable` carries as a code alone.

Either way, the sentence "Nothing in the repository changed." (`NOTHING_CHANGED`) must not print beside a commit object
that exists, since `SPEC.md:23364` requires the wrapper's line to be the true one.

Not yours: what the wrapper does about a build that did not land because the branch moved (the owner's note above, which
stands), the policy gate's events, or the summary line of a commit the service builds itself.

## What the build has to meet

**A control that shows the order, red first.** A repository whose commit the service refuses, with the built commit's
object in the store, and a check of what the terminal held before the refusal. The package's means for a refused landing
are in `package/git-policy/cli/src/native/landing/` and the binary-level controls in
`package/git-policy/cli/src/native/binary/` (`binary_client_service_tests.rs` already runs a commit Git builds and reads
its summary, at `:231`). Rule `GFP` of `AGENTS.md`: "A guard test proves nothing until shown to fail:" commit the control,
take the guard out, run it, restore, and quote both runs.

**What a person sees.** For a refused commit: no line that reads as a commit that was made, and a refusal that says what
stands, naming the built commit by the hash Git printed for it. For a commit that lands: the output is exactly what it is
today, Git's summary and diffstat for a commit Git builds, the wrapper's one line for a commit the service builds, and
nothing for `--quiet`.

**What else must not move.** The exit status of a refused commit, the reason it is refused, the object store's contents,
and the `kept` reference a batch that will not land leaves behind.

**How this package's code and tests are written**: `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
and `.agents/skills/dum-dum-non-ts/SKILL.md`; read both before your first change. The sections that bind this work are
"Show that a guard works", "A filtered run counts only when it ran the tests you meant", "Every wait has a deadline",
"Format with the root `rustfmt.toml` before each commit" and "Run the whole `source_guard` module before you report".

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
a stand-in), with both mechanisms' costs stated, and the report marked unapproved and non-final.
