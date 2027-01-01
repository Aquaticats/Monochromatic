# Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.6, read on 2026-12-06

Unapproved and non-final.
Second pass (same vendor,
Claude Sonnet),
not an independent review.
The reader changed nothing in the repository and committed nothing;
everything it kept is under `~/temp/agent/search-shadow-second-pass-read-of-0.2.3-alpha.6-2026-12-06/keep/`,
and the paths in this page start at `keep/`.
Every claim was looked up in a file,
a command's output or a fetched primary source;
what could only be reasoned is said to be reasoned.

## What was read

- The release as GitHub and the workflows carry it:
  `gh release view` (`keep/release-metadata/release-alpha6.json`),
  and the two named runs `47690340075` (`crate-release`,
  head `65b209ad7e`) and `47690466148`
  (`cargo-publish`,
  head `8afd698d27`),
  both concluded `success`
  (`keep/checks/alpha6-workflow-runs.txt`).
  In the second run the build jobs for both architectures and `ss-create-release` succeeded,
  and every crates.io step of `ss-publish-crate` was skipped,
  as an alpha label requires.
- The assets,
  whole:
  both archives and the checksum file in `keep/downloaded-release-assets-untrusted/`,
  and the previous release's x86_64 archive and checksum file in
  `keep/control-0.2.3-alpha.5-downloaded-release-assets-untrusted/`.
  Member lists were read before extraction (`keep/checks/archive-listings/`).
  Extracted into `keep/extracted-x86_64-untrusted/`,
  `keep/extracted-aarch64-untrusted/` and `keep/control-0.2.3-alpha.5-extracted-x86_64-untrusted/`.
  The two x86_64 programs ran only by absolute path,
  under `env --ignore-environment` with a fixture `HOME`,
  `XDG_RUNTIME_DIR`,
  `TMPDIR` and `PATH` of their own,
  each in its own `systemd-run --user --scope` (200% CPU,
  2 GiB,
  64 tasks,
  IO weight 1),
  each case in a fixture folder of its own under `keep/cases/<case>/<arm>/fixture/`.
  Arm `alpha6` is the release,
  arm `alpha5` is the control.
  Each case folder holds `command.txt`,
  `status.txt`,
  `duration.txt`,
  `stdout.txt`,
  `stderr.txt` and where files matter `before-listing.txt` and `after-listing.txt`.
  The runner is `keep/cases/runner/run-the-cases.ts`.
- The commits in the range from `monochromatic-search-shadow-v0.2.3-alpha.5` (`b951bb7fcc`) to
  `monochromatic-search-shadow-v0.2.3-alpha.6` (`8afd698d27`) that touch the crate,
  by `git log --no-merges` (`keep/checks/tag-diff/per-commit-crate-stat.txt`):
  `880ee5ff0f`,
  `2bf0f7646a`,
  `6ce22d8241`,
  `055af642e5`,
  `5f91a87612`,
  `aa62efa847`,
  `27b4a7d174`,
  `31e5fd7708`,
  `b5bc8fe53c`,
  `b0d01043bc`,
  `ae344956c9`,
  `7b6cac14e4`,
  `a99bfb6fc4`,
  `734f3c49d4`,
  `59a8227c23`,
  `8afd698d27`.
  Besides the four named changes they hold three things the release commit does not name:
  `a99bfb6fc4` (doc prose of 11 files cut at semantic boundaries),
  `59a8227c23` (two imports and the tuple fields of `IgnoreChange` documented),
  and the constants `THE_LOOKS_A_START_IS_GIVEN` and `A_PAUSE_BETWEEN_TWO_LOOKS` in `ae344956c9`
  that replace the literals 600 and 5 ms in two older tests.
  `f7cb5ba3d3` brings one line into the crate against its first parent:
  the title line of the alpha.4 read (`keep/checks/alpha5-sweep-open-and-doc-references.txt`).
  The other named merges are `686c3e7891`,
  `87d9c27e05`,
  `ddae803b9b` and `835aa3bfb9`;
  all five are ancestors of the alpha.6 tag and none of the alpha.5 tag.
  `c28bf81e12` (the lock row) is an ancestor of neither tag.
