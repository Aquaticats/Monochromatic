# The policy file, split by what its parts decide

**Unapproved and non-final.**
The round that wrote this file did the work and checked it;
the owner declares it complete.
What is open is named in the last two sections.

The round ran from 2026-12-01T04:27:32-05:00 on branch
`refactor/search-shadow-cli-the-policy-file-comes-under-the-linters-line-bound-split-by-what-its-parts-decide`,
made from `main` at `4672011e24`
(`2026-12-01T09:24:02Z`),
and its own commits are:

- `192c020d24`,
  the split itself,
- `f2d409e392`,
  the doc breaks the linter refused in the head docs it wrote,
- `85a6c9dcee`,
  every reference to the old file name,
- `40b4923cd2`,
  `git merge origin/main` at `5ac217d8ba`,
- `6d7030e0ee`,
  the walk reader's head doc,
  joined where its break stood at no boundary,
- `10952ca46b`,
  the record itself,
- `0ff3c04e85`,
  every figure in the record set to what the run that produced it printed,
- `9b79ed1b7e`,
  `git merge origin/main` again,
  which brought this branch onto `0ddc5bca8a`,
- `2e66fb3fac`,
  what the end-of-round scan found,
  and the last two commits that carry this file,
- and the commit that carries this text,
  which is its last line break and the check of every quotation it makes.

## What the linter said before

`monochromatic-lint package/search-shadow/cli/src/policy.rs` on the base commit,
at 2026-12-01T04:28Z,
answered with one error:

```json
{"message":"file has 394 code lines, limit is 300 (blank and comment lines excluded)","code":"rust/max-lines","severity":"error","filename":"package/search-shadow/cli/src/policy.rs"}
```

The file held 951 lines (`wc --lines`),
of which the rule counted 394 as code:
it counts neither blank lines nor comment lines.
The same run reported five `warn` findings of `markdown/semantic-line-breaks-at-no-boundary`
on the module doc and on four doc comments,
at:

- line 14,
- line 19,
- line 156,
- line 662,
- line 865.

It reported no other finding of that rule.
It also reported one `core/processing-failure` error on `Cargo.toml`
for the type-aware `rust/avoidable-closure` check,
which could not build its Dylint library.

## What the linter says after

No `rust/max-lines` finding stands on any of the three files.
The five `markdown/semantic-line-breaks-at-no-boundary` findings are the same five paragraphs,
now in the file each paragraph moved to:

- `src/rg_refusal.rs` lines 15,
  20 and 95,
- `src/walk_reader.rs` line 121,
- `src/policy.rs` line 101.

`scripts/compare-the-two-linter-runs.ts` compares the two runs by the sentences each finding quotes
and prints `five findings before, five after, zero lost, zero added`.
Each sits on a line this round moved verbatim,
not on a line it wrote.

A finding that is absent proves nothing by itself,
so each file's count was measured rather than inferred:
the run was repeated with a copy of `monochromatic-lint.config.jsonc`
whose one repository-wide Rust block sets `"max": 1`,
which makes every file it visits report its own count.
The counts are:

- `src/policy.rs` -> 58 code lines,
- `src/walk_reader.rs` -> 265 code lines,
- `src/rg_refusal.rs` -> 88 code lines,
- `src/lib.rs` -> 50 code lines,
  where the two `pub mod` lines and their docs were added.

`awk 'NF && $0 !~ /^[[:space:]]*(\/\/|\/\*)/'` on the same files counts the same four numbers:
58,
265,
88 and 50,
and on the base commit's `src/policy.rs` it counts 394,
so the rule's counter and that one agree on every file.

## What moved where

The split keeps one decision per file,
and each name says what its file decides:

- `src/walk_reader.rs`,
  new and 265 code lines,
  decides what one ripgrep command line says about its walk.
  It holds `WalkDescription`,
  the record of that answer,
  `describe_walk`,
  the reader that writes it from the argument list,
  the six small readers of a flag's value
  (`long_flag_name`,
  `is_stdin_marker`,
  `inline_value`,
  `cluster_value_is_stdin_marker`,
  `apply_ignore_change`,
  `apply_unrestricted_step`),
  and `words_ripgrep_reads`,
  which answers which words ripgrep parses given its configuration file.
  `long_flag_name` moved to `src/rg_flags.rs` on 2026-12-11,
  where the flag names live and where the configuration read asks whether a word is a flag at all
  (`command_line_stops_config`).
