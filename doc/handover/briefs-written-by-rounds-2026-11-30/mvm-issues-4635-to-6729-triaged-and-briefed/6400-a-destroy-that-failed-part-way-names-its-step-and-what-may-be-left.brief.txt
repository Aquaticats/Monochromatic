```text
NAME: mvm-cli-a-destroy-that-failed-part-way-names-the-step-and-what-may-be-left
KIND: fix
ISSUES: 6400
TITLE: A libvirt destroy that stops part-way says which step failed and what may be left, instead of printing libvirt's own error text.
 CPU: 400
MEMORY: 12G
QUOTE: package/mvm/cli/src/destroy.ts :: Removes a machine's libvirt definition, if libvirt has one, and reports whether it had one.
QUOTE: package/mvm/cli/src/destroy.ts :: A machine libvirt still defines after the failed `undefine` refuses to go, because removing the disk its definition points at leaves a definition pointing at nothing.
QUOTE: package/mvm/cli/src/destroy.ts :: libvirt lost the definition of ${name} while it was removed
QUOTE: package/mvm/cli/src/spawn-errors.ts :: Command exited with status ${String(exitCode,)}: ${commandLine}
QUOTE: package/mvm/cli/src/cli.ts :: Caught here, so the failure exit status has to be set by hand.
QUOTE: AGENTS.md :: User-facing diagnostics: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
REPORT: what the issue asked, what already landed and what is left, the sentence a person now reads for each failing step with the red first, each control red and then green, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
On this host the backend is libvirt,
driven through `virsh` children:
`destroyVm` force-stops the domain,
`undefineVm` removes the definition with `--remove-all-storage`,
and `package/mvm/cli/src/destroy.ts` removes the folder this host kept under the machine's name.

The issue was filed because a destroy of a guest that no longer existed printed libvirt's own failure:

```text
Error: Command exited with status 1: virsh --connect qemu:///session undefine mvm-<name> --remove-all-storage
error: failed to get domain 'mvm-<name>'
```

**Half of it has landed,
and your work starts after that half.**
Commit `1b0e5a7d7b` (`fix(mvm-cli): a destroy leaves nothing of the machine under the vms folder`,
`2026-11-29T06:36:34-05:00`) added `undefineIfDefined` to `package/mvm/cli/src/destroy.ts`:
it catches the failed `undefine`,
asks `listVms()` whether libvirt still defines the machine,
and when it does not,
logs `libvirt lost the definition of ${name} while it was removed` and carries on,
so a guest that is gone says `libvirt defines no machine named <name>`,
and a name neither libvirt nor the disk has is refused with `no VM named <name>: libvirt defines none, and <folder> does not exist`.
That is not libvirt's raw text and it is not the message the issue quoted.
The cases are in `package/mvm/cli/src/destroy-leaves-no-folder.unit.test.ts` ("a destroy of a folder libvirt never defined removes it,
which is the machine a failed create left",
"a destroy of a name neither libvirt nor the disk has is still refused,
naming the folder").

The owner's question the issue flags is settled by that code:
the not-defined case is not a refusal,
it removes what is left and says so;
the refusal is kept for a name nothing knows.
Do not re-open it.

**What is left** is the issue's other clause,
in its own words:

> The tool names the guest and says plainly that no guest by that name is defined on the backend (so there is nothing to destroy and no storage of its own left),
> distinct from a destroy that failed part-way,
> which should say which step failed and what may be left (the domain,
> or its storage volumes,
> by path).

Today a destroy whose `undefine --remove-all-storage` fails **while libvirt still defines the machine** rethrows the `CommandFailedError`,
which `package/mvm/cli/src/cli.ts` prints as `mvm: Command exited with status 1: virsh --connect qemu:///session undefine mvm-<name> --remove-all-storage` with libvirt's stderr line under it.
So a person who meets it reads a command line and libvirt's words,
and cannot tell from them what still stands:
the definition,
its disk volumes,
or both.

