# The measurements the report and the briefs rest on

Unapproved and non-final.
Taken by the survey round `survey-briefs-for-lift-the-git-free-half-of-the-wrapper-s-test-folders-as-a-library-split-round-10-of-2026-12-07-night`
on 2026-12-07 and 2026-12-08,
from `main` as its worktree held it (`c6f34e4d0d`),
read only:
no repository file was changed,
nothing was built,
no test ran,
and no guest or container was started.
Every command below is typed from the worktree's root unless it says otherwise.

## The split command's line for round 10, and the line for round 5

Not run by this round (the round runs no `mise` task).
Both lines are quoted from the page that records the command's output:

- `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
  "What the command answered",
  at 2026-12-07T21:36:40-05:00:

  ```text
  round 5 split-libraries-stand-alone: not done (read 260 library files; 320 paths in library files name the program, 0 name a library the order puts below their own, and 3 cannot be placed; 196 name a library the order puts above their own, which the plan lets a library use; first: ...)
  round 10 split-test-folders-library: not done (read 1 entry; no manifest stands at package/disposable-test-folders/core-rust/Cargo.toml)
  ```

## 218 paths in 45 files: the test half of the round-5 count

The list is kept in the repository:

```sh
# from the worktree's root
python3 -I - <<'EOF'
import json, collections
d = json.load(open('package/git-policy/cli/doc/'
    'the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-'
    'every-path-the-split-command-counts-for-round-5.json'))
