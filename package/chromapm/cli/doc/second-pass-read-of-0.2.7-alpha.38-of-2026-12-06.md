# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.38, read on 2026-12-06

Unapproved and non-final.
One Claude Sonnet reader wrote this for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the code's writers,
so this is a second pass and never an independent review,
and the owner declares completion.
Every finding says whether a real run met its state.
Paths under `keep/` are in `~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.38-2026-12-06/keep/`,
which expires;
the quoted lines are what this page rests on.
Nothing was built,
no test suite or linter was run,
and nothing was written in the repository or committed.

## What was read

- The release.
  Release commit `78b7acd89608d90a56986800cb2fc642d2b1786f` (2026-12-06T19:27:01Z),
  made by `crate-release` run 47691384598 (success,
  jobs `release` and `publish`).
  Tag `monochromatic-mpm-shadow-v0.2.7-alpha.38` points at `fa2784e3026471dd8fed62d9ed0e88b449c15a63`,
  a merge of `origin/main` into `main` whose second parent is the release commit.
  `cargo-publish` run 47691530763 built from that merge (success;
  in the job `ms-publish-crate` the five crates.io steps were skipped,
  as an alpha label is by design) (`keep/notes/workflow-runs-47691384598-and-47691530763.json`,
  `keep/notes/run-47691530763-ms-jobs-steps.json`).
  The previous release is `556f2c5b4087bad45af94e474963d31b11237311` (alpha.37).
- The assets.
  Both archives and the checksum file,
  downloaded with `gh release download` into `keep/downloaded-release-assets-untrusted`,
  extracted into `keep/extracted-x86_64-untrusted` and `keep/extracted-aarch64-untrusted`.
  The alpha.37 x86_64 archive went the same way into `keep/control-0.2.7-alpha.37-downloaded-untrusted`
  and `keep/control-0.2.7-alpha.37-extracted-x86_64-untrusted`,
  and its program is the control.
- The diff.
  `git diff` between the two tags for `package/mpm-shadow/cli` without `doc`:
  109 files,
  3094 insertions,
  521 deletions (`keep/notes/crate-diff-alpha.37-to-alpha.38-without-doc.diff`).
  The shipped source (54 files outside tests) and the README and manifest hunks were read whole
  (`keep/notes/shipped-source-diff.diff`,
  `keep/notes/manifest-lock-readme-diff.diff`).
  The test files were read with comment-only lines and the mechanical `error.message` to `error.text()` swaps left out
  (`keep/notes/test-diff-code-lines-only.txt`,
  `keep/notes/test-diff-remainder-without-mechanical-swaps.txt`).
