# Second-pass read of cargo-shadow 0.1.5-alpha.41

Unapproved and non-final.
Read by a Claude Sonnet 5.5 subagent for the coordinating session (an agent),
from 2026-12-08T07:01:39-05:00 to 2026-12-08T07:18:42-05:00.
This is a second pass by a model of the same vendor as the agents that wrote and merged the release,
so it is not an independent review.
Only the owner declares completion.

What was run:
no `cargo` command and no build,
no test,
and no change to the repository.
What was used besides reading:
`git show`,
`git diff`,
`git log`,
`git grep`,
`git ls-tree` and `git show` on one tracked file of this repository to read the path spellings,
`cargo-shadow --version`,
and read-only `gh` calls for the release,
its assets and its runs.
Every sentence about what the program prints or decides was read from source at the tag,
with a file and a line,
and was not run.

The sizes the session gives a finding are used as follows.
First kind:
a real run has met the state,
or work is lost when it is met.
Second kind:
nobody has met the state,
and work or a wrong pass could be lost.
Third kind:
nobody has met the state,
and nothing is lost.

## What was released

The tags are `monochromatic-cargo-shadow-v0.1.5-alpha.40`,
at commit `950f8c6564`,
and `monochromatic-cargo-shadow-v0.1.5-alpha.41`,
at commit `4e11cac3eb` with parent `20bbcab3e7`.
Another tag,
`monochromatic-cargo-shadow-v0.1.5-alpha.4` of 2026-11-07,
matches the same glob and is not part of this range.
The alpha.41 tag is an ancestor of `main`.
The release commit changes only the version line of `Cargo.toml` and of `Cargo.lock`,
and the crate's version at the tag is 0.1.5-alpha.41 (`Cargo.toml` line 3).
The crate's sources at the tag equal those of the merge `91f5a4efa3`,
and its crate files equal those of `2ecdb7470c`,
the commit the release run checked out,
apart from those version lines.
The path dependency `package/dependency-catalog/core-native` (`=0.2.1`) has an empty diff between the tags.

The files under `package/cargo-shadow` that differ between the tags are:
`cli/Cargo.lock`,
`cli/Cargo.toml`,
`cli/src/git_base.rs`,
`cli/src/git_base_tests.rs`,
`cli/src/install_stale_roots.rs`,
`cli/src/verify.rs`,
`cli/src/verify_tests.rs`,
and the documents in `cli/doc/`:
the second-pass read of alpha.40,
the page of briefs after it,
and the page of stated limits.

The release `monochromatic-cargo-shadow-v0.1.5-alpha.41` was published at 2026-12-08T11:55:40Z,
with `isPrerelease` false as `gh` reports it,
and its target is the tag's commit.
Its assets are an archive for `aarch64-unknown-linux-gnu`,
an archive for `x86_64-unknown-linux-gnu`,
and a sha256 sums file.
The release run 48053739774 (`crate-release`,
checkout `2ecdb7470c`) ended with success,
and so did the publish run 48053941417 (`cargo-publish`,
checkout `4e11cac3eb`),
whose `cgs-build-binary` jobs for both targets and `cgs-create-release` succeeded.

Only the sums file was downloaded.
The lock entry `cargo:monochromatic-cargo-shadow` in `toolchain.lock.json` holds version 0.1.5-alpha.41,
route `archive`,
and a `sha256` for `linux-arm64` and one for `linux-x64`.
Each lock value equals the release's sums-file value for the matching archive:
`linux-arm64` is equal,
and `linux-x64` is equal.
`cargo-shadow --version` on this machine prints `cargo-shadow 0.1.5-alpha.41`.

## The diff between the tags, change by change

### Changes outside tests

`lockfile_path_for_git` (`src/git_base.rs` lines 177 to 185) decides one thing:
how the lockfile's path is spelled for both Git calls.
An empty crate dir gives `Cargo.lock`,
and any other crate dir gives the same `{crate_dir}/Cargo.lock` text as before.

`crate_root_spelled_for_a_person` (lines 202 to 210) decides how a crate root is named in a line a person reads:
`.` for the empty crate dir,
the crate dir itself otherwise.
It is called at `src/verify.rs` line 624 and `src/install_stale_roots.rs` line 555,
and only the text of the refusal for an unreadable base changes,
from "for the crate root ,"
to "for the crate root .".