- The diff of the two tags without the `doc` folder,
  whole (`keep/checks/tag-diff/whole-diff-without-doc.diff`,
  1181 lines):
  19 files,
  all modified,
  none added,
  deleted or renamed,
  581 added and 72 removed lines
  (`keep/checks/tag-diff/name-status.txt`).
  Read again with comment lines dropped (`keep/checks/code-only-diff/summary.txt`):
  the code of 13 of the 16 changed `src` and `tests` files is identical between the tags.
  Three differ:
  `src/shadow_identity/start_name_directory.rs` (the sweep),
  `src/shadow_identity_tests.rs` (the constants,
  a `use std::time::Duration`,
  two new controls and a helper test),
  and `src/rg_flags.rs` (two trailing commas that came with the documented tuple fields;
  no change of meaning).
  `Cargo.toml` and `Cargo.lock` change only the crate's own version line,
  so no dependency moved.
  The `doc` folder changed in three notes and the added alpha.5 read.
- The files `src/shadow_identity/start_name_directory.rs` (whole),
  `src/shadow_identity/vetted_program.rs`
  (the check and its refusal),
  `src/refused_start.rs` (the line and its advice),
  the README at the tag (sections "The name a started tool shows",
  the refused-start section and "Exit codes"),
  and the tests that stage a refused start (`tests/shim.rs` lines 1486 to 1600).
- The alpha.5 read (`doc/second-pass-read-of-0.2.3-alpha.5-of-2026-12-06.md`) for its findings.
  What this release answers of it:
  L1 (the sweep follows a link) is answered by `31e5fd7708` and shown on the built program in case `b`;
  L2 (three false sentences) is answered,
  see "What holds";
  L3 (the release note names no change) is answered in part:
  the release commit names the changes,
  the release page body does not (Low finding L2 of this page).
  The pipe hang is the `pnpm-shadow` 0.1.3-alpha.5 read's M1,
  shown here on this crate's alpha.5 program.

## High

None found.

## Medium

None found.

## Low

### L1: the release note says a refused start says what to do next, and this crate's refused start did not change

