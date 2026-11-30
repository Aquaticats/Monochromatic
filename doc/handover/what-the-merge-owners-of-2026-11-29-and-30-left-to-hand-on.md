# What the merge owners of 2026-11-29 and 30 left to hand on

Unapproved and non-final;
the owner declares completion.

From 2026-11-29T19:55-05:00 to 2026-11-30T04:22-05:00 seven merge owners merged ten rounds each into `main` and kept one digest of what they read.
Each owner ended its stretch with the things it found and could not act on:
work ready to hand to a new round,
findings another round's report named as not its task,
red checks that are not the round's,
records that need an index entry,
and choices that are the owner's.
This page goes through those items once and leaves each in one of four states:
done on `main`,
covered by an open issue,
filed as a new issue,
or the owner's to decide.

## What this page rests on

The digest is `~/temp/agent/merge-owner-digest-2026-11-29/keep/digest.md`,
5,829 lines,
under the run's scratch folder,
which expires a day after its last change.
The line numbers below are that file's,
read on 2026-11-30;
when the scratch is gone,
the numbers point nowhere and the item's words in this page are the record.

Every fact about `main` in this page was checked against it on 2026-11-30 at `059db1f982` (`git log -1 --format=%cI origin/main` read `2026-11-30T04:21:27-05:00`,
the tenth merge).
Checks that ran a program were run in their own `systemd-run --user --scope --slice=agent-work.slice` with a memory cap,
a CPU quota and a runtime bound,
and the command is named beside its result.
Checks that only read files name the path and the line.
A fact that rests on a round's report alone says so.

Issues were found by two searches for each item:
a `gh issue list --state open --search <terms>` with the item's symptom and file names,
and a sweep of the titles of all 5,122 open issues (`gh issue list --state open --limit 6000 --json number,createdAt,title`),
grepped for the same terms.
The terms are named with each item.

## How many items there were

Eighty-seven.
They came from the head of each owner's list of what it left:
the section "Open items across the six merges" (digest lines 150 to 215),
each stretch's closing "Ready to hand to a new round,
from this stretch" list (lines 1726 to 1737,
2383 to 2410,
3610 to 3630,
4074 to 4084,
4744 to 4760,
5572 to 5584,
5783 to 5792),
each stretch's "Standing" section (lines 416 to 425,
866 to 893,
1687 to 1725,
2326 to 2382,
3557 to 3609,
4712 to 4743,
5539 to 5571,
5753 to 5791,
5818 to 5829),
and the per-round bullets those lists point back to:
every paragraph in the digest matching "ready to hand",
"ready to route",
"to route",
"for the coordinating session",
"not its task" or "for the owner",
read with its continuation lines (159 such paragraphs).
Duplicates across stretches are one item here,
and the item names every line where the digest states it.

## Done on `main`

1.  The container ledger's missing entry for `package/firewall/ivpn-ipv6-rule-repair/mise.toml`.
    Digest lines 262,
    559,
    735 and 890.
    Done at `948f654919` (2026-11-29T20:26:05-05:00,
    an ancestor of `main`):
    `package/container-limit/core/src/container-start-sites.unit.test.ts:138` now lists that path,
    checked with `rg -n 'ivpn-ipv6-rule-repair' package/container-limit/`.

2.  The libndp install.
    Digest lines 1406,
    1739 and 2403.
    Done,
    and the digest already called the item stale at line 2403:
    `7e151b6e73` (2026-11-29T22:09:40-05:00) records `libndp 1.9-1.2 with the address family set is installed, checked before and after, and NetworkManager not restarted`,
    and `af5673fa8d` says the same in the handover;
    both are on `main` (`git log` on the two hashes).

3.  The dylint error column,
    `794:59` or `794:66`.
    Digest lines 1201,
    1726 and 3610.
    Done:
    `package/linter/monochromatic-lint/doc/dylint-built-from-upstreams-merged-fix-measured-2026-11-29/README.md:57` and `:235` both read `794:66`,
    and `rg -n '794:59' doc/ package/` prints nothing.

4.  The `21 of the 23` count in `doc/troubleshooting/typescript.md`.
    Digest lines 364,
    460 and 890.
    Done at `6711975b2e` (2026-11-29T23:09:31-05:00),
    read with `git blame -L 1454,1459` on that file:
    line 1457 now reads `None of the 23 is left to the caller now:` and the paragraph says the rounds declared it for the other 21.

5.  The linter's test image starting from a Debian base,
    the code half.
    Digest lines 3753,
    3775 and 4074.
    Done at `49df95b5cd` (2026-11-29T19:44:32-05:00):
    `package/linter/monochromatic-lint/test.Containerfile:19` is `ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest` and `:20` is `FROM ${CACHYOS_IMAGE}`.
    The planning page that still lists it is item 34.

6.  The 6319 real-child control round resumed to merge `main`,
    then merged.
    Digest lines 1726 and 2383.
    Done:
    `f1dc7a3d0e` (2026-11-30T02:06:06-05:00),
    a merge of `fix/pi-shared-subagent-driver-the-real-child-control-of-work-outliving-the-turn-holds-in-the-whole-...`.