`git_lock_reader_at` (lines 284 to 292) is now a thin function:
it builds `Duration::from_secs(crate::git_refs::GIT_CALL_SECONDS)` and returns `git_lock_reader_within`.
`GIT_CALL_SECONDS` is 60 (`src/git_refs_environment.rs` line 127) and the diff does not touch it.
The only non-test caller of `git_lock_reader_at` is `src/shadow_step.rs` line 765,
untouched,
and the only non-test caller of `git_lock_reader_within` is line 291 of `src/git_base.rs`,
so the bound the program ships is unchanged.

`git_lock_reader_within` (line 317 onward) is the old reader with the bound as an argument.
`Bound.limit` takes `limit`,
`path` comes from `lockfile_path_for_git`,
and `limit` is passed on to `base_lock_without_an_answer` in both arms that reach it.
The arms themselves are not in the diff:
a `git show` that succeeds answers `Text`,
a stop of `git show` answers `Absent` with a warning,
and anything else asks the second call.

`base_lock_without_an_answer` (line 451) gains a `limit` parameter that becomes its `Bound.limit`.
Its arms are not in the diff either:
success with no output is `Absent`,
and a bad status,
a stop or a failure to start fall to the warning and `Unreadable`,
so a stopped `git ls-tree` is never an absence.

In `src/verify.rs` and `src/install_stale_roots.rs`,
the imports and format arguments pass the crate dir through the helper.
`Cargo.toml` and `Cargo.lock` change their version line only.
The other changes outside tests are documents and doc comments.

### Which answers changed

For every crate dir that is not empty,
the path string is the same text as in alpha.40,
and no arm changed,
so `Text`,
`Absent` and `Unreadable` are answered as before.
For the empty crate dir,
which is how the shim's update route hands over a crate whose folder is the catalog root,
there are these states.

- The base holds the lockfile:
  `Text` in alpha.40 (through `<commit>:.//Cargo.lock`) and `Text` now.
  The commit message of `c0430efda0` records the control for this case green on the unmended code.
- The base holds no lockfile:
  `Unreadable` in alpha.40 and `Absent` now.
  `git ls-tree` of `/Cargo.lock` at the commit ended with status 128 ("is outside repository"),
  and the spelling without the slash ends with status 0 and no output for a path the base does not hold,
  which the page of briefs and the merge message record and I did not run (I read only the listing case).
  This is the one answer the release changed,
  and it is a refusal that became a check of every version.
- A commit Git cannot read:
  `Unreadable` in both,
  because the `git show` and the `git ls-tree` both fail.
  No control runs this at the root;
  both merge readers say so.

What `Absent` makes the consumers do:
`src/verify.rs` pushes the empty text as the base source,
and `added_versions` then finds no version in the base,
so every registry version of the current lockfile goes to `check_policy`.
`src/install_stale_roots.rs` pushes the empty text as the baseline,
and `set_aside_pass` judges every locked version.
A lockfile holding a version the policy refuses is therefore still refused.
The new pass is on the strict side and skips nothing,
so I found no change in the dangerous direction.
The release subject's closing words "no answer changed" are true of the stop controls,
and not of the catalog-root state,
as the merge message of `119e56a607` states when it limits its claim to crates not at the catalog root.