The release commit `8afd698d27` names "a refused start says what to do next";
and the session's description of this release names the check of `ddae803b9b`,
as one that also says what the exit status means.
In this crate that change is a comment:
`src/shadow_identity/vetted_program.rs` differs only in the doc comment of `VetRefusal`
(`880ee5ff0f`;
code-only comparison `SAME-CODE`),
and `src/refused_start.rs` is byte-identical in the two tags
(both `e5a589fd224cf4e8c48913b19301049520e7f726705627ad6fdf1c1816ffa03e`,
`keep/checks/refused-start-release-claim-versus-the-crate.txt`).
The built programs agree:
three refused starts (a corrupt ELF on the exec path and on the spawn path,
a script whose interpreter is missing;
`keep/cases/c1-...`,
`c2-...`,
`c3-...`) ended with status 126 and printed the same bytes in both arms after the arm's folder name
(`keep/cases/c-cases-stderr-equal-in-both-arms.txt`).
The line already carried a repair at alpha.5
(for the corrupt ELF:
"Install or upgrade `rg` again,
which writes a whole new copy into place ...").
It names no exit status:
the status 126 is written in the README (lines 975 and 1227) and in no printed line,
where `pnpm-shadow` 0.1.3-alpha.6 now prints a line beginning `pnpm-shadow: exit status:`
(`src/refused_start.rs` line 217 of that crate at its tag).
What a person loses:
someone who moves the lock row for the refused-start improvement gets none,
and a person who meets the line in this crate still reads no status in it.
A real run has met it:
every reader of the release note,
and the three cases named in this finding.
Whether this crate should print the status is the owner's design choice,
not shown to be wrong.

Answered on 2026-12-07T16:32:59-05:00,
after the owner took the choice the last sentence leaves open
(`doc/handover/questions-for-the-owner.md`,
"Four choices from the read-only rounds of 2026-12-07 on open tasks"):
this crate now prints three parts for a refused start,
the last of which says what the status `126` means,
in `pnpm-shadow`'s words
(`src/refused_start.rs`,
`exit_status_part`,
commit `663511afaa`),
so the status no longer stands in the README alone,
and the README quotes the parts where it quoted one line.
The three cases this finding names are met again by the crate's own end-to-end controls,
which now read the parts and the status sentence (`tests/shim.rs`),
and by a real invocation at both start paths,
whose reading is in `doc/the-parts-of-a-refused-start-of-2026-12-07/`.
The text above is what the crate printed at alpha.6 and stands as that read found it.

### L2: the release page body names no change, again

The body is `monochromatic-search-shadow v0.2.3-alpha.6. Not published to crates.io: a version labelled alpha or beta
goes to GitHub releases only.. Linux only (x86_64 and aarch64 gnu). Verify an archive with sha256sum --check ...`
(`keep/release-metadata/release-alpha6.json`),
the template text of alpha.5 with the same double full stop.
The release commit names the changes this time,
so the second half of the alpha.5 read's L3 is answered
and the first half is not.
What a person loses:
a reader of the release page learns none of the changes
(the link fix,
the pipe fix,
the unnamed documentation and test commits).
A real run has met it:
every reader of the page.
It is the project's own template,
so no decision is shown to be wrong.

### L3: three doc comments of the file the release changed carry a stray `///` inside a sentence

`src/shadow_identity/start_name_directory.rs` lines 77,
82 and 223
(`keep/checks/stranded-doc-slashes-at-the-two-tags.txt`) hold a second `///` in the middle of a line,
for example "and a name can already exist when an /// earlier process had this number".
They came with `80caa86e00` (2026-11-30T20:19:53-05:00) and are identical in both tags,
so this release did not make them and the release touched the file around them.
What a person loses:
rustdoc prints the characters `///` inside those sentences.
A real run has met the text in the source;
I did not build rustdoc.

### L4: the two musl platform entries of the lock row name the gnu archives

In `toolchain.lock.json` the platforms `linux-x64-musl` and `linux-arm64-musl` carry the `x86_64` and `aarch64`
`unknown-linux-gnu` archive and its hash
(`keep/checks/lock-row-cargo-monochromatic-search-shadow-at-working-tree.txt`);
the diff of `c28bf81e12` changes those four URLs by the version alone
(`keep/checks/lock-row-diff-lines-of-c28bf81e12.txt`),
so alpha.5 did the same.
The program is a dynamically linked ELF with interpreter `/lib64/ld-linux-x86-64.so.2`
(`file` on `keep/extracted-x86_64-untrusted/.../search-shadow`),
and the release body says "Linux only (x86_64 and aarch64 gnu)".
What a person loses,
reasoned and not run:
on a machine with no glibc loader the locked program cannot start.
No real run is known to have met it;
the lock row differs from alpha.5 by the version alone.

## What holds

- The checksum file matches both archives:
  `sha256sum --check` printed `OK` for the x86_64 and the aarch64 archive (`keep/checks/alpha6-sha256sum-check.txt`),
  and `OK` for the control (`keep/checks/alpha5-control-sha256sum-check.txt`).
- The build attestation verifies for both archives against `Aquaticats/Monochromatic`
  (`gh attestation verify`,
  exit 0,
  `keep/checks/alpha6-attestation-verify-x86_64.txt` and `keep/checks/alpha6-attestation-verify-aarch64.txt`).
  The x86_64 statement (`keep/checks/alpha6-attestation-verify-x86_64-summary.txt`) is
  `https://slsa.dev/provenance/v1`,
  subject sha256 `5c78860fc0cf344fd376b56a068728bac89e22d261063f740d3c156dce40b568`,
  source commit `8afd698d271d5e620cfbb49b6a73a45f7c161ab2` on `refs/heads/main`,
  signer `.github/workflows/cargo-publish.yml@refs/heads/main`,
  run `47690466148` attempt 1.
  The control verified the same way (`keep/checks/alpha6-aarch64-and-alpha5-control-attestation-summary.txt`).
- The lock row names these archives:
  each of the four platform URLs is a release asset,
  and each lock hash equals both the GitHub digest and the checksum file line
  (`keep/checks/lock-row-urls-and-hashes-against-the-release-assets.txt`);
  the row's version is `0.2.3-alpha.6`.
- The archive holds the program,
  the README and the two licence texts;
  the README and both licences are byte-identical to the tag's files
  (`git show` against `keep/extracted-x86_64-untrusted/`),
  and the x86_64 program prints `search-shadow 0.2.3-alpha.6` (`keep/cases/d1-search-shadow-version/alpha6/stdout.txt`).
- The tag diff holds only what the commits say (see "What was read"):
  the sweep,
  the README and doc words,
  the test controls and the version line;
  the release commit simply names fewer of them than the range holds.
- The pipe case.
  The source,
  with file and line (tag alpha.6,
  `src/shadow_identity/start_name_directory.rs`):
  `root_folder` (line 412) tries `$XDG_RUNTIME_DIR` (line 444),
  then `$TMPDIR` (line 447),
  then `$HOME/.cache` (line 450),
  then `/tmp` (line 453),
  and takes the first for which `prepare_root` (line 459) and `usable_root` (line 503) make
  `<candidate>/monochromatic-shadow-start-names-<uid>` at mode 0700 owned by the account.
  `sweep_abandoned` (line 583) reads that one folder with `read_dir`,
  takes the names that begin with `start-` (lines 73 and 599),
  and clears those older than a minute (line 100).
  `root_folder` is byte-identical in the two tags
  (sha256 `19b7380b204c93f0ba39ffd83aafd53bd45b3023a2b7b588f67e60876fa1fbf6`).
  So an environment that sets `XDG_RUNTIME_DIR` to a fixture folder of mode 0700 moves the base into the fixture.
  That was shown before any pipe was staged:
  case `a0r-which-base-a-start-uses` ran a copy of `ls` as the real tool and it listed
  `start-<pid>-0` inside the fixture base,
  with the fixture `TMPDIR` and `.cache` empty,
  in both arms.
  Only then was a pipe staged,
  by `mkfifo`,
  as `start-4444-0` in that fixture base,
  aged an hour with
  `touch --no-dereference` so nothing opened it (`keep/cases/a-pipe-named-like-a-start-folder/*/stat-before.txt`).
  Result,
  each arm bounded by `timeout --kill-after=5 30` inside its scope:
  the release (`keep/cases/a-pipe-named-like-a-start-folder/alpha6/`) ended with exit 0 and printed `needle one`,
  0.026 seconds for the whole `systemd-run` call;
  the control (`.../alpha5/`) was still waiting when `timeout` sent its signal at 30 seconds,
  and ended only when the bound's kill came,
  35.013 seconds in,
  with no output;
  its recorded status is `exit null signal SIGKILL` (`alpha5/status.txt`)
  (why `timeout` itself shows as killed by a signal was not looked up).
  The same fixture without a pipe (`keep/cases/a0-no-pipe-the-start-returns-and-uses-the-fixture-base/`)
  returned with exit 0 in 0.023 seconds in both arms,
  so the only difference is the pipe.
  The pipe was still a pipe after the release's run (`stat-after.txt`).
  The release's program was started with the pipe present twice:
  once in the case just described and once in `keep/cases/a1-pipe-with-a-tool-that-lists-the-base/alpha6/`
  (a root proof with the `ls` stand-in,
  also under the 30 second bound;
  it returned at once and showed `start-4444-0` and its own start folder in the base);
  the control was started once.
  Afterwards the three pipes and the three fixture bases were removed by literal path
  (`keep/cases/pipe-fixture-bases-listed-just-before-removal.txt`),
  `find` finds no named pipe under `keep/`,
  and `ps` and `systemctl --user` show no program or scope of this read.
- The link case (`keep/cases/b-link-named-like-a-start-folder/`).
  Fixture:
  a link `start-7777-0` in the fixture base leading to a folder holding `plain-file-that-must-stay.txt`
  (the folder aged an hour),
  beside a real abandoned folder `start-8888-0` as the positive control.
  After one ordinary start the release left the link,
  the folder and the file,
  and removed `start-8888-0`
  (`alpha6/after-listing.txt`).
  The control left the link but emptied the folder the link leads to,
  and also removed `start-8888-0`
  (`alpha5/after-listing.txt`),
  which is the alpha.5 read's L1 shown on the built control.
- The README's new sweep sentences (lines 338 to 343) match the source
  (`open_start_folder` lines 679 to 691 read the name's own record first and return at a non-folder,
  lines 712 to 727 refuse a link and a name whose device and inode differ from the opened folder) and the two cases.
- `--help` and `--version` (`keep/cases/d1-...`,
  `d2-...`,
  `d3-...`):
  `search-shadow --version` exits 0 and prints `search-shadow 0.2.3-alpha.6, a shadow of rg, grep, ...`;
  `search-shadow --help` exits 0 and its 937 bytes are identical to the control's (empty diff in
  `keep/cases/d2-search-shadow-help/diff-alpha5-to-alpha6-stdout.txt`);
  `rg --version` under the shadow prints the real ripgrep output followed by
  `search-shadow 0.2.3-alpha.6, shadowing rg at <path>`.