7.  The model-selection eight-packages round resumed to merge `main`,
    then merged.
    Digest lines 460 and 2383.
    Done:
    `3e543ecb7d` (2026-11-30T02:04:20-05:00).

8.  The forced-act round 5 round resumed to merge `main`,
    then merged.
    Digest lines 1471 and 2383.
    Done:
    `dd13bfda0e` (2026-11-30T02:07:18-05:00).

9.  The detached-child round resumed from its own session,
    then merged.
    Digest lines 3903 and 2383.
    Done:
    `a5a7852e1a` (2026-11-30T03:05:31-05:00),
    the merge of the alpha.57 four-lows branch the detached child's work rode in.

10. The nine rounds merged after the 04:05 note,
    including the round that stops a run from powering the machine off,
    and the two resumed at 03:35.
    Digest lines 4744,
    5545,
    5572 and 5783.
    Done:
    the merge commits are `6afc306da3` (power-off round),
    `f94189acd3`,
    `1e832f613c`,
    `facb71183d`,
    `ea2cd386d2`,
    `813a3f71c8`,
    `63ebd95fb3`,
    `c583988880` and `d9960a0ab2`,
    each named in the digest's own seventh-stretch section at lines 5753 to 5791.

11. The 3.7 GB disk image counted as ignored state to copy into every worktree.
    Digest lines 3958,
    4074 and 4309.
    Done at `059db1f982` (2026-11-30T04:21:27-05:00),
    the tenth merge:
    `package/git-policy/cli/src/native/worktree_copying/worktree_copy_other_file_systems.rs` exists and leaves out whole any entry whose file system differs from the walked root's,
    which the round's report says is what keeps `package/vm-builder/cli/output` from being walked.

12. A worktree's record not saying whether its ignored-state copy ended or was cut off.
    Digest lines 4074 and 4309.
    Done at the same merge `059db1f982`,
    which added the `ended=1` record the digest's entry for it describes;
    the module names are `worktree_copy_manifest.rs` and `worktree_copy_notices.rs`,
    both present.

13. The masking of the refused guest rounds' evidence.
    Digest line 5572,
    whose first bullet asks for the rounds `to mask what their entries name`.
    Done:
    each of those rounds was merged under the coordinating session's corrected ruling and a fresh scan,
    and the digest's section at lines 5753 to 5791 gives the counts it asks for (labels found,
    each of a destroyed machine,
    live machines named 0) and records that the refused list is empty.

## An open issue covers it

14. `package/electron-infra/core`'s two `prefer-readonly-parameter-type` errors.
    Digest lines 455 and 2545.
    Issue 4965.
    Searched `gh issue list --state open --search 'prefer-readonly-parameter-type electron-infra'` and `--search 'wayland-state lint:oxlint'`;
    the sweep's terms were `prefer-readonly` and `wayland-state`.
    Measured here:
    `mise run //package/electron-infra/core:lint:oxlint` prints `Found 0 warnings and 2 errors.` at `package/electron-infra/core/src/wayland-state.ts:176:3` and `:185:42`,
    so the issue's line numbers have moved;
    a comment with that measurement was posted on 2026-11-30.

15. The `prefer-readonly-parameter-type` plugin crashing partway through a lint run.
    Digest lines 842,
    2804,
    4029 and 4336.
    Issue 6268.
    Searched `--search 'prefer-readonly-parameter-type panics semantic evidence'` and `--search 'readonly-parameter plugin crash oxlint'`;
    the sweep's terms were `prefer-readonly` and `sync-API`.
    Seen here:
    `mise run //package/pi-shared/subagent-driver:lint:oxlint` prints a stack from `package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/typescript-sync-adapter.ts:357` in `openSemanticFileUnclassified`.

16. The Git wrapper package's `lint:oxlint` red on `main` (74 errors and 21 warnings when the digest measured it).
    Digest lines 156,
    559 and 842.
    Issue 6584,
    which is about nothing running the task on `main` and it being red unnoticed;
    the red itself is the same debt.
    Searched `--search 'git-policy-cli oxlint red main'` and `--search 'oxlint 74 errors wrapper'`;
    the sweep's terms were `oxlint` and `git-policy-cli`.

17. `package/mvm/cli` and `package/mcp/mvm`'s `lint:oxlint` red.
    Digest line 2366.
    Issue 6718.
    Searched `--search 'mvm-cli lint:oxlint red main'` and `--search 'mcp/mvm oxlint'`;
    the sweep's terms were `oxlint` and `mvm-cli`.

18. A `GH006` push plan not reported as failed at its count.
    Digest lines 183 to 190.
    Issue 6723,
    filed by the merge-owner fork itself on 2026-11-30.
    Searched `--search 'GH006 retry plan failed at its count'` and `--search 'PROTECTED_BRANCH_TRIES out_of_tries'`;
    the sweep's term was `GH006`.

19. The record sentences about a `GH009` refusal being final and cleared by a plain `git push`.
    Digest lines 1931 and 1966.
    Issue 6559.
    Searched `--search 'GH009 refusal final commit service'` and `--search 'GH009 push retry spec'`;
    the sweep's term was `GH009`.
    The handover sentence at digest line 1966 is a separate file and is not this issue's.

