# Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.5, read on 2026-12-06

Unapproved and non-final.
Second pass (same vendor,
Claude Sonnet),
not an independent review.
The reader changed nothing in the repository and committed nothing;
everything it kept is under `~/temp/agent/search-shadow-second-pass-read-of-0.2.3-alpha.5-2026-12-06/keep/`,
and the paths in this page start at `keep/`.
Every claim in this page was looked up in a file,
a command's output or a fetched primary source;
what could only be reasoned is said to be reasoned.

## What was read

- The release as GitHub and the workflows carry it:
  `gh release view` of the alpha.5 and alpha.4 releases (`keep/release-metadata/`),
  and the two workflow runs `47664307763` and `47664441799` (`keep/checks/workflow-runs.txt`).
- The assets,
  whole:
  both archives and the checksum file of alpha.5,
  and the alpha.4 archives and checksum file as the control,
  each in its own `...-untrusted` folder under `keep/`.
  The archive member lists were read before extraction (`keep/checks/archive-listings/`).
  Nothing extracted was run from inside its folder.
  The two extracted x86_64 programs ran only by absolute path,
  under `env --ignore-environment`,
  each case in its own `systemd-run --user --scope` cgroup (200% CPU,
  at most 2 GiB memory,
  64 tasks,
  IO weight 1).
  On the `--` bound:
  `--` stood after the `systemd-run` options and before `/usr/bin/env`;
  the program path followed `env`'s own options and the `NAME=VALUE` words (`env` had no `--`),
  and the program's arguments followed the path,
  so no `--` stood between the program and its arguments
  (a `--` there would have changed what `rg` reads).
- The tag range,
  from `monochromatic-search-shadow-v0.2.3-alpha.4` (`dd126307a7`) to
  `monochromatic-search-shadow-v0.2.3-alpha.5` (`b951bb7fcc`),
  without the `doc` folder:
  68 files,
  15 added and 53 modified,
  none deleted or renamed,
  12424 lines added and 2320 removed
  (7110 added in test files,
  4935 in non-test `src` files);
  84 non-merge commits touch the crate in that range,
  68 of them outside `doc`.
  `8335bf54fd` and `f1ede45a04` are both ancestors of the alpha.5 tag,
  and the alpha.4 tag is an ancestor of it.
  Read in full as diffs or files:
  `Cargo.toml`,
  `Cargo.lock`,
  `mise.toml`,
  `src/constants.rs`,
  `src/cli.rs`,
  `src/lib.rs`,
  `src/announce.rs`,
  `src/shim.rs`,
  `src/exec_directly.rs`,
  `src/shadow_identity/launcher_chain.rs`,
  `src/output_cap/ending_by_the_callers_signal.rs`,
  and the sweep and root-folder code of `src/shadow_identity/start_name_directory.rs`.
  Read as code lines with comment lines dropped (`keep/checks/tag-diff-by-path/*.codeonly.diff`),
  so that doc comments were read only where this page quotes them:
  every other non-test file of `src` in the range
  (for example `src/output_cap.rs`,
  `src/output_cap/the_loop_that_waits_on_both_pipes.rs`,
  `src/output_cap/the_two_streams_of_a_tool.rs`,
  `src/output_cap/ways_to_read_less.rs`,
  `src/rg_config.rs`,
  `src/rg_flags.rs`,
  `src/shadow_identity/arrival_stops.rs`).
  Four files were compared by machine instead:
  the nine long-flag lists of `src/rg_flags_the_long_flags.rs` (content and order against alpha.4),
  and `src/walk_reader.rs`,
  `src/rg_refusal.rs` and `src/policy.rs`
  (the sorted code lines of the three against `policy.rs` of alpha.4).
  Not read line by line:
  the 7110 lines added in test files and the 76 removed `assert` lines;
  those were read by test names,
  by counts of `#[test]` and `assert` lines
  (`keep/checks/test-and-assert-line-counts-in-the-tag-range.txt`),
  and by the mapping of every added file to its commit (`keep/checks/added-files-and-their-commits.txt`).
- The README at the tag,
  every line of its 1284 (the copy inside the archive is byte-identical to it),
  and the crate's `doc` folder by search:
  every reference to `policy.rs`,
  `rg_flags.rs`,
  the nine list names,
  the launch record and relative names (`keep/checks/doc-references-to-launch-records-and-relative.txt`),
  and every sentence about what the cap counts.
