# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.37, read on 2026-12-06

Unapproved and non-final.
One Claude Sonnet reader wrote this for the coordinating session,
which is an agent and not the owner.
The reader is of the same vendor as the code's writers,
so this is a second pass and never an independent review,
and the owner declares completion.
Every finding says whether a real run met its state.
Paths under `keep/` are in `~/temp/agent/mpm-shadow-second-pass-read-of-0.2.7-alpha.37-2026-12-06/keep/`,
which expires;
the quoted lines are what this page rests on.
Nothing was built,
no test suite or linter was run,
and nothing was written in the repository or committed.

## What was read

- **The release.**
  Release commit `556f2c5b4087bad45af94e474963d31b11237311` (2026-12-06T15:20:39Z),
  tag `monochromatic-mpm-shadow-v0.2.7-alpha.37`,
  made by `crate-release` run 47666210734 and built by `cargo-publish` run 47666342753.
  The previous release is `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f` (alpha.36).
- **The assets.**
  Both archives and the checksum file,
  downloaded with `gh release download` into `downloaded-release-assets-untrusted`,
  and extracted into `extracted-x86_64-untrusted` and `extracted-aarch64-untrusted`.
  The alpha.36 archives went the same way into `control-alpha36-...-untrusted` folders,
  and its x86_64 program is the control.
- **The diff.**
  `git diff` between the tags for `package/mpm-shadow/cli` without its `doc` folder:
  17 files,
  989 insertions,
  243 deletions,
  read whole (`keep/diff/crate-diff-without-doc.patch`).
  The diff of the whole repository between the tags is other packages (375 files),
  and only its stat was read.
- **The program.**
  The extracted x86_64 program,
  started by its absolute path,
  or by a fixture link named `mpm` whose target is that absolute path,
  which is how the crate's own tests start the shadow.
  Every start used `env --ignore-environment`,
  a throwaway `HOME`,
  XDG folders,
  `CARGO_HOME`,
  `PNPM_HOME`,
  `UV_TOOL_BIN_DIR` and `XDG_RUNTIME_DIR` under `keep/cases/`,
  the fixture's home as the working folder (`b4` stands in the record's own folder on purpose),
  and a `PATH` of fixture folders only.
  Each case folder holds `result-new` and `result-old`,
  each with `command.txt`,
  `stdout.txt`,
  `stderr.txt` and `status.txt`;
  `keep/cases/INDEX.txt` lists every status and line count,
  and `keep/scripts/` holds the helper scripts.
  Folders `b1`,
  `b2`,
  `b4` and `b5` hold `launchers/mpm-shadow`,
  a copy of the alpha.36 program,
  which the programs under test only read;
  every `b` folder holds `launchers/mpm`,
  a copy of `/usr/bin/true`,
  which the alpha.36 program started where it did not skip the launcher.
- **The text.**
  The README and the crate's `doc` folder as exported at the tag with `git archive`,
  and `git log` of the crate between the two release commits.

## High

None.

## Medium

None.

## Low

### L1: a refusal of several lines that the release did not mend still prints as one line