20. The driver's `pi-not-stopped` bound and its measurement before a bound is chosen.
    Digest lines 1908 and 2383.
    Issue 6651.
    Searched `--search 'pi-not-stopped SIGKILL 5000 ms'` and `--search 'subagent-driver run ends pi-not-stopped'`;
    the sweep's terms were `pi-not-stopped` and `SIGKILL`.

21. A worktree whose ignored-state copy differs at one cache file,
    printing a notice on every command.
    Digest lines 4074,
    4309 and 5829.
    Issue 6339,
    with a comment posted on 2026-11-30 carrying the fact the issue lacked:
    the entry that stops a copy today is `.cache/toolchain-launchers/.manager-installs.json`,
    and the tenth merge does not settle it.
    Searched `--search 'ignored-state copy differing destination entry'` and `--search 'worktree copy notice every command'`;
    the sweep's terms were `ignored-state` and `manager-installs`.

22. `doc/handover/depot-expanded-ci-rollout.md` lines 126 and 127 being stale.
    Digest line 205.
    Issue 1783,
    which the digest names as the issue of that subject.
    Searched `--search 'depot-expanded-ci-rollout stale'` and `--search 'depot expanded CI rollout'`;
    the sweep's term was `depot`.
    Read here:
    lines 124 to 128 hold the text the digest calls stale.

23. `rust/avoidable-closure` skipped on every host run because its Dylint driver is absent.
    Digest lines 916,
    963 to 1006 and 3479.
    Issue 6643.
    Searched `--search 'rust/avoidable-closure dylint driver absent skip'` and `--search 'dylint-link RUSTUP_TOOLCHAIN avoidable-closure'`;
    the sweep's term was `dylint`.

24. Four `markdown/semantic-line-breaks` errors in the doc comments of `manager_installs/what_the_known_locks_name.rs`.
    Digest line 601.
    Issue 294,
    `docs(markdown): clear the current semantic-line-breaks migration debt`,
    which is the open issue for that rule's debt.
    Searched `--search 'markdown/semantic-line-breaks errors'` and `--search 'what_the_known_locks_name'`;
    the sweep's terms were `semantic-line-breaks` and `semantic line`.

25. Two instances of `mvm` under one name,
    and deleting one by its identifier.
    Digest lines 2407 and 5495.
    Issue 6662 covers the create that makes the second machine and the ambiguous later lookup.
    Searched `--search 'mvm two instances one name'` and `--search 'mvm destroy ambiguous name'`;
    the sweep's terms were `mvm-cli` and `ambiguous`.
    The owner's half of the item (whether `mvm` should delete one by identifier) is item 85.

26. The driver's stage-bound controls and `take-the-first-prompt` failing under a loaded suite.
    Digest lines 3713 and 4336.
    Issue 6416,
    with a comment posted on 2026-11-30 naming the cases and the load the rounds measured.
    Searched `--search 'stage bound drive-pi-subagent under load'` and `--search 'wall clock test passed alone'`;
    the sweep's terms were `stage`,
    `wall clock` and `passes alone`.

## Filed as a new issue on 2026-11-30

27. `package/config/pnpr/config.yaml` one package behind.
    Digest lines 450,
    454,
    559 and 890.
    Issue 6724.
    Searched `--search 'pnpr config drift'` and `--search 'Published package count config.yaml'`;
    the sweep's terms were `pnpr` and `config drift`.
    Measured:
    `mise run //package/config/pnpr:check:config` ends 1 with `expected "# Published package count: 180", found "# Published package count: 179"` and `Packages the file lacks (1): @monochromatic-dev/firewall-ivpn-ipv6-rule-repair`.

28. Eight useless `void` operators across three packages.
    Digest lines 348,
    455,
    2545 and 2753.
    Issue 6725.
    Searched `--search 'no-meaningless-void-operator oxlint'` and `--search 'import/no-meaningless-void-operator build.unit.test'`;
    the sweep's term was `void-operator`.
    Measured:
    `package/css/cli` `Found 0 warnings and 1 error.` at `src/build.unit.test.ts:73:3`;
    `package/config/pnpr` `Found 0 warnings and 3 errors.` at `src/publish-plan.ts:254:3`,
    `src/publish-steps.ts:318:3`,
    `:319:3`;
    `package/pi-plugin/rate-limit-fallback` `Found 2 warnings and 4 errors.` at `src/member-attempt-options.ts:48:3` to `:51:3`.

29. `package/pi-shared/subagent-driver`'s package-wide `lint:oxlint` red.
    Digest lines 842,
    2804,
    4029 and 4336.
    Issue 6726.
    Searched `--search 'subagent-driver lint:oxlint 88 findings'` and `--search 'stand-in-pi fixtures oxlint errors'`;
    the sweep's terms were `subagent-driver` and `oxlint`.
    Measured:
    `Found 9 warnings and 104 errors.`