- `src/rg_refusal.rs`,
  new and 88 code lines,
  decides whether an `rg` run is refused and what the line says:
  `rg_refusal`,
  `rg_refusal_with_ripgrep_config`,
  and the three messages,
  for `-r`,
  for a dropped pipe and for a wide walk.
- `src/policy.rs` (394 code lines before,
  58 after) decides which tool's policy answers a run.
  It keeps `Invocation`,
  the record every rule reads,
  `refusal_for`,
  the choice by tool name,
  and the re-exports of the two moved sets of names,
  so `crate::policy::describe_walk` and `crate::policy::rg_refusal` still name what they named.

`src/lib.rs` declares the two new modules with their own docs,
and the doc of `pub mod policy` now says what that module decides.
It said "the rules that refuse `rg -r` and repository-wide unrestricted ripgrep walks",
which is no longer what the file holds.

Four other files named `src/policy.rs` for code that moved,
and each now names the file that holds it:
`src/walk_part.rs` (two mentions in its head doc),
`src/rg_flags.rs` (one),
`src/policy_tests.rs` (one),
`src/widening_flag_pair_tests.rs` (one),
and the measurement script `tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts` (one).
`src/announce.rs` names `refusal_for` in `policy.rs`,
which still holds it,
so it is unchanged.
The second-pass read of 0.2.3-alpha.3 keeps its line numbers,
which name the file as it stood at that release,
and gained one in-place note,
because the paths in it point at code that moved on 2026-12-01.

## The moved code is the same bytes

Each of the eight items moved by taking its whole range out of the base commit's file
and putting it in its new home unchanged.
`scripts/check-the-moved-bytes.ts` reads the base file out of Git
and asks,
for each range,
whether that exact text stands in the file the item moved to.
It printed `eight of eight moved verbatim, 810 of 951 lines covered`,
and its output is `keep/check-the-moved-bytes-output.txt`.
The 141 lines that are not in a moved range are the old head doc and import block
(lines 1 to 134,
rewritten into three head docs and three import blocks),
and the seven blank lines between items.

## The suite's test names, before and after

`mise run //package/search-shadow/cli:test` prints one line per test,
and the names were taken from that output with
`sed -n 's/^ *(PASS|FAIL|SKIP) \[[^]]*\] ( *[0-9]*\/[0-9]*) //p'` and `sort`.
The two lists are:

- before,
  258 lines,
  `keep/test-names-before.txt`,
- after,
  on the merged tree,
  258 lines,
  `keep/test-names-after-the-merge.txt`,
- and `diff` of the two prints nothing.

So no test was added,
removed or renamed.
The suites that name the moved code are `policy_tests` with 27 cases,
`policy_walk_tests` with 15,
and `widening_flag_pair_tests` with 3,
and they run the same names against the split files.
No test was written for this change:
it moves code and adds no behaviour,
so the rule for a behaviour change,
a control that is red before it,
has nothing to bind.

## The tasks run, and what their output named

Each of these ran in the package's own `mise` task,
in a scope of its own,
which is `systemd-run --user --scope --slice=agent-work.slice`,
with these limits:
`MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`:

- `mise run //package/search-shadow/cli:lint`,
  which is `cargo check`,
  and printed no finding,
  its last line naming the `Finished` profile as `dev` and `unoptimized + partial debuginfo`,
- `mise run //package/search-shadow/cli:lint:clippy`,
  which is `cargo clippy --release --all-targets -- --deny warnings`.
  It printed no finding,
  its last line naming the `Finished` profile as `release` and `optimized`,
  with no warning and no error,
- `mise run //package/search-shadow/cli:test`,
  which is `cargo nextest run --release`,
  and printed `Summary [   2.719s] 258 tests run: 258 passed, 0 skipped`,
  and the run before the last merge printed `Summary [   2.595s] 258 tests run: 258 passed, 0 skipped`,
  whose last two lines name
  `monochromatic-search-shadow::the_output_cap the_same_signal_to_the_tool_alone_gives_the_same_shell_code`
  and `monochromatic-search-shadow::the_output_cap a_signal_sent_to_the_search_ends_the_tool_with_it`,
- `monochromatic-lint` on every Rust file this round changed,
  on both Markdown files,
  and on the measurement script,
  each run from the worktree's root,
