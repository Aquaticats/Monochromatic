NAME: git-policy-cli-a-push-to-an-address-that-cannot-be-a-remote-ends-its-retry-at-once
KIND: fix
ISSUES: 6320
TITLE: A push to an address that cannot be a remote ends its retry plan at once and the person is told once
CPU: 800
MEMORY: 24G
QUOTE: doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md :: "End the plan at once, say so once (Recommended)".
QUOTE: doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md :: The plan ends on the first refusal with one line; an address that might come back (an unmounted drive, a host that is down) keeps its retries.
QUOTE: package/git-policy/cli/src/native/landing/service_work_pushes.rs :: // A conflict, a login the service does not have and a server hook's decline need the person and stop the retry;
QUOTE: package/git-policy/cli/src/native/landing/service_work_pushes.rs :: //  every other failure can pass (a stall, the network, an LFS server error, a held lock, a host key this machine
QUOTE: AGENTS.md :: before committing in one, run `git remote set-url --push origin DISABLED`; never in any `git worktree add` folder of this repo, which shares its `.git/config`.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
QUOTE: AGENTS.md :: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
REPORT: the reading that tells an address that cannot be a remote from one that might come back, with the evidence for each arm and what Git's own words are; the plan before and after, with the file on disk it wrote; the line the person reads, whole, on the commit and on a later command; each control red and then green; what still retries and why; the relation to issue 6293's second half; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`. When a commit lands, the wrapper
queues its push, and a commit service that runs for the worktree makes it.
A push that fails for a reason that can pass is planned again by the service, with pauses that grow
(`package/git-policy/cli/src/native/push/push_retry.rs`, whose plan is kept on disk under the instance's journal).
A failure that needs the person ends the plan, and `package/git-policy/cli/src/native/landing/service_work_pushes.rs:163`
is where that is decided:

```text
// A conflict, a login the service does not have and a server hook's decline need the person and stop the retry;
//  every other failure can pass (a stall, the network, an LFS server error, a held lock, a host key this machine
//  does not know), and the record of one whose words ask something of the person says what to do and that the
//  service keeps its schedule.
```

This repository's own rule makes the state that fails: `AGENTS.md` rule `APQ` says
"before committing in one, run `git remote set-url --push origin DISABLED`; never in any `git worktree add` folder of this
repo, which shares its `.git/config`."
So a third-party clone whose commits go through the wrapper has a push address that can never be a remote, and the issue
reports what that costs:

```text
The backup push of branch main for commit <sha> did not finish, so the remote may or may not have taken that commit.
...
monochromatic-git-policy-cli: the commit service tries this push again by itself in 80 seconds (try 5), and keeps
trying with longer pauses until the push lands or a conflict needs you.
fatal: 'DISABLED' does not appear to be a git repository
```

The commit was then published by a typed `git push <url> main`, and the service kept trying to push to `DISABLED` on its
plan, doubling to 600 s, with no end. A comment on the issue adds that the retry notice is printed into the output of
later, unrelated Git commands in that clone, for a commit that is already on the remote.

The owner decided this on 2026-11-13, and the decision covers the issue's own first option: it is recorded in
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`, lines 45 to 50, as the
answer to "What happens to a push whose address cannot be a remote at all":
"End the plan at once, say so once (Recommended)".
"The plan ends on the first refusal with one line; an address that might come back (an unmounted drive, a host that is
down) keeps its retries."
The two shapes not chosen are stop after a few tries, and leave it as it is.

`main` does not do it. `final_failure`
(`package/git-policy/cli/src/native/push/push_retry_failure.rs:243`) ends a plan for a conflict, a login the service does
not have, and a server hook's decline, and for nothing else, and every other failure goes to `Verdict::Retry`.
The precedent for ending a plan on a proof is
`package/git-policy/cli/src/native/service/service_plans_of_a_gone_repository.rs`, which ends the plans of a repository
whose Git directory the file system proves gone, through `unreachable_git_dir_proven_gone.rs`; it exists precisely so a
service stops spending a try every ten minutes on something that cannot work.

## Your task

One thing: a push to an address that cannot be a remote ends its retry plan at once, and the person is told once.

Then, in this order:

1. **The reading that tells the two addresses apart.** The decision needs a proof, not a guess: what in the repository
   or from Git tells an address that can never be a remote (a push URL that is not a URL and names no configured remote,
   such as `DISABLED`) from one that might come back (an unmounted drive, a host that is down, an address that answers
   slowly). Measure both arms: set a clone's push URL to `DISABLED`, and push to a path that is not there and to a host
   that does not answer, and record what Git answers in each case and which programs were asked. Git's own words are one
   evidence and not the only one: say which of them you rely on and what happens on a Git release whose words differ. If
   the words are all there is, pin the release you read them from and say why nothing else can prove it.
2. **End the plan.** With the proof, the plan is not written for that branch, the journal line says the plan ended and
   names the address and the proof, and a plan that already stands for that branch is ended by the next round rather
   than retried.
3. **One line, once.** The person is told once, in the line the wrapper prints on the commit or on the next command in
   that worktree (`package/git-policy/cli/src/native/push/push_failure_notice*.rs`): which address it was, that auto-push
   is off for this clone because that address can never take a push, and what to do (name a real push address, or push by
   hand). Rule `DGT` of `AGENTS.md` governs it:
   "name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained
   implementation terms; length is unconstrained."
   A similar failure printed again by every later command in a clone for a commit already on the remote is what a
   person cannot act on; the record the notice comes from is settled by the line once.
4. **What still retries.** Everything the code lets pass today stays: a stall, the network, an LFS server error, a held
   lock, a host key this machine does not know, and a repository behind an unmounted mount point. Change nothing of
   `final_failure`'s three causes.

Not yours: issue 6293's first half, the bus boundary a throwaway clone with its own `HOME` and `XDG_RUNTIME_DIR` still
crosses. That issue's second half is the same retry path this brief takes, so name the path in your report and leave the
bus to whichever round or to the coordinating session takes it.

## What the build has to meet

**A control per arm, and no network.** A control plants the failure it studies in the clone's own configuration or in a Git
it answers for, and asks no network for a failure it can plant; a push a control does not send says so in its name.
The arms are: a push URL of `DISABLED` (planted by writing the clone's config), a push URL naming a path that is not
there (planted), and one that might come back (a server the control starts and stops, or a Git the fixture answers for).
The suite's push controls are the place to start:
`package/git-policy/cli/src/native/landing/service_push_retry_tests.rs`,
`package/git-policy/cli/src/native/push/push_retry_tests.rs`, `push_retry_failure_tests.rs`,
`push_retry_cause_line_tests.rs` and `push_failure_notice_tests.rs`.

**Shown red first.** Rule `GFP` of `AGENTS.md`: "A guard test proves nothing until shown to fail:" commit the control,
take the guard out, run it, restore, and quote both runs. The control must fail, without the guard, for the reason it
names: a plan written for `DISABLED`, or the second try the plan makes after the first refusal.

**What a person sees.** For the clone whose push URL is `DISABLED`: one line, once, naming the address, that auto-push is
off for this clone, and the way on. For a failure that can pass: today's line, unchanged, and the plan still kept.

**What does not change.** The commit's own output and status, the plan's schedule for a failure that can pass, the
`final_failure` causes, and the files the plan is kept in.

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
a stand-in), and the report marked unapproved and non-final.