- The program.
  The extracted x86_64 program and the alpha.37 control,
  each started by absolute path,
  or for shadow mode through a fixture link named `mpm` whose target is that absolute path
  (the program picks shadow mode by the name it is started under,
  which is how the crate's own tests start it).
  Every start used `env --ignore-environment`,
  a throwaway `HOME`,
  `XDG_*` folders,
  `TMPDIR`,
  `CARGO_HOME`,
  `PNPM_HOME`,
  `UV_TOOL_BIN_DIR` and `XDG_RUNTIME_DIR` under `keep/cases/`,
  a `PATH` of fixture folders only,
  and standard input from `/dev/null`.
  `keep/cases/INDEX.txt` lists every status,
  duration and line count;
  each result folder holds `command.txt`,
  `stdout.txt`,
  `stderr.txt`,
  `status.txt` and `duration.txt`;
  `keep/scripts/` holds the scripts.
  The stand-ins are a `cargo` shell script of the fixture (case `a4`) and a copy of `/usr/bin/true` named `mpm`.
  Cases `a3` and `a3b` are six program starts that each made a read-only lookup request to `registry.npmjs.org`
  for a package name no registry holds:
  the four starts of `a3` answered no response within 30 seconds,
  the two of `a3b` `HTTP 404`.
- The text.
  The README:
  every hunk of the diff,
  the sections those hunks sit in,
  and the section "What a release note must hold".
  The crate's `doc` folder:
  the four files the release changes
  (`keep/notes/doc-folder-diff-stat-alpha.37-to-alpha.38.txt`),
  of which the new round record `every-refusal-built-of-parts-reaches-the-terminal-as-its-lines-2026-12-06.md`
  (lines 1 to 130 and its statements on `cargo binstall`),
  the section "The rounds `0.2.7-alpha.38` carries" of the reads file,
  and the alpha.37 page were read;
  the alpha.32 page's change is a re-wrap and was not read.
  The README and the `doc` folder were also searched at the tag for sentences the release could make false
  (the sweep and a link or pipe,
  the order of `stage:`,
  `nesting:` and `cause:`,
  a refusal described as one line;
  `keep/notes/readme-and-doc-sentences-searched-for-falsity.txt`).
  And `git log` of the crate between the two release commits
  (`keep/notes/crate-commits-between-the-release-commits.txt`,
  `keep/notes/crate-commits-no-merges-full-history.txt`).

## High

None.

## Medium

None.

## Low

### L1: the section says the `cargo binstall` refusal now leaves through the shim's writer, and nothing changed for it

What is wrong:
the section "The rounds `0.2.7-alpha.38` carries" says of `ebea03f4d4`
that the four refusals "still printed as one line" and "now leave through the shim's writer as several lines",
and names the `cargo binstall` refusal among them
(`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
lines 5259 to 5263).
For the plan and lock disagreement,
the frozen policy and the lock preparation that holds.
For the `cargo binstall` refusal it does not.
The refusal is built only in `install_cargo_binstall` (`src/toolchain/install_cargo.rs` line 173),
which has one caller (`src/toolchain/install.rs` line 65,
`install_tool`),
and `install_tool` has one caller (`src/toolchain/sync/the_sync_itself.rs` line 441).
There the error is turned into text and pushed into `report.failed` (lines 484 to 497),
and `src/toolchain/sync_report_text.rs` line 101 prints it on standard output under `toolchain install:`.
On no verb does it reach `say_the_refusal`.
At the program it prints as 12 lines on both releases,
and `diff` of the two `stdout.txt` finds nothing
(`keep/cases/a4-binstall-finds-no-archive/result-old-install/stdout.txt`,
`result-new-install/stdout.txt`;
standard error is empty on both;
run in the fixture's checkout scope with a stand-in `cargo`).
So the change to `no_archive_failure` (`failure_lines`) has no effect a person can see,
and alpha.37 already printed the refusal as several lines.
The same report path prints a line break inside the tool id raw,
splitting the sentence,
where the other refusals show it as `\n`:
`keep/cases/a4b-binstall-finds-no-archive-id-holds-a-line-break/result-new-install/stdout.txt` against `a1b-...`,
`a2b-...` and `a3b-...` (`\n` kept on one line in each).
None of the four refusals prints a path,
so the break went into the tool id there;
case `n1` is the path case (see What holds).
The round record says "The `cargo binstall` refusal is mended and no run reached it"
(`doc/every-refusal-built-of-parts-reaches-the-terminal-as-its-lines-2026-12-06.md`,
lines 303 to 304),
and the section's "Named and not held" sentence says it was not run at the built program;
it was run here.
A real run met it (a fixture with a stand-in `cargo`).
What a person loses:
nothing in the refusal's words;
the record overstates what the round changed for one of four refusals,
and a plan id holding a line break (no real plan has one) splits that one refusal's sentence.

### L2: a refusal that carries a started program's own lines as one part still prints as one line

What is wrong:
the README bullet the release added says a toolchain verb's refusal is a list of parts,
and that such a refusal "printed as one line holding the two characters `\n`
until every builder of one came back as its parts,
which is what this release does" (`README.md` line 5183 at the tag).
That holds for builders that make their own parts.
A refusal that takes a program's words as one part is not mended:
`ask_the_manager` in `src/toolchain/commands/the_service_install_verb.rs` puts `outcome.failure_text()`,
the stand-in's whole standard error,
inside one `ToolchainError::failure(format!(...))`,
and the caller hands it to `report`,
which is `say_the_refusal`.
With a `systemctl` that prints two lines,
`service-install --global` prints one line holding
`...Connection refused\nsecond line: the manager's own words; the two unit files are written...`
(`keep/cases/s-service-install-when-the-manager-answers-two-lines/result-new/stderr.txt`;
the alpha.37 `stderr.txt` is byte-identical,
`cmp` finds no difference).
The round record's search for a literal `\n` could not find it,
and the record leaves a captured program's breaks alone for the postinstall reason
(lines 56 to 60),
which prints raw on standard output where this one is flattened.
A real run met it (a fixture with a stand-in `systemctl`;
the real `systemctl`'s refusal the code documents is one line,
so no real run has shown two).
What a person loses:
a manager's second line arrives joined after the two characters `\n`;
no word is lost.

### L3: a merge of comment-only changes to shipped source has no section

What is wrong:
`git log --full-history` of the crate between the release commits holds 30 commits that are not merges
and 117 merges
(`keep/notes/crate-commits-no-merges-full-history.txt`).
Every one of the 109 non-doc files of the diff maps to one of the non-merge commits
(`keep/notes/crate-non-doc-files-by-commit-no-merges.txt`),
and the rounds the section names are all there with the figures it states:
`ebea03f4d4` (74 files),
`26e0dabb04` (5),
`2e3529dedf` (11),
`686c3e7891`,
`87d9c27e05`,
the shared program check `ddae803b9b` (one file,
`src/shadow_identity/vetted_program.rs`),
and `f7cb5ba3d3` (one line of `doc/second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`).
Two commits that touch shipped `.rs` files belong to none of them:
`58f6037591` (30 files,
167 insertions,
81 deletions,
doc comments re-wrapped at clause boundaries) and `0dba8d02e6` (4 files:
three import doc comments,
a doc comment on the `Unknown` variant's field in `the_owner_of_a_hidden_sibling.rs`,
and one moved `use` line).
Together they touch 33 distinct files,
21 of shipped source and 12 of tests
(`keep/notes/files-of-the-two-comment-only-commits.txt`).
Both reached `main` through the merge `5946962bc1` (2026-12-06T14:07:54-05:00),
whose first parent is `2dfc429da8`,
the commit that holds the section (14:07:52),
and the section's blob is the same at `2dfc429da8`,
`5946962bc1` and the tag.
(The brief for this read says the section was written in `5946962bc1`;
the commit that wrote it is `2dfc429da8`,
and `5946962bc1` is the merge that came on top of it.)
So the section could not name the merge,
and it also does not say that a round arrived after it.
The README's "What a release note must hold" asks for a section for every round between the release commits.
The diff read shows only comments and one `use` line moved in these files,
so no behaviour change was read;
no build was made to show the binary equal.
A real run met it:
this release.
What a person loses:
the file the release note points at does not say that these files changed their comments,
so a reader of a later `git blame` or `git diff` between tags meets them with no record of why.

### L4: the tag is the merge after the release commit, not the release commit

What is wrong:
alpha.37's tag points at its release commit (`556f2c5b40`).
alpha.38's tag points at `fa2784e302`,
a local merge of `origin/main` into `main` five seconds after the bot's release commit `78b7acd896`
(19:27:01Z and 14:27:06-05:00),
and the attestation's `sourceRepositoryDigest` names `fa2784e302` as well
(`keep/notes/attestation-verify-alpha.38-x86_64.json`,
`keep/notes/the-tagged-merge-against-the-release-commit.txt`).
Eight files differ between the two commits,
seven files of `package/monorepo-task/core-exec/` and one `doc/planning` page;
none is an input of this program:
`package/mpm-shadow`,
`package/jsonc-edit/core-rust`,
`rust-catalog.toml`,
`.cargo`,
`rustfmt.toml`,
`rust-toolchain.toml`,
`Cargo.toml`,
both workflow files and the `rust` row of the lock are identical at the two commits.
A real run met it:
this release.
What a person loses:
a person who checks the tag against the release commit named in the note finds two hashes,
and has to show for themselves that the extra merge changed nothing the program is built from.

### L5: alpha.37's L6 is still open and the section does not say so

What is wrong:
the section says the round answers L1,
L2,
L4 and L5 of the read of alpha.37,
and the alpha.37 section holds L3.
L6,
the last assertion of the relative-record control that cannot fail,
is at the tag unchanged
(`src/shadow_identity_tests.rs` line 525,
`relative_shadow.is_file()`,
where `relative_shadow` is a path the control itself made),
and the new section does not name it as open.
No real run has met a state this hides.
What a person loses:
a comment that claims more than the line does,
and a record that does not say what became of the finding.

### L6: no assertion at the built program holds the line shape of four of the refusals

Reasoned,
not run.
Held at the built program with a line-by-line check:
the plan and lock disagreement at both scopes
(`the_plan_and_lock_disagreement_refusal_prints_its_parts_as_lines` in `tests/toolchain.rs`),
the nesting refusal,
and the order of the start failure
(both in `tests/shim/a_start_that_fails_and_the_nesting_bound.rs`).
Not held:
the missing-real-`mpm` refusal,
whose built-program control asserts only `.contains("no real")`
(`tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs` line 121,
a file the release did not change);
the frozen refusal and the lock preparation,
whose opening sentences (`did not resolve them itself`,
`could not resolve the plan entries the lock lacks`) no test names
(a search of `src` and `tests` with the globs `*_tests.rs` and `tests/**` finds neither,
and the same globs find `wrote nothing and installed nothing` in `src/toolchain/sync_resolve_tests.rs`
and the disagreement control's name in `tests/toolchain.rs`,
so the search can match);
and the `cargo binstall` refusal,
which no test starts at the built program.
The unit `a_failed_lookup_of_the_new_entry_stops_before_anything_is_written_or_installed`
(`src/toolchain/sync_resolve_tests.rs` line 345) reads `error.text()`,
which joins the parts and cannot tell them from one string.
Every verb shares `report` (`src/toolchain/commands/what_every_verb_prints.rs` lines 67 to 76),
so a return of `report` to one joined line would turn the disagreement control red;
a builder that handed `ToolchainError::failure` one joined text again would pass every test.
No real run has met that state;
what a person would lose is the mend,
with no test turning red.

## What holds

- The assets are what the lock names.
  `sha256sum --check` passes for both archives (`keep/notes/sha256sum-check-alpha.38.txt`).
  `gh attestation verify --repo Aquaticats/Monochromatic` exits 0 for both;
  the saved JSON shows SLSA provenance,
  issuer `https://token.actions.githubusercontent.com`,
  `cargo-publish.yml@refs/heads/main`,
  run 47691530763 attempt 1,
  source digest `fa2784e3026471dd8fed62d9ed0e88b449c15a63`,
  and subject digests equal to the two archive hashes
  (`keep/notes/attestation-verify-alpha.38-x86_64.json`,
  `attestation-verify-alpha.38-aarch64.json`).
  The four artifact rows of the `mpm-shadow` lock row (`toolchain.lock.json` lines 821 to 861,
  commit `c28bf81e12`) carry the URL of the tag `monochromatic-mpm-shadow-v0.2.7-alpha.38`
  and the hash of these two archives
  (`keep/notes/lock-row-against-release-assets-alpha.38.txt`).
  The control archive passes its checksum and attestation too
  (`keep/notes/sha256sum-check-alpha.37-control.txt`,
  `keep/notes/attestation-verify-alpha.37-control-x86_64.json`).
  The release page is not a draft and not marked a prerelease,
  and carries the two archives and `monochromatic-mpm-shadow-0.2.7-alpha.38-sha256sums.txt`.
- The installed program is the archive's.
  `command -v mpm-shadow` resolves to a launcher file in the checkout's `.cache/toolchain-launchers/`,
  and its SHA-256 equals the extracted x86_64 program's (read,
  not run;
  `keep/notes/installed-binary-against-the-archive.txt`).
  The archives hold `mpm-shadow`,
  `README.md` and the two licence texts;
  the x86_64 program is an x86-64 ELF and the aarch64 one an aarch64 ELF
  (`keep/notes/file-type-of-extracted-programs.txt`).
- The diff holds what the commits say.
  Every one of the 109 non-doc files maps to a commit of the range
  (`keep/notes/crate-non-doc-files-by-commit-no-merges.txt`).
  The shipped source change is the refusal parts (`error.rs`,
  `agree.rs`,
  `the_frozen_policy.rs`,
  `preparing_the_lock.rs`,
  `binstall_no_archive.rs`,
  `what_a_failed_run_says_it_removed.rs`,
  `the_prune_command.rs`),
  the `.message` to `.text()` swaps at every caller,
  the nesting note moved beside the stage (`start_failure.rs`),
  the sweep (`start_name_directory.rs`),
  one visibility widening and one test-only constructor for the prune controls,
  and comment re-wraps (see L3).
  No file is added to shipped source;
  the two added files are test sidecars.
  `Cargo.toml` and `Cargo.lock` change only the version line,
  and no dependency changed.
  The `message` field of `ToolchainError` is gone (the field is `lines`),
  and the only `join("\n")` left in shipped source is `ToolchainError::text`.
- Case (a):
  three of the four refusals print several lines on standard error,
  and a break in a name keeps its escape;
  the fourth prints several lines on standard output and is unchanged (L1).
  The plan and lock disagreement prints 3 lines at both scopes where alpha.37 printed 1
  (`keep/cases/a1-plan-and-lock-disagree/`).
  The frozen policy prints 4 lines where alpha.37 printed 1 (`a2-frozen-policy/`).
  The lock preparation prints 3 lines where alpha.37 printed 1 (`a3-lock-preparation/`,
  `a3b-lock-preparation-id-holds-a-line-break/`).
  None of the four refusals prints a path,
  so the line break went into the tool id.
  With a tool id that holds a real line break,
  the disagreement,
  frozen and lock preparation refusals keep it as `\n` inside one line
  (`a1b-...`,
  `a2b-...`,
  `a3b-...`),
  and the nesting refusal is the path case:
  a real `mpm` folder whose name holds a break keeps its escape,
  once in the first line and once in the candidate line,
  with no raw break in any line
  (`n1-nesting-refusal-real-mpm-folder-name-holds-a-line-break/result-new/stderr.txt`).
  The `cargo binstall` refusal was staged and prints several lines,
  but on standard output and unchanged from alpha.37 (see L1).
  In the `list`,
  `install` and `service-install` cases the first line of standard error begins with `mpm-shadow: `
  and no later line does;
  the `cargo binstall` refusal is lines of the install report under `toolchain install:`.
- Case (b) stands:
  the sweep opens only a folder.
  Source:
  the start-folder base is read in `root_folder`
  (`src/shadow_identity/start_name_directory.rs` lines 412 to 464).
  The candidates are `XDG_RUNTIME_DIR`,
  `TMPDIR`,
  `$HOME/.cache` and `/tmp` (lines 444 to 453),
  each with `monochromatic-shadow-start-names-<uid>` appended,
  and the first one `usable_root` accepts wins (lines 503 to 531:
  made with mode `0700`,
  owned by this account,
  no group or other bits).
  `sweep_abandoned` (lines 583 to 634) reads that base with `read_dir` and takes each name that starts with `start-`;
  `open_start_folder` (lines 672 to 737) reads the name's own record before opening
  and refuses anything that is not a folder.
  So a fixture `XDG_RUNTIME_DIR` that this account owns with mode `0700` moves the base into the fixture,
  and no pipe was staged outside `keep/cases/`
  (the script refuses to run `mkfifo` unless `realpath` of the base is under `keep/cases/`,
  and the base's parent is the fixture's runtime folder,
  owned by this account with mode `700`;
  `keep/scripts/case-p1-a-named-pipe-called-like-a-start-folder.sh`).
  Positive control first (`keep/cases/c0-the-sweep-reads-the-fixture-base-new`,
  `...-old`):
  an aged real start folder in the fixture base is removed by a start of each program,
  so each program's sweep reads that base.
  The pipe case (`keep/cases/p1-a-named-pipe-called-like-a-start-folder-new`,
  `...-old`),
  each base holding the pipe `start-pipe-1` and an aged real folder `start-aged-1`,
  each run bounded by `timeout 30` and nothing else:
  the alpha.38 program returned at once (status 0,
  0.006 seconds,
  the aged folder removed,
  the pipe still a pipe);
  the alpha.37 control waited at the pipe until `timeout` ended it (status 124,
  30.005 seconds),
  which is the behaviour the release mends.
  Afterwards both pipes and both fixture bases were removed by literal path,
  `ps` showed no program of this read left,
  and no named pipe is left under the scratch folder.
  By the source's candidate order the real `/tmp/monochromatic-shadow-start-names-1000` is only the last fallback;
  it was listed (read) and its modification time (14:30:56) is unchanged by this read,
  whose first shadow-mode start was at about 15:08.
  The real `XDG_RUNTIME_DIR` base,
  which a real start of the program would use first,
  was not looked at.
- Case (c) stands:
  a link named like a start folder is left alone.
  The fixture base held `start-link-1`,
  a link to a folder aged two hours that holds `keepme.txt`
  (`keep/cases/c1-a-link-named-like-a-start-folder-new`).
  After a start of the alpha.38 program the link,
  the folder and the file are all there
  (`state-before.txt` equals `state-after.txt`);
  the alpha.37 control (`...-old`) deleted `keepme.txt` and left the emptied folder and the link,
  so the case can fail and the release's mend shows.
- Case (d):
  `--version` prints `mpm-shadow 0.2.7-alpha.38` (control `0.2.7-alpha.37`),
  and `--help` prints 18 lines that are byte-identical on the two programs
  (`keep/cases/d-help-and-version/`).
- The alpha.37 findings the release answers.
  L1 (the disagreement refusal printed as one line) is mended at the program (`a1-...`).
  L2 (the `nesting:` part after the cause) is mended:
  the order is `stage:`,
  `nesting:`,
  `cause:` (`keep/cases/n3-start-failure-at-nesting-level-one/result-new/stderr.txt`;
  the control prints `stage:`,
  `cause:`,
  `nesting:`).
  L4 (the README describing the nesting refusal as one line) is mended in the README
  (hunk at `README.md` line 4807 in `keep/notes/manifest-lock-readme-diff.diff`);
  the nesting refusal prints 6 lines with one `mpm` candidate and the built-program control expects 7 with two,
  as the README says of its measurement.
  L5 (the three shim refusals have no line-shape assertion at the built program) is partly answered:
  the nesting refusal and the order of the start failure are now held,
  and the missing-real-`mpm` refusal still has only a substring check (see L6 here).
  L3 was answered in the alpha.37 section by the commit `f2d804e2a2`.
  L6 is open (L5 here).
- The README and the crate's docs.
  The new README sentences are true of the built program:
  the sweep leaves a link alone (case c),
  reads a name's own record first and never opens a name that is not a folder (case p1),
  and a refusal built of parts is a list of parts with the program's name before the first only (case a;
  L2 here is a refusal that is not built of parts).
  The README paragraph on the process table names seven test functions;
  each exists at the tag (`keep/notes/prune-cases-that-do-not-arm-the-process-table.txt` and `git grep`).
  A text scan (not a parse) of the 83 test functions that call `prune_toolchain(` finds exactly three
  that name no process-table answer,
  and they are the three the README names with their reason.
  The section's figures hold:
  merge times and file counts of `ebea03f4d4`,
  `26e0dabb04`,
  `2e3529dedf`,
  `686c3e7891` and `87d9c27e05`,
  and the statements about `ddae803b9b` (one file) and `f7cb5ba3d3` (one line).
