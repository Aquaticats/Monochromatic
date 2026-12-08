# The commands behind every number in `report.md`

Written by the survey round `survey-briefs-for-rewrite-the-wrapper-s-byte-tests-after-the-folder-move-split-round-8-of-2026-12-07-late`,
2026-12-07 late.
Unapproved and non-final.
Every command ran in the worktree
`/home/user/Monochromatic/.claude/worktrees/pi-survey-briefs-for-rewrite-the-wrapper-s-byte-tests-after-the-folder-move-split-round-8-of-2026-12-07-late`,
whose `HEAD` is `60fc83b308` and whose `origin/main` is `d600dd5225`.

## The sites of debt ledger item 12

The eight names the ledger lists (`package/git-policy/cli/doc/debt-ledger-2026-11-25.md:1484` to `:1505`):

```sh
cd <worktree>/package/git-policy/cli
rg --line-number --no-heading -g '*.rs' \
  'fn (is_nul_byte|is_nul|is_line_feed_byte|is_newline|is_line_feed|is_slash|is_space_byte|is_space)\b' src | wc -l
```

answers `104`,
and the same command with `cut -d: -f1 | sort -u | wc -l` answers `81`.

A script of mine (python3,
`-I`,
no network) read every `*.rs` under `src/`,
found each definition of those eight names with its argument type and its body,
and wrote one row per site to `byte-test-sites-on-main-2026-12-07.tsv` in this folder
(path,
line,
name,
argument type,
body).
Its counts:

- bodies:
  `*byte == 0` 43,
  `*byte == b'\n'` 32,
  `*byte == b' '` 16,
  `*byte == b'/'` 10 (101 in all),
  then `*byte == b'\0'` 1 (`src/native/repo_read/repo_read_main_worktree.rs:77`),
  `matches!(byte, b' ' | b'\t' | b'\n' | b'\r')` 1 (`src/native/invocation/alias_value.rs:140`,
  which takes `u8` by value),
  and `character == '/'` 1 (`src/native/config/config_rules_file.rs:105`,
  which takes a `char`);
- by name:
  `is_nul_byte` 29,
  `is_nul` 15,
  `is_line_feed_byte` 14,
  `is_newline` 11,
  `is_slash` 11,
  `is_space` 10,
  `is_space_byte` 7,
  `is_line_feed` 7;
- the argument type is `&u8` at 102 sites,
  `u8` at 1 (`alias_value.rs`) and `char` at 1 (`config_rules_file.rs`);
- 80 of the 81 files are release files;
  one is a test sidecar
  (`src/native/candidate/candidate_prediction_tests.rs`,
  1 site);
- the same script walked back over the contiguous `///` lines above each definition:
  the 104 sites' own TSDoc blocks plus their bodies are 946 lines,
  and 49 of the 104 blocks carry a `In TS you'd write` line.

The wider family,
measured with a narrower script that took any `fn` with a `&u8`,
`u8` or `char` argument,
a `-> bool` and a one-line `return <x> == <byte or char literal>` body:

```sh
cd <worktree>/package/git-policy/cli && rg --line-number -g '*.rs' 'fn is_[a-z_]+\([a-z]+: (&u8|u8|char)\) -> bool' src | wc -l
```

and a script of the same shape answers 174 definitions in 120 files under 44 names,
of which the ledger's eight names are 104.

The published ones:

```sh
cd <worktree>/package/git-policy/cli
grep -n 'is_slash' src/native/source_guard/items_nameable_from_outside_release.txt
wc -l src/native/source_guard/items_nameable_from_outside_release.txt
```

answer `3265:index::index_byte_search fn is_slash`,
`8886:worktree::worktree_add_plan_path_questions fn is_slash`,
and `13678` lines.

## The linter's own count of the files over `rust/max-lines`

`keep/lint-crate-src-2026-12-07T2055.jsonl` is the whole output,
written once,
of:

```sh
cd <worktree>
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=8G --property=CPUQuota=200% --property=TasksMax=1024 \
  --property=IOWeight=1 --property=RuntimeMaxSec=900 --expand-environment=no -- \
  /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint \
  --config monochromatic-lint.config.jsonc 'package/git-policy/cli/src/**/*.rs'
```

exit `2`,
19,294 findings by my count of its JSON lines
(19,233 `markdown/semantic-line-breaks-at-no-boundary` warnings,
45 `rust/folder-uses-links`,
14 `rust/max-lines`,
1 `rust/file-order-in-folder`,
1 `core/processing-failure`).
The 14 `rust/max-lines` findings,
by message:

- `native/health/doctor.rs` 392 code lines
- `native/health/doctor_filesystem.rs` 337
- `native/invocation/entry.rs` 653
- `native/invocation/entry_forward_action_planning.rs` 365
- `native/invocation/global_arguments.rs` 305
- `native/invocation/management.rs` 549
- `native/invocation/management_arguments.rs` 310
- `native/invocation/management_service_settle_earlier_batches.rs` 355
- `native/invocation/real_git.rs` 308
- `native/invocation/started_as_git.rs` 343
- `native/invocation/wrapped_command.rs` 371
- `native/invocation/wrapped_command_notices_snapshots_and_manual_push.rs` 490
- `native/worktree/mod.rs` 367
- `native/worktree_clone_forced_removal/mod.rs` 312