- `cargo fmt --check` in the package folder,
  which printed 135 diff hunks across the crate,
  none of them in `src/policy.rs`,
  and the five in the two new files,
  three in the walk reader and two in the refusal file,
  are moved lines whose length the crate's formatting has never taken,
- `pandoc --from=gfm --to=html5` on this file and on the second-pass read,
  read in the rendered text.

No task and no workflow runs `rustfmt` for this crate,
so a formatted tree is not a gate it can claim.

## What I did not verify, and why

- **The type-aware closure check (`rust/avoidable-closure`) never ran.**
  Both runs of the linter printed a finding for it,
  and each says why it could not run:

  ```text
  rust/avoidable-closure skipped package/search-shadow/cli: the toolchain selected in the library package/linter/monochromatic-lint-closure is not installed
  rust/avoidable-closure could not check this package: `cargo dylint` exited with 1
  ```

  Neither finding stands on a line this round wrote.
  The base commit's own run carries the same failure with the same words,
  so it is not this round's to clear.
  Both logs stand in `keep/mise-and-linter-failures/`.
- **`rustfmt` compliance**:
  no gate runs it,
  and the crate stands 135 hunks away from it,
  so a formatted tree is not something this change can claim.

## What I chose that the brief did not decide

- **Two flat sibling files,
  with their names re-exported through `policy`.**
  Way not taken:
  a `src/policy/` folder module,
  the shape `src/shadow_identity/` uses,
  which puts the parts one level below the file a reader opens and needs no `pub use` block.
  Taken:
  flat files,
  because every other file of this crate is flat in `src/`,
  and re-exports,
  because the repository's rule for an over-long file asks for them,
  and because they leave every caller and every test naming `crate::policy::...` as before.
  Cost:
  two `pub use` blocks of about 12 code lines in the smallest of the three files.
- **`words_ripgrep_reads` went with the walk reader,
  not with the refusal.**
  It decides which words are read,
  which is the reader's input,
  and the refusal only consumes it.
  Cost:
  `src/walk_reader.rs` stands at 265 code lines,
  35 under the bound,
  so the next addition to it has little room.
  Way not taken:
  put it in `src/rg_refusal.rs`,
  which would make that file 103 code lines and leave the reader at 250.
- **Two files,
  not three.**
  The six flag-value helpers,
  69 code lines,
  stayed beside `describe_walk` rather than becoming a file of their own,
  because nothing else reads them.
  Way not taken:
  a third file,
  which would leave three files of about 88,
  158 and 69 code lines,
  and add a `use` block to the reader.
- **The round's record is a file in the crate's `doc/`,**
  copied to the scratch `keep/`.
  Way not taken:
  `keep/` alone,
  which expires a day after the round,
  and would leave the crate's own records silent about why three files replace one.
- **A per-run `HOME` under the scratch,
  with the account's XDG folders.**
  `mise` reads the repository's secret store through the age identity at `$HOME/.config/mise/age.txt`
  and its tool state from `~/.local/share` and `~/.local/state`,
  so an empty home stops every `mise run` at `mise ERROR failed to decrypt sops file`,
  and would send `mise` looking for tools it must not install.
  Taken:
  `HOME` a folder of the run's own,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME` and `XDG_STATE_HOME` the account's,
  `CARGO_TARGET_DIR` a folder under the scratch,
  and a `PATH` written out by the command rather than inherited.
  The reading of a file is not a store a run must not read,
  and every secret is masked in what this run prints.
  The stopped run's own words are `keep/mise-and-linter-failures/mise-with-an-empty-home-and-no-account-config.log`.
- **The code-line counts come from the linter itself,**
  given a copy of the repository configuration with `"max": 1`.
  Way not taken:
  `awk` alone,
  whose comment rule is a guess at the linter's;
  it was run as a second opinion that agrees on all five files.

## What I did not run, and why

- `mise run //package/search-shadow/cli:test:container`:
  it builds an image with `pacman --sync` inside `podman build`,
  which needs the network.
  Nothing this round changed touches linking,
  the real tool's arguments or the disk priority,
  which are what that task checks.
- `:build`,
  `:package`,
  `:publish:dry-run`,
  `:publish`,
  `:release` and `:release:wait`:
  `cargo check`,
  `cargo clippy --all-targets` and `cargo nextest run --release` already built every target,
  and no release is this round's to make.