What is wrong:
the plan and lock disagreement refusal is built with line breaks in it
(`src/toolchain/agree.rs`,
`refusal`,
line 449:
`String::from("the toolchain plan and lock disagree:\n")`,
then a `push('\n')` after each line),
and `list --global` on a plan that names a row the lock lacks prints it as one line
holding the two characters `\` and `n` where the parts should break
(wrapped here at clause boundaries;
the program prints no line end in it):

```text
mpm-shadow: the toolchain plan and lock disagree:\n  npm:wrangler is in the plan but not in the lock\n
run `mpm-shadow update -g npm:wrangler` to resolve just those tools
(it needs the network; every other row keeps its version), or `mpm-shadow update -g` to resolve every tool
```

The alpha.36 program prints the same bytes
(`keep/cases/e1-another-refusal-of-several-lines-the-plan-and-the-lock-disagree/`,
both `stderr.txt` are 277 bytes and one line,
status 1).
The section "The rounds `0.2.7-alpha.37` carries" says "A refusal of several lines now prints as several lines",
and the README bullet the release added (line 5148,
`say_lines`) is scoped to notices handed over as lines,
so the section's sentence is wider than the mend,
which reaches the three shim refusals and nothing else.
The round's report names one refusal it left alone,
the `cargo binstall` one
(`doc/a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-2026-12-06.md`,
lines 505 to 512),
and its list of places that build a refusal from parts does not hold this one
(a search of the report for `agree.rs`,
`disagree`,
`plan and lock` and `drift` finds nothing).
A record at line 1355 of `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`
shows the same refusal as separate lines.
A real run met it:
this reader's `list --global`;
the README (line 1062) names `list` and a frozen `install` as the commands that refuse on this disagreement.
What a person loses:
the parts of the refusal (the list of disagreements and the remedy) arrive run together;
no word is lost and the remedy is on the line.

### L2: in the start-failure refusal the `nesting:` part moved from beside the stage to after the cause

What is wrong:
with a nesting depth of at least one and a real `mpm` that cannot be started,
alpha.36 printed the order `stage:`,
`nesting:`,
`cause:`,
and alpha.37 prints `stage:`,
`cause:`,
`nesting:` (`keep/cases/a3-start-failure-at-nesting-depth-one-and-a-line-break-in-the-path/result-new/stderr.txt`,
lines 4 to 6;
`result-old/stderr.txt` holds the old order inside its one line).
The comment beside the push says "It belongs beside the stage it describes" (`src/start_failure.rs` at the tag,
line 293),
but `nesting_note` is pushed after `cause` is already in the list.
No test holds the part:
the sentence `one shadow starting another is not the intended chain` is in no test,
and every `message_for` call in `src/start_failure_tests.rs` passes depth 0.
Neither the section nor a commit message names the reorder.
A real run met it (nesting level 1,
an interpreter that is not there).
What a person loses:
the nesting note stands two lines from the stage it describes;
no text is lost.

### L3: the README-only round `0e97837a0b` ships in the archive and has no section

What is wrong:
`git log --full-history` of the crate between the release commits holds 19 commits without merges
(65 entries with the merges of `main` into round branches,
nine on the first-parent line;
`keep/commits/crate-commits-full-history.txt`,
`keep/commits/commits-per-merge.txt`).
Every file of the diff maps to one of them (`keep/commits/crate-non-doc-files-by-commit-no-merges.txt`),
and every code round is named in the section:
`b10ed11606` with its format mend `7a27c6b5e7`,
`8335bf54fd`,
`2d862482e0` and `0159c34528`.
`0e97837a0b` changes only `README.md` (14 insertions,
4 deletions),
and by its message answers three of the five Lows of the alpha.36 read (L1,
L3 in part,
L4).
Its text is in the archive's `README.md`
(the archive's README equals the tag's by hash,
`keep/asset-checks/extracted-file-hashes.txt`),
yet the section (lines 5152 to 5211 of `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`)
and the release note (187 characters,
within the 200) name no README round,
and the section says nothing of what became of the alpha.36 read's other Lows.
The README's section "What a release note must hold" asks that a section exist
for every round between the previous release's commit and the one being released.
The other commits outside the four code rounds are `44995b7874` (the alpha.36 read,
a document),
`e3b3c791ea` (the section itself) and the release commit,
none of which is a round that ships.
A real run met it:
this release.
What a person loses:
the file the note points at does not say that the shipped README's Cleanup wording changed,
or which of the alpha.36 Lows that wording answers and which stay open.

### L4: the README still describes the nesting refusal as one line

What is wrong:
`README.md` lines 4810 to 4822 at the tag say three things of the refusal:
that the shadow "prints a line whose first words are" `refusing to start`,
that "That line names the variable the count rides in" with the inherited count,
and that it "gives the same two ways past it as the cap of starts".
The release makes it seven lines:
the variable and the inherited count are on the `cause:` line,
and the ways past are on the `what to do:` line
(`keep/cases/a1-nesting-refusal/result-new/stderr.txt`,
seven lines;
`result-old/stderr.txt`,
one).
The same release added the README bullet at line 5148 that says a refusal's parts stand apart,
so the README now holds both.
A real run met it (a1).
What a person loses:
a reader who counts or searches for one line finds the first of seven;
nothing else is lost.

### L5: nothing at the program holds the line shape of the three refusals

Reasoned,
not run.
Commit `5458805da8` added `say_lines` and `say_lines_on` in the old shape (join,
then escape) with the two writer controls,
so those controls were red on behaviour,
as the section says,
and `9251115bf6` then changed the builders and the writer.
The two tests that start the built program on the nesting refusal
(`a_shadow_nested_to_the_limit_refuses_to_start_another_program` in
`tests/shim/a_start_that_fails_and_the_nesting_bound.rs`,
`a_program_on_path_that_runs_this_shadow_as_a_child_ends_at_the_nesting_bound` in
`tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs`)
assert with `contains` and neither counts nor splits its lines,
and neither file is in the release diff,
so builders that hand `say_lines` one joined text again would pass them and the writer controls.
No real run has met that state;
what a person would lose is the mend,
with no test turning red.

### L6: the last assertion of the new relative-record control cannot fail

What is wrong:
`a_record_naming_its_target_relatively_leads_to_the_shadow_beside_it` ends with `assert!(relative_shadow.is_file())`,
and its comment says the assertion shows the record leads to the file beside it,
but `relative_shadow` is the path of the copy the control itself made,
and nothing the program answers reaches it,
so it is true whatever the program under test does.
The `shadow_behind(&relative_launcher)` assertion in the same test carries the rule,
and by the section's account it failed before the mend.
No real run has met a state this hides;
what a person loses is a comment that claims more than the line does.

## What holds

- **The assets are what the lock names.**
  `sha256sum --check` passes for both archives (`keep/asset-checks/sha256sum-check-alpha37.txt`).
  `gh attestation verify` exits 0 for both against `Aquaticats/Monochromatic`;
  the saved JSON shows SLSA provenance,
  issuer `https://token.actions.githubusercontent.com`,
  commit `556f2c5b4087bad45af94e474963d31b11237311`,
  `cargo-publish.yml@refs/heads/main`,
  run 47666342753 attempt 1,
  and subject digests equal to the two hashes
  (`keep/asset-checks/attestation-x86_64.json`,
  `attestation-aarch64.json`).
  The four artifact rows of the `mpm-shadow` lock row at `e50d9e0c15`
  carry the URL of the tag `monochromatic-mpm-shadow-v0.2.7-alpha.37` and the hash of these two archives
  (`keep/asset-checks/lock-row-against-downloaded-archives.txt`);
  that commit changes ten lines of `toolchain.lock.json` in three hunks (the version,
  the rows,
  the digest).
  The jobs `ms-release-state`,
  `ms-publish-crate`,
  both `ms-build-binary` jobs and `ms-create-release` all succeeded;
  the crates.io steps of `ms-publish-crate` were skipped,
  as an alpha label is by design
  (`keep/asset-checks/run-47666342753-ms-jobs.json`).
  The release page is not marked a prerelease,
  as alpha.35 and alpha.36 were not
  (`keep/asset-checks/release-pages-alpha35-36-37.json`).