None of those 14 paths is one of the 81 site files
(`comm -12` of the two sorted lists prints nothing;
the lists are this file's `byte-test-files-81.txt` and the 14 paths above).

The `core/processing-failure` finding,
word for word from the log:
`rust/avoidable-closure could not check this package: cargo dylint exited with 1.`
and the end of cargo's messages it prints is `error: could not compile `dylint_linting` (lib)`
with `error[E0603]` on `rustc_session::config::ErrorOutputType`.
The linter itself started that `cargo dylint`;
no `cargo` of mine ran.

## What the rounds running now share with the 81 site files

The list of running rounds,
and each one's prompt:

```sh
systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend
```

11 such units at 2026-12-07T20:52-05:00.
Each round's own branch was asked for the site files it changes:

```sh
cd <worktree>
git diff --name-only origin/main...<branch> -- $(cat keep/byte-test-files-81.txt) | wc -l
git diff --name-only origin/main...<branch> | wc -l
```

- `refactor/git-policy-cli-every-use-names-the-module-that-defines-a-name-and-no-file-outside-an-index-reexports-one`:
  55 of the 81,
  1,839 files in the branch (its five commits are `bcabe85275`,
  `ecbcaf9784`,
  `2f74e17c9d`,
  `9a75389bd1` and `c543dbbffe`;
  their own name lists hold 433,
  870,
  490,
  448 and 317 entries);
- `refactor/git-policy-cli-the-policy-folder-is-gone-and-its-modules-stand-in-the-folders-the-placement-data-names`:
  11 of the 81,
  370 files in the branch;
- `refactor/git-policy-cli-the-first-source-folder-of-step-7-is-the-zfs-kernel-gate-and-five-allow-list-lines-are-gone`:
  0 of the 81,
  58 files;
- `feat/git-policy-cli-a-forced-removal-writes-the-caller-and-force-properties-before-its-intent`:
  0 of the 81,
  27 files;
- `fix/git-policy-cli-a-correcting-commit-stages-each-corrected-entry-once`:
  0 of the 81,
  39 files;
- `fix/git-policy-cli-issue-6733-the-step-22-driver-reads-a-guest-log-through-the-route-its-backend-allows`:
  0 of the 81,
  8 files;
- `fix/git-policy-cli-the-forced-acts-guest-arm-and-the-acts-stop-agree-on-the-stops-words`:
  0 of the 81,
  5 files.

The one walk over the remote refs that touches the 81 paths:

```sh
cd <worktree>
git log --remotes --not origin/main --format='%h %D %s' -- $(cat keep/byte-test-files-81.txt)
```

lists the re-export round's five commits and the policy round's two
(`41a0339170`,
`935115c299`) and no commit of any branch that rewrites a byte predicate.

## The placement of a new file in `foundation/`

```sh
cd <worktree>
ls package/git-policy/cli/src/native/foundation/*.rs | wc -l
ls package/git-policy/cli/layout-placement/decided/
```

answer 165 `.rs` files and nine JSON files,
of which none is `native__foundation.json`.

A script of mine read `doc/planning/cli-git-source-layout-groups.json`,
key `after_the_reformat`:

- `folder_placement["native/foundation"]` gives ten targets
  (`parallel-work-within-a-budget/running_independent_jobs_side_by_side`,
  `safe-file-saving/saving_files_so_a_crash_leaves_no_half_file`,
  `text-time-and-log-line-formats/lines_printed_for_the_person`,
  `text-time-and-log-line-formats/text_time_and_records_written_like_javascript`,
  `cli/moving_kept_files_to_the_new_names`,
  `cli/names_this_release_and_the_one_before`,
  `cli/the_settings_file_cli_git_config_jsonc`,
  `cli/finding_the_git_folders`,
  `cli/stopping_the_program_at_a_named_step_for_tests`,
  `cli/the_words_meant_for_this_wrapper`);
- the 81 site files stand in 26 source folders,
  whose `folder_placement` entries name 90 distinct target folders and library crates;
- 63 of the 81 have a `placements` row of their own (61 crate `cli`,
  1 `linux-file-and-disk-calls`,
  1 `safe-file-saving`),
  and 18 are placed by the split-from rule or the one-target-folder rule.

The libraries and what each depends on is the "Depends on crates:"
line of each block of `doc/planning/cli-git-source-layout-target-tree-files.md`
(read with a script that pairs each `### ` heading with its `Depends on crates:` lines):
`dependent-version-bump-check` none (`:56`),
`parallel-work-within-a-budget` none (`:98`),
`text-time-and-log-line-formats` none (`:165`),
`safe-file-saving` text-time (`:216`),
`starting-and-watching-programs` text-time (`:271`),
`fix-packages-after-copying-a-folder` parallel,
safe-file-saving,
starting-and-watching-programs,
text-time (`:392`),
`linux-file-and-disk-calls` text-time (`:452`),
`talking-to-the-systemd-user-manager` none (`:507`),
and the program crate depends on most of them (`:527`).

## The state round 7 has reached

```sh
cd <worktree>
ls -d package/git-policy/cli/src/native | cat
ls package/git-policy/cli/src/native | wc -l
ls -d package/git-policy/cli/src/native/the_dataset_the_checkout_sits_on
```

answer:
69 entries directly under `src/native/` (67 source folders plus `lib.rs` and `main.rs`),
and the target folder this round's own demo move names does not exist.
