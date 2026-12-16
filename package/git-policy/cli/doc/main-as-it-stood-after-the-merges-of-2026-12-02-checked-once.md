# `main` as it stood after the merges of 2026-12-02, checked once on a rented machine

Unapproved and non-final:
one Pi run made this measurement,
and the owner declares completion.
No source file of the crate changed here,
so every count below is what one run of each command gave on the commit this page names.

The merges of 2026-12-02 brought about fifteen rounds into `main` within a few hours,
by two merge owners working at once.
Each round was checked on its own branch before it merged,
and no merged tree was built.
So this page records whether `main` itself compiles,
and whether the controls this round names pass on it.

## The commit measured

The commit is `1677a20e479822656f224e4e44a3e17bab953936`,
whose commit time is `2026-12-02T19:37:09-05:00`.
The worktree this run started in printed that same commit for `HEAD` and for `origin/main` after its fetch,
and the measurement began at `2026-12-02T19:47:45-05:00`.

## What ran, and each command's exit status

Two variables named the backend and the size for every call:
`MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR=c3-16-flex`.
Each command below reached one machine,
and no file here names that machine.

- `mise run //package/git-policy/cli:native:rented:check -- <the machine>`,
  from `2026-12-02T20:04:19-05:00` to `2026-12-02T20:10:09-05:00`:
  exit 0,
  and its cargo line said the dev profile finished in `2m 04s`.
- `mise run //package/git-policy/cli:native:rented:clippy -- <the machine>`,
  from `2026-12-02T20:13:08-05:00` to `2026-12-02T20:15:48-05:00`:
  exit 0,
  and its cargo line said the same of the same profile in `1m 36s`.
- `mise run //package/git-policy/cli:format:rust -- --check`,
  from `2026-12-02T20:16:45-05:00` to `2026-12-02T20:16:54-05:00`:
  exit 0,
  and it printed its own task line and `cargo fmt --check` and nothing else.

Every time above is `date --iso-8601=seconds` around the call.
The machine read its own highest memory in use from `/proc/meminfo` as 5,810 MiB during the check,
and 6,075 MiB during clippy.

## The tests, counted per filter

Each test call ran the library target alone,
as `cargo nextest run --locked --offline --lib --features test-only-switches` with one filter word after the machine's name.
Every log names the tests it started,
so a reader can see which ones ran,
and every summary line adds up to a library target of 12,235 tests.

- `source_guard`,
  from `2026-12-02T20:18:58-05:00` to `2026-12-02T20:22:45-05:00`:
  271 tests run,
  271 passed,
  0 failed,
  11,964 skipped,
  exit 0.
- `worktree_clone_forced_removal`,
  from `2026-12-02T20:25:34-05:00` to `2026-12-02T20:26:45-05:00`:
  339 run,
  339 passed,
  0 failed,
  11,896 skipped,
  exit 0.
- `worktree_clone_removal_proof_and_plan`,
  from `2026-12-02T20:29:52-05:00` to `2026-12-02T20:31:09-05:00`:
  287 run,
  287 passed,
  0 failed,
  11,948 skipped,
  exit 0.
- `lock`,
  from `2026-12-02T20:34:03-05:00` to `2026-12-02T20:35:33-05:00`:
  885 run,
  885 passed,
  0 failed,
  11,350 skipped,
  exit 0.

The word `lock` is nextest's substring filter and not the module path.
That run reached 33 modules,
among them `lock`,
`landing`,
`service`,
`commit`,
`worktree_clone_managed_lock` and `source_guard`,
because the letters `lock` stand inside words such as `blocking` and `unlocked`.
So the run is broader than the lock module and narrower than the whole library,
which is what the brief's filter word asks for.

## The failures

There are none.
No log holds a `FAIL` line,
and every summary line above reads `0 failed`.
So there is no failing test to name,
no assertion's own words to copy,
and no merge of the day to attribute a failure to.

The check,
the clippy and the format check ended 0 as well,
and clippy was given the crate's own `-D warnings`,
so a warning anywhere in the targets it reads would have failed it.

## What was not run

- The whole library,
  which this tree's own summaries put at 12,235 tests:
  the measurement is the four filters the brief names,
  run once each,
  and no run without a filter was made.
- The executable's own target,
  `native:rented:test:binary`,
  and with it the eight controls that ask for a ZFS fixture root and the four that ask a real SSH question of a throwaway `sshd`.
- Any guest:
  none was made for this round,
  so no arm that needs a file-backed pool ran.
- The two walk controls and the ZFS control that the package's guide runs on this workstation,
  `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind` and the
  `worktree_clone_forced_removal::taskless_namespace_walk::tests` pair:
  this crate compiles nothing on the workstation,
  and the recipe's own image boots a kernel that answers no namespace id,
  so the walk's id control would print `CONTROL NOT RUN` there rather than passing.
- The repository's linter over the crate:
  it ran on this page alone.

## What each later merge of `main` brought

Six rounds merged into `main` after the commit measured,
four of them rounds of this crate,
and four `git merge origin/main` calls carried them and the commits beside them into this branch,
each ending 0:

- `b2d3620cad` (`2026-12-02T21:00:19-05:00`),
  36 files,
  33 of them in this crate.
  `531cdf880e` (`2026-12-02T20:16:18-05:00`),
  the round on issues 6406 and 6403,
  brought `README.md`,
  `SPEC.md`,
  the `lfs` and `push` modules and one file of the executable's target tests.
  `906984403c` (`2026-12-02T20:38:47-05:00`),
  round E1 of the unmount build plan,
  brought 26 files,
  most under `src/native/worktree_clone_forced_removal`,
  among them `the_stops_the_act_makes.rs` and a test file of 1,076 lines beside it.
- `2b230c876d` (`2026-12-02T21:11:02-05:00`),
  39 files,
  none of this crate:
  `45152af77e` (`2026-12-02T21:10:52-05:00`),
  the subagent driver's round on issue 6893,
  and three documentation commits.
- `f5ca238436` (`2026-12-02T22:36:24-05:00`),
  45 files,
  ten of this crate:
  `a11a98677c` (`2026-12-02T22:22:55-05:00`),
  the round on issue 6790,
  changed `README.md`,
  `SPEC.md`,
  the two `binary` test files and the `command` and `policy` modules;
  the rest is documentation,
  a plugin and image files.
- `8a8f5462be` (`2026-12-02T22:52:27-05:00`),
  50 files,
  four of this crate:
  `096f5f9524` (`2026-12-02T22:46:46-05:00`),
  the stat-data round,
  changed `SPEC.md` and three files of the `index` module;
  the rest is a cargo-shadow round,
  documentation,
  a plugin and image files.

So the counts above are of `1677a20e47`,
and the crate in the tree this page is committed on is not the crate they were measured on.
Nothing was re-run:
the measurement is one run of each command on the commit it names.

One record on `main` bears on that gap.
`doc/handover/cli-git-rust-implementation.md` says this in `54b3434c1c` (`2026-12-02T22:26:24-05:00`):

> Three tests of `source_guard` are red on `main`

and it names `906984403c` as the merge that brought them:
two printed commands without the end-of-options mark,
a blocking sleep on the runtime,
and three test waits with no deadline.
This page's `source_guard` run is on `1677a20e47`,
which is before `906984403c`,
so its 271 of 271 passing says nothing about those three.
No run here repeats it:
the measurement is one run of each command.