- `monochromatic-lint --fix` on the Rust files and `:format:clippy`:
  the line breaks the linter refused were rewritten by hand,
  because both commands rewrite whole files,
  and this round's diff had to stay the split alone.
- No container was made,
  no guest was started through `mvm`,
  no provider's API was called,
  no `sudo` ran,
  no `systemctl` verb touched a unit this round did not start,
  and nothing was installed,
  linked,
  enabled,
  masked,
  loaded or removed on this workstation.

## Open questions for the owner

- **`src/rg_flags.rs` is over the same bound**,
  at 321 code lines on the base commit.
  The linter reports it,
  and the file's own findings are the ten a run on the base commit's text reports as well.
  The brief said to split only `src/policy.rs`,
  so this round left it.
  It is the crate's only other over-bound file.
- **The closure check** needs a toolchain its Dylint library can build inside a capped scope.
  Nobody can say whether the three files pass `rust/avoidable-closure` until that runs.

## Nothing of this round is left running

`keep/processes-and-units-at-the-end.txt` holds the listings below,
taken at 2026-12-01T05:07:01-05:00.

- No process of the round:
  the only process whose working folder is this round's worktree is `pi`,
  which is the agent writing this record,
  and every other entry the scan printed was the shell of the scan itself.
- No `systemd-run` scope or service of the round:
  `systemctl --user --no-ask-password list-units --all --no-legend --plain 'run-*'`
  names none whose words mention this worktree or this scratch folder.
  The one unit it lists for this round is the driver's own:
  `pi-search-shadow-cli-the-policy-file-...-decide.service`,
  started to run `pi` itself,
  and it ends with the round.
- No container of the round:
  no command of this round ran `podman`.
  `podman ps --all` lists one container that is up,
  `search-shadow-remedies-2026-12-01T0430-0500`,
  which another round made half an hour before this one and which is not this round's,
  and four that have exited.
- No guest:
  `mvm` was never invoked.
- Other rounds were working on this machine throughout,
  which is what the listings show:
  several `pi-*` units and their `mise run` children belong to them.

## What the scratch folder keeps

`keep/` holds this report and what a reader of it needs to check:

- `report.md`,
  the same report this file carries,
- `test-names-before.txt` and `test-names-after-the-merge.txt`,
  the 258 test names of each run,
- `test-run-before.log`,
  `test-run-after-the-merge.log` and `test-run-after-the-last-merge.log`,
  the runs those names came from,
- `files-this-round-changed.txt`,
  the paths the branch's commits touched,
- `lint/lint-on-policy-rs-before.log`,
  the base commit's findings,
- `lint/lint-on-the-four-rust-files-after-the-split.log`,
  the findings after the last merge,
- `lint/lint-on-every-changed-rust-file-after-the-split.log`,
  the same run over every Rust file the round changed,
- `lint/lint-on-rg-flags-at-the-base-commit.log`,
  the ten findings that file carries on its own,
- `lint/lint-on-the-two-markdown-files.log`,
  the two Markdown files after the mending,
- `lint/lint-on-the-second-pass-read.log`,
  the second-pass read on its own,
- `lint/code-line-count-with-a-limit-of-one.log`,
  each file's count as the rule measures it,
- `lint/lint-task-after-the-merge.log` and `lint/clippy-task-after-the-merge.log`,
  the package's check and clippy tasks after the first merge,
- `lint/lint-task-after-the-last-merge.log` and `lint/clippy-task-after-the-last-merge.log`,
  the same two tasks after the last merge,
- `lint/lint-on-the-report.log`,
  the linter on this file,
- `mise-and-linter-failures/`,
  the two runs that could not check closures,
  one with no toolchain installed and one whose `dylint-link` found no `RUSTUP_TOOLCHAIN`,
  and the `mise` run that an empty home stopped,
- `processes-and-units-at-the-end.txt`,
  the scan for anything this round left running,
- `check-the-moved-bytes-output.txt`,
  `compare-the-two-linter-runs-output.txt` and `check-the-quotations-output.txt`,
  what the three scripts printed last,
- `scripts/check-the-moved-bytes.ts`,
  `scripts/compare-the-two-linter-runs.ts` and `scripts/check-the-quotations.ts`,
  the three scripts themselves.