- **The archives hold what the tag holds.**
  Each holds `mpm-shadow`,
  `README.md` and the two licence texts.
  The README equals the tag's `package/mpm-shadow/cli/README.md` by hash,
  and the licence texts equal the tag's.
  The x86_64 program is an x86-64 ELF and the aarch64 one an aarch64 ELF,
  and both carry the identity text `monochromatic-mpm-shadow 0.2.7-alpha.37`.
  The `mpm-shadow` that `command -v` finds on this machine resolves to a launcher file
  in the checkout's `.cache/toolchain-launchers/` folder,
  and its bytes equal the extracted x86_64 program
  (read,
  not run;
  `keep/asset-checks/installed-binary-against-the-archive.txt`).
  Both releases need glibc symbol version 2.39 and the same two shared libraries
  (`keep/asset-checks/glibc-and-needed-libraries.txt`).
- **The diff holds only what the section and the commits say.**
  All 17 files map to a commit:
  the two version lines to the release commit;
  `src/notices.rs`,
  `src/notices_tests.rs`,
  `src/shim.rs`,
  `src/shim_tests.rs`,
  `src/start_failure.rs`,
  `src/start_failure/path_commands.rs`,
  `src/start_failure_tests.rs`,
  the test under `tests/never_start_another_shadow/` and the README bullet to the `b10ed11606` round;
  `src/shadow_identity/launcher_chain.rs` and `src/shadow_identity_tests.rs` to `8335bf54fd`;
  the four files of the two splits to `2d862482e0` and `0159c34528`;
  the three README hunks of the Cleanup bullets to `0e97837a0b` (see L3).
  `7a27c6b5e7` changes layout only:
  four lines added and nine removed,
  the same tokens re-wrapped.
  Issues 6882 and 6768 are closed,
  at 14:28:27Z and 14:45:57Z,
  seconds after the merges `b10ed11606` and `8335bf54fd` (`keep/asset-checks/issues-6882-and-6768-state.txt`).
  Outside the crate,
  the program's other inputs did not change between the tags
  (`package/jsonc-edit/core-rust`,
  `rust-catalog.toml`,
  `.cargo`,
  `rustfmt.toml`,
  and the `rust` row of the lock,
  `nightly-2026-12-06` at both;
  `keep/diff/what-else-changed-between-the-tags-and-the-build-inputs.txt`).
