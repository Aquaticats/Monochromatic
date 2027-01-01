# Second pass of `monochromatic-cargo-shadow` 0.1.5-alpha.36, against 0.1.5-alpha.35

Status:
unapproved and non-final.
This is a second pass by a Claude model (Sonnet 5.5),
on a release whose rounds were written by agents of the same vendor.
It is not an independent review.
Only the owner declares completion.
Written by the release reader at 2026-12-06T15:15:40-05:00,
for the coordinating session to write into the repository.

Every `keep/` path in this page lies under
`~/temp/agent/cargo-shadow-second-pass-read-of-0.1.5-alpha.36-2026-12-06/keep/`.
Scratch under `~/temp` expires a day after its last change,
so the session copies what it wants to outlast that.

## What was read

### The tags and the release

- `monochromatic-cargo-shadow-v0.1.5-alpha.36` is `c8bda7481e`,
  the bot's release commit (2026-12-06T19:21:32Z),
  whose parent is `8afd698d27`.
  `monochromatic-cargo-shadow-v0.1.5-alpha.35` is `e8654f112b`.
- Run 47690823253 (`crate-release`) ran on `8afd698d27`,
  and run 47690963790 (`cargo-publish`) on `c8bda7481e`.
  Both are `workflow_dispatch` on `main` and concluded `success` (`keep/assets/run-47690823253.json`,
  `keep/assets/run-47690963790.json`).
- The GitHub release was published at 2026-12-06T19:24:05Z with an archive per architecture and a checksum file.
  Its body is the same fixed boilerplate as alpha.35's (`keep/assets/release-view-alpha36.json`).
- The lock row moved in `c28bf81e12` (2026-12-06T14:31:55-05:00),
  which is an ancestor of `HEAD`.

### Does the release carry anything besides the named items?

Yes,
and none of it changes behaviour.
The commit lists are `keep/diff/crate-commits-no-merges.txt`
and `keep/diff/crate-commits-between-the-two-release-commits.txt`;
which commit touched which file is `keep/diff/which-commits-touched-what.txt`.

The named items are there,
each with its own commits:

- The tag rule:
  `045ee33c45` (the control,
  written first),
  `7e8f5a71c0` (the fix),
  `4e6aedac19` and `6d296a6284` (prose),
  merged by `3a64bf384c`.
- The sweep leaves a link alone:
  `aa62efa847` (control),
  `31e5fd7708` (fix),
  `b0d01043bc` (README sentence),
  merged by `686c3e7891`.
- The sweep opens only a folder:
  `ae344956c9` (control),
  `7b6cac14e4` (fix),
  merged by `87d9c27e05`.
- The shared program check:
  `880ee5ff0f` through `ddae803b9b`.
  In this crate it is one doc comment of `src/shadow_identity/vetted_program.rs`
  (seven changed lines,
  all comment lines).
  The code that merge is about lies in `pnpm-shadow`,
  which I did not read.

The tag also carries these,
which the release commit title does not name:

- The reflow of doc prose in `src/` and `tests/`:
  `041a88fd8c`,
  and the merge `5946962bc1`.
  I took each changed `.rs` file of the tag diff,
  removed full-line comments and blank lines from both tags' copies,
  and compared (`keep/diff/non-comment-line-changes-per-file.txt`).
  All but four files differ in no remaining line.
  The four are `src/lean_build_trees/what_a_build_tree_holds.rs`,
  `src/shadow_identity/start_name_directory.rs`,
  `src/lean_run_tests.rs` and `src/shadow_identity_tests.rs`,
  which hold the tag rule,
  the sweep fix and the new controls.
- Three added doc comments (`98ef3b9a50`),
  and a restored `ts` fence in `src/lean_build_trees/token_readings.rs` (`a5efb0580e`).
- README sentences that answer two Lows of the previous read,
  and the previous read's page,
  both in `3d0141f817`.
- Two edits to older read pages under `doc/` (`68a152c679`,
  `734f3c49d4`),
  which are outside the code diff.
- `f7cb5ba3d3` is not "one line".
  In the crate it changes only `doc/second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md`
  against its first parent (174 added and 23 removed lines),
  and nothing against its second parent (`keep/diff/what-f7cb5ba3d3-changes-in-the-crate.txt`).
  The one added source line of the release is the doc line `98ef3b9a50` put in `src/lean_idle_trees.rs`.
- The release commit changes `Cargo.toml` and `Cargo.lock` by the crate's own version only.
  The x86_64 binaries of alpha.35 and alpha.36 embed the same dependency crates at the same versions
  (`keep/binaries/crate-versions-seen-in-the-binaries.txt`).