30. Two driver test fixtures whose checkout has no `package/pi-plugin` folder,
    so the launcher's plugin refresh throws.
    Digest line 5631.
    Issue 6727.
    Searched `--search 'bringTheBuiltFilesOfThePiPluginsUpToDate ENOENT'` and `--search 'start-pi-run-in-a-worktree test:unit fails'`;
    the sweep's terms were `pi-plugin` and `built files`.
    Measured:
    `node --test src/start-pi-run-in-a-worktree.unit.test.ts` reports `pass 0`,
    `fail 18`,
    three of them printing `expected 'node:internal/fs/promises:1786\n  con…' to include 'refused was not started'`;
    the read the round names is `package/pi-shared/subagent-driver/src/bringing-the-built-files-of-the-pi-plugins-up-to-date.ts:127`.

31. Two `bin/mvm-guest-*.unit.test.ts` files failing inside the suite and passing alone.
    Digest lines 4259,
    5746 and 5783.
    Issue 6728.
    Searched `--search 'mvm-guest-step-command.unit.test.ts fails in suite'` and `--search 'spawned driver program exiting -1'`;
    the sweep's terms were `mvm-guest`,
    `step-command` and `detached-script`.
    Measured:
    `node --test --test-timeout=240000 bin/mvm-guest-detached-script.unit.test.ts` ends 0 with `pass 1` in 60,252 ms.

32. Two OVHcloud backend comments reading `did not answered 404`.
    Digest line 3990.
    Issue 6729.
    Searched `--search 'did not answered 404'` and `--search 'ovh backend comment grammar'`;
    the sweep's terms were `ovh` and `404`.
    Read here:
    `package/mvm/cli/src/backend/ovh/config.ts:159` and `package/mvm/cli/src/backend/ovh/types.ts:382` (the digest says 381;
    the line is 382 today).

33. `doc/troubleshooting/README.md` indexing 82 of the 1,031 records beside it.
    Digest lines 1912,
    2320,
    3527,
    4074 and 4744.
    Issue 6730.
    Searched `--search 'doc/troubleshooting README index records'` and `--search 'troubleshooting records not indexed'`;
    the sweep's terms were `troubleshooting/README` and `index`.
    Measured:
    1,031 `.md` files including the README,
    82 distinct `.md` files of that folder linked,
    948 unlinked.

34. `e2e/forced-act-guest.ts`'s `EXPECTED_MARKERS` missing phases the arm asserts.
    Digest lines 4642 and 5482.
    Issue 6731.
    Searched `--search 'EXPECTED_MARKERS forced-act-guest'` and `--search 'locked-unit-fallback marker'`;
    the sweep's terms were `forced-act` and `EXPECTED_MARKERS`.
    Read here:
    `package/git-policy/cli/e2e/forced-act-guest.ts:128` to `:141` names ten markers and neither `phase=locked-unit-fallback` nor the other-account and system-unit phases.

35. The forced act's guest arm stopping at phase 11 `system-unit-task-ended` on rented guests.
    Digest lines 5731 and 5748.
    Issue 6732.
    Searched `--search 'forced act phase 11 system-unit-task-ended'` and `--search 'unmount errno 2 destroy refused guest'`;
    the sweep's terms were `forced-act` and `system-unit`.
    Read here:
    `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs` exists and holds the arm's assertions;
    the failure is the four rounds' report,
    not measured here.

36. The guest driver's arm step that cannot start a binary built outside the guest,
    and the driver's refusal on the rented backend.
    Digest lines 4661,
    4666 and 5508 to 5731.
    Issue 6733.
    Searched `--search 'guest driver cargo nextest run pushed binary'` and `--search 'driver refuses every step ovh backend'`;
    the sweep's terms were `forced-act` and `nextest`.
    Read here:
    `package/git-policy/cli/bin/mvm-guest-step-command.ts` and `package/git-policy/cli/bin/mvm-guest-backend.ts:37` (`export type GuestBackendKind = 'libvirt' | 'ovh';`).

37. `doc/planning/git-policy-cli-cachyos-test-containers.md`'s "Left open" still naming the linter's test image.
    Digest lines 3753,
    3775 and 4074.
    Issue 6734.
    Searched `--search 'cachyos test containers left open Debian base'` and `--search 'test.Containerfile CACHYOS_IMAGE'`;
    the sweep's terms were `cachyos-test-containers` and `Debian base`.
    Read here:
    the page's line 343 names `package/linter/monochromatic-lint/test.Containerfile` as still starting from Debian,
    and the file's line 20 is `FROM ${CACHYOS_IMAGE}`.

38. `doc/planning/cli-git-resident-service.md`'s sentence about which command prints a notice.
    Digest lines 3811 and 4074.
    Issue 6735.
    Searched `--search 'resident service next wrapped command machine-read'` and `--search 'notice taken at a pipe'`;
    the sweep's terms were `resident-service` and `machine-read`.
    Read here:
    line 1734 still says `the next wrapped command that is not machine-read prints it once and removes it,`.

39. Two records saying a refused push may or may not have reached the server.
    Digest lines 1958 and 1963.
    Issue 6736.
    Searched `--search 'did not finish, so the remote may or may not have taken'` and `--search 'refusal-with-retry outcome record'`;
    the sweep's terms were `may or may not have taken` and `GH006`.
    Read here:
    `doc/troubleshooting/cli-git-matching-push-refused-sibling.md:20` and `doc/planning/cli-git-push-refused-by-the-server-with-gh009.md:1625`.

