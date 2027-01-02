# @monochromatic-dev/installing-a-user-unit-core-ts

What TypeScript programs that install a unit of the user's systemd manager need
**without ever reloading that manager**:
a reload of this workstation's manager once ended the graphical session
(`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).

Sibling of `package/installing-a-user-unit/core-rust`,
which carries the same steps for Rust programs.
A manager reads a unit file when it first loads that unit,
and only a reload makes it read a file whose unit it already holds;
the steps here make it let go of an older copy instead,
and the sentence here says what runs until the manager next reads its files
as measured in `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.

The package also holds the parts every unit installer of this repository shares:
rendering an at-sign unit template,
the folder an account's units live in,
the interpreter a unit names,
the check that a checkout is the main one whose path may stand in a unit,
writing a unit file only when its text differs,
finding the main checkout a command's own code belongs to,
and a bounded command runner (`runCommandWithChildProcess`).
A test hands in its own runner where it wants one instead of asking the machine.

## What it exports

- `renderUnit` and `renderedTemplateOf`:
  fill the at-sign placeholders of a unit template and refuse an unpaired at sign or a missing value.
- `unitFolderOf` and `pathNamedOnPath`:
  the account's `~/.config/systemd/user` folder and the path `which` answers for the interpreter.
- `requireMainCheckout` and `checkoutFolderOf`:
  refuse a linked worktree and find the main checkout from a folder inside it.
- `writeFileOnlyWhenItDiffers`:
  writes a unit file only when its text differs,
  so an unchanged install leaves its time alone.
- `readOrdinaryFile` and `answerWithinABound`:
  read a file without waiting on a named pipe and bound a wait on a call.
- `runCommandWithChildProcess` and `runCommandShowingItsOutput`:
  run a program within a bound and read what it printed.

- `heldUnits`:
  asks `systemctl --user list-units`,
  the one question that does not load a unit,
  which units of a named list the manager already holds.
- `resetTheLastRun` and `stopTheUnit`:
  clear a service's failed state and stop one unit,
  so a manager that holds a copy can let go of it.
- `waitForTheManagerToLetGo`:
  asks again at a fixed pace under a five-second bound until it lists none of them.
- `runOrExplain`:
  runs one command and reports what its failure leaves standing.
- `theManagerStillHoldsThese`:
  the sentence a removal prints when the manager keeps a copy.
- `theLingeringAnswerOf`,
  `whenTheManagerNextReadsItsUnitFiles` and `theOlderWordsSentence`:
  ask whether the account lingers,
  name the moment the written files count,
  and build the one sentence an install prints when the manager keeps the older copy.
- `absentUnit` and `complaintOf`:
  read a manager refusal that means the unit is already gone,
  and take the first line a refused command printed.

Nothing here runs `systemctl --user daemon-reload`.

Status:
unapproved and non-final,
written on 2026-12-27,
no review by another vendor has read it.

EXTREMELY UNSTABLE AND FINISHED ENOUGH FOR ITS TWO CALLERS.
No release of this package is out.