- The README's "nine files" (`README.md` line 4632 at the tag,
  and the same sentence in the other three shadows' READMEs) is not enumerated anywhere.
  The files whose blobs are identical in all four crates at both release commits are nine shipped files
  and the shared test file `shadow_identity_tests.rs`
  (`keep/notes/files-identical-in-the-four-shadow-crates-at-HEAD.txt`,
  `...-at-556f2c5b40.txt`),
  so the sentence is true if the test file is not counted;
  no finding is made of it.
- The source comment at `start_name_directory.rs` lines 664 to 666 is accurate:
  the three open flags that would close the window between the record read and the open
  belong to `rustix` in two shadows
  and to `libc` in the other two (`Cargo.toml` of each),
  so the shared file cannot name them.

## Not checked

- The aarch64 program was extracted and its file type read,
  but it was not run:
  this machine is x86-64.
- No test suite,
  `cargo` build or linter was run,
  so the section's suite figures (1507 of 1507,
  1500 of 1500,
  1508 of 1508) are the section's own and were not repeated.
  No build was made to show that the comment-only commits of L3 leave the binary equal.
- The two windows the source states and the section names as states nobody has met:
  a folder replaced by a pipe,
  or by a link,
  between the record read and the open
  (`start_name_directory.rs` lines 661 to 666).
  Staging them needs a process racing the program,
  which is a synthetic load this read may not make.
