# Open issues outside the review of 2026-10-31, part 11 of 12, read against the tree

This file reads 95 open issues that the whole-repository review of 2026-10-31 did not file,
part 11 of 12,
against `origin/main` at `e901d647c1` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Each entry gives the verdict,
what the state rests on,
what is lost while the issue stays,
whether one of the three later changes overtook it,
and which other issue of this list says the same.
No build,
test suite or GitHub write was run.

## Counts

- Verdicts:
  holds 70,
  no longer holds 23,
  cannot tell 2.
- Overtaken by a later change:
  17 entries;
  among them the split of the Git wrapper's crate in 7,
  the ZFS checkout move in 6,
  and chromapm replacing mpm-shadow in 5 (some entries name two).
- Entries that name another issue of this list as the same or a paired subject: 43.
- No issue was closed,
  labelled or commented on;
  no repository file was changed.

### 6318

Verdict:
holds.
Met by:
a real run (Node v26.13.1 under the permission audit default).
Loss:
work and time:
the shared durable-write helper is unbuilt and five callers still run coreutils sync --data as a child.
Overtaken:
none of the three.
Same as:
none in this list.

### 6319

Verdict:
holds.
Met by:
a real run (the test failed once in a full run at 4811e9edf6).
Loss:
time:
a full-suite red sends the driver test back through a rerun,
and the cause is unmeasured.
Overtaken:
none of the three.
Same as:
6393 and 6416 are the same shape.

### 6326

Verdict:
no longer holds.
Met by:
a real run (reproduced on 2026-11-20 with mise 2026.11.9).
Loss:
nothing a user meets now:
the fix merged as f512a9b278,
and the issue was left open for the owner to close.
Overtaken:
none of the three.
Same as:
6326 is the parent of 6328.

### 6328

Verdict:
holds.
Met by:
a real run (measured on 2026-11-20 by the 6326 fix rounds).
Loss:
a wrong result a user meets:
inline node tasks taking --help or -h still get forwarded words pasted into their script.
Overtaken:
none of the three.
Same as:
6328 is the follow-up of 6326.

### 6329

Verdict:
holds.
Met by:
a real run (the unit test failed on 2026-11-20).
Loss:
a wrong result a user meets:
playwright.Dockerfile pins v1.65.2 while pnpm-lock.yaml resolves @playwright/test 1.66.0,
so the version test is red.
Overtaken:
none of the three.
Same as:
none in this list.

### 6337

Verdict:
holds.
Met by:
a real run (the 2026-11-21 summary.json held only the confirmation).
Loss:
a wrong result a user meets:
summary.json lastAssistantText still keeps only the last message,
and a coordinator reads the whole report through print-the-whole-final-message-of-a-run instead.
Overtaken:
none of the three.
Same as:
none in this list.

### 6339

Verdict:
no longer holds.
Met by:
a real run (2026-11-21 worktrees printed the failure on every command).
Loss:
nothing a user meets:
main carries the newer-entry copy f466922388,
the relink record c7a1b17792 and the scoped notice 36342e8590 since 2026-12-04.
Overtaken:
none of the three.
Same as:
none in this list.

### 6345

Verdict:
holds.
Met by:
a real run (the control failed in whole container gates of 2026-11-21,
2026-11-22 and 2026-12-06).
Loss:
time:
the cause of the slow hand-over is still unknown,
and whole gates report this control red.
Overtaken:
none of the three.
Same as:
none in this list.

### 6356

Verdict:
holds.
Met by:
a real run (the 2026-10-06 Windows campaign left one timeout mutant).
Loss:
nothing a user meets:
a Windows-only verification waits on the owner pause.
Overtaken:
none of the three.
Same as:
none in this list.

### 6357

Verdict:
holds.
Met by:
a plan (the audit findings were never recorded).
Loss:
nothing a user meets:
work on loops over independent items waits on issue 6364.
Overtaken:
none of the three.
Same as:
none in this list.

### 6358

Verdict:
holds.
Met by:
a real run (slow commit records of 2026-11-12).
Loss:
time:
commit shapes over the five-second rule and the named-path route remain unmeasured against the rule.
Overtaken:
none of the three.
Same as:
6358 shares the branch 85e5e20476 with 6426.

### 6359