40. A test helper that waits for a process number to leave its cgroup instead of for the process to end.
    Digest lines 1043,
    2589 and 1726.
    Issue 6737.
    Searched `--search 'startAProcessThatLeavesTheRun stop waits process folder'` and `--search 'test helper waits for pgid to leave'`;
    the sweep's terms were `startAProcessThatLeavesTheRun` and `stop`.
    Read here:
    `package/pi-shared/subagent-driver/src/work-the-run-left-running.unit.test.ts:541` to `:559`,
    whose loop calls `cgroupShownByMachine` and throws `` `${String(pid,)} is still there after the test ended it` ``.

41. Two cargo-shadow lean age-pass tests needing a mount that records access time.
    Digest lines 1615 and 1726.
    Issue 6738.
    Searched `--search 'lean_age_pass_tests noatime mount'` and `--search 'nothing is removed by age records no access time'`;
    the sweep's terms were `noatime` and `lean_age`.
    Read here:
    `package/cargo-shadow/cli/src/lean_age_pass_tests.rs:110` and `:153`,
    and `findmnt --target "$HOME/temp"` answers `zfs rw,noatime,xattr,posixacl,casesensitive`.

42. A troubleshooting record owed for the `dylint-link` build failure.
    Digest line 3479.
    Issue 6739.
    Searched `--search 'dylint-link could not compile proc-macro2'` and `--search 'linking with dylint-link failed record'`;
    the sweep's term was `dylint-link`.

43. A troubleshooting record owed for rootless podman's `invalid internal status`.
    Digest line 5240.
    Issue 6740.
    Searched `--search 'rootless podman invalid internal status paused'` and `--search 'podman pause process status record'`;
    the sweep's terms were `podman` and `invalid internal status`.

44. Five sentences in `doc/planning/pi-driver-order-of-worktree-adds-across-launchers.md` that the worktree-add round made untrue.
    Digest line 4332 and 4744.
    Issue 6741.
    Searched `--search 'pi-driver-order-of-worktree-adds fifteen minutes backstop'` and `--search 'driver kills the wrapper at the bound'`;
    the sweep's terms were `pi-driver-order` and `fifteen minutes`.
    Read here:
    lines 911,
    969,
    992 and 1947 still carry the sentences.

45. Four `sops` fixture tests failing at the reader's 15,000 ms deadline under a loaded suite.
    Digest lines 3713 and 4336.
    Issue 6742.
    Searched `--search 'sops did not complete within 15,000 ms'` and `--search 'SOPS_TIMEOUT_MS test fails under load'`;
    the sweep's term was `sops`.

## The owner's to decide

Each of these is a choice the digest marks for the owner,
not a defect,
so none is an issue.
The round that raised it is named,
and the words are the digest's.

### 46. How the two tools name their cache folder

Digest lines 1866 and 2407,
from the record round whose report is merged at `a6b5846bf4` and the rounds beside it.
The digest asks `whether the mvm round that moves its images under `~/.cache/mvm` should follow this round's `monochromatic-dev/<tool>` instead, so the two tools of one record do not name their folders two ways. This round did not change mvm.`

### 47. Whether `mvm update` may run under a running guest

Digest line 2407.
`whether `update` should refuse under a running guest`.

### 48. How to read the `bfs` date gap

Digest line 2407.
`the `bfs` date gap's reading`.

### 49. Whether to comment on the upstream `O_TMPFILE` issue

Digest lines 2407 and 2120,
the latter naming the prototype round that could not start a guest.
`the `O_TMPFILE` issue comment`,
and the OpenZFS pull request 19203 the digest names as open upstream.

### 50. The `unmask=ALL` change for the gate's container

Digest line 2407.
`the `unmask=ALL` change for the gate's container`.

### 51. The cap of 4,096 member folders

Digest line 2407.
`the cap of 4,096 member folders`.

### 52. Whether the pool prefers a transport failure over a refusal it owes

Digest lines 2017 and 2407,
from the rate-limit-fallback round.
`Whether the pool should prefer a transport failure over a member's refusal when it owes one. That is a design decision for the pool's owner, and the record states the cost of leaving it.`

### 53. `T_release` of 1000 ms

Digest lines 4256 and 5747,
from forced-act round 8.
The digest calls it `a pick with the owner's veto open, sized at about sixty times the longest measured first-ask time, and it does not rest on a measured deferred release`,
and says `The deferred release this round exists for was never observed`.

### 54. Whether the intent is read before the bookmark rule

Digest lines 4480 and 4784,
from the removal-resume guest arm's round.
`With no force and no live request, a person is now told about the bookmark and not about the missing intent, and with two forces they are told about the intent. Both stop before anything is destroyed, and no record orders the two refusals. Whether the intent should be read first is a design question this round did not decide and did not change.`

### 55. Whether `branch.autoSetupMerge=simple` is set in this repository's own configuration

Digest lines 3840,
4074 and 4784,
from the branch-pushed round.
`Whether the owner wants `branch.autoSetupMerge=simple` set in this repository's own configuration. The record names it as a workaround; setting it is the owner's decision and nothing here changed any configuration.`