- The frozen and lock-preparation refusals were staged through the real program;
  the lookup of the lock-preparation cases depends on the network,
  and `registry.npmjs.org` answered no response within 30 seconds in `a3` and `HTTP 404` in `a3b`,
  so the lookup text differs between those two cases and the refusal's shape does not.
- The `cargo binstall` refusal was staged with a stand-in `cargo`
  that prints the report shape the crate's unit test quotes,
  not with the real `cargo-binstall`.
  My first stand-in printed an ASCII `x` where cargo-binstall draws `U+00D7`,
  so the generic failure ran;
  that attempt is kept in `keep/cases/a4-attempt-1-my-stand-in-printed-an-ascii-x-so-the-generic-failure-ran/`.
- The installed `mpm-shadow` was compared by hash and not run,
  since running it would use this machine's real `HOME`.
- The `crates.io` side was not checked:
  an alpha label is not published there by design.
- The test files were read with comment-only lines and the mechanical swaps left out,
  and the new test files were read for what they assert,
  not run.
- The older pages of the crate's `doc` folder were searched for the sentences listed in What was read,
  not read through,
  and the alpha.32 page's re-wrap was not read.
- The verbs `update` and `outdated` were not started:
  their refusals reach `report` through the same `say_the_refusal`,
  which is read in `src/toolchain/commands/what_every_verb_prints.rs` and shown by `list`,
  `install` and `service-install`.
- The real `XDG_RUNTIME_DIR` start-folder base of this account was not looked at:
  a read of it would show only other sessions' starts,
  and every case of this read named its own fixture base.