I read the spellings in this repository with its Git (2.56.1,
behind the repository's Git wrapper):
`git ls-tree` of `/rust-catalog.toml` at `HEAD` ended with status 128 and said the path is outside the repository,
`git ls-tree` of `rust-catalog.toml` listed the file,
and `git show` read the same committed file through both `.//` and `./`.
That matches the commit message of `c0430efda0` and the merge message of `119e56a607`.

### The tests

- `a_crate_at_the_catalog_root_whose_base_holds_no_lockfile_is_read_as_absent` (`src/git_base_tests.rs` line 430):
  the child reads the empty crate dir at the commit that holds the manifest only and asserts `LockBaseRead::Absent`,
  and the outer half asserts about the child's standard error:
  it holds neither "could not be read" nor "not treated as absent".
  Red on the unmended code with `Unreadable` (commit message of `c0430efda0`).
- `a_crate_at_the_catalog_root_reads_the_lockfile_its_base_holds` (line 480):
  reads the empty crate dir at the commit that holds `version = 4` and asserts a `Text` that starts with it.
  It was green before the mend and guards the case the mend must not break;
  the merge reader's plant shows it can fail.
- `a_line_that_names_the_catalog_root_names_it` (`src/verify_tests.rs` line 283):
  an empty crate dir and a reader that answers `Unreadable`;
  it asserts that the refusal holds "for the crate root .,
  so no version new since the base",
  and that it does not hold "for the crate root ,".
  It holds the `src/verify.rs` copy only.
- `a_show_that_ends_at_its_bound_answers_absent_and_says_so` (line 664):
  a stand-in `git` that is `exec sleep 30`,
  `git_lock_reader_within` with 50 milliseconds,
  the assertion `Absent`,
  and,
  in the outer half,
  one line of standard error that begins with `WARNING_LEAD`,
  and holds "the lockfile is treated as absent at the base,
  so every version in it is checked".
  The same stand-in also stops the second call,
  so an answer of `Absent` can only come from the stop arm of `git show`.
- `an_ls_tree_that_ends_at_its_bound_answers_unreadable_and_says_so` (line 741):
  a stand-in that answers `show` with status 128 and a line,
  and sleeps for every other call,
  under 5 seconds for both calls;
  the assertion `Unreadable`,
  and these parts of the line in the outer half:
  the lead with "could not be read for" the object `the-base:./package/a/one/Cargo.lock`,
  "so whether the base holds that lockfile is unknown",
  and "the lockfile is not treated as absent at the base".
  The words "unknown" and "could not be read" are shared with a `git ls-tree` that ends with a bad status,
  so the line cannot tell a stop from a failure;
  the answer does,
  because the stand-in's `sleep` would end with status 0 and no output and answer `Absent` if it were not stopped.

## The findings of the read of alpha.40

The page `second-pass-read-of-0.1.5-alpha.40-of-2026-12-08.md` labels the findings M-1 and L-1 to L-10.
The files named in each state here have an empty `git diff --stat` between the tags unless this page says otherwise,
which is the ground for "unchanged";
the diff of the files that did change was read whole.

- M-1 (no control holds either answer of a stopped read):
  mended by `b677502d0f`,
  merged as `91f5a4efa3`.
  The doc of `git_lock_reader_within` now says it "is the same reader with that bound named by its caller",
  and the controls at `src/git_base_tests.rs` lines 664 and 741 hold the answers.
  The answer of the stop arm is unchanged and still the owner's open question:
  `src/git_base.rs` line 370 reads "Whether this answer stays is the third question of".
- L-1 (no control holds the lead `cargo-shadow: `):
  standing.
  `assert_base_read_refusal` (`src/install_tests.rs` lines 918 to 928) asserts "package/a/one",
  "could not be read" and the policy clause,
  and the new control at `src/verify_tests.rs` line 308 asserts only this:
  "for the crate root .,
  so no version new since the base".
  A fixed-string search of the test files for "cargo-shadow:
  the lockfile of the verification base" finds nothing,
  and the same search over the non-test sources finds line 623 of `src/verify.rs`,
  and line 554 of `src/install_stale_roots.rs`,
  which is its positive control.
- L-2 (the local-route control reaches no restore with anything to put back):
  standing.
  `src/install_tests.rs` is unchanged,
  and the control at lines 966 to 984 still ends with the message "the local route puts every lockfile back".
- L-3 (the line says nothing new since the base was checked,
  and on one local state it was):
  standing.
  In `src/install_stale_roots.rs`,
  the call at line 520,
  `set_aside_pass(request, &before_sources, produced)`,
  still runs before the base is read at line 544 onward,
  and the sentence is unchanged apart from the crate root it names.
- L-4 (the docs of the consequence leave out `cargo update` under the shim and the local install):
  standing.
  `src/git_base.rs` lines 259 and 260 still read "a cargo command runs under the shim with" `--locked` "added",
  and the README lines 645 to 652 are unchanged.
- L-5 (the base check is called a check for trust):
  standing.
  `README.md` lines 629 and 630 still end "are checked,"
  and "for trust.",
  and `src/verify.rs` line 474 still reads "and only for trust;".
- L-6 (four test docs headed "Issue 6555:"):
  standing.
  The docs at `src/install_tests.rs` lines 930 to 932 and 956 to 958,
  and at `src/update_tests.rs` lines 2312 to 2314,
  still say:
  "stops it instead of checking every version in that lockfile as new" (or the same words for the local route),
  and `src/verify_tests.rs` lines 245 to 249 are unchanged.
- L-7 (the README does not say widening on the local route may write `Cargo.lock`):
  standing.
  `README.md` lines 640 to 644 are unchanged and say nothing of writing `Cargo.lock`.
- L-8 (the quoted `git show` needs a work tree,
  and the warning names no folder):
  standing.
  The warning texts are unchanged,
  and the new doc of `lockfile_path_for_git` says both calls read the path from the catalog root,
  with no sentence that a quoted command is right only from that folder.
  The planning page still lists `git show <commit>:<crate dir>/Cargo.lock` and pins `git_base.rs:166`,
  at lines 99 and 570 of `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`,
  and line 166 of the file is now a doc-comment line of the new helper.
- L-9 (the glibc control can drift):
  standing.
  The control is in this file:
  `package/mpm-shadow/cli/tests/the_four_shadow_readmes_state_the_c_library_their_linux_archive_needs.rs`.
  The file has an empty diff between the tags,
  and so does the workflow cited for it.
- L-10 (the TLS library of the registry client changed,
  and nothing reaches it):
  standing.
  `src/http.rs` is unchanged,
  and the only changed lines of `Cargo.toml` and `Cargo.lock` are the crate's own version.

None of these is in the page of stated limits.
The page of briefs says the session would write one sentence for each in the file it belongs in,
"after both briefs have merged and before the release that follows",
and none of those files carries a sentence at the tag (new finding N-3).

The page of the read of alpha.40 also lists carry-overs from alpha.39 that it calls standing.
I did not trace those.

## The page of stated limits, checked

The page is `what-is-stated-and-not-built-after-the-second-pass-read-of-0.1.5-alpha.40-2026-12-08.md`.
Every file it names exists at the tag.

- The opening sentences (merges `119e56a607` and `91f5a4efa3` on 2026-12-08,
  and the page of the read standing beside it):
  true.
  The merges were committed at 2026-12-08T05:52:31-05:00 and 2026-12-08T06:40:50-05:00.
- "Their merge reads named states that nobody has met on a real repository and in which nothing is lost":
  not true as stated for some of the states it then lists.
  The blank crate roots were met in a probe (new finding N-2),
  and the install step's skip can lose a wrong pass (new finding N-1).
- "The base lockfile of such a crate is read since `119e56a607`,
  and the line that names its crate root names it":
  true by the diff.
- "About a dozen other printed lines ... still name the crate root of such a crate as nothing",
  in the files it names:
  true.
  The lines that print `{crate_dir}` are at `shadow_update.rs` 454 and 530,
  `update_resolve.rs` 177 and 216,
  `update_error.rs` 107,
  `set_aside.rs` 380,
  518 and 524,
  `command_report_printing.rs` 108 and 171,
  `install_stale_roots.rs` 484 and 487,
  and `install_error.rs` 156.
  I found no other file that prints such a crate dir:
  `shadow_step.rs` line 886 and `install_step.rs` line 518 take their crate dir from `relative_crate_dir`,
  which answers `None` for the empty text.
- "The journal's lines print the lockfile of such a crate as `/Cargo.lock`",
  and "Only the printed text carries the slash":
  true.
  `journal.rs` lines 473,
  510 and 551 to 562,
  and `journal_recover_one.rs` lines 191 and 243,
  print `{crate_dir}/{LOCKFILE_NAME}`,
  and the file opened is `root.join(&snapshot.crate_dir).join(LOCKFILE_NAME)` (`journal.rs` line 497).
  The index also survives an empty crate dir:
  `journal_transaction.rs` writes the crate dir and a newline,
  `journal_directory_readers.rs` reads with `index.lines()`,
  which keeps an empty line,
  and `journal_manifests.rs` splits `crate_dir`,
  a tab and the path with `split_once('\t')`.
- "The install step skips a crate at the catalog root,
  with a sentence that says the workspace is not below ...":
  true of the value and incomplete in effect,
  because that sentence is never printed (new finding N-1).
  `src/shadow_step.rs` line 894 reads this:
  `StepOutcome::Skipped(_) | StepOutcome::FastPath | StepOutcome::Passed => return None`,
  and I found no other consumer of `Skipped` in the non-test sources.
- "The copy of the crate-root sentence in `install_stale_roots.rs` has no control of its own",
  and "the copy in `verify.rs` has one":
  true.
  The only test that names the dot is `src/verify_tests.rs` line 308.
  Both copies call `crate_root_spelled_for_a_person`.
- "Nobody ran a commit Git cannot read against a crate at the catalog root":
  true by the tests I read,
  and it matches both merge messages.
- "The first two belong with a question that waits for the owner ... If the owner widens them,
  one change gives every such line the helper":
  the file `doc/handover/questions-for-the-owner.md` holds the question (heading at line 98),
  and the claim is not exact (new finding N-1 and N-5).
  The question is about `install`,
  `update` and `verify`,
  which walk `package/` and never hand over an empty crate dir (`locked_crate_dirs` in `src/crates.rs`),
  while the blank lines are reached through the shim's update route.
  The first option spells the root `.` for those commands only.
- "The reader of the base lockfile asks Git twice,
  each call under one bound of 60 seconds":
  the bound is true.
  The second call is asked only after a `git show` that did not answer,
  which the bullets that follow say.
- The two bullets on what each stopped call answers:
  true (`src/git_base.rs` lines 366 to 380 for the stop arm of `git show`,
  and the `Err` arm of `base_lock_without_an_answer` for `git ls-tree`).
- "Each answer has a control since `91f5a4efa3`,
  and each control was shown red by a planted fault":
  true by the merge message of `91f5a4efa3`,
  which cites the round's kept logs and the merge reader's two plants.
  I did not reproduce them.
- The five-second bound,
  the stand-in measured at about a fifth of a second,
  and "about five seconds a run":
  true.
  The doc of `THE_BOUND_THAT_LETS_THE_FIRST_CALL_ANSWER` records 0.179,
  0.185 and 0.225 seconds,
  and the merge reader's run took 5.123 seconds.
  A `git show` that took more than the bound would be stopped and answer `Absent`,
  so the control would fail by its assertion message.
- "The first control's stand-in was never seen alive":
  true by the merge message of `91f5a4efa3` (a listing every quarter of a second).
- "The doc of the first stand-in does not say that no claim about real Git rests on it;
  the second's does":
  true.
  The first doc says "and not a capture of any program:"
  and stops there,
  and the second adds "so no claim about a real Git rests on it".
- "Nobody builds `main`'s own tip after either merge":
  true when written (2026-12-08T06:47:02-05:00) and out of date since the release (new finding N-4).
- "Each merge read ran the crate's test task,
  its clippy task and its format check on the merged tree":
  true by both merge messages.
  The second merge reader ran on `700e4900f6`,
  which holds the first merge,
  so both changes were run together.
- "Three passages of the crate's planning page still describe the tree before `fcd7e68c1c`":
  true.
  I read the passages at lines 735 to 743 and 749 to 754 of the planning page,
  `doc/planning/cargo-shadow-bound-on-the-git-calls-before-a-command.md`,
  and they still say that every other failure of the read is read as an absent lockfile with no warning.

## New findings

The release's own diff holds no finding of the first kind:
it changes one answer,
a refusal that became a check of every version,
and no run met a state in which that loses anything.
The findings that follow come from the stated limits and the documents.

### N-1: the install step does not check a crate at the catalog root, and no line says so

Has a real run met the state:
no record that I found.
The page of briefs says "no run has met that route there",
and the only probes at this layout ran the update route,
the session's of alpha.40 and the merge round's of `119e56a607`.
What is lost when it is met:
a wrong pass,
read and not run.
`relative_crate_dir` (`src/install_step.rs`) answers `None` for an empty relative path,
`run_install_step` then returns `Skipped`,
with the sentence that the Cargo workspace is not below the catalog repository,
and `preflight_of` (`src/shadow_step.rs` line 894) turns it into "run the command" without printing it.
A command in that layout that resolves dependencies would therefore run with no policy check and no line.
I did not run `cargo`,
so whether any other check stands between the skip and the fetch was not traced.
The release did not change this (neither file is in the diff),
and alpha.41 now checks the same layout on the update route,
which can read as support for it.

The same fact contradicts the owner question the page cites.
`doc/handover/questions-for-the-owner.md` says,
at line 139,
that a repository whose crate is the catalog root "is checked by the shim's install step only",
and says,
at line 146,
that both options "leave the shim's check in place".
The install step does not check that layout.
The question also says "Nobody has met the state on a real repository",
while the same entry records a scratch-repository run in which the root crate was refused.

This fits none of the sizes cleanly:
it is unmet,
and what it loses is a wrong pass,
which is the direction this tool exists to prevent.
The smallest remedy has a part for the documents and a part for the program.
The documents:
correct the page's bullet and the owner question in one sentence each,
saying that the install step skips that layout without a line.
The program,
the cheapest safe change and one control,
which the page of briefs already sized:
print the skip sentence for this layout,
which `StepOutcome::Skipped` already carries,
or have `relative_crate_dir` answer an empty crate dir so that the step reads and compares.
The route through `relative_crate_dir` changes which of the blank lines can print,
so printing the sentence is the narrower change.

### N-2: the blank crate roots were met in a probe, and what is lost is a confusing line

Has a real run met the state:
yes,
in a scratch repository whose crate is the catalog root.
The merge message of `119e56a607` quotes its kept probe log,
which printed `cargo-shadow: resolving` with nothing after it (`src/update_resolve.rs` line 216),
and brief 1 counted the probe of alpha.40 as a real run that met its state.
The page says "nobody has met on a real repository".
What is lost when it is met:
a line that names no folder,
and no work and no answer;
I read these lines as printing text only.
Smallest remedy:
state in the page where the state was seen,
so that the sentence and the session's size rule agree,
and let the session size it:
by its rule a state a run met gets a fix with a control,
and the fix is the helper at each of those lines.

### N-3: the sentences the page of briefs promised were not written before the release

Has a real run met the state:
no run for any of L-1 to L-10.
What is lost:
nothing for most;
L-7 is the one where a state could change a committed lockfile in the working tree,
which Git restores,
and L-8 is the one where a bare repository would answer `Unreadable` where alpha.39 read the text,
which is a refusal.
The page of briefs states that the session writes one sentence for each,
in the file named beside it,
before the release,
and the page of stated limits does not hold them.
Third kind.
Smallest remedy:
one list in the page of stated limits,
taking the sentences the page of briefs already drafted.

### N-4: one sentence of the stated limits is out of date, and some limits of the merge messages have no sentence

Has a real run met the state:
not applicable to a sentence;
the release run and the publish run are records.
What is lost:
nothing.
"Nobody builds `main`'s own tip after either merge" was true at 2026-12-08T06:47:02-05:00.
The publish run then built the tagged commit for both Linux targets,
and the sources of that commit equal those of the merge `91f5a4efa3` apart from the version lines,
so what remains unrun on the tag's own tree is the test task,
the clippy task and the format check.
The merge messages also name limits that the page does not carry:
the layout lint and the `source_guard` module of the wrapper crate were not run,
the rule `rust/avoidable-closure` could not run on this machine on either arm (its build script failed),
the `expect(avoidable_closure)` attribute now stands on `git_lock_reader_within` and nothing linted it here,
and the prose copies of the 60-second number in the added docs were named and left.
I did not check whether continuous integration runs those lints.
Third kind.
Smallest remedy:
one sentence in the page of stated limits.

### N-5: wording and drift in documents and doc comments

Has a real run met the state:
no.
What is lost:
nothing.
The TypeScript sketch in the doc of `base_lock_without_an_answer`,
at line 449 of `src/git_base.rs`,
still lists the parameters without `limit`,
which the function gained.
The page of stated limits says the reader "asks Git twice" where the second call follows only a failed first.
Its remark that one change gives every blank line the helper does not hold for the first option of the owner question,
which spells the root `.` for the repository-wide commands only.
Third kind.
Smallest remedy:
one stated sentence for each,
and no round.

## What I did not check

- The archives:
  only the sums file was downloaded and compared,
  so the bytes of the archives and of the installed binary were not hashed.
- A run of any of the program's code,
  including the shim at a catalog-root crate,
  because no `cargo` command was allowed.
  Whether `registry_versions` of the empty text yields no versions was not read;
  that the `Absent` arm of `verify.rs` works with an empty base is taken from its use for other crates,
  and from the merge probe.
- The merge readers' plants,
  kept logs and red lines:
  cited as the merge messages state them,
  and not reproduced.
- Line ranges of the long documents:
  of the page of the read of alpha.40,
  lines 42 to 178 and 510 to 728 were not read;
  of the page of briefs,
  lines 337 to 561 were not read.
  Of the crate's README (a very long file),
  only the passages cited here were read.
- The release workflow;
  the statement that its smoke step runs `--version` only is the read of alpha.40's (L-9) and was not re-read.
- The alpha.39 carry-overs the page of the read of alpha.40 lists as standing.
- Whether `rust/avoidable-closure`,
  the layout lint or the repository linter pass on the tag.
- `isPrerelease` false on an alpha version:
  observed and not judged.
- Other Git versions:
  the spellings were read with Git 2.56.1 on this machine only.
- `cache_file` in `src/verify.rs` and the stamp file name in `src/stamp.rs` build a name from the crate dir,
  and an empty crate dir gives a name that starts with a dot;
  I read them and saw no collision,
  and did not test one.
