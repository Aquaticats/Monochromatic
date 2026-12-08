# What is stated and not built after the second-pass read of 0.1.5-alpha.40

Unapproved and non-final.
Written by the coordinating session (an agent) at 2026-12-08T06:47:02-05:00.
The owner declares completion.

The second-pass read of the release 0.1.5-alpha.40 led to two changes,
merged as `119e56a607` and `91f5a4efa3` on 2026-12-08.
Its page stands beside this one:
`second-pass-read-of-0.1.5-alpha.40-of-2026-12-08.md`.
Their merge reads named states that nobody has met on a real repository and in which nothing is lost.
Each gets one sentence here and no change to the program.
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
- The install step skips a crate at the catalog root,
  with a sentence that says the workspace is not below the catalog repository.
- The copy of the crate-root sentence in `install_stale_roots.rs` has no control of its own;
  the copy in `verify.rs` has one,
  and both call the one helper `crate_root_spelled_for_a_person`.
- Nobody ran a commit Git cannot read against a crate at the catalog root;
  that answer is read from arms the change did not touch.

The first two belong with a question that waits for the owner,
on whether the repository-wide commands serve a crate at the catalog root
(`doc/handover/questions-for-the-owner.md`).
If the owner widens them,
one change gives every such line the helper.

## A read of the base lockfile that is stopped at its bound

The reader of the base lockfile asks Git twice,
each call under one bound of 60 seconds (`GIT_CALL_SECONDS`).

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

- Nobody builds `main`'s own tip after either merge;
  each merge read ran the crate's test task,
  its clippy task and its format check on the merged tree.
- Three passages of the crate's planning page still describe the tree before `fcd7e68c1c`;
  the round that found them left them by its brief.