- The many merges of `main` into the branches carry no change of the crate.

### Which findings of the alpha.35 read this release answers

- L-3 (any file named `CACHEDIR.TAG` made a directory a tree) is answered by `3a64bf384c`.
  The trees run in "What holds",
  check 3,
  shows it.
- L-1 (the README said the whole `test` task prints a line only a one-control run prints) is answered.
  `README.md` lines 4823 to 4827 now say the whole-task run names the control once in its list of left-out tests,
  and that the control run alone prints its own line.
  The round's kept logs agree:
  `green-run-2-no-route-after-the-change.log` names the control once at line 66 and has no `not run [` line,
  and `green-run-2b-one-control-no-route-says-it-cannot-run.log` has that line at line 29
  (read in the kept folder of the round that made `ec8d997896`,
  under `~/temp/agent/`).
- L-2 (the README did not state the rule for a relative `real` field) is answered.
  `README.md` lines 677 to 680 state it,
  including that alpha.34 and older read it against the working folder,
  which is what the alpha.35 read's cases showed.
- M-1 was about the record of alpha.35 and a later release cannot answer it.
  This release's record is the commit title,
  which names both behaviour changes,
  and the release body,
  which is boilerplate.
  What the title leaves out is comment-only or test-only,
  as measured in the previous section.
  At `HEAD`,
  `0.1.5-alpha.36` appears under `doc/` and `package/cargo-shadow/` only in `Cargo.toml` and `Cargo.lock`,
  so this page is the first record of what the release carries.

### What I ran

- `gh release view`,
  `gh release download` of alpha.36 and of the alpha.35 x86_64 archive (the control),
  `sha256sum --check`,
  `gh attestation verify --repo Aquaticats/Monochromatic`,
  and again with `--signer-workflow`,
  `--source-digest` and `--source-ref`.
- `git diff` of the tags for the crate without `doc/`,
  read whole in `keep/diff/diff-between-tags-without-doc.patch`,
  and `git archive` exports of both tags in `keep/exports/`.
- The extracted x86_64 programs of both releases,
  by absolute path,
  under `env --ignore-environment`,
  each case in a folder of `keep/cases/` with its own `HOME`,
  `XDG_*` folders and (where a start is made) `XDG_RUNTIME_DIR` and `TMPDIR`.
  The scripts that built the cases are in `keep/scripts/`,
  and `keep/NOTES-where-each-piece-of-evidence-is.txt` maps the folders.
- I never ran the shim against this machine's real `HOME`,
  tool folders,
  start-folder base or lock.
  I printed no environment and no credential.

### A slip of mine, about the shared files

My first attempt to compare the four crates' copies of `start_name_directory.rs` hashed `git show TAG:PATH 2>&1`.
It printed one hash for the `cargo-shadow` copy and another for the other three.
I do not know what that first line hashed.
Blob ids (`git rev-parse TAG:PATH`),
three further hashing passes and `cmp` of the saved copies all say the four are identical,
and that settles it (`keep/diff/four-copies-of-start-name-directory-at-alpha36.txt`).

### The severity scale

The scale is the one the read of alpha.35 used.
High is a wrong removal at no fault or one fault in a state a real account can be in without doing anything unusual.
Medium is a wrong removal at one fault or none in a state that needs something unusual of the account,
or a sentence that would make a person act wrongly.
Low is a sentence that says more or less than the code does,
or a wrong removal at one fault in a state this account cannot be in.

## High

None shown.
I found no wrong removal at no fault or one fault.
Both behaviour changes narrow what a start or a pass touches:
the sweep now leaves a link and a non-folder alone,
and the trees pass judges fewer directories.

## Medium

None shown.

## Low

### L-1: the README's sentence on the sweep omits the swap window the code's comment states

What is wrong.
`README.md` lines 85 to 87 say the sweep "reads a name's own record before it opens anything,
and it never opens a name whose own record is not a folder,
so a named pipe there is left alone rather than waited on".
The doc comment of `open_start_folder` (`src/shadow_identity/start_name_directory.rs` lines 661 to 666) says what the
record cannot cover:
a folder replaced by a named pipe between the two reads,
whose open waits,
so that the comparison after it is never reached.
The README states the case the code closes and leaves out the one it names as open.
This is shown by reading the two texts;
I did not run the race.

What a person loses when the state is met.
A `cargo` start that waits without end and prints nothing,
the state the alpha.35 control showed for a pipe that was there from the start
(`keep/cases/pipe-sweep-alpha35-control/exit-status.txt`:
status 124 at 30.003 s under `timeout 30`).
It needs a process of the same account to swap a folder for a pipe in the instant between two reads of one name.
No real run has met it.

