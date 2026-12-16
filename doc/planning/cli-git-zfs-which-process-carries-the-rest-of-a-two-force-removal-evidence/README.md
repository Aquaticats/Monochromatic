# What this folder holds

The evidence for `doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal.md`,
begun by the round that corrected the page against the gate read of 2026-12-01.
It holds no label,
address or identifier of any machine,
and nothing here came from a guest,
a container or a service manager of this machine.

Each file says what it is and what changed it.

## `gate-read-of-2026-12-01-a-second-pass-read.md`

The gate read of the page's third revision,
a second pass by a Claude model,
which its own second line says is "not an independent review".
It was written in a scratch folder that expires a day after its last change,
so it is copied here whole,
with its words unchanged:
only its line breaks moved,
where this repository's linter asks,
and its sentences are the same bytes once whitespace is read as one space,
which `diff` of the two collapsed texts shows.
The page answers each of its 24 findings by number,
under "What the gate read of 2026-12-01 found,
and what this revision did with each",
and lays out the five ways it named as left out as ways G to K.

## `the-manual-sentences-this-page-quotes-2026-12-01.txt`

The paragraphs of `systemd.service(5)`,
`systemd.exec(5)` and `setns(2)` that the page quotes,
copied whole from the render of those pages on this workstation on 2026-12-01,
with the version of `systemd` and of `man` beside them.
The page quoted these from a scratch folder that expired;
it cites this file instead.

## `issue-6805-and-its-comment-2026-12-01.txt`

The whole of issue 6805,
its body and its one comment,
as `gh issue view 6805 --json title,body,comments` printed them on 2026-12-01,
when it answered OPEN.
The page cites it for the cost of the message-of-its-own way that its round left to the owner.

## `measured-2026-12-01T23-05-00-the-threads-at-the-hand-over-fork.md`

The threads a removal command has at its hand-over fork,
counted by the release's own fork on a rented machine.
It says what each thread is,
why the fork comes after the process's runtime and never before it,
what the child calls after the fork,
which of those the manual pages name unsafe,
and what was not measured.
Its probe is compiled for tests only,
in `worktree_clone_forced_removal/the_detached_child.rs`.
Its two controls live in `removal_completion_forced_arm_tests.rs`.

## `check-the-quotations.py`

Compares every fenced quotation of the page with the range its `<!-- quote-block: path:lines -->` marker cites,
finding the quoted words with every run of whitespace read as one space,
and failing a marker with no quotation after it,
a quotation that is not found,
and a count of markers that does not match the count of comparisons.

## `check-the-inline-quotations.py`

Does the same for every quotation inside a sentence of the page,
against every range the page cites anywhere and against the page as it stood at `328036081b`,
which is the revision the gate-read section quotes when it says what the page used to say.
A quotation that is the name of one of the page's own sections is a cross-reference and is counted apart,
and a quotation spanning an ellipsis is checked as its parts.

## `check-the-citations.py`

Resolves every `path:line` citation of the page to a file in this tree,
checks that the last line it cites exists there,
and reads every number in the tree the run stands in.
A path written short,
as the page writes the wrapper's own source files,
is read under `package/git-policy/cli/src/native/`,
and a name in this folder is read under `doc/planning/`.

## `check-the-quotations-this-revision-added.py`

Checks the thirty quotations the page's fifth revision added,
against the file each rests on,
finding each with every run of whitespace read as one space and printing the line the file holds it at.
Two of them are the page's own earlier words,
read from `328036081b`.
Its run at that revision:
`quotations this revision added: 30`,
`not found: 0`.

## `check-the-second-records-figures.py`

Reads every figure the record of 2026-12-01T23-49-03 states,
and the file this folder keeps for it,
and fails a figure the file contradicts.
It fails a figure whose run was not kept
unless the sentence beside it says the run's log was not kept,
and it fails a record that claims every figure is copied from a file here.
Its run at the commit that corrects the record:
`figures checked: 58`,
`mismatched: 0`.

## `the-checkers-run.txt`