Verdict:
holds.
Met by:
a plan (the owner pause of 2026-11-04).
Loss:
nothing a user meets:
the mutation campaigns wait on the owner lifting the pause.
Overtaken:
none of the three.
Same as:
6359 waits on the same protocol as 6401.

### 6360

Verdict:
holds.
Met by:
a plan (doc/planning/git-policy-cli-typescript-to-rust.md is still a proposal).
Loss:
work:
724 TypeScript files of the package remain and the port waits on the layout move.
Overtaken:
split of the Git wrapper's crate (every source file moved,
so the plan's file paths are stale).
Same as:
none in this list.

### 6361

Verdict:
holds.
Met by:
a plan and a reader's observation (no yank code in package/crate-release).
Loss:
nothing a user meets:
the owner has not answered the crates.io footprint question.
Overtaken:
none of the three.
Same as:
none in this list.

### 6362

Verdict:
holds.
Met by:
a plan (doc/planning/self-hosted-cargo-registry.md is a proposal).
Loss:
nothing a user meets:
the pnpr Cargo registry is not deployed.
Overtaken:
none of the three.
Same as:
6362 waits on 6363.

### 6363

Verdict:
holds.
Met by:
a plan (the Cargo patch is in no file of the repository).
Loss:
nothing a user meets:
tokenless crate publishing is unbuilt.
Overtaken:
none of the three.
Same as:
6363 blocks 6362.

### 6365

Verdict:
holds.
Met by:
a real run (the end-to-end test stalled under load).
Loss:
time:
a stalled platform e2e check stays unexplained.
Overtaken:
none of the three.
Same as:
none in this list.

### 6366

Verdict:
holds.
Met by:
a plan (doc/handover/container-limits-everywhere.md,
section Open).
Loss:
nothing a user meets:
two rootful container runs are unverified.
Overtaken:
none of the three.
Same as:
none in this list.

### 6367

Verdict:
holds.
Met by:
a plan (the owner keeps the old drives untouched).
Loss:
nothing a user meets:
the owner has not wiped the old SATA and NVMe drives.
Overtaken:
ZFS checkout move (the checkout now runs on ZFS since 2026-12-13,
so the precondition changed).
Same as:
6367 pairs with 6392.

### 6368

Verdict:
holds.
Met by:
an owner request and a recorded failure (doc/troubleshooting/kopia-missing-pack-repair.md).
Loss:
work:
the kopia job still has no defined failure behaviour.
Overtaken:
none of the three.
Same as:
none in this list.

### 6369

Verdict:
holds.
Met by:
a plan (the crash watcher is outside the repository).
Loss:
nothing a user meets:
no crash has been captured.
Overtaken:
none of the three.
Same as:
none in this list.

### 6370

Verdict:
no longer holds.
Met by:
a real run (the round merged and recorded in package/pi-shared/subagent-driver/doc/the-round-that-answers-issue-6370-the-last-launcher-functions-are-commands-or-dropped-2026-12-03.md).
Loss:
nothing a user meets:
the functions are commands or dropped with reasons;
the first real batch through the package is the session's step.
Overtaken:
none of the three.
Same as:
none in this list.

### 6371

Verdict:
holds.
Met by:
a real run (the defects were reproduced inside network namespaces).
Loss:
a wrong result a user meets:
the unmerged fixes leave tunnel-removal defects on main.
Overtaken:
none of the three.
Same as:
none in this list.

### 6372

Verdict:
holds.
Met by:
a plan (the owner has not decided the branch).
Loss:
nothing a user meets:
the route watcher branch stays unmerged.
Overtaken:
none of the three.
Same as:
none in this list.

### 6373

Verdict:
holds.
Met by:
a real run (three losses reproduced in the library harness,
and four states probed with real Git 2.56.1).
Loss:
work:
a removal can still take a commit,
a hidden edit or a nested detached worktree.
Overtaken:
none of the three.
Same as:
6373 is the basis of 6379.

### 6374

Verdict:
holds.
Met by:
a real run (the one real send at load average 129 did not arrive).
Loss:
a wrong result a user meets:
a settle notification can miss under load,
and NOTIFICATION_ATTEMPT_TIMEOUT_MS is still 6_000.
Overtaken:
none of the three.
Same as:
none in this list.