### L-2: the doc of `CACHE_DIRECTORY_TAG_FILE` still says holding the file makes a directory a tree

What is wrong.
`src/lean_build_trees/what_a_build_tree_holds.rs` lines 104 to 106 say that a tree Cargo made and a build has not yet
written into "holds this file,
so it is a tree and not a directory of a person's".
The same file now says the opposite of the name alone:
the module doc at lines 13 to 16,
and the doc of `CACHE_DIRECTORY_TAG_SIGNATURE` ("a file of that name is Cargo's build directory marker only when it
begins with this header"),
and the code (`holds_cargos_cache_directory_tag`,
line 167).
The commit that changed the rule left that sentence as it was.

What a person loses when the state is met.
Nothing at run time.
A maintainer who reads the constant's doc could restore a bare `exists()` check and re-open L-3 of the alpha.35 read.
No real run has met it.

### L-3: three doc comments of the shared sweep file hold a literal `///` inside their text (not from this release)

What is wrong.
`src/shadow_identity/start_name_directory.rs` lines 77,
82 and 223 each hold a second `///` in the middle of a doc line
(for example "when an /// earlier process had this number").
The same three lines are in alpha.35's copy (`keep/diff/stray-doc-markers-in-start-name-directory.txt`),
and the file is one blob in all four crates,
so each crate carries them.
The release did not introduce them,
and its reflow of 38 files did not reach this file.

What a person loses when the state is met.
Three sentences of the rendered docs read with a stray `///`.
No behaviour depends on it.

### L-4: the index of the reads stops at alpha.30 (not from this release)

What is wrong.
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` says it holds "one section per release".
The highest release it names is `0.1.5-alpha.30`,
while pages for the reads of alpha.31 to alpha.35 stand in the same `doc/` folder.
The release does not make this false;
it is one more release the index does not reach.

What a person loses when the state is met.
A reader who starts from the index misses five reads.
No real run is involved.

## What holds

### Check 1: the assets

- `gh release download` gave the two archives and the checksum file.
  `sha256sum --check` printed `OK` for both archives,
  exit 0 (`keep/assets/sha256sum-check-alpha36.txt`),
  and for the alpha.35 x86_64 control archive (`keep/assets/sha256sum-check-alpha35-control.txt`).
  The digests GitHub shows agree with the checksum file (`keep/assets/release-view-alpha36.json`).
- `gh attestation verify` of both archives against `Aquaticats/Monochromatic` exits 0,
  and so does the run with `--signer-workflow Aquaticats/Monochromatic/.github/workflows/cargo-publish.yml`,
  `--source-digest c8bda7481e4c0d657e8086b844a19c47901f969e` and `--source-ref refs/heads/main`.
  The certificate names run 47690963790 (attempt 1),
  the predicate `https://slsa.dev/provenance/v1`,
  the issuer `https://token.actions.githubusercontent.com`,
  and the source digest `c8bda7481e` (`keep/assets/attestation/`).
- The lock row `cargo:monochromatic-cargo-shadow` at `c28bf81e12` and at `HEAD` names `0.1.5-alpha.36`.
  Its four artifact entries (`linux-arm64`,
  `linux-arm64-musl`,
  `linux-x64`,
  `linux-x64-musl`) carry the URLs and sha256 of these two archives,
  compared with my own `sha256sum` (`keep/lock/lock-row-against-release-assets.txt`).
  The musl entries name the gnu archives,
  as the alpha.35 row did,
  and the move changed only the version,
  the URLs and the hashes of that row (`keep/lock/lock-row-change-in-c28bf81e12.txt`).
  The control archive's sha256 equals the alpha.35 row's x86_64 entry (`keep/lock/control-archive-sha256.txt`).
- The archives hold `README.md`,
  `LICENSES/` and `cargo-shadow` only (`keep/assets/lists/`).
  The archive's `README.md` is byte-identical to the crate's at the tag (sha256 `74ea98f999fb...`,
  `keep/binaries/readme-at-tag-sha256.txt`).
- The x86_64 binary is a stripped x86-64 ELF,
  embeds `cargo-shadow 0.1.5-alpha.36`,
  and needs `libgcc_s.so.1` and `libc.so.6` with `GLIBC_2.39` as its highest versioned symbol (`keep/binaries/`).
- The `cargo-publish` run's crate-publish job for this crate concluded `success` with its crates.io steps skipped
  (`gh run view 47690963790 --json jobs`),
  which agrees with the release body's statement that an alpha label is not published to crates.io.

### Check 2: the diff of the tags without `doc/`

- I read the whole patch (`keep/diff/diff-between-tags-without-doc.patch`).
  Every changed file maps to named commits (`keep/diff/which-commits-touched-what.txt`),
  and what the patch holds is what the commits say,
  plus the comment-only reflow,
  the three added doc comments and the test-only constants listed in "What was read".
- The tag rule is `holds_cargos_cache_directory_tag` (`what_a_build_tree_holds.rs:167`).
  It reads at most the header's length through `read_small_bytes` (`src/lean_text.rs:189`),
  which opens with `NONBLOCK` and refuses anything that is not a regular file (`lean_text.rs:214` to `:222`),
  and `not_a_build_tree` answers "left alone" only when that read finds no header (`what_a_build_tree_holds.rs:305`).
  The README's two sentences on the rule (line 2408) say what the code does.
- The sweep fix is two reads of one name in `open_start_folder` (`start_name_directory.rs:672` to `:737`):
  `symlink_metadata` before the open,
  refusing a name that is not a folder (lines 679 to 691),
  and after the open a comparison of device and inode with the name's own record,
  refusing a link (lines 712 to 727).
- All eleven files the copies guard test covers
  (`src/shadow_identity.rs`,
  the eight files of `src/shadow_identity/`,
  `src/shadow_identity_tests.rs` and `tests/shadow_identity_copies.rs`) are one blob in all four shadow crates,
  at both tags (`keep/diff/shared-identity-files-blob-ids-across-the-four-crates.txt`).
  This matters because the release touched `arrival_stops.rs`,
  `vetted_program.rs`,
  `start_name_directory.rs` and `shadow_identity_tests.rs`.
  The README's "nine files" (line 105) fits `src/shadow_identity.rs` and the eight files beneath it,
  and the two test files make the eleven.

### Check 3: the built program

All cases are in `keep/cases/`,
each with `command.txt`,
`exit-status.txt`,
`stdout.txt`,
`stderr.txt` and a listing of the fixture before and after.

- The pipe case,
  source first.
  `root_folder` (`start_name_directory.rs`) tries `XDG_RUNTIME_DIR` (line 444),
  `TMPDIR` (line 447),
  `HOME/.cache` (line 450) and `/tmp` (line 453) in that order,
  joined to the name `monochromatic-shadow-start-names-<uid>` (line 457).
  `usable_root` (line 503) takes the first that is a folder of this account with no group or other bits and not a link.
  `sweep_abandoned` then reads `read_dir(root)` (line 587) and takes the names that begin with `start-` (line 599).
  So the base can be moved into a fixture,
  by an `XDG_RUNTIME_DIR` that holds a mode 700 base of that name.
  Each case set `XDG_RUNTIME_DIR`,
  `TMPDIR` and `HOME/.cache` inside its own folder,
  so no later candidate was reached.
  The aged decoy folder in each base (`start-555-0`) shows the sweep read the fixture base:
  the release removed it in `keep/cases/sweep-plain-decoy-only-alpha36/` with no pipe and no link present.
- The pipe case,
  run.
  The extracted alpha.36 program,
  started as `cargo` with a stand-in real tool (a copy of `/usr/bin/echo`),
  returned at once with a pipe named `start-444-0` in the base:
  exit 0 in 0.004 s,
  stdout `hello from the stub`,
  the pipe still a pipe afterwards,
  the decoy removed (`keep/cases/pipe-sweep-alpha36-release/`).
  The alpha.35 control on the same fixture waited:
  `timeout 30` ended it with status 124 at 30.003 s with empty stdout,
  the pipe still there (`keep/cases/pipe-sweep-alpha35-control/`).
  I removed both pipes by literal path,
  then both fixture bases by literal path;
  `find` finds no named pipe under `keep/`,
  and a scan of `/proc/*/cwd` and of `ps` finds no program of mine left.
  The real fallback base `/tmp/monochromatic-shadow-start-names-<uid>` holds two entries dated 14:30:56,
  before my scratch folder existed,
  and `/run/user/<uid>` holds none of my start process numbers.
- The link case.
  A link `start-777-0` to a folder holding `plain-file-that-must-stay.txt`,
  in the same shape of fixture base (built by the same script,
  since the pipe base was removed as required).
  After a start by alpha.36 the link,
  the folder it leads to and the file are all still there (`keep/cases/link-sweep-alpha36-release/`).
  After a start by alpha.35 the file is gone and the folder and link remain (`keep/cases/link-sweep-alpha35-control/`).
  That is the red arm of the fix,
  on a throwaway base.
- The trees pass,
  dry run (`lean run --dry-run --only trees`,
  which takes no lock and removes nothing;
  the base listing is unchanged after each run).
  One fixture base holds five directories dated 2026-10-01:
  `0000000000000c` with the exact bytes Cargo writes in `CACHEDIR.TAG` (header and two comment lines),
  `0000000000000a` with notes and a `CACHEDIR.TAG` of other text,
  `0000000000000d` with a `CACHEDIR.TAG` whose first line is blank and whose second line is the header,
  `0000000000000e` with the header cut short by one byte,
  and `0000000000000b` with notes and no tag.
  Alpha.36 judges only `c` ("1 of 1 trees judged;
  would remove 1") and names `a`,
  `b`,
  `d` and `e` as left alone
  (`keep/cases/trees-dry-run-four-tag-shapes-alpha36-release/`).
  The alpha.35 control judges `a`,
  `c`,
  `d` and `e` ("4 of 4 trees judged;
  would remove 4") and leaves only `b` alone (`keep/cases/trees-dry-run-four-tag-shapes-alpha35-control/`).
  A directory whose tag begins with the header counts as a tree,
  one whose tag holds other text does not,
  and the control counts both.
- `--help`,
  `--version` and `-V` of both releases exit 0 with empty stderr.
  `--version` prints `cargo-shadow 0.1.5-alpha.36` and `cargo-shadow 0.1.5-alpha.35`,
  and the `--help` text is byte-identical (`keep/cases/help-and-version-alpha36/`,
  `keep/cases/help-and-version-alpha35/`).
- The `--help`,
  `--version` and trees runs set no `XDG_RUNTIME_DIR`,
  `TMPDIR` or `HOME/.cache`,
  so a start made there would have fallen to the real `/tmp` base.
  None was made:
  `src/main.rs` lines 55 to 63 take the shim path only when `argv[0]` ends in `cargo`,
  and I started those runs as `cargo-shadow`;
  the only routes to `StartName::make` are `vet` in `src/shim.rs` (lines 205 and 417) and `src/cargo_run.rs` (line 182)
  (`keep/cases/no-start-name-reached-by-the-help-version-and-trees-runs.txt`).

### Check 4: the README and the docs at the tag

- `README.md` lines 82 to 87 (the sweep leaves a link alone and a non-folder unopened) match the cases,
  except for the omission in L-1.
- `README.md` lines 2406 to 2410 (the trees pass and the tag) match the trees run.
- The rule for a relative `real` (lines 677 to 680) and the test-task passage (lines 4819 to 4830) match the alpha.35
  read's cases and the round's logs,
  as listed in "What was read".
- The crate's `doc/` at the tag,
  searched for `CACHEDIR` and for the sweep topics
  (start folder,
  named pipe,
  link,
  `StartName`,
  `start_name_directory`):
  every hit is a dated record or a read page,
  and no undated page states the old behaviour of the tag rule or the sweep.

## Not checked

- The test suite,
  a build,
  `cargo clippy`,
  `cargo fmt` and the repository's linter:
  I wrote nothing in the repository and ran no suite.
  The new controls (`only_a_cachedir_tag_beginning_with_the_specifications_signature_makes_a_directory_a_tree`,
  `the_sweep_leaves_a_name_that_is_a_link_alone`,
  `the_sweep_leaves_a_name_that_is_a_named_pipe_alone`) were read,
  not run.
- The aarch64 binary:
  this host is x86_64 and has no emulator.
  I checked its archive,
  checksum,
  attestation,
  `file` line and the lock row,
  not its behaviour.
- A live trees pass (a removal),
  on a fixture or on a real base:
  I ran dry runs only.
- A pipe or a link named `CACHEDIR.TAG` inside a tree:
  read (`lean_text.rs:214` to `:222` opens with `NONBLOCK` and refuses a non-regular file,
  and the doc of `CACHE_DIRECTORY_TAG_SIGNATURE` says a link is followed),
  not run.
  I staged no second pipe.
- The swap window of L-1 (a folder replaced by a pipe between the two reads),
  which needs a race.
- Whether run 47690466148 (`cargo-publish`,
  `workflow_dispatch`,
  `success`,
  2026-12-06T19:16:58Z,
  on `8afd698d27`) was the dry run the prompt mentions:
  `gh run view` does not show a run's inputs,
  so I did not establish it.
- crates.io:
  I did not query it.
  The release body and the skipped publish steps are what I read.
- The workflow files themselves,
  and the behaviour of the other three shadow crates' releases;
  only the byte identity of their shared copies.
- Ordinary shadowed `cargo` commands with a real `cargo`.
  The sweep cases used a stand-in real tool (a copy of `/usr/bin/echo`,
  an ELF file),
  which is what the start-name code is reached for.