The three checkers run on the page at the commit that carries its fourth revision,
with the command for each and its whole output.
The last lines are `quotations checked: 3, failed: 0`,
`inline quotations checked: 135, not found: 0, section names skipped: 27, quotations with an ellipsis: 0`
and `citations checked: 336, unresolved: 0, past the end: 0, drifted: 0`.

## The measurement of the commit service's way, added by the round of 2026-12-01T23-49-03

That round measured what a two-force removal meets when the commit service carries its rest,
in a guest it rented and destroyed,
and its files are these:

- `measured-2026-12-01T23-49-03-a-removal-carried-by-the-commit-service.md`:
  the record,
  each measurement with its command and its output.
- `the-measuring-device-a-patch-against-3247ad8457-and-later.patch`:
  the test module that round wrote to take the measurements,
  as a patch against the commit it measured.
  It is a measuring device and no design,
  it is never part of the release executable,
  and it is not on the branch.
- `the-run-of-the-carrier-arms-in-the-guest.sh`:
  the script that builds and runs that module's four arms in the guest.
- `the-clearing-of-the-guests-wreckage.sh`:
  the script that takes away what a failed arm left,
  its pool,
  its mounts and its services,
  so the next run starts on a machine it made.
- `the-device-for-the-last-sessions-measurement.sh`:
  the two-phase script that measures what the account's manager does,
  when the account's last login session ends,
  with lingering off and with it on.
- `the-last-session-with-lingering-off-begin.txt`:
  the begin phase of the run with lingering off.
- `the-last-session-with-lingering-off-read.txt`:
  the read phase of that run,
  which found the manager gone and a new one started.
- `the-last-session-with-lingering-on-begin.txt`:
  the begin phase of the run with lingering on.
- `the-last-session-with-lingering-on-read.txt`:
  the read phase of that run,
  which found the manager and both units still there.
- `the-unit-text-the-slices-and-the-sessions.txt`:
  the unit files the wrapper wrote,
  as the manager reads them,
  the manager's properties for the service,
  and the kernel's own session and group numbers for the service's task,
  its manager's task and the login session's shell.
- `the-manuals-at-systemd-255-on-the-guest.txt`:
  every passage of the guest's own manuals that the record quotes,
  read at `255.4-1ubuntu8.19`.
- `the-carrier-arms-run-1.txt`:
  the first run of the arms,
  which failed on the device's own fault.
- `the-carrier-arms-run-7.txt`:
  the run whose arm read the service's control group every two milliseconds,
  while a 2,000-file commit landed.
- `the-carrier-arms-run-9.txt`:
  the run whose four arms all passed,
  and whose numbers the record uses for the whole removal,
  beside the service's checks,
  the whole order in a transient unit,
  and the kernel's refusal of the slot's unmount.

Every file of that round has had three things taken out before it was committed,
because the guest stood while the record was written:
its own name is written `<the round's guest>`,
each 8-4-4-4-12 identifier is written `<invocation id>` or `<digest>`,
and each 32-hex digest is written `<digest>` too.
The machine the round's crate checks ran on is written `<the round's machine>`,
in the record's checks section.
Nothing else was rewritten:
the numbers and the sentences the programs printed are as the guest gave them.

### The record's figures brought to its kept files

A later round read every figure the record states,
and the file this folder keeps for each one;
it read them with `check-the-second-records-figures.py`,
and corrected those the files contradicted.
Four ranges moved:
- the whole removal now reads `1,283`,
  `1,289` and `1,300` milliseconds in the three kept runs,
  where it read `1,284` to `1,300` milliseconds in five runs;
- the manager's start now reads `15`,
  `17` and `23` milliseconds in the kept runs,
  where it read `14` to `18` milliseconds;
- the unit's whole order now reads `1,273` to `1,287` milliseconds,
  where it read `1,275` to `1,287` milliseconds;
- the service's own stop now reads `58,713` and `59,189` milliseconds,
  where it read `58,707` and `59,187` milliseconds.
Two further corrections are the same kind:
the clock's third line in the lingering-off begin phase reads `03:04:13`
and not `03:04:11`,
and that phase's read was taken `99` seconds after it ended,
not `45`.
Every figure whose run was not kept now says so,
and the record's head no longer claims every figure is copied from a file here.
It also says which run failed and names the file,
where it had named one failed run and not the other.