test = [x for x in d['program'] if x['test']]
by = collections.Counter(x['user'] for x in test)
print(len(test), 'paths in', len({x['file'] for x in test}), 'files', dict(by))
EOF
```

prints:

```text
218 paths in 45 files {'starting-and-watching-programs': 141, 'fix-packages-after-copying-a-folder': 59,
'parallel-work-within-a-budget': 14, 'dependent-version-bump-check': 4}
```

The per-file counts each brief states are the same script grouped by `(user, file)`;
the files count 28,
9,
5 and 3 in that order.

## The 32 files the decided rows place in the test-folders library, and the 8 sidecars

```sh
# from the worktree's root
python3 -I - <<'EOF'
import json, collections
rows = json.load(open('package/git-policy/cli/layout-placement/decided/native__testing.json'))
print(len(rows), 'rows')
print(collections.Counter(v['crate'] for v in rows.values()))
print(sum(1 for v in rows.values() if v['crate'] == 'disposable-test-folders'), 'in the test-folders library')
EOF
```

prints `65 rows`,
`Counter({'disposable-test-folders': 32, 'cli': 27,
'starting-and-watching-programs': 3, 'parallel-work-within-a-budget': 2, 'text-time-and-log-line-formats': 1})`,
and `32 in the test-folders library`.

The folder holds 84 `.rs` files (`ls package/git-policy/cli/src/native/testing/*.rs | wc --lines`),
and the 19 files with no row are 18 sidecars plus `mod.rs` plus one release file,
`fixture_root_taking_any_name_of_unit_tests.rs`,
which no rule places either:

```sh
python3 -I - <<'EOF'
import json, os
d = json.load(open('package/git-policy/cli/layout-placement/decided/native__testing.json'))
folder = 'package/git-policy/cli/src/native/testing'
print(len([f for f in os.listdir(folder) if f.endswith('.rs')]))
print(sorted(set('native/testing/' + f for f in os.listdir(folder) if f.endswith('.rs')) - set(d)))
EOF
```

prints 84 and the 19 names.

The library's own set is 40 files:
the 32 the rows place there,
and the 8 sidecars that follow a subject of those 32
(`a_printed_command_and_its_words_tests.rs`,
`a_writer_a_nested_namespace_gives_its_number_tests.rs`,
`fixture_repository_copy_tests.rs`,
`no_threads_child_test_support_tests.rs`,
`pid_namespace_controls_that_ran_elsewhere_tests.rs`,
`run_progress_tests.rs`,
`strace_the_controls_run_under_tests.rs`,
`text_without_the_paths_a_fixture_chose_tests.rs`).
`run_progress_readers.rs`,
`run_progress_one_look.rs` and `run_progress_watchdog.rs` are `#[path]` siblings of the
library's `run_progress.rs` and the rows place them in `starting-and-watching-programs`,
not here.

## The 15 `#[path]` lines in the program that include a library file

```sh
rg --line-number '#\[path[^]]*testing/' package/git-policy/cli/src
```

prints 18 lines,
of which 15 name a file of the 40:
10 in `src/native/binary/binary_tests.rs`,
2 in `src/native/binary/binary_support_fixture_directories.rs`,
1 in `src/native/binary/binary_support_fixture_service.rs`
and 2 in `src/native/candidate/candidate_consumer_tests.rs`.
The other three are `src/native/binary/binary_tests.rs` lines that include three files of the program
(`the_unit_files_an_earlier_release_left.rs`,
`the_destruction_plan_a_control_plants.rs`,
`real_git_lfs_the_run_requires.rs`),
which stay where they are.

## The 10 lines in 6 library files that name a program file

The log is `uses-in-the-37-library-files-that-name-the-program-2026-12-07.txt` beside this file,
and the command that wrote it ran over the 40 files by name:

```sh
rg -n 'crate::(process|push|worktree|invocation|service|transaction|commit|lfs|lock|foundation)::|crate::testing::(test_support\b|fixture_support_shared_by_both_test_targets|fixture_notice_sinks|runtime_directory_folders|fixture_environment_naming_a_cache_place|fixture_repository_makers|fixture_git_commands|test_support_dead_copy_owner)|super::test_support\b' <the 40 files>
```

prints 10 lines in 6 files:
`run_progress_tests.rs` 4,
`a_printed_command_and_its_words_tests.rs` 3,
`fixture_repository_copy_tests.rs` 1,
`helper_process_test_support.rs` 1,
`strace_the_controls_run_under_tests.rs` 1.
Four of them are `crate::` paths the split command counts;
six are `super::` paths it does not read.

## The reading that finds more than the command, and what it cannot be used for

The measurement page's own `scan.py` was extracted from
`package/git-policy/cli/doc/the-uses-that-keep-the-wrappers-libraries-from-standing-alone-measured-2026-12-07-the-scripts-behind-every-count.txt`
and run in a capped scope:

```sh
systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=2G --property=CPUQuota=200% \
  --property=TasksMax=256 --property=IOWeight=1 --property=RuntimeMaxSec=600 --expand-environment=no \
  -- python3 -I scan.py . scan-2026-12-07-survey-round-10.json
```

printed `files 4552 placed 4096 uses 43448 unresolved kinds 420`,
and grouping its `uses` by the crates of both ends gives 382 uses of a program file by a library file,
254 of them in files whose name looks like a test's.
That reading is NOT the command's:
`scan.py` takes its file-by-file rows from the planning page's table
(`cli-git-source-layout-target-tree-files.md`) and not from `doc/planning/cli-git-source-layout-groups.json`,
so it reads `native/worktree/shell_quote.rs` in `text-time-and-log-line-formats` where the planning data says
`fix-packages-after-copying-a-folder`.
Its counts are used here only for relations the command cannot see at all
(a `super::` path,
and a sidecar of a subject that only a decided row places).

## The command's blind spots, measured

A sidecar whose subject has a decided row and no planning row is placed by nothing:
`placementIn` reads the planning rows,
then the split rule over the planning rows,
then the one-target folder rule,
then `decided/` by the file's own path,
and a sidecar has no row of its own.
`run_progress_tests.rs` and `a_printed_command_and_its_words_tests.rs` are such files,
so the round-5 line counts none of their uses;
the 10 lines above hold 6 of that kind.

## What this round ran, and what it did not

- Ran:
  `python3` over the repository's own JSON files and over the round-5 path list,
  `rg`,
  `ls`,
  `git log`,
  and the measurement page's `scan.py` once,
  in the capped scope above.
- Did not run:
  any `mise` task,
  `cargo`,
  a test,
  a container,
  a guest,
  the wrapper,
  the split command.
- No file of the repository was written and nothing was committed.
- No process,
  unit,
  container or guest of this round is left:
  the only process it started was each command above,
  and the `systemd-run` scope ended with it.