### 56. Whether `exit` joins the verbs the driver's guard refuses whatever the scope

Digest line 5635,
from the round that stops a run from powering the machine off.
The digest asks `whether to add `exit` to the verbs refused whatever the scope (the report names it as the way to close `systemctl --user exit`)`.

### 57. Whether a copy's stage outlives the command that was killed

Digest line 5812,
from the ignored-state copy round.
`May a copy's stage outlive the command that made it when that command was killed, or must the next command anywhere remove it?`,
with the alternative the digest prices:
it keeps `only the journal, removes the stage at the next command anywhere`
and `costs one full re-staging of the source's ignored state after a kill`,
and it `needs the journal to record which selection the copy took`.
The stage bound that waits on this answer is the digest's own item at line 5813 and is not built.

### 58. Which ignored paths a repository may name to leave out of a copy

Digest line 5812.
`Which ignored paths may a repository name to leave out of a copy?`,
against `doc/decision/cli-git-policies-platform.md:155-156`,
which the digest says fixes Git's ignore stack as the sole selector.

### 59. Whether a copy has a size above which it is refused

Digest line 5812.
`Is there a size above which a copy is refused instead of attempted?`,
and `nothing measured on this machine sizes that bound`.

### 60. The bound a check starter gets, raised from 120,000 ms to 700,000 ms

Digest line 743,
from the gate-image round.
`The bound `the-home-a-check-writes-under.check.ts` gives each check it starts rose from 120,000 ms to 700,000 ms`,
sized from `2m8.524s beside six siblings on this host (load average 133.79 on 4 CPUs)`,
and the cost it names is one `test:tooling` run of 17m19.144s.

### 61. Whether the lean service unit waits for its mount

Digest line 4169,
from the cargo-shadow round that revised the typed-limits page.
`src/lean_service_units.rs` `names no mount`,
and `render_service(repository, binary)` `is not given the build base, and `RequiresMountsFor=` needs it`.

### 62. The unenterable-namespace refusal, and the ancestor-half pick

Digest lines 2646 and 4231,
from forced-act round 6 and the removal-order round.
`The unenterable-namespace case is unchanged: a namespace the act cannot enter whose tasks it could signal is still refused, though the design's 'Every refusal that survives two forces' withdraws that refusal for the same reason this round lifts the locked one.`,
and the second:
`Keeping the ancestor half beside the unit's tasks` is `the pick nobody has made`.

### 63. The typed-limits page's five questions

Digest lines 3132,
4841,
4849 and 5231,
from the round `planning-every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-1` and its revision.
The questions stand in `doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md` from line 2775,
and are:

- `### Question 1: may a typed copy of Pi's own default window stay in the code, held to Pi by a check?` (line 2793)
- `### Question 2: what sets how many Pi runs the driver puts on one provider account at once?` (line 2878)
- `### Question 3: which governs the Qwen Token Plan facts table, the 2026-11-11 decision that a Pi catalog row wins, or the rule that a limit someone else owns is never typed?` (line 2981)
- `### Question 4: do the goal reviewer's and the advisor's own typed reserves count under your rule?` (line 3048)
- `### Question 5: does the rule reach this account's own Pi configuration?` (line 3107)

Two first steps need the owner's own credential,
as the digest says at line 4841:
`the account's own Neuralwatt readings and whether its Token Plan key may call Model Studio's `GET /api/v1/models`: both need the owner's credential`.

### 64. The polkit proposal's three questions

Digest lines 3436 and 5238,
from the round `pi-shared-subagent-driver-a-runs-request-to-the-system-service-manager-is-refused-before-it-opens-a-password-dialog-1` and its revision.
The questions stand in `doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`,
whose status section says `Proposal for the owner.` and `Nothing here is installed.`,
and are:

- `### Question 1: how should a run be stopped from opening a password dialog on this machine?` (line 1322)
- `### Question 2: if the rule is chosen, which requests should it refuse?` (line 1429)
- `### Question 3: if the rule is chosen, what should it do when its helper cannot run?` (line 1497)

### 65. The rate-limit-fallback round's five undecided points

Digest line 2748,
from the round `pi-plugin-rate-limit-fallback-a-members-refusal-for-size-goes-to-the-next-member-and-no-window-is-typed-1`.
`Whether the plugin should read more than one provider wording before a capture exists`,
`Whether `SIZE_REFUSAL_WORDINGS` should be matched case-insensitively`,
`Whether the driver should treat a `RequestTooLargeError` from the pool as retryable after compaction`,
`Whether to fix `src/member-attempt-options.ts`'s four lint errors, which block the package's `lint:oxlint` task for everyone` (that half is item 28),
and `Whether to file the upstream pattern addition through an approved account, if one exists`.

### 66. The compaction-control round's three questions

Digest line 3712,
from the round `pi-shared-subagent-driver-the-connections-compaction-control-no-longer-decides-its-ending-on-a-300-ms-race-2`.
`Is the optional `now` on three shipped types wanted, given that only a test passes it?`;
`Should the wait keep both compaction guards (`silence` answering none, `arm` arming the deadline)? Either one alone keeps the control green, so one is redundant`;
and `sendTo`'s silence bound of 60 s:
keep it,
or return the file's answers to the shipped 30 s and accept the start-up failures at a small cap?`.

