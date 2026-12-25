# What the wrapper's alpha releases and their rented gates measured

**Written by Claude**,
unapproved and non-final,
from the handover page's release records of 2026-12-23 to 2026-12-25.

## Releases and gates

- Release `0.6.1-alpha.136` carries the fixes for issues 7217,
  7218,
  7227 and 7242.
  A whole rented run of that shipped code passed all 14,641 tests,
  Clippy and the type check.
  The `checks` call passed on a fresh machine on 2026-12-23T00:35:46-05:00:
  the type check and every test of `cli.container-tests`,
  `cli.e2e` and `cli.mutation`.
  A full check of `3909b2ee04a` passed every part on 2026-12-23.
- The gate of 2026-12-23T22:50-05:00 found eight red tests,
  all faults of tests and none of the wrapper;
  they were repaired and seen green under the gate's conditions before the release.
- Release `0.6.1-alpha.139` was installed on 2026-12-24T00:23-05:00.
- Release `0.6.1-alpha.141` was installed on 2026-12-24T10:12-05:00.
  Its gate `rg-r22` was green with Git 2.98.0 in every part:
  15,140 tests of the wrapper,
  671 end to end,
  3,293 of the containers and 62 of the mutation package.
  It was the first gate on two machines and took 33.6 minutes,
  where `rg-r19` took 43.0 on one and the gate of `0.6.1-alpha.140` took 47.6.
  It closed issues 7256,
  7259,
  7269,
  7270 and 7274;
  7273 followed at 10:46.
- Release `0.6.1-alpha.142` was installed on 2026-12-24T16:19-05:00.
  Its gate `rg-r24` was green with Git 2.98.0:
  15,223 tests of the wrapper,
  671 end to end,
  3,329 of the containers and 62 of the mutation package.
  The whole `zfs_add_guest` suite passed on a machine of its own.
  In real use a restarted add took 133.6 s (issue 7264),
  where `0.6.1-alpha.141` took 352 to 812;
  an add that did not start again took 38 to 75 s in that quarter of an hour.
- Release `0.6.1-alpha.143` was installed on 2026-12-25T00:38-05:00.
  It was published from a branch at its own release commit,
  because other wrapper code landed on `main` while its publish job waited for a machine at GitHub.
  A restarted add (issue 7264) reads the change times of its first clone instead of comparing both trees:
  13 to 60 s on this computer's pool,
  where the comparison and its watch took 350.
  ZFS frees files that were removed while open when it mounts a clone and counts that as written,
  which is why the repair of `0.6.1-alpha.139` did not take effect.
  A snapshot of a throwaway clone goes with it,
  and a second clone that will not go no longer ends the add.
- On `main` for the release after alpha.143,
  with 15,161 tests of the wrapper green:
  `container_process_fixture_cases_match` failed now and then because the kernel shows
  the starter's command line for a moment after a start (12 of 4,000 starts in a probe);
  it waits for the helper's own line now.
  `dependency_stubs_alone_let_cargo_check_the_crate` failed once after 60 s
  because its nested `cargo check` waited for a build folder another build had locked;
  it builds in its own scratch now.
- The rehearsal of the gate `rg-r23` ended at 13:33 after 30.4 minutes:
  15,199 of 15,201 tests of the wrapper passed,
  and all other packages.
  The two red ones deleted the `.git` of a repository that held nothing else;
  their repository holds a file now.
  The program built here was copied in 15 s.
- With alpha.144 on 2026-12-25,
  42 of 82 worktrees carry a rule file whose line swallows the next
  (issue 7295).

## What the gate spent before its first stage

- `rg-r22` spent 11 min 26 s before its first stage:
  the build of the call here 66 s,
  listing machines 74 s,
  the machine 44 s,
  its preparation 155 s,
  the checkout 100 s,
  `pnpm install` 58 s,
  crates 23 s,
  and its own program 154 s.
  The preparation installed nothing but Rust,
  which was a day behind the lock in the stored image;
  what the 155 s were spent on is not known,
  because the log lines arrive in batches.
- With the steps beside each other the first stage began after 9 min 10 s in `rg-r23`:
  what runs on the machine takes 51 s for the preparation and the commit
  and 23 s for the crates and `pnpm install`;
  most of the rest is spent on calls to it.
- A listing took 3 to 7 s since 11:39,
  and a create reads the machine types from an answer kept for a day.
- A call to a machine at Google takes as long as its command since 2026-12-24T18:22-05:00,
  where it took 12 to 16 s before.
  The gate makes about a dozen before its first stage.