### 6375

Verdict:
holds.
Met by:
a real run (observed on release 0.6.1-alpha.11).
Loss:
a wrong result a user meets:
a removal can refuse on a foreign nested subvolume.
Overtaken:
ZFS checkout move (worktrees are now ZFS datasets,
which changes the subvolume question).
Same as:
none in this list.

### 6376

Verdict:
no longer holds.
Met by:
a real run (the lean pass overran its deadline on 2026-11-12).
Loss:
nothing a user meets:
the deadline work merged as 46f7bb661c and 38f724c8ee,
and cargo-shadow 0.1.5-alpha.54 carries it;
a live-pass record and owner sign-off remain open.
Overtaken:
none of the three.
Same as:
6376 pairs with 6440.

### 6377

Verdict:
holds.
Met by:
a plan (the owner set the bisect method).
Loss:
work:
the agent ceiling on the new drive is not found.
Overtaken:
ZFS checkout move (the home folder now sits on the ZFS pool since 2026-12-13).
Same as:
none in this list.

### 6378

Verdict:
holds.
Met by:
a real run (writes into the main checkout occurred on 2026-11-27 and 2026-11-30).
Loss:
a wrong result a user meets:
a run can still write the main checkout through the routes the guard does not read.
Overtaken:
none of the three.
Same as:
none in this list.

### 6379

Verdict:
no longer holds.
Met by:
a plan (the release was asked after the landed-removal fix).
Loss:
nothing a user meets:
releases up to 0.6.1-alpha.106 exist and the landed-removal guards and gates landed.
Overtaken:
none of the three.
Same as:
6379 waited on 6373.

### 6380

Verdict:
no longer holds.
Met by:
a real run (the default route landed an empty tree in reviews,
and a 288-cell matrix ran on 2026-12-11).
Loss:
nothing a user meets:
the default route refuses lost private state since 6c89154697,
73dacede9a and 919530577a;
owner sign-off remains open.
Overtaken:
none of the three.
Same as:
6380 shares the branch 3822c44c2f with 6445.

### 6381

Verdict:
holds.
Met by:
a real run (the removal branch measured a 33.9 to 34.8 times install cost).
Loss:
time:
the old-version removal is not on main,
and chromapm carries no installed-version removal pass.
Overtaken:
chromapm replacing mpm-shadow (the package is now package/chromapm).
Same as:
6381 pairs with 6431 and 6434.

### 6383

