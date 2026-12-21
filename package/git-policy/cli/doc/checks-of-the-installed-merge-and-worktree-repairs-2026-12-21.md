# Checking ordinary Git merges and worktree repairs

## Incoming packages at 2026-12-21T00:34:04-05:00

Codex checked issue 7034 against merge parents and the commit service log.
The version check change in `1c2d2c2eddd` reached release `0.6.1-alpha.118`,
installed at `a2c44c30d5e`.
The service log shows `0.6.1-alpha.121` processing merge `2eac2f35948` and pushing it to `main`.
The first parent lacked the advisor packages `evidence-size` and `reviewer-prompt`.
Both kept version `0.0.1` from the incoming side.
Existing advisor versions rose in the same merge.
The service on `0.6.1-alpha.122` also pushed `5f7729000f0`,
which introduced the advisor Claude Code MCP package.
These were ordinary project merges.
Codex closed issue 7034 with the delivery and use evidence.

## Time before a link repair at 2026-12-21T00:33:46-05:00

For issue 7010 Codex read completed relink records in the main checkout's
`.git/monochromatic-git-policy-cli/work/done` and the commit service log in the runtime directory.
The interval began at 2026-12-20T00:00:00-05:00.
The log spans releases `0.6.1-alpha.121` through `0.6.1-alpha.124`.
`ask_relink` in `service_work_drain_waves_of_one_kind.rs` logs `relink_ms` at the end of a successful call.
Subtracting that duration and the record's creation time from `at_ms` estimates the delay before that call.
For retries the result includes the failed attempts.

There were 208 success lines and 279 completed records.
Codex restricted the calculation to repository paths with exactly one success line and one completed record,
leaving 95 pairs.
The other 71 completed records without a success line and the 14 failed records cannot establish a duration.
No relink was pending or claimed at inspection.

- Among 94 pairs with no retries the median delay was 20 ms,
  the 90th percentile was 84 ms and the maximum was 1,961 ms.
- The other pair had two failed attempts,
  including a pnpm lockfile check refusal.
  It took 240,113 ms to reach the successful attempt.
- The median duration of the successful repair itself across the 95 pairs was 4,844 ms.

This sample cannot show how long an add waited when no service took its record.
The dedicated test in which a service reads the wake but never claims the record passed.
The missing offline metadata and failed online retry tests for issue 7122 passed too.
The log contained no successful relink with the online fetch note.
Codex left these issues open for the affected conditions in normal use.

## Branch queries at 2026-12-21T00:38:16-05:00

The issue 7019 fix is on `main` in `60666161829`.
Codex ran the nextest controls for a push whose branch question could not start
and a deleted branch whose refs could not be read.
Both passed.
The tests check that the retry names the failed question and scratch folder and distinguishes a missing branch.
This check cites no ordinary incident under the published fix or owner sign-off.

## Checkout migration fixtures at 2026-12-21T00:41:05-05:00

Codex reran the issue 6420 controls on the local Btrfs filesystem.
The first fixture name fell outside the [Git profile's test directory rule][test-root].
The kernel audit log showed the `git` AppArmor profile denying creation of the fixture's `.git` directory.
The first run passed the real subvolume exchange but failed ten cases at `git init`.
The plain directory controls and the separate relink and branch query controls passed.

Codex set `CLI_GIT_REAL_BTRFS_ROOT` to a disposable directory matching the existing rule.
The new selection ran all eleven Btrfs tests and passed,
including actual subvolume exchange,
concurrent writes,
hard links,
named pipes and rollback.
There were no `REAL BTRFS CONTROL NOT RUN` lines.
No security profile or mount changed.
This confirms the covered cases.
It does not settle the remaining [rollback review and concurrent write windows][migration].

[test-root]: ../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#git-on-the-btrfs-test-mount-at-2026-12-12t0528330000
[migration]: ../../../../doc/audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md#issue-6420

## Recognizing add evidence in doctor at 2026-12-21T00:53:58-05:00

Codex filed issue 7139 when the installed `0.6.1-alpha.125` doctor marked the wrapper's own capture and settle files
as unrecognized during a real add.
That made the listing incomplete for unrelated slots.
The test at `7e26a5eb7f5` reproduced the refusal on `topic.claim.7.capture`.
The doctor now uses the add writer's suffixes,
validates the slot and preserves the evidence without treating it as a binding.
The listing still reports a record whose binding is missing.
Unknown files and unsafe names still mark the listing incomplete.
No cleanup or recovery decision changed.

Codex compared the installed program with a fresh `native.build` from `main` after removing the test worktree.
The installed report counted 13 records and marked 14 capture and four settle files unrecognized.
The fresh report counted 31 records and no longer marked those names unrecognized.
Both reported 1,395 claims,
the copied administration at the retained layout slot and a passing handler installation.
The fresh report named the individual records without a binding.
The 35 selected route tests,
Clippy and the repository linter passed.
The fix in `43771db6eb2` and the folder link in `a92d0ca1bd7` postdate the installed release.
This record cites no owner sign-off on the reporting change.

## Installed doctor at 2026-12-21T11:57:44-05:00

Codex verified the checksum and workflow attestation of the [published Linux archive][release126]
against the source commit reported by `native.release.wait`.
The toolchain commit `3348cb9e645` changed the Git version, Linux archive URLs and digests, and the lock digest.
The account command and root-owned handler both reported `0.6.1-alpha.126` and matched byte for byte.
The replacement kept no manual backup under the standing authorization.

Codex used the installed doctor on the working store for the retained clone in issue 7134.
It reported 1,400 claims and 49 records.
The store contained 14 capture and four settle files.
None appeared as unrecognized.
Doctor identified 11 records without a binding,
passed the handler check and reported the retained slot's copied Git directory.
The slot still had its managed lock and no destruction plan.
Codex kept the draft intact and closed [issue 7139][checked126].
This check cites no separate owner review.

[release126]: https://github.com/Aquaticats/Monochromatic/actions/runs/50849838786
[checked126]: https://github.com/Aquaticats/Monochromatic/issues/7139#issuecomment-7920108834