### 67. The iwd-alone design's twelve questions

Digest line 4618,
from the round `planning-the-move-to-iwd-alone-is-revised-against-its-gate-read-finding-by-finding-1`.
The digest does not copy them:
`they stand word for word in the merged design and in the report`,
each with a recommended option and a ranking,
from how iwd names its resolver to whether the first rehearsal is run.

### 68. The homes-snapshots page's three questions and the plugin round's two

Digest lines 4356 and 4744,
from the homes-snapshots round and the round `pi-plugin-a-merged-change-to-a-pi-plugin-is-what-the-next-pi-run-loads-1`.
The first three:
stop copying a mounted dataset into a worktree;
whether `~/temp/agent` should be without snapshots;
which of the two comes first.
The second two:
`how to close the window for a person's own Pi session`,
and `rebuild every plugin per merge or only what changed`.

### 69. The `c3-16-flex` round's two questions and the managed-git-lock round's three

Digest lines 5646 and 5702,
from `guest-build-measurement-the-managed-git-lock-driver-on-c3-16-flex-beside-the-standing-size-1` and `guest-build-measurement-the-managed-git-lock-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size-1`.
`Is the size worth two project places?` and `What is a wait for a build slot worth?`;
then `whether the outside route is worth a slot mechanism that a round waits an hour for; whether the bigger size should be named by a round as it stands; and what the ranking of the three routes is once every round's figures are read together`.

### 70. The refused-push rule left open

Digest lines 3809 and 4074,
from the round `git-policy-cli-alpha-57-read-a-refused-push-is-told-to-the-person-who-committed-and-not-used-up-by-a-prompt-1`.
`a command whose standard error is a pipe that a program discards still takes the notice. If the owner wants a notice taken only at a terminal, the change is the one line above, and its cost is that no agent harness or prompt with a piped status call would ever see a refusal.`

### 71. The branch-pushed round's six choices

Digest line 4281,
from the round `git-policy-cli-alpha-57-read-a-branch-is-pushed-where-gits-own-settings-say-and-never-to-a-hard-coded-origin-2`.
The six are `push.default=upstream` with a branch that names no upstream,
the branch's own name and `--set-upstream` for `simple` and unset,
a gone upstream of a different name being refused rather than pushed to the tracked name,
the silence for a repository that names no remote and has no `origin`,
the origin fallback read from the configuration listing,
and where the record's section lives.

### 72. The linter test-image round's three questions

Digest line 3775,
from the round `monochromatic-lint-the-test-image-names-its-base-through-the-cachyos-build-argument-and-not-by-an-image-id-1`.
`Why does Arch's cargo 1.100 write a unit's artifacts under `target/debug/build/<crate>/<hash>/out`?`,
`Should the test image install pacman's `clippy` and stop mounting the host's nightly for `lint:container`?`,
and the planning page's stale "Left open" item (that is item 34's subject).

### 73. The daily update's two questions

Digest lines 3548 and 3929.
`Whether the daily update's first-error scan should wait past a download line for a compiler error is a decision about this repository's tooling`,
and `Whether the daily toolchain update should surface ignored packages is a question for the owner, not this record.`

### 74. Every filing decision the rounds left to the owner