Verdict:
holds.
Met by:
a real run (main loses a person's file in revision-matrix rows run with real Git).
Loss:
work:
states on the 2026-12-02 page remain open though the guard merged as 04de0369a3 and 0.6.1-alpha.106 carries it.
Overtaken:
none of the three.
Same as:
none in this list.

### 6385

Verdict:
holds.
Met by:
a plan (a reader's reading of unmerged test-only branches).
Loss:
nothing a user meets:
the test-only branches stay unreviewed.
Overtaken:
none of the three.
Same as:
none in this list.

### 6386

Verdict:
holds.
Met by:
a plan and a read-only survey of 2026-12-02.
Loss:
work:
the rebuild of the service that needs no manager is laid out in rounds and not finished.
Overtaken:
none of the three.
Same as:
6386 pairs with 6425 and 6426.

### 6387

Verdict:
holds.
Met by:
an owner answer and a reader's observation of the sweep.
Loss:
work:
a kept worktree is still not recorded and retried at later sweeps.
Overtaken:
none of the three.
Same as:
6387 is the same sweep as 6373.

### 6391

Verdict:
holds.
Met by:
a reader's observation (the table and README were read).
Loss:
time:
the pool table findings and the missing resume note remain,
though the pool machinery moved to pi-shared-model-pool.
Overtaken:
none of the three.
Same as:
6391 names the branch 6425 also lists.

### 6392

Verdict:
holds.
Met by:
a plan (the owner chose patches only).
Loss:
work:
patches on the old drives are not rescued and the stale worktree records are not pruned.
Overtaken:
ZFS checkout move (the old drives are now due for the wipe after the 2026-12-13 migration).
Same as:
6392 pairs with 6367.

### 6393

Verdict:
holds.
Met by:
a real run (start-pi-run-when-a-pool-has-room failed once in a full run).
Loss:
time:
a false red in the driver suite and no kept failing output.
Overtaken:
none of the three.
Same as:
6393 is the same shape as 6319 and 6416.

### 6394

Verdict:
cannot tell.
Met by:
a reader's observation (the issue body is empty).
Loss:
unknown:
the gh route in search-fetch was not found in the README,
so what breaks is missing.
Overtaken:
none of the three.
Same as:
none in this list.

### 6395

Verdict:
no longer holds.
Met by:
a real run (the completion failure was captured).
Loss:
nothing a user meets:
package/pi-plugin/rate-limit-fallback now matches the completion-failure text and retries it.
Overtaken:
none of the three.
Same as:
none in this list.

### 6398

Verdict:
holds.
Met by:
a real run (file-enforcer check reported drift on main,
and a release dry run failed on the lock).
Loss:
a wrong result a user meets:
the guard merged as 8ed853863b,
but no real daily run has moved or refused a floor.
Overtaken:
none of the three.
Same as:
6398 is named by 6523.

### 6400

Verdict:
holds.
Met by:
a real run (destroying a vanished guest failed with libvirt's raw text).
Loss:
a wrong result a user meets:
virsh.ts still reports the raw undefine failure for a guest that is not defined.
Overtaken:
none of the three.
Same as:
none in this list.

### 6401

Verdict:
holds.
Met by:
a plan (the protocol work is on two unmerged branches).
Loss:
work:
the design record and protocol models live only on held branches.
Overtaken:
none of the three.
Same as:
6401 describes the protocol 6359 waits on.

### 6413

Verdict:
holds.
Met by:
a real run (a doctor scope ran eight hours on 2026-11-18).
Loss:
time:
no bound or cause is recorded for a hanging agent-browser doctor.
Overtaken:
none of the three.
Same as:
none in this list.

### 6416

Verdict:
holds.
Met by:
a real run (the wall-clock test failed once in a full run on 2026-11-16).
Loss:
time:
a false red in the driver suite under load,
with no cause.
Overtaken:
none of the three.
Same as:
6416 is the same shape as 6319 and 6393.

### 6419

Verdict:
holds.
Met by:
an owner answer and a reader's check of main (no run).
Loss:
work:
hall-monitor still sits in package/ and its paused move branch is unmerged.
Overtaken:
none of the three.
Same as:
none in this list.

### 6420

Verdict:
no longer holds.
Met by:
a real run (the four losses reproduced on a build of main).
Loss:
nothing a user meets:
the losses are mended by 191242ba0e,
bdb406695c and ce58775a3e,
with owner sign-off open.
Overtaken:
ZFS checkout move (the checkout on ZFS no longer uses the Btrfs subvolume migration route).
Same as:
none in this list.

### 6422

Verdict:
holds.
Met by:
a reader's observation (the branch is unmerged and behind main).
Loss:
nothing a user meets:
doc/decision prose rules remain unmet.
Overtaken:
none of the three.
Same as:
none in this list.

### 6423

Verdict:
holds.
Met by:
an owner decision and a reader's observation (the branch is unmerged).
Loss:
nothing a user meets:
a tests-only change still gets a hand-written review brief.
Overtaken:
none of the three.
Same as:
none in this list.

### 6425

Verdict:
holds.
Met by:
a plan and a read-only survey of 2026-12-02.
Loss:
time:
the held driver states are rebuilt in small rounds,
and the 24-hour bound on an unclaimed worktree is queued.
Overtaken:
none of the three.
Same as:
6425 pairs with 6386 and 6426.

### 6426

Verdict:
holds.
Met by:
a plan and reviews the repository does not hold.
Loss:
work:
five held branches remain unmerged.
Overtaken:
none of the three.
Same as:
6426 shares the branch 85e5e20476 with 6358.

### 6428

Verdict:
holds.
Met by:
a real run (findings reproduced by the author's harness) and a review.
Loss:
work:
the removal and renamed-subvolume branches stay unmerged,
and owner entry 8 is decided.
Overtaken:
none of the three.
Same as:
none in this list.

### 6431

Verdict:
no longer holds.
Met by:
a real run (the stale-launcher branch was built and reviewed).
Loss:
nothing a user meets:
the fix merged as dbeb364f05 and the code now stands under package/chromapm.
Overtaken:
chromapm replacing mpm-shadow (stale launchers live in package/chromapm/cli/src/toolchain/links_and_launchers).
Same as:
6431 pairs with 6381 and 6434.

### 6432

Verdict:
holds.
Met by:
a real run (a lint waited 529 s on the package cache lock on 2026-11-13).
Loss:
time:
fetch:rust-dependencies still runs cargo fetch per lock file and takes the package cache lock.
Overtaken:
none of the three.
Same as:
none in this list.

### 6434

Verdict:
no longer holds.
Met by:
a real run (a review reproduced a child holding an install past its deadline).
Loss:
nothing a user meets:
package/chromapm/cli/src/toolchain/runner.rs carries a deadline and ending_a_program_at_its_deadline.
Overtaken:
chromapm replacing mpm-shadow (the package was renamed and the runner rewritten).
Same as:
6434 pairs with 6381 and 6431.

### 6435

Verdict:
no longer holds.
Met by:
a real run (container gates built with the locked nightly and passed).
Loss:
nothing a user meets:
the change is on main since 70cfb45dd6 and the gate ran green;
owner sign-off remains open.
Overtaken:
none of the three.
Same as:
none in this list.

### 6439

Verdict:
no longer holds.
Met by:
a real run (a degraded run reached status 69).
Loss:
nothing a user meets:
status 69 merged as 0c133a35f1 and the cross-vendor review fixed d21afdd61e;
owner sign-off remains open.
Overtaken:
none of the three.
Same as:
none in this list.

### 6440

Verdict:
holds.
Met by:
a plan (the 2026-12-02 survey found four states needing work).
Loss:
work:
the old-toolchain folder removal waits on the owner's answer beside the newer mechanism.
Overtaken:
none of the three.
Same as:
6440 pairs with 6376.

### 6443

Verdict:
holds.
Met by:
a reader's observation (reading and rg on main).
Loss:
nothing a user meets:
the snapshot-ahead modules still stand and neither the MCP info control nor the chromapm gaps exist.
Overtaken:
split of the Git wrapper's crate and chromapm replacing mpm-shadow (the paths of two items moved or were renamed).
Same as:
none in this list.

### 6444

Verdict:
holds.
Met by:
a reader's observation (the four branches still exist on origin).
Loss:
work:
four finished branches of 2026-11-10 remain unmerged.
Overtaken:
none of the three.
Same as:
none in this list.

### 6445

Verdict:
holds.
Met by:
a real run (reproduced by reviews with a real service and repository).
Loss:
a wrong result a user meets:
a commit can still fail when its drawn shadow tree is swept.
Overtaken:
split of the Git wrapper's crate (every source file moved,
including shadow_drawn.rs).
Same as:
6445 shares the branch 3822c44c2f with 6380.

### 6446

Verdict:
holds.
Met by:
a real run (the author reported the stale binary;
a branch control used real Cargo).
Loss:
a wrong result a user meets:
the step never ran against this crate,
and owner sign-off is open.
Overtaken:
none of the three.
Same as:
none in this list.

### 6449

Verdict:
cannot tell.
Met by:
a reader's observation (the issue body is empty).
Loss:
a wrong result a user meets:
a white flash on a slow drive is reported but not reproduced in any file found.
Overtaken:
none of the three.
Same as:
none in this list.

### 6457

Verdict:
no longer holds.
Met by:
a real run (the manual dispatch of 2026-11-25 failed on cargo-nextest).
Loss:
nothing a user meets:
.github/workflows/advisory-core.yml was deleted in 23344eba5e and its checks live in push-checks.yml.
Overtaken:
none of the three.
Same as:
none in this list.

### 6474

Verdict:
no longer holds.
Met by:
a real run (pdeath measurements and suite runs).
Loss:
nothing a user meets:
the ledger holds one permanent exception and the /bin/sleep question is answered in 664aebd8f1;
owner sign-off remains open.
Overtaken:
split of the Git wrapper's crate (the ledger and test paths moved).
Same as:
none in this list.

### 6490

Verdict:
holds.
Met by:
a real run (release:wait failed on monochromatic-file-enforcer 0.1.3-alpha.1).
Loss:
a wrong result a user meets:
the README still says a library alpha ends PUBLISH CHECK FAILED on missing assets.
Overtaken:
none of the three.
Same as:
none in this list.

### 6523

Verdict:
holds.
Met by:
a real run (the compile error was measured at 289eddd854 and 4487136938).
Loss:
nothing a user meets:
the call is fixed since 4df352241d,
and the owner choices on parley and the glyph tests remain open.
Overtaken:
none of the three.
Same as:
6523 names the Slint drift of 6398.

### 6555

Verdict:
holds.
Met by:
a real run (25 round logs of 2026-11-26 hold the 60 s stop).
Loss:
time and a wrong result a user meets:
GIT_CALL_SECONDS is still 60 and a stop can widen the trust check.
Overtaken:
none of the three.
Same as:
6555 is the same bound family as 6577.

### 6556

Verdict:
holds.
Met by:
a real run (seven starts ended without a run on 2026-11-26).
Loss:
time:
no bound was changed and the four silent starts still write no summary.
Overtaken:
none of the three.
Same as:
6556 pairs with 6563 and 6651.

### 6563

Verdict:
holds.
Met by:
a real run (30 starts,
16 failed,
on 2026-11-27).
Loss:
time:
starts from several lists still share no measured order,
though a-batch-started-in-turn counts adds in flight.
Overtaken:
none of the three.
Same as:
6563 pairs with 6556.

### 6577

Verdict:
no longer holds.
Met by:
a real run (a refusal on the loaded host of 2026-11-26).
Loss:
nothing a user meets:
the owner answer of 2026-11-29 chose the wait past QUIESCE_BOUND up to a measured five-minute ceiling,
now in bounded_run.rs.
Overtaken:
none of the three.
Same as:
6577 is the same bound family as 6555.

### 6578

Verdict:
no longer holds.
Met by:
a real run (twelve empty scopes were seen on 2026-11-27).
Loss:
nothing a user meets:
control_group::sweep::sweep_scopes now stops empty scope units an earlier run left.
Overtaken:
none of the three.
Same as:
none in this list.

### 6628

Verdict:
holds.
Met by:
a real run (ten controls failed once after a manager reexec on 2026-11-27).
Loss:
time:
no measurement reproduces it and the next refusal's words are awaited.
Overtaken:
none of the three.
Same as:
6628 is the same discovery as 6629.

### 6629

Verdict:
holds.
Met by:
a real run (the 20.55 times cost was measured in a container with no manager).
Loss:
time:
the reopened residue still asks five times when a dead manager left its socket.
Overtaken:
none of the three.
Same as:
6629 is the same discovery as 6628.

### 6637

Verdict:
holds.
Met by:
a real run (toml-edit/core:test:unit failed against a dist from 2026-10-25).
Loss:
a wrong result a user meets and time:
package test:unit tasks still run against a stale dist they do not build.
Overtaken:
none of the three.
Same as:
6637 is the same shape as 6660.

### 6642

Verdict:
holds.
Met by:
a reader's observation (counts over the merge diff).
Loss:
nothing a user meets:
the remaining question on line breaks is a planning proposal.
Overtaken:
split of the Git wrapper's crate (the wrapper doc comments and file paths moved).
Same as:
none in this list.

### 6643

Verdict:
holds.
Met by:
a real run (the skip line was measured on 2026-11-27).
Loss:
nothing a user meets:
a skip now exits 3,
but who provides the driver and the findings count remain open.
Overtaken:
none of the three.
Same as:
none in this list.

### 6647

Verdict:
holds.
Met by:
a real run (the 5000 ms verification line printed once on 2026-11-27).
Loss:
nothing a user meets:
the 5000 ms bound and its words are unchanged.
Overtaken:
none of the three.
Same as:
6647 is the same package family as 6652.

### 6648

Verdict:
no longer holds.
Met by:
a real run (the command failed on 2026-11-27 after the removal happened).
Loss:
nothing a user meets:
dd2c082445 answers exit 0 with one line,
and the live-service reproduction remains undone.
Overtaken:
split of the Git wrapper's crate (the removal source and control paths moved).
Same as:
none in this list.

### 6650

Verdict:
no longer holds.
Met by:
a real run (the control failed at its 20 s bound on 2026-11-28).
Loss:
nothing a user meets:
the measurement merged as 9510d34b18 and CLEAN_UP_STEP cites it;
owner sign-off remains open.
Overtaken:
none of the three.
Same as:
6650 is the same class as 6656 and 6659.

### 6651

Verdict:
holds.
Met by:
a real run (a run ended pi-not-stopped on 2026-11-27).
Loss:
a wrong result a user meets:
the summary reads as a failed run though the work was pushed.
Overtaken:
none of the three.
Same as:
6651 pairs with 6556.

### 6652

Verdict:
holds.
Met by:
a real run (the flush-deadline control failed once on 2026-11-28).
Loss:
time:
a false red on a loaded host with no cause.
Overtaken:
none of the three.
Same as:
6652 is the same package family as 6647.

### 6654

Verdict:
holds.
Met by:
a real run (met on 2026-11-28 while building a fixture).
Loss:
a wrong result a user meets:
the linter reports a readable #[path] file as unreadable.
Overtaken:
none of the three.
Same as:
none in this list.

### 6656

Verdict:
holds.
Met by:
a real run (four controls failed in the gate on 05cf4c8820 with no available memory).
Loss:
time:
a red whole gate from wall-clock bounds on a starved host.
Overtaken:
split of the Git wrapper's crate (the native_binary test paths moved).
Same as:
6656 is the same class as 6650 and 6659.

### 6657

Verdict:
holds.
Met by:
a real run (a merge was unpushed for 150 s on 2026-11-28).
Loss:
work and time:
doctor now reports the stale owed entry (035b9bf5dd),
but the late push and the blocking question are unanswered.
Overtaken:
none of the three.
Same as:
none in this list.

### 6658

Verdict:
holds.
Met by:
a real run (a batch of three with sessionOf as a path ended with a stack trace).
Loss:
time:
a path value still joins under the runs folder,
and the sentence names the paths looked for rather than the entry and its form.
Overtaken:
none of the three.
Same as:
none in this list.

### 6659

Verdict:
no longer holds.
Met by:
a real run (the case failed in one of three suite runs on 2026-11-28).
Loss:
nothing a user meets:
the case now gates both starts with STARTS_TO_MEET_ENV so they are rivals.
Overtaken:
none of the three.
Same as:
6659 is the same class as 6650 and 6656.

### 6660

Verdict:
holds.
Met by:
a real run (a stale built copy was measured for mvm).
Loss:
a wrong result a user meets:
mvm is fixed,
while the other stale-build commands are not shown fixed.
Overtaken:
none of the three.
Same as:
6660 is the same shape as 6637.

### 6662

Verdict:
no longer holds.
Met by:
a reader's observation and a round's measurement on OVHcloud.
Loss:
nothing a user meets:
create and clone refuse a held name and destroy --by id exits the ambiguous state.
Overtaken:
none of the three.
Same as:
none in this list.

### 6663

Verdict:
no longer holds.
Met by:
a reader's observation (read from source,
nothing measured against Hetzner).
Loss:
nothing a user meets:
hetzner destroy now waits on the delete action through waitForDeleteActions.
Overtaken:
none of the three.
Same as:
none in this list.

### 6681

Verdict:
holds.
Met by:
a real run (measured by hand in a guest with pnpm 12.23.0 on 2026-11-28).
Loss:
a wrong result a user meets:
an offline pnpm install of a registry dependency still fails in a ZFS clone.
Overtaken:
ZFS checkout move (the checkout now runs on ZFS since 2026-12-13,
so the layout is live).
Same as:
none in this list.

### 6688

Verdict:
no longer holds.
Met by:
a real run (the below build failed with the eBPF diagnostic).
Loss:
nothing a user meets:
the row was taken out of the plan and mpm-shadow is now chromapm.
Overtaken:
chromapm replacing mpm-shadow (the plan format is chromapm's).
Same as:
6688 pairs with 6381.

### 6718

Verdict:
no longer holds.
Met by:
a real run (lint:oxlint reported 21 errors and 27 warnings on 2026-11-29).
Loss:
nothing a user meets:
both findings the 2026-12-02 comment names are fixed in 1bd8c77c04 and 5056c71b77,
and the full count was not rerun.
Overtaken:
none of the three.
Same as:
none in this list.