- The three false sentences of the alpha.5 read's L2 are answered at the tag
  (`keep/checks/alpha5-l2-sentences-at-the-alpha6-tag.txt`):
  the README's exit-code sentence (line 1207) now says "has made as many shadow starts as one chain of starts may";
  `src/walk_reader.rs` and `src/rg_flags_tests.rs` name `rg_flags_the_long_flags.rs` and `rg_flags.rs` for the lists;
  `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md` line 96 says standard error is
  capped on its own,
  and `doc/du-tree-tokei-and-cloc-remedies-run-under-the-cap-of-2026-12-01.md` keeps its line 182 as a record
  followed in place by a dated note (lines 185 to 196) that gives the current behaviour.
- No sentence of the README or the crate's other docs that I searched is made false by the release:
  the README's "next start removes a folder older than a minute" is still true,
  and a search of the README and of `doc/start-names/` for sentences saying the sweep follows a link or opens a name
  finds none (`keep/checks/alpha5-sweep-open-and-doc-references.txt`).

## Not checked

- The aarch64 program:
  no aarch64 machine;
  its archive was checked by checksum,
  attestation and member list only.
- The `search-shadow` installed on this machine:
  I did not run it,
  because it resolves through the real toolchain folders and the real `HOME`;
  the lock row,
  which is what installs it,
  was checked instead.
