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
and it did until 2026-12-11,
when the install step began to read that crate
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`).
Each gets one sentence here and no change to the program,
except the install step's skip of a crate at the catalog root,
which `0fb5d70dc6` and the round of 2026-12-11 changed:
its bullet says what the program does now.
The file and line references are the merge readers',
taken at those two commits.

## A crate whose folder is the catalog root

The base lockfile of such a crate is read since `119e56a607`,
and the line that names its crate root names it.

Since 2026-12-11 the shim reads that crate at all:
its crate dir is `.`,
so the lines of the shim's install and update paths that name a crate root name the catalog root for it,
and the journal prints that crate's lockfile as `./Cargo.lock` where it printed `/Cargo.lock`
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`).
Only the printed text ever carried the leading slash:
the path the journal opens is built from the root and the crate folder,
which is the root's own lockfile.

- The install step reads a crate at the catalog root since 2026-12-11:
  it resolves the crate dir as `.`,
  reads the manifest and the lockfile the workspace that holds the working directory resolves,
  and holds what cargo resolves there to the catalog policy.
  The four layouts are a crate at the catalog root,
  a member of a workspace whose root is the catalog root,
  a workspace at that root with no crate of its own,
  and a crate that the root workspace's `exclude` list keeps out of itself,
  whose own lockfile is then the one read.
  Each has a control in `src/install_step_tests.rs`,
  and each was shown red on the code before the change
  (`doc/the-install-step-checks-a-crate-whose-folder-is-the-catalog-root-2026-12-11.md`).
- The line this step printed from `0fb5d70dc6` until 2026-12-11,
  that it checks no dependency of the crate whose folder is the catalog root,
  is gone with the skip,
  and so is the skip:
  the step skips only a workspace that is not below the catalog repository.
  The state finding S-3 named is answered too:
  a crate at the catalog root with no lockfile yet is a quiet skip,
  which is what the README says of a workspace without a `Cargo.lock`.
- Nobody ran a commit Git cannot read against a crate at the catalog root;
  that answer is read from arms the change did not touch.
- Since 2026-12-11 the repository-wide commands include the catalog root when it holds both
  `Cargo.toml` and `Cargo.lock`.
  The discovery in `src/crates.rs` uses the same `.` as the shim.
  The controls in `src/crates_tests.rs` cover each missing file and the snapshot and restore of that lockfile.
- The copy of the crate-root sentence in `install_stale_roots.rs` has no control of its own;
  the copy in `verify.rs` has one,
  and both call the one helper `crate_root_spelled_for_a_person`.

## A read of the base lockfile that is stopped at its bound

The reader of the base lockfile asks Git once,
and a second time when the first call fails;
each call has the one bound of 60 seconds (`GIT_CALL_SECONDS`).

- A `git show` stopped at its bound answered that the lockfile was absent at the base,
  with a warning,
  so every version in the lockfile was checked:
  the strict side.
- A `git ls-tree` stopped at its bound,
  asked after a `git show` that failed,
  answered that the lockfile could not be read,
  and was never treated as absent.

Each answer had a control since `91f5a4efa3`,
and each control was shown red by a planted fault.

Both answers were superseded on 2026-12-11 by the owner's choice for issue 6555
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
"Read the base lockfile only when Git can answer"):
a `git show` stopped at its bound now takes the second answer too,
`Unreadable` with the line that names the stopped read,
and only a `git ls-tree` that succeeds and prints nothing is an absence.
The control of the first stop holds `Unreadable` and that line,
and the route of a genuine absence keeps its own control over a real repository.

- Both controls give their stand-in a bound of five seconds,
  because a stand-in's own call was measured at about a fifth of a second;
  each costs about five seconds a run,
  and each fails by name on a host slow enough to take longer than that for the call it needs answered.
- The doc of each stand-in says that no claim about real Git rests on it,
  and the one whose `ls-tree` answers says that its object name is made up.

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