Digest lines 3522,
3744,
3840,
3929,
3956,
3988,
4303 and 4784.
Each record round says it filed nothing and that filing is the owner's:
the `agent-browser` draft (digest line 3522),
the `jiff` rename (3744 and 3840,
where the project's policy leaves only a comment the owner writes),
the daily update (3929),
the `git worktree remove` upstream design question (3956),
the OVHcloud record's filing (3988),
the `systemd` issue 36785 comment (4303),
and the consolidated list of the `GH009`,
`systemctl`,
pacman,
`journalctl`,
`git worktree add`,
`git worktree remove`,
OVHcloud,
`jiff` and `agent-browser` records (4784).

### 75. An independent review of the IVPN record by another vendor's model

Digest lines 314,
1153,
1726 and 3610.
`No independent review by another vendor's model was run this round.`,
carried as written because the coordinating session asked that the sentence reach the digest as it is;
digest line 51 says such a review `is still the coordinating session's to get`.

### 76. Filing anything upstream about IVPN

Digest line 423.
`filing anything upstream about IVPN`,
listed with the items `Waiting for the owner or a design`.

### 77. Root work only the coordinating session or the owner can do

Digest lines 645,
748,
1058,
1359,
1362 and 3871.
The three learning profiles `cannot be removed without root, so they stay until the machine restarts or someone removes them by name` (1359);
an `agent-browser` daemon the round stopped,
`If it was another round's, that round's next browser command would have relaunched a daemon` (1362);
the image `19b0b4b5bcf9`,
now untagged,
`which this round left in the store rather than prune: another session's copy is not this round's to delete` (748);
a build tree the linter's Dylint step wrote under the shared build folder (645);
a lint run that wrote its findings to `/tmp/x.jsonl` and removed them (1058);
and the `journalctl` AppArmor profile,
whose widening `needs a `local/journalctl` file and a reload, which is root work and the coordinating session's` (3871).

### 78. The amendment `doc/decision/rust-closure-lint-dylint.md` needs

Digest line 987,
from the round `monochromatic-lint-a-run-that-left-the-closure-rule-out-for-a-missing-dylint-driver-ends-with-a-status-of-its-own-1`.
The report's section `The sentences `doc/decision/rust-closure-lint-dylint.md` needs` holds the amendment of 2026-11-29 `ready to paste after that record's "Amendment of 2026-11-07T22:19:43-05:00: a skip is a warning"`;
a round may not edit `doc/decision/`.

### 79. The e2e README round's two suggestions

Digest lines 205 and 206.
`a rule in the package's guide that a round re-reads a line before it cites it, and a standing fence check of about sixty lines; both priced in its report and neither built`.

### 80. One shared guard-test helper against the copies, and the root `mise.toml` `depends` ban

Digest lines 350,
460 and 2407,
from the five-packages round and the eight-packages round.
`One guard test per package, no shared helper. The three worked examples each carry their own copy, so these five do too, at 214 to 215 lines each. A shared helper would live beside the harness, in `package/test-harness/core/src/`, exported through its `/ts` subpath. It would need a round of its own`,
and the declaration is `the pick still carrying the owner's veto against the root `mise.toml`'s `depends` ban`.

### 81. A recorded-atime control in the suite

Digest line 661,
from the round `cargo-shadow-lean-removes-a-build-unit-whole-once-nothing-read-it-for-a-day-by-its-access-time-1`.
`A recorded-atime control in the suite needs the namespace module described above`,
a module of about two hundred lines,
and the digest marks it `if the owner wants it in the gate`;
today the arm that can fail on a recording file system runs only in the round's scratch.

### 82. The cargo-shadow ledger recording the folder each build started in

Digest line 2067,
from the round `cargo-shadow-alpha-25-read-member-folders-are-read-where-cargo-builds-them-and-the-pattern-matcher-neither-recurses-nor-hangs-1`.
`The ledger could record the folder each build started in: weighed here, not built, because two other rounds read the ledger's format at the same time`,
and the digest calls it `worth proposing ... because it is the one change that reads a pin where rustup actually looked rather than where cargo would build`.

### 83. The guest rounds that cost money

Digest lines 1555,
2120,
2161,
2270,
2637,
3439,
4203 and 4257.
Each is a control or a measurement that needs a guest or a rented machine,
and the digest prices them:
the OpenZFS `relatime` arm (1555),
the `O_TMPFILE` prototype (2120),
a control for a `start` job and a `restart` job on a stopping slice (2161),
the mvm move's not-exercised list (2270),
forced-act round 10's extended `locked-holder-refused` phase (2637),
the polkit rule's six steps `only if the owner wants the rule` (3439),
a guest control that asks the removal to run without a force at a real ZFS slot (4203),
and a guest reading of a deferred release past `T_release` (4257).

### 84. Whether the driver's reader stops waiting at its bound or ends the child

Digest lines 1908 and 2383,
from the sops-record round.
`Whether the reader should stop waiting at its bound and leave the child, or end it with `SIGKILL`, which the record sets out with their trade-offs and decides nothing about.` The measurement that must come first is issue 6651's.

### 85. Whether `mvm` deletes one instance by its identifier when two share a name

Digest lines 2407 and 5495,
from the round `guest-build-measurement-one-rented-build-machine-builds-every-drivers-test-binaries-once-1`.
The one-rented-build-machine round met a provider read error that left a machine billing,
with `two instances` under one name,
and deleted one by identifier with a script of its own `because `mvm destroy <name>` refuses an ambiguous name and `destroy --all` sweeps every round's machines`;
the digest puts the question to the owner as `whether `mvm` should delete one instance by identifier`.
Issue 6662 covers the create that makes the second machine (item 25) and does not decide this.

## Not found on `main`

86. The two records that cite "no public source" for Pi.
    Digest line 3610.
    Searched `rg -n 'no public source' doc/ package/pi-plugin/ package/pi-shared/` on `main` at `059db1f982`;
    it printed three lines,
    all about other subjects (`doc/research/claude-code-agent-teams-experimental.md:615`,
    `doc/audit/.../screening-registry-chunk-3.md:1480`,
    and a 2026-10-18 handover),
    and no line about Pi.
    No issue filed;
    either the two records were corrected before this reading or the phrase was never as the digest has it.

87. The `2026-12-0` dates in two comments.
    Digest line 3610.
    Searched `rg -n '2026-12-0([^0-9]|$)' doc/ package/`;
    it printed nothing,
    so every `2026-12-0` on `main` carries its day and the two malformed dates the digest names are gone.

## What this page does not settle

The eighty-seven items on this page are the digest's,
not a survey of `main`:
a defect nobody wrote down is not here.
Two states rest on a round's report and not on a run of mine,
and say so where they appear:
the forced act's phase 11 failure (item 35) and the driver's arm step on the rented backend (item 36).
Nothing here was run as a whole test suite or a container gate,
so no item is called green.
The work is unapproved and non-final;
the owner declares completion.
