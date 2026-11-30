```text
NAME: vmsync-cli-the-lifecycle-suite-starts-the-mvm-that-exists-and-reaches-its-assertions
KIND: fix
ISSUES: 4781
TITLE: The vmsync lifecycle suite runs the `mvm` that exists, and a run of it reaches its first assertion and then says what else stops it.
 CPU: 400
MEMORY: 16G
QUOTE: package/vmsync/cli/src/lifecycle.expensive.unit.test.ts :: /** Args prefix for running mvm from any working directory. */
QUOTE: package/vmsync/cli/src/lifecycle.expensive.unit.test.ts :: /** Absolute path to the vmsync package root: the nearest ancestor of this file whose manifest names the package. */
QUOTE: package/mvm/cli/README.md :: `mise run //package/mvm/cli:run` runs the same file.
QUOTE: package/vmsync/cli/mise.toml :: description = "Build the node bin, then run unit tests (lifecycle.expensive VM tests run via test:e2e)"
REPORT: what the suite ran before and after and what each run printed, the path you chose and the check that the file exists, what else stopped the suite and what you did about each, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/vmsync/cli` builds `vmsync`,
a tool that synchronises files into and out of a virtual machine through NBD.
Its expensive end-to-end suite,
`package/vmsync/cli/src/lifecycle.expensive.unit.test.ts`,
makes a real guest through `mvm`,
runs commands in it,
pushes and pulls files,
and destroys it.

That suite starts `mvm` as a `node` child:

```text
/** Args prefix for running mvm from any working directory. */
const MVM_ARGS = [join(PKG_ROOT, '..', 'mvm', 'src', 'cli.ts'),];
```

`PKG_ROOT` is `package/vmsync/cli`,
so that path is `package/vmsync/mvm/src/cli.ts`.
Nothing writes that file:
`ls package/vmsync/` lists `cli` alone,
because a category-elimination move put `mvm` at `package/mvm/cli` (`package/mvm/cli/src/cli.ts` is the entry,
and the package's README says "`mise run //package/mvm/cli:run` runs the same file.").

So every `mvm` call the suite makes starts `node` on a file that does not exist,
and the suite fails before its first assertion.
The issue records it,
in its own words:

> Every mvm invocation in the lifecycle suite (create,
> exec,
> push,
> destroy) runs `node` on a nonexistent file,
> so setup fails before any assertion and the whole expensive suite is dead code as committed.

and:

> No preferred resolution has been picked for this finding.
> This issue records the verified defect and its evidence only.

The suite is excluded from the ordinary unit run by its name (`.expensive.`),
so nothing in the repository's daily tasks has been red about it.

## Your task

One thing:
the suite starts the `mvm` that exists,
and its next stop is measured rather than guessed.

1. **The path,
   and the reading that makes it right.**
   `MVM_ARGS` must name a file that exists.
   Weigh the two readings and take the one the repository's own shape supports:
   an absolute path derived from the package's own location (as today's does,
   one directory further away),
   or a run through the package's mise task.
   The second costs a mise start per call and makes the suite depend on mise;
   the first is what the file already does.
   Take the first,
   and derive it from the same `PKG_ROOT` the file already computes so the path does not depend on the working directory.
2. **A check that the file is there,
   so the next move cannot break it silently.**
   A case that asserts the resolved entry exists is cheap and it is the red this issue is about:
   it fails on `main` today.
   Show it red,
   then green.
3. **Run the suite once and measure where it stops next.**
   The issue's claim is that setup fails before any assertion;
   after the path is right,
   the suite may stop somewhere else.
   Run it once,
   in a scope of its own,
   and say exactly what it printed and how far it got.
   For each further stop you meet:
   - if it is this suite's own defect (a stale assumption about `mvm`'s output,
     a path that moved with the category elimination,
     a word the CLI no longer prints),
     fix it,
     with a case or the suite's own run as the control;
   - if it is a defect of `package/mvm/cli`,
     `package/vmsync/cli` or another package's code,
     fix it only if it is small,
     provable and inside the suite's own reach;
     otherwise write it up in your report with the exact output and the file and line that decides,
     and leave it;
   - if it is a missing host tool or an unavailable resource,
     say which and stop there:
     nothing in this round installs a tool or changes this machine.
     Do not chase the suite past the point where its next stop needs something this round may not have.
4. **Say what the suite is for,
   in one place.**
   The suite's own header and the package's `mise.toml` describe it ("Build the node bin,
   then run unit tests (lifecycle.expensive VM tests run via test:e2e)");
   if either sentence is untrue of what the suite now does,
   correct it and name the line.

## What the work has to meet

- **The red first**:
  the existence case,
  or the suite's own first failure,
  against the code as it stands.
  Quote it in your report.
  Rule `GFP` of `AGENTS.md`:
  a control proves nothing until it is shown to fail.
- **The suite reaches its first assertion**:
  a run whose output shows an assertion being made,
  not a spawn failure.
  If a guest cannot be made on this machine,
  say what stopped it,
  with the command and its output,
  and say plainly that the suite was not carried past that point.
- **Nothing about this machine changes**:
  the guest the suite makes is made through `mvm`,
  and it is destroyed through `mvm` when the run ends.
  No `virsh` by hand,
  no `mvm-libvirt-session.service` touched,
  no image downloaded by hand,
  no tool installed.
- **What a person sees afterwards**:
  the command a person runs for the suite,
  and its first lines.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/vmsync/cli:build
mise run //package/vmsync/cli:lint
mise run //package/vmsync/cli:test:unit -- src/lifecycle.expensive.unit.test.ts
```

The `test:unit` task takes file paths to filter,
and the `.expensive.` file is one it otherwise leaves out;
if the argument form does not reach it on your branch,
say what you ran instead and why.
The suite makes a real guest with `mvm`'s default size,
so give its scope the memory a guest of that size needs,
and give it a `RuntimeMaxSec` so a stuck guest cannot hold the round.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
The suite's own header says what it drives and how it drives it,
and `package/vmsync/cli/README.md` is the package's account of the tool.
`package/mvm/cli/README.md`'s "What the `mvm` command runs" section says which file the command is and why,
which is the sentence your path change rests on.

## What your report must say

- the suite's output before your change,
  and the first line that shows it never reached an assertion;
- the path you chose,
  the line it is computed from,
  and the case that holds it;
- the run after your change:
  what it printed,
  how far it got,
  and each further stop with the output and the file and line that decides it,
  and what you did or why you left it;
- every sentence of the suite's header or the package's `mise.toml` you corrected,
  with the line;
- that any guest the run made was destroyed through `mvm`,
  and how you know;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
