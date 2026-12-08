# What is stated and not built after the second-pass read of 0.1.5-alpha.40

Unapproved and non-final.
Written by the coordinating session (an agent) at 2026-12-08T06:47:02-05:00.
The owner declares completion.

The second-pass read of the release 0.1.5-alpha.40 led to two changes,
merged as `119e56a607` and `91f5a4efa3` on 2026-12-08.
Its page stands beside this one:
`second-pass-read-of-0.1.5-alpha.40-of-2026-12-08.md`.
Their merge reads named states that nobody has met on a real repository,
and in all but the install step's skip nothing is lost;
that skip let a new dependency of a crate at the catalog root be locked and downloaded unchecked in a scratch run,
and it still does.
Each gets one sentence here and no change to the program,
except the install step's skip of a crate at the catalog root,
which `0fb5d70dc6` changed:
its bullet says what the program does now.
The file and line references are the merge readers',
taken at those two commits.

## A crate whose folder is the catalog root

The base lockfile of such a crate is read since `119e56a607`,
and the line that names its crate root names it.

- About a dozen other printed lines of the update and install paths still name the crate root of such a crate as nothing:
  they stand in `shadow_update.rs`,
  `update_resolve.rs`,
  `update_error.rs`,
  `set_aside.rs`,
  `command_report_printing.rs`,
  `install_stale_roots.rs` and `install_error.rs`.
- The journal's lines print the lockfile of such a crate as `/Cargo.lock`,
  with a leading slash
  (`journal.rs` and `journal_recover_one.rs`).
  Only the printed text carries the slash:
  the path the journal opens is built from the root and the crate folder,
  which is the root's own lockfile.
- The install step skips a crate at the catalog root and runs the command with no policy check.
  Since `0fb5d70dc6` the step says so,
  in one line on standard error before the command runs:
  this step checks no dependency of the crate whose folder is the catalog root,
  because it reads a crate only when that crate's folder stands below the catalog root,
  and `cargo update` does check that crate.
  The skip itself is unchanged,
  so nothing in that layout is held to the catalog policy before a command that resolves dependencies;
  whether the step checks such a crate is the second of two questions for the owner,
  in `doc/handover/questions-for-the-owner.md`;
  its first option makes the step read and compare there,
  and that option is not built.
  The first of the two questions is about the three repository-wide commands,
  and neither of its options changes the step.
  The line was run on the installed 0.1.5-alpha.42,
  started as `cargo` in a scratch fixture whose crate is the catalog root,
  and a second fixture one folder below printed no line
  (`second-pass-read-of-0.1.5-alpha.42-of-2026-12-08.md`).
  The control `a_crate_at_the_catalog_root_is_not_skipped_without_a_line` holds facts of the line,
  not its other clauses,
  and no committed test starts the binary in this layout.
  The same line prints for a workspace whose root is the catalog root,
  when the command runs in a member crate or at the root,
  including a workspace with no crate at its root,
  where it names a crate the root does not hold;
  and for a crate that the root workspace excludes,
  where `cargo update` checks the root's lockfile and not that crate's.
  It prints whether or not a lockfile stands,
  where the README says the step does nothing without one.
- The copy of the crate-root sentence in `install_stale_roots.rs` has no control of its own;
  the copy in `verify.rs` has one,
  and both call the one helper `crate_root_spelled_for_a_person`.
- Nobody ran a commit Git cannot read against a crate at the catalog root;
  that answer is read from arms the change did not touch.

The first two belong with a question that waits for the owner,
on whether the repository-wide commands serve a crate at the catalog root
(`doc/handover/questions-for-the-owner.md`).
If the owner widens them,
the change that widens them gives those printed lines the helper.

## A read of the base lockfile that is stopped at its bound

The reader of the base lockfile asks Git once,
and a second time when the first call fails;
each call has the one bound of 60 seconds (`GIT_CALL_SECONDS`).

- A `git show` stopped at its bound answers that the lockfile is absent at the base,
  with a warning,
  so every version in the lockfile is checked:
  the strict side.
- A `git ls-tree` stopped at its bound,
  asked after a `git show` that failed,
  answers that the lockfile could not be read,
  and is never treated as absent.

Each answer has a control since `91f5a4efa3`,
and each control was shown red by a planted fault.

- The control of the second answer gives its stand-in a bound of five seconds,
  because the stand-in's own first call was measured at about a fifth of a second;
  it costs about five seconds a run,
  and it fails by name on a host slow enough to take longer than that for the first call.
- The first control's stand-in was never seen alive by the merge read's process listing,
  so whether it starts before its bound of 50 milliseconds is not shown;
  the control holds the answer and the printed line of that arm either way.
- The doc of the first stand-in does not say that no claim about real Git rests on it;
  the second's does.

## What nobody did

- The publish run of 0.1.5-alpha.42 (48073200420) built the tagged tree for both Linux targets,
  and ran `--version` on each binary.
  The crate's test task,
  its clippy task and its format check were run by the merge read of `07f9dde094` on its merged tree,
  whose crate folder equals the tag's apart from the version lines,
  and not again on the tag;
  whether continuous integration runs those tasks is not shown.
  The same held for 0.1.5-alpha.41,
  whose publish run built its tagged tree for both Linux targets.
- The repository linter's rule `rust/avoidable-closure` does not build on this machine,
  so no merge read ran it on the changed files.
- Three passages of the crate's planning page still describe the tree before `fcd7e68c1c`;
  the round that found them left them by its brief.

## The ten findings of the read of 0.1.5-alpha.40 that stand

Added by the coordinating session at 2026-12-08T07:22:24-05:00,
after the read of 0.1.5-alpha.41 found that these sentences had been promised and not written.
Each is a state nobody has met and in which nothing is lost.
The read's own page gives the files and lines:
`second-pass-read-of-0.1.5-alpha.41-of-2026-12-08.md`.

- No control holds the lead `cargo-shadow: ` of the line that says the base lockfile could not be read.
- The control of the local route reaches no restore that has anything to put back.
- That line says no version new since the base was checked;
  on one local state a pass had already checked some before the base was read.
- The docs of what an unreadable base leads to leave out `cargo update` under the shim and the local install.
- The README and one doc comment call the base check a check for trust;
  it checks release age and trust.
- Four test docs under the heading of issue 6555 say a read that does not answer stops the command;
  a `git show` stopped at its bound has every version checked.
- The README does not say that the wider check on the local route may write `Cargo.lock`.
- The `git show` a warning quotes is right only from the catalog root,
  and the warning names no folder;
  the planning page still lists the older form of it.
- The control that the four shadow READMEs state the C library of their Linux archive stands in another crate's suite,
  and it reads the release workflow by its text,
  so the two can drift apart.
- The TLS library of the registry client changed with the dependencies of 0.1.5-alpha.40,
  and no test reaches that client.

## What the release note of 0.1.5-alpha.41 says and what changed

The note says no answer changed.
That is true of a read stopped at its bound.
One answer did change,
as the note's first sentence says in other words:
for a crate at the catalog root whose base holds no lockfile,
0.1.5-alpha.40 answered that the lockfile could not be read,
and 0.1.5-alpha.41 answers that it is absent,
so every version in it is checked.

## What the release note of 0.1.5-alpha.42 says

The note says the install step now prints,
before the command runs,
that it checks none of the dependencies of a crate at the catalog root,
and that what is checked is unchanged.
Both are true of the diff between the two tags,
by the read of that release.