- **Both splits read as a move.**
  For `leftovers_of_a_killed_install.rs` into `what_a_leftovers_name_says.rs`,
  117 removed lines were set against the added lines of both files.
  The only removed lines with no identical added line are the three signatures that gained `pub(super)`
  and one rewritten import comment;
  the 51 added lines with no identical removed line are module and import documentation,
  `use` lines,
  the `mod` line and the same three signatures
  (`keep/diff/split-leftovers-removed-not-added.txt`,
  `split-leftovers-added-not-removed.txt`).
  For `the_plan.rs` into `what_one_entry_no_lock_answered_becomes.rs`,
  the removed lines with no identical added line are the call's formatting,
  two import lines with their comments,
  the `continue` and two comment lines;
  the one change of control flow,
  `continue` to `return`,
  is equivalent because the call is the last statement of the loop body (`the_plan.rs` at the tag,
  lines 485 and 486) (`keep/diff/split-plan-removed-not-added.txt`,
  `split-plan-added-code-not-removed.txt`).
- **Case (a):
  a refusal of several lines prints as several lines.**
  The nesting refusal (`MPM_SHADOW_NESTING=4`) prints seven lines with status 126 where alpha.36 printed one
  (`keep/cases/a1-nesting-refusal/`).
  The missing-real-`mpm` refusal prints four lines with one candidate and five with two,
  status 127,
  where alpha.36 printed one (`a2b-...`,
  `a2-...`);
  with `PATH` not set it prints four (`a2c-path-not-set`).
  The start-failure refusal at nesting level 1 prints nine lines where alpha.36 printed one (`a3-...`).
  A `PATH` folder named `real`,
  a line break and `with a line break` adds no line to the nesting refusal
  (`a1b-...`:
  seven lines,
  the escaped name twice,
  no raw break inside a path),
  to the missing-real refusal (`a2-...`:
  five lines for two candidates),
  or to the start failure (`a3-...`).
  The name keeps its `\n` escape in the candidate lines,
  in the remedy's backticks
  and inside the `chmod +x $'...'` text (`a2-...`),
  so the tempting split at every break did not happen.
  With standard error on `/dev/full` both programs still exit 126
  (`a1-nesting-refusal/result-devfull/status-with-standard-error-on-dev-full.txt`).
- **Case (b):
  a relative `real` leads to the file beside the record.**
  With the record `{"real":"mpm-shadow"}` beside a launcher and a shadow beside both,
  run from a working folder that is not the record's,
  alpha.37 skips the launcher and starts the real `mpm` (`REAL mpm some-tool-verb x`,
  status 0),
  and alpha.36 starts the launcher (no output) (`keep/cases/b1-...`).
  With no real `mpm` on `PATH`,
  alpha.37 refuses with status 127
  and names the launcher as `skipped: a shadow (monochromatic-mpm-shadow 0.2.7-alpha.36)`,
  and alpha.36 starts the launcher,
  status 0 (`b5-...`).
  The probes can show a difference,
  and where none is owed none shows:
  an absolute record gives the same on both (`b2-...`);
  a relative record naming a program that is no shadow starts the launcher on both (`b3-...`);
  a run from the record's own folder gives the same on both (`b4-...`);
  a relative circle of two records is skipped on alpha.37 as an absolute circle is on both (`b6-...`,
  `b7-...`).