- The built x86_64 programs of alpha.5 and alpha.4 on 41 cases,
  each run once per arm,
  kept as `keep/cases/results/<case>/<arm>/command.txt`,
  `stdout.txt`,
  `stderr.txt`,
  `status.txt` (case `h1` has no `stdout.txt`:
  its runner records the exit status or signal and standard error only);
  the runner is `keep/cases/runner/`,
  and the arm-by-arm comparison is `keep/cases/comparison-of-the-two-arms.txt`.
  Two first run sets were discarded because my runner gave the program a socket where a pipe was meant
  (`keep/cases/first-run-discarded-stdin-was-a-socket-results/`) and a socket for standard error where a
  file was meant (`keep/cases/first-run-discarded-e-cases-stderr-was-a-socket/`);
  no number in this page comes from them.

## High

None found.

## Medium

None found.

## Low

### L1: the sweep of abandoned start folders follows a link, and what that lets it empty is not recorded

Mended on 2026-12-06 by `686c3e7891` (merged 11:53:30-05:00) in all four shadow crates:
the sweep leaves a name that is a link alone,
and a control red first in each crate holds it.

What is wrong:
`open_start_folder` in `src/shadow_identity/start_name_directory.rs` (line 652) opens each name with `fs::File::open`,
which follows a link,
and then checks only that what it opened is a folder this account owns.
Alpha.4 tested `symlink_metadata` first,
so a link was skipped.
At alpha.5 `clear_folder` removes every plain file directly inside the folder a link leads to,
once that folder's own modification time is older than a minute.
The follow is a recorded choice:
commit `20f3721434` first opened with `O_NOFOLLOW` and `O_DIRECTORY` and said so in its message;
commit `f0d3e5460a`,
24 minutes later,
replaced that with std's `File::open` because `cargo-shadow`,
`mpm-shadow` and `pnpm-shadow` do not depend on `libc`,
and its message and the function's doc (line 644) say a link to this account's
own folder "is this account's own just the same".
Neither record says that the sweep then empties the folder the link leads to,
and the message of `20f3721434` ("without following a link") is left standing in the log as written.
Evidence:
the case `g1-sweep-meets-a-link-named-like-a-start-folder`.
The fixture is a link `start-7777-0` in the account's own `monochromatic-shadow-start-names-<uid>` folder (mode 0700)
leading to a folder of the same account that holds `plain-file-that-must-stay.txt`,
set to an old time,
beside a real abandoned `start-8888-0` folder as the positive control.
After one ordinary `rg` run,
alpha.5 left the target folder empty
(`keep/cases/results/g1-sweep-meets-a-link-named-like-a-start-folder/alpha5/after-listing.txt`),
alpha.4 left the file (`.../alpha4/after-listing.txt`),
and both removed the real abandoned folder.
What a person loses when the state is met:
the plain files (not subfolders) of one folder the link leads to.
Has a real run met it:
no.
The link has to be made by hand inside a folder only this account (or root) can write,
and the shadow itself makes only folders there;
no other account can place it,
because the folder is refused unless this account owns it.
A fix that needs no `libc` is to compare the `dev` and `ino` of the opened folder with those of `symlink_metadata`
of the same name (both are in std's `MetadataExt`).
The same file is a byte-identical copy in `cargo-shadow`,
`mpm-shadow` and `pnpm-shadow`
(`keep/checks/shadow-identity-copies-across-four-crates.txt`),
so all four carry it.

### L2: sentences the release makes false

- `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md` line 96 and
  `doc/du-tree-tokei-and-cloc-remedies-run-under-the-cap-of-2026-12-01.md` line 182 each say
  "Standard error is not capped".
  At the tag it is capped at 8,388,608 bytes:
  a stand-in tool that writes 9 MiB to standard error ended with status 124 and 8,389,909 bytes,
  where alpha.4 passed 9,437,184 bytes and ended 0
  (`keep/cases/results/e1-cap-standard-error-over-the-cap/`).
  The README,
  which names `what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md` as the backing
  of its stop-line sentences,
  is right on this.
- README line 1201 (section "Exit codes") says a chain of starts "changed names as many times as one chain may".
  The program's own reason text,
  `src/shadow_identity/arrival_stops.rs` line 470,
  now says the chain "has made as many shadow starts as one chain of starts may",
  which is what commit `8be9756165` changed it to.
- `src/walk_reader.rs` lines 33 and 83 and `src/rg_flags_tests.rs` line 2 say the flag lists live in `rg_flags.rs`.
  The nine long-flag lists moved to `src/rg_flags_the_long_flags.rs`;
  `rg_flags.rs` keeps the short-letter lists and the questions.
  The README (line 173) names both files correctly.

What a person loses:
a reader looks for the lists in the wrong file,
or a script author is told standard error is uncapped.
A real run has met the reading of these sentences only.

### L3: the release note names no change, and the release commit names three of many

The note body of alpha.5 is `monochromatic-search-shadow v0.2.3-alpha.5. Not published to crates.io: a version labelled
alpha or beta goes to GitHub releases only.. Linux only ...`
(`keep/release-metadata/release-alpha5.json`),
word for word the text of alpha.3 and alpha.4 apart from the version,
with the double full stop.
The release commit `b951bb7fcc` names the relative launch record,
the move of the flag lists and the rustfmt layout.
The range also carries changes a caller sees,
each shown on the built program:
standard error capped on its own (`e1`),
`ncdu` never capped (`e4`:
9 MiB passed whole with status 0,
where alpha.4 stopped it at 8 MiB with 124),
a run ended by the caller's `SIGTERM` dies of that signal (`h1`:
alpha.5 reports the signal,
alpha.4 exits 143),
an unreadable `RIPGREP_CONFIG_PATH` file no longer lifts the wide-walk refusal (`f1`,
`f3`:
alpha.5 exit 2 with a line naming the file,
alpha.4 exit 0 and a walk of the fixture),
the help text of `search-shadow` and the `rg --help` section (`d2`,
`d5`),
and the owner check of the start folder (read in the source,
not run across accounts).
`Cargo.lock` also moves six registry crates (`anstream`,
`anstyle`,
`anstyle-parse`,
`anstyle-query`,
`anstyle-wincon`,
`colorchoice`) and adds `windows-link 0.101.0` and `windows-sys 0.101.0`;
the index rows give `anstyle-query` and `anstyle-wincon` their `windows-sys` dependency only under `cfg(windows)`
(`keep/checks/crates-index/windows-deps-targets.txt`),
so a Linux build does not compile the new crates;
every changed checksum equals the crates.io index entry and none is yanked
(`keep/checks/crates-index/lock-checksums-vs-index.txt`).
What a person loses:
someone choosing whether to move the lock row learns none of this from the release page.
Met by every reader of the page;
the project's own template,
so no decision is shown to be wrong.

