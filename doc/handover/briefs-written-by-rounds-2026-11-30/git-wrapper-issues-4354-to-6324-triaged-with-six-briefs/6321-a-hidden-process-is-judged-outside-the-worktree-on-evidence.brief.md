NAME: git-policy-cli-a-landed-worktree-removal-goes-on-past-a-process-this-account-cannot-see-into
KIND: fix
ISSUES: 6321
TITLE: A landed worktree is removed past a process that hides its folder when something else shows the process works outside it
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/worktree/worktree_process_inside.rs :: "process {} belongs to this account, hides its working folder, and nothing shows it started before this worktree was made, so nothing proves it is outside it",
QUOTE: doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md :: and no process of this account that hides its working folder and started after the worktree was made
QUOTE: doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md :: The kernel answers nothing else about one,
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
QUOTE: AGENTS.md :: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
REPORT: the table of what each `/proc` file answers for a non-dumpable process of this account, measured in each of the shapes; the rule you built and the line that decides it; each control red and then green, including the one where the process really is inside; what the person now reads in each case; the added cost as a ratio to the scan as it stands, measured in the same round; whether the module doc's open question to the owner is now decided or still open; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`. After a branch lands on `main`, the
wrapper removes the worktree the merge ran in, and it removes it only when nothing is working inside it:
a process whose working folder is the worktree is a person's shell, an agent's session, or a build that would fail the
moment the folder went.
That judgement is `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs`, which reads each process's
working folder (`/proc/<pid>/cwd`) and the files it holds open (`/proc/<pid>/fd`), never its environment.

A program can hide its working folder from its own account: `PR_SET_DUMPABLE` 0 makes `/proc/<pid>/cwd` unreadable to the
account that owns the process.
The wrapper's answer for such a process is its start time alone, and the line it prints says so:
"process {} belongs to this account, hides its working folder, and nothing shows it started before this worktree was made,
so nothing proves it is outside it" (`worktree_process_inside.rs:168`).
The rule the sweep's own record states is the same one:
"and no process of this account that hides its working folder and started after the worktree was made"
(`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md`).

That answer is wrong for the common case on a desktop, and the issue reports what it costs. On 2026-11-20 a merge left its
worktree because the process named was `kscreenlocker_greet --immediateLock --graceTime 5000`, which KDE starts when the
screen locks: it hides its folder, and it was younger than the worktree.
The issue's comment reports the same thing again at 2026-11-20T21:00:35-05:00, with the coordinator removing the worktree
by hand afterwards.
The issue's own words for what would let the removal go on are:
"What would let it go on is a positive way to tell that such a process works outside the worktree: for example an
executable path outside it that the process table does show, a known system program, or the process's mount namespace or
root differing. Each needs a reading of what `/proc` still shows for a process that is not dumpable."

The module's doc admits the rule is a guess and names the miss it leaves, an open question for the owner: a process that
started before the worktree was made can change into it afterwards, and one that does is removed under it.
The plan record says the same of the same rule: "The kernel answers nothing else about one," and then that the programs
which hide their folders here are the services that start at boot or login, so keeping every worktree such a process might
be in would remove none at all.

## Your task

One thing: a landed worktree's removal goes on past a process this account cannot see into when something the kernel still
shows proves the process works outside the worktree, and the removal keeps the folder when nothing does.

The list below is the order of work, not five optional ideas:

1. **Measure what `/proc` still answers.** A control makes a process of this account that is not dumpable (`PR_SET_DUMPABLE`
   0, which the package's own lock tests already do:
   `package/git-policy/cli/src/native/lock/abandoned_lock_proving_tests.rs` and
   `binary/binary_killed_holder_lock_tests.rs`) and reads, for it, every file the wrapper could use: `/proc/<pid>/cwd`,
   `/proc/<pid>/root`, `/proc/<pid>/exe`, `/proc/<pid>/fd`, `/proc/<pid>/ns/mnt`, `/proc/<pid>/mountinfo`,
   `/proc/<pid>/stat` (its start time, its state), `/proc/<pid>/status`, `/proc/<pid>/cmdline` and anything else your
   reading of `proc(5)` and `proc_pid_*(5)` on this machine suggests.
   Do the same for a process whose working folder is the worktree, one whose working folder is elsewhere, one that entered
   the worktree and then hid its folder, one in a mount namespace of its own, one behind a different root, and one whose
   folder was deleted while it stood in it.
   The table of answers, with the errno each refusal gives, is the evidence the rest rests on. Measure; do not assume.
2. **Judge only by a positive fact.** A fact may let the removal go on only when it shows the process is outside: for
   example, the process's mount namespace or root differing from the command's, so the folder at that path is not this
   worktree for that process. Whatever rule you build must be a fact that answers, never a fact that is merely missing, and
   it may not widen the miss the module doc names: a process the wrapper cannot place still keeps the worktree.
3. **Say what still cannot be told.** Where nothing proves the process outside, the line names the process, says what the
   kernel refused and what would tell a person where the process is, and gives the way on (unlock the screen and run the
   command again, or remove the worktree by hand). Rule `DGT` of `AGENTS.md` governs it:
   "name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained
   implementation terms; length is unconstrained."
4. **Both callers.** The landed sweep and the merge's own removal both judge this way; name each in your report and say
   which one your controls reach.
5. **Cost.** The scan runs on every merge that lands a branch, and its descriptor read was measured at about a hundred
   milliseconds per worktree (the module doc's own figures). Whatever you add is reported as a ratio to the scan as it
   stands, with the two arms interleaved in the same round and the range of repeated runs, never as an absolute time.

Not yours: removing a worktree under a process the wrapper cannot place (the miss the module doc leaves open, which the
owner has not accepted closing), any signal or ending of a process (the wrapper reads `/proc` and nothing else), and the
guards the sweep already has.

## What the build has to meet

**A control per shape, red first.** Rule `GFP` of `AGENTS.md`: "A guard test proves nothing until shown to fail:" commit the
control, take the guard out, run it, restore, and quote both runs. The shapes that must have a control:

- a process that hid its folder and works elsewhere (the screen locker's shape), whose worktree is removed;
- a process that entered the worktree and then hid its folder, whose worktree stays and whose line says why;
- a process in a mount namespace of its own, whose answer follows from what you measured in step 1 and is stated;
- a process whose folder cannot be read and whose age is unknown, which keeps the worktree as it does today.

A control starts every process it reads, owns it, and ends it on every path; no control signals a process it did not start.

**What a person sees.** A merge that lands a branch removes its worktree while the screen is locked, with no refusal and
no line; a merge that cannot tell prints one line naming the process, what was refused, and the way on.

**What does not move.** The descriptor read, the other-account skip, the command's own process being read like any other,
the worktree's Git directory being left out, and the answer for a process that started before the worktree was made.

**How this package's code and tests are written**: `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
and `.agents/skills/dum-dum-non-ts/SKILL.md`; read both before your first change. The sections that bind this work are
"Own every child, end it on every path", "One fixture folder per test", "A control that wants a namespace of its own holds
in the gate's container", "Every wait has a deadline", "Show that a guard works", "Format with the root `rustfmt.toml`
before each commit" and "Run the whole `source_guard` module before you report".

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