## Your task

One thing:
the sentence a person reads when a destroy stops part-way,
for each step that can stop.

1. **Name the steps.**
   Read `destroy.ts` and `virsh.ts` and list,
   in your report,
   every call a destroy makes that can fail on this backend,
   in the order it makes them:
   the force-stop,
   the undefine,
   the listing read that follows a failed undefine,
   the folder's removal.
   For each,
   say what is certain when it fails and what is not.
2. **Say what may be left,
   per step.**
   A failure of the force-stop leaves the domain running and its storage untouched.
   A failure of the undefine while libvirt still defines the machine leaves the definition and whatever it points at,
   and the disk's own path is known to the tool (`vm-folder.ts` and the folder under the account's vms directory) so it can be named.
   A failure after the definition is gone leaves the folder.
   Each of those is a different sentence,
   and each names the machine as a person typed it,
   the step,
   and what to type next.
3. **Keep the exit status and the distinction the code already has.**
   A destroy that stops part-way must still exit non-zero,
   and a destroy that found nothing to do must still not be reported as a failure:
   the half that landed decided which is which,
   and your change does not move that line.
4. **Keep libvirt's own words where they help,
   and out of the first line.**
   The step's sentence is the diagnostic (rule `DGT` of `AGENTS.md`);
   libvirt's stderr belongs under it,
   labelled as the command's answer,
   for a person who wants it.
   Do not drop the command's stderr:
   a reader diagnosing a storage failure needs it.
5. **If a second failure mode shows up while you work** (for example a `--remove-all-storage` that fails because one volume is in use while the definition goes anyway),
   say what you found and give it its own sentence or say why not,
   in your report.

## What the work has to meet

- **The sentence,
  whole,
  in your report,
  for each step**:
  what it says before your change and after it.
- **Controls against the stand-in `virsh`,
  red first.**
  `package/mvm/cli/src/fixture.fake-virsh.ts` is the stand-in the package's cases drive;
  `package/mvm/cli/src/destroy-leaves-no-folder.unit.test.ts` and `package/mvm/cli/src/cli-libvirt.unit.test.ts` are the files that use it,
  and one of them already makes a `virsh` call fail.
  Rule `GFP` of `AGENTS.md` holds:
  show each control red against the code as it stands,
  then green.
  For each control,
  say what it shows:
  an undefine that fails while the domain is still defined names the definition and the disk path;
  a force-stop that fails names the domain as still running;
  a folder removal that fails names the folder.
- **What a person sees afterwards**:
  the whole output of one failing destroy,
  as the CLI prints it (`mvm: ...`),
  and of one destroy that found nothing,
  so the two are visibly different.
- **Nothing about a real guest.**
  Every arm runs against the stand-in;
  no `virsh` on this machine is asked to destroy anything,
  and no guest is made.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mvm/cli:test:unit -- src/destroy-leaves-no-folder.unit.test.ts src/cli-libvirt.unit.test.ts
```

The first runs the type check and the oxlint run after the build both read;
the second builds the package and then runs the two files that drive the stand-in `virsh`,
plus whatever file you add or extend.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
`package/mvm/cli/README.md` describes the tool,
and its "Folders a machine left behind" and "What a destroy does with the shared directory" sections are where a person reads what a destroy does;
if a sentence there says something the new code does not,
it changes with the code,
and your report lists each sentence you corrected with the line it now matches.

## What your report must say

- what the issue asked for,
  which half `1b0e5a7d7b` delivered (with the lines you read),
  and what was left;
- every step a destroy makes that can fail,
  in order,
  and what each failure leaves standing;
- the sentence for each step,
  before and after,
  whole;
- each control,
  red and then green,
  with the output of each;
- the whole output of one failing destroy and one destroy that found nothing;
- every README or doc sentence you corrected,
  with the code line it now matches;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