- No build and no test of the crate from source:
  nothing was compiled.
  The new controls `the_sweep_leaves_a_name_that_is_a_link_alone`
  and `the_sweep_leaves_a_name_that_is_a_named_pipe_alone` were read,
  not run,
  and I did not show that either turns red with its guard removed.
- The window the doc of `open_start_folder` names,
  a folder replaced by a named pipe between its two reads:
  not staged.
  Reasoned:
  that open would wait in this release too,
  and a stop signal would not end the wait,
  because the control's wait was not ended by the bound's first signal and the source installs handlers with
  `sa_flags` zero (`src/output_cap/carrying_a_stop_signal.rs` lines 139 to 143) while the installed standard library
  retries an interrupted `File::open` (`library/std/src/sys/fs/unix.rs` line 1282,
  `cvt_r`).
  Only this account or root can write in the base,
  and the doc records the window.
- A named pipe called like the base folder itself,
  `monochromatic-shadow-start-names-<uid>`:
  read only (`usable_root` asks `symlink_metadata`,
  line 517,
  and opens nothing),
  not staged.
- The three sibling crates' copies of `start_name_directory.rs` at their alpha.6 tags:
  not compared in this read.
- The dry run the description of the release mentions:
  I did not identify it;
  the runs I listed (`keep/checks/recent-release-workflow-runs.txt`) do not name one,
  and the two named runs skipped every crates.io step.
  That the alpha label keeps the crate off crates.io was read from those skipped steps,
  not from crates.io.
- A pipe in this machine's real start-folder base,
  and any run of the extracted programs against the real `HOME`:
  not done,
  by the bounds of this read;
  every case used a throwaway `HOME` and `XDG_RUNTIME_DIR`.
- A musl machine,
  and rustdoc output:
  not run.