## What holds

- Assets.
  `sha256sum --check` printed `OK` for both alpha.5 archives and both alpha.4 archives
  (`keep/checks/sha256-check-alpha5.txt`,
  `keep/checks/sha256-check-alpha4.txt`),
  and the `digest` fields of the alpha.5 release equal its checksum file.
  `gh attestation verify --repo Aquaticats/Monochromatic --format json` exited 0 for both architectures
  (`keep/checks/attestations/`):
  SLSA provenance v1,
  signer `cargo-publish.yml@refs/heads/main`,
  source and signer digest `b951bb7fcc`
  (the tag's target),
  run `47664441799` attempt 1 on a GitHub-hosted runner,
  and each attested subject digest equals the archive's sha256.
  The `crate-release` run `47664307763` and the `cargo-publish` run `47664441799` concluded `success`,
  and so did the six `ss-` jobs of run `47664441799`.
  The alpha.4 x86_64 archive,
  the control,
  verified the same way
  (`keep/checks/attestations/alpha4-x86_64-control-summary.txt`).
  The archives hold a folder,
  `README.md`,
  `search-shadow` and `LICENSES/`,
  with no absolute or `..` member.
- Lock row.
  All four platform keys of `cargo:monochromatic-search-shadow` name one of the two alpha.5 archives by the
  release's own asset URL,
  and each hash equals the computed sha256
  (`keep/checks/lock-row-matches-archives.txt`,
  `keep/checks/lock-row-urls.txt`);
  the row is unchanged between `c872bc9f51` and the working tree.
  The installed program's launcher record names an absolute path whose file has the sha256 of the extracted x86_64
  program (`keep/checks/installed-target-vs-extracted-sha256.txt`);
  none of the eight `.launch` records of this checkout holds a relative `real`.
  Both architectures' programs carry the identity text `MONOCHROMATIC-SHADOW-IDENTITY/1 monochromatic-search-shadow
  0.2.3-alpha.5` (`keep/checks/identity-section-of-each-binary.txt`).
  No alpha.5 entry exists in the crates.io index for the crate,
  as the note says.
- The two named changes.
  Launch record (a):
  with `real` a relative name and the shadow beside the record,
  the launcher is passed over and the real `rg` runs,
  with the caller standing elsewhere
  (`a1`:
  alpha.5 printed the match,
  status 0;
  alpha.4 printed nothing,
  status 0,
  having started the launcher),
  with `..` in the name (`a6`),
  with two relative records naming each other (`a7`),
  and with the launcher alone on `PATH` (`a3`:
  alpha.5 status 127 with the line naming the missing `rg`,
  alpha.4 status 0).
  Where nothing should change it did not:
  the caller standing in the record's folder (`a2`),
  a relative name of a program that carries no identity (`a4`) or of a missing file (`a5`),
  where the launcher is started in both arms as the code documents,
  and an absolute `real` (`b1`,
  `b2`:
  identical output and status in both arms).
  The alpha.4 arm is red on `a1`,
  `a3`,
  `a6` and `a7`,
  so the cases can fail.
  The nine long-flag lists are identical to alpha.4 in content and order,
  9 of 9
  (`keep/checks/move-purity/lists-compared.txt`;
  `KNOWN` 152,
  `VALUE` 40,
  `WIDE` 9,
  `CLEARING` 8,
  `IGNORE` 7,
  `INFORMATIONAL` 5,
  `STDIN_VALUE` 3,
  `PATH_LIST` 2 and `HIDDEN` 1 names),
  and the diff of `rg_flags.rs` outside the lists is the bindings,
  the re-exports and doc text.
  A run with one long flag from each list gave the same status,
  stdout and stderr in both arms:
  `c1` value flags,
  `c2` known and unknown,
  `c3` widening,
  `c4` hidden,
  `c5` ignore,
  `c6` clearing,
  `c7` printing,
  `c8` standard-input value,
  `c9` path list,
  `c10` both together
  (`keep/cases/comparison-of-the-two-arms.txt`);
  the refusals fire in these cases with status 2 and the walks that must run print their matches,
  so the cases can fail too.
  The only difference in the `c6` cases is the line order of ripgrep's parallel walk,
  equal once sorted.
- `--help` and `--version`.
  `search-shadow --version` printed `search-shadow 0.2.3-alpha.5, a shadow of rg, grep, ...` (`d1`);
  `search-shadow --help` and the `rg --help` section differ from alpha.4 only in the sentence about the cap,
  now naming both streams (`d2`,
  `d5`);
  `rg --version` printed ripgrep's own output and one added line (`d4`).
- Other mends of the alpha.4 read,
  shown on the built program:
  both stop lines the `README.md` quotes (standard output and standard error) equal the program's lines byte for byte
  once the command and the real path are named alike (`keep/checks/readme-stop-line-vs-built-program.txt`);
  a run under the cap on both streams passes whole (`e3`);
  an unreadable or directory-valued `RIPGREP_CONFIG_PATH` keeps the refusal and the line says the file could not be read
  (`f1`,
  `f3`);
  a configuration file with `--hidden` on a line refuses as if typed,
  as in alpha.4 (`f2`).
- The diff against the note and the commits (check 2).
  Scoped to what was read (all non-test `src` code lines,
  and test files by name and count only),
  the diff holds what the commits say and nothing the commits contradict,
  except one place where a commit message and the code disagree (L1);
  the release note says nothing of content (L3),
  so the commits are the only account of it.
  The topics of the code read match the subjects of the commits in the range:
  the split of the ripgrep policy into three files,
  the configuration-file mend,
  the stop at the cap of starts and the escaping of its line,
  the start folder's owner check,
  the unreadable-copy sentence,
  the signal mends,
  the second pipe and its loop,
  `ncdu` uncapped,
  the relative launch record,
  and the move of the long-flag lists.
  Every one of the 15 added files was added by a commit whose subject names that topic
  (`keep/checks/added-files-and-their-commits.txt`).
  No file was deleted or renamed.
  A token search of the added non-test lines for `std::net`,
  `TcpStream`,
  `Command::new`,
  `fs::write`,
  `File::create`,
  `OpenOptions`,
  `remove_file`,
  `remove_dir`,
  `set_var` and `libc::` calls found none that is a socket,
  a write,
  a removal,
  a start of a program or a change of the environment;
  the added `unsafe` calls are the signal,
  `poll` and `sigaction` ones the new files document (`keep/checks/added-lines-with-side-effect-calls.txt`).
  The `policy.rs` split leaves 10 sorted code lines of alpha.4 without a counterpart,
  and the 65 new ones are the configuration-file mend (`keep/checks/policy-split/`).
  The test files gained 71 `#[test]` lines and lost none,
  gained 344 `assert` lines and lost 76 (the removed ones were not read),
  and gained no `#[ignore]` (`keep/checks/test-and-assert-line-counts-in-the-tag-range.txt`);
  every removed test function name has a successor by name pattern in the tree,
  which is a name match and not a proof
  that it checks the same thing (`keep/checks/successors-of-removed-test-names.txt`).
  `rustfmt --check` with the repository's locked rustfmt and `rustfmt.toml` exits 0 on the crate's `src` and the
  eight integration test files extracted at the tag,
  as the README says (`keep/checks/rustfmt-at-tag/`);
  the README's "40 files and 231 hunks" reproduces:
  the same check on the crate before `d7575e6a7c` printed 231
  `Diff in` blocks over 40 files (`keep/checks/rustfmt-before-the-format-commit/check-output.txt`;
  `git show` counts 205 or 251 hunks depending on context,
  which is a different measure).
  The four shadow crates hold byte-identical copies of all 11 `shadow_identity` files at the tag,
  as the README says.
- The README and the crate's documents (check 4).
  Every file the README names exists at the tag (`keep/checks/readme-paths-missing.txt`:
  three hits,
  all gitignored runtime folders or a folder named with its slash),
  the constants it quotes (five seconds,
  300 ms,
  eight hops,
  8,388,608) equal the source,
  and its account of `ncdu`,
  of the cap's stop lines and of the unreadable configuration file matches the built program
  (`e4`,
  `e1`,
  `e2`,
  `f1`).
  Nothing in the README or the crate's `doc` folder gives the form of a launch record's `real` field:
  the README says only that a candidate with a record is "judged by the program the record names" (line 447),
  which stays true,
  so the relative-name rule is a gap and not a false sentence.
  A search of the `doc` folder for the launch record and for relative names found one hit,
  a historical line of the alpha.3 read,
  with a broad search of the same folder for `launcher` as the control
  (`keep/checks/doc-references-to-launch-records-and-relative.txt`).
  The case flags were checked as members of the lists they are named for:
  19 flag-and-list pairs,
  0 mismatches (`keep/checks/move-purity/case-flags-are-members-of-the-lists-they-are-named-for.txt`).

## Not checked

- The aarch64 program was not run:
  this machine has no `qemu-aarch64`.
  Its checksum,
  attestation,
  member list,
  identity text and README were checked,
  nothing else.
- No `cargo build`,
  `cargo test`,
  `nextest` or fuzz run,
  by the brief's bound on load;
  the 7110 added test lines were not read line by line and no test of the crate was run by this read.
- Behaviours of the alpha.4 findings that need a terminal or a long-lived process:
  `SIGPIPE` left ignored by a start that replaces the process (M2),
  `nohup` and an ignored signal staying ignored
  (M3),
  the five-second grace and the `SIGKILL` bound at the cap,
  the eight-hop arrival stop,
  and the start folder's owner check across accounts (needs a second account).
  The `SIGTERM` case `h1` and the output cap,
  `ncdu` and configuration-file cases were run.
- No shadowed tool other than `rg` was run through the program:
  no real `grep`,
  `find`,
  `ugrep`,
  `ncdu` or `tokei` search;
  the `ncdu`,
  cap and signal cases used stand-ins (copies of `dd` and `sleep`,
  under the names `rg` and `ncdu`),
  and `link` ran once into a throwaway folder with `rg` the only real tool on `PATH` (`d6`).
- No case had a terminal on standard output or standard error,
  so the start that replaces the process,
  which a run with a terminal on each stream takes,
  was not exercised (the start-folder sweep and the capped child start were).
- The README's own measurements (the 631 widening rows,
  the `hyperfine` and `strace` figures,
  the 45 and 900 stop timings) were not measured again.
- The other three shadow crates (`cargo-shadow`,
  `mpm-shadow`,
  `pnpm-shadow`) carry the same `launcher_chain.rs`
  and `start_name_directory.rs`;
  their own releases were not read.
- How the toolchain resolves `@latest` for this row was not tested.
  Two things were seen and not weighed:
  GitHub shows the alpha release with `isPrerelease` false (as for alpha.3 and alpha.4),
  and the `linux-x64-musl` and `linux-arm64-musl` keys name the glibc archives (the same in alpha.4).
- The `doc` folder was out of the tag diff by the brief,
  so the new documents added in the range were not read,
  and the older documents were searched,
  not read whole.
- The crates.io index was read for the alpha.5 entry and for the changed lock checksums only.