- **Case (c):
  the splits change nothing the cleanup prints.**
  `prune --toolchain --global --dry-run` over three stores prints the same stdout and stderr on both programs,
  status 0,
  with the fixture's tree and file hashes unchanged (`c1-...`,
  `c2-...`,
  `c3-...`;
  `fixture-unchanged.txt` in each).
  Only `c1` holds hidden leftovers,
  of each name shape (the newest,
  with a boot field;
  the one with a start time;
  the oldest;
  and a name that is not the scheme's),
  across the purposes `staging`,
  `replaced`,
  `removing` and `recovered`,
  so each shape branch of `parse_name` and its no-match return had a name to read,
  and the output holds both the would-delete lines and the cannot-judge lines.
  `prune --managers --global --dry-run` with a stand-in `pnpm` that lists the recorded version,
  lists nothing,
  or lists another version,
  and with no `pnpm` and no `rustup` on `PATH`,
  reaches every arm of the moved function
  (`would remove`,
  `forgot the record`,
  `left ... at 9.9.9`,
  `left ... alone`,
  the kept rustup toolchain),
  and the two programs print the same text each time (`m1-...` to `m5-...`).
- **Case (d):
  `--version` and `--help`.**
  `--version` prints `mpm-shadow 0.2.7-alpha.37` (alpha.36 prints `mpm-shadow 0.2.7-alpha.36`),
  status 0;
  `--help` prints the same 18 lines on both,
  status 0 (`keep/cases/d-help-and-version/`).
- **The README's Cleanup sentences that the release changed are true.**
  The two newest and the pinned version stay in the dotted store (`c3-...`),
  build numbers are ordered by number (`c1-...`),
  revisions are kept with the one line "cannot tell which of them is the newer" (`c2-...`),
  and the documented limit holds on both programs:
  `v1.7.0 v1.8.0 v1.9.0 v2.0.0` (pin `v1.7.0`) deletes `v2.0.0`,
  and `r-b990 r-b998 r-b999 r-b1000 r-b1001` (pin `r-b990`) deletes `r-b1001` and `r-b1000` (`c4-...`,
  `c5-...`).
  The statement that no lock holds such a name is true of the repository's lock for what I ran:
  of its 69 versions three do not begin with a digit (`b9829`,
  `nightly-2026-12-06`,
  `temurin-21.0.13.1+2.0.LTS`),
  and names shaped like the `java` row are ordered correctly within a major version and across one with an older pin
  (`c6-...`,
  `c7-...`).
  I did not run every shape the lock holds.
- **The committed plan and lock agree.**
  Copies of `toolchain.plan.jsonc` and `toolchain.lock.json` at `e50d9e0c15` in a throwaway machine-wide scope
  are accepted by `list --global`:
  no disagreement refusal,
  69 drift lines and a summary line,
  the row reading `drift   mpm-shadow  locked=0.2.7-alpha.37  observed=(absent)`,
  so the lock's digest matches its plan
  (`keep/cases/f1-the-committed-lock-and-plan-copied-into-a-throwaway-scope/`).
- **The section's sentence on the toolchain's own walk is true.**
  `src/toolchain/launcher_chain.rs` still follows a record's `real` against the process's folder
  (`current = record.real`,
  line 101,
  then `fs::canonicalize(&current)` on each hop).

## Not checked

- No build,
  no test suite,
  no linter,
  no formatter,
  no clippy.
  The section's counts (1498 passed of 1498,
  1499 with six skipped,
  1497 names before and after each split)
  and its red-then-green and "the line-limit finding on each file is gone" claims are the section's,
  not mine.
- The program was not rebuilt from the tagged source,
  so that the archive is what the tag builds rests on the attestation (build run and commit) alone.
  `.github/workflows/cargo-publish.yml` changed between the tags (1772 lines of diff),
  and I read only the run's job results,
  not the file.
- The aarch64 program was checked for hash,
  attestation,
  file type and identity text,
  and never run.
- `prune --managers` ran in the machine-wide scope only;
  the repository scope with git worktrees did not run.
  `may_still_be_running` and a hidden sibling whose installer still runs were not reached.
- The one-line arrival stop (exit status 2) and the cap of starts were not re-run;
  the release did not touch them.
- `install --frozen` and `prune --managers` on a disagreeing plan and lock were not run;
  L1 rests on `list --global` and the README's naming of the others.
- The sentence that the toolchain writes every launch record with an absolute `real`
  was read at `src/toolchain/exposure.rs` and `src/toolchain/launcher/making_the_launcher.rs` only;
  `ensure_launcher` does not check that `real` is absolute,
  and I did not trace every caller's value.
- The other three shadow crates that `8335bf54fd` changed,
  `package/crate-release` and the repository-wide diff between the tags were not read beyond their stat.
- `service-install`,
  `update` and `install` against the network,
  real stores and the machine's own folders:
  none was run,
  and no extracted program touched this machine's own `HOME`,
  tool folders or lock.
- crates.io was not queried;
  an alpha label is not published there by design,
  and the publish job's crates.io steps were skipped.

Finished at 2026-12-06T10:57:05-05:00 by one same-vendor reader;
a second pass of `a9243d65c975e98ef12e4fbc3cd0abb6ec787a1f` through `556f2c5b4087bad45af94e474963d31b11237311`,
unapproved and non-final.
