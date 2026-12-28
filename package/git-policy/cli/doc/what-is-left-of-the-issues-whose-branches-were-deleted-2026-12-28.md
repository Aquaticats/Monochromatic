# What is left of the issues whose branches were deleted on 2026-12-28

**Written by Claude**.
Read on 2026-12-28 against `origin/main` at `d5535ba49e2`:
each issue with `gh issue view <n> --comments`,
the source lines named here,
and `git cat-file -t` for each deleted branch tip the issues name.
Unapproved and non-final;
the owner declares completion.
This page cites no owner acceptance,
rejection or requested edits.
No source was changed,
no branch was brought back,
nothing was posted and no issue was closed.

## Issue 6383

The wish is a guarded command that refuses to overwrite work existing nowhere else and reads the command line and path as Git does.
The branch tips `54733be64c` and `be13e799eb` are deleted and `git cat-file -t` still answers `commit` for each.

On main today:
- R1 and R3 and R4 in `66d4fb87655` (alpha.61) with controls `binary_discard_tests.rs:3940` and `the_list_of_shipped_checks_tests.rs:1655` and `command_clean_nested_repositories_tests.rs:391`.
- R5 and R7 in `874f4a832bd` (alpha.62) with controls `binary_discard_tests.rs:1402` and `binary_discard_tests.rs:1312`.
- R2 and R6 in `04de0369a3` (alpha.62) with controls `binary_discard_tests.rs:4990` and `binary_discard_tests.rs:5226`.
- R12 in `33cf2f34383` (alpha.61) with control `binary_autocorrection_tests.rs:228`.
- `git rm -f --sparse` in `f8df43bb719` (alpha.108) with control `binary_discard_tests.rs:5304`.
- Outside-worktree write warns by `cf852f4a510` (alpha.110) with control `binary_discard_tests.rs:4096` and decision `doc/decision/the-git-wrapper-only-warns-when-a-command-overwrites-a-file-outside-the-worktree.md`.
- Executable bit behind a mark by `e92de9ef453` (alpha.110) with controls `binary_discard_tests.rs:4869` and `repository_facts_the_marks_the_index_hides_tests.rs:221`.
- Tree as its command resolves it by `073c13b75db` (alpha.110) with control `binary_discard_tests.rs:2152`.
Installed `0.6.1-alpha.150` includes alpha.110 and no record shows real use meeting these repairs.
Still open is R9 where the owner said "Delete and log (Recommended)" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 479 to 482) while main saves the repository (`discarded_nested_repository.rs:71`) with control `binary_discard_tests.rs:1053`.
Safe-only states R10 R11 and R13 to R16 are not on main and `doc/discarding-branches-of-november-read-against-main-2026-12-15.md` line 495 says none loses work.
R8 is decided with plain `!git` judged and other aliases forwarded (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
Smallest left is to settle R9 or record that the save stays and then close after real use of an installed release shows the loss-state repairs.
```text
# comment for issue 6383, package/git-policy/cli/doc/what-is-left-of-the-issues-whose-branches-were-deleted-2026-12-28.md
All loss states this issue names are on main in another form and go out with 0.6.1-alpha.110, which installed 0.6.1-alpha.150 carries: R1 to R7 and R12 through 66d4fb87655, 874f4a832bd, 04de0369a3 and 33cf2f34383; rm -f --sparse through f8df43bb719; the outside-worktree write warns by decision through cf852f4a510; the executable bit behind a mark through e92de9ef453; and a tree resolved as its command resolves it through 073c13b75db. Still open is R9: the owner answered "Delete and log (Recommended)" while main saves the nested repository, which loses nothing but contradicts the record. The safe-only states R10, R11 and R13 to R16 lose nothing and stay stated limits. Keep open with a new text naming R9 and real use of an installed release for the rest.
```
Verdict is keep open with a new text.

## Issue 6401

The wish is the never-fail commit protocol designed on 2026-11-03 and 2026-11-04 whose design record and models lived only on `1fc759ba80` and `11829f62e5` until the tokio commit path landed.
The branches are deleted and `git cat-file -t` still answers `commit` for each commit the issue names.
The design record is still readable as a blob at `1fc759ba80:doc/planning/cli-git-commits-never-fail.md` of 268891 bytes and the models tree at `11829f62e5` while no ref points at either.

A later decision in `doc/decision/owner-answers-of-2026-12-28-on-waste.md:309` voids keeping them with "Simply delete every branch that we can't prove is in use right now."
It adds at lines 321 to 323 "711 of them had commits that are not on `main`,
and that work is given up.
No copy of it was bundled."
Nothing is broken on main today and the rules stand in `SPEC.md:14279` and the owner answers stand in `doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md`.
Issue 6364 is closed on 2026-12-03 and the planning page records its commit-path step not landed (`doc/planning/what-is-left-to-build-of-the-commit-design-of-early-november.md:640`).
Smallest left is to correct the stale README sentence at `package/git-policy/cli/README.md` lines 13332 to 13334 then close.
```text
# comment for issue 6401, package/git-policy/cli/doc/what-is-left-of-the-issues-whose-branches-were-deleted-2026-12-28.md
The branches this issue was filed to keep are deleted under the owner's decision of 2026-12-28: "Simply delete every branch that we can't prove is in use right now", and "711 of them had commits that are not on main, and that work is given up. No copy of it was bundled." The design record and protocol models are still readable by hash at 1fc759ba80 and 11829f62e5, but no ref points at them, and none is brought back. Nothing is broken on main; the owner rules stand in SPEC.md, and the owner answers stand in the decision records. The stale line I found is README.md lines 13332 to 13334, which still says these branches are kept on origin. Close now.
```
Verdict is close now.

## Issue 6426

The wish is an umbrella for held branches covering a typed push of a branch not checked out and the relink wake and a landing that never waits and a retiring service and a bounded stopped push.
Each named branch tip is deleted and `git cat-file -t` still answers `commit` for each hash this issue names.

On main today:
- Package repair F27 by `97de3f20596` (alpha.110) with `package_repair_tree_clone_placing.rs` lines 176 to 185 and control `package_repair_tree_clone_placing_tests.rs:271`.
- Retry plan F18 by `71bd7ac7b1b` (alpha.130) with controls `service_push_retry_tests.rs:4074` and `service_push_retry_tests.rs:4135`.
- Push naming F4 by `3a12c27855` (alpha.61) with `the_stacking_of_a_failed_push.rs:260` and control `binary_push_stacking_tests.rs:432`.
- Landing waits and pool and slow lane and exit bound and stopped push are on main in another form or replaced (`doc/what-the-branches-held-for-the-zfs-switch-still-hold.md` lines 210 to 263).
Still open is the owner answer of 2026-11-12 that wants auto merge also for a typed push of a branch not checked out (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:367-370`) and the 2026-12-15 trial on alpha.107 saw Git refuse with no merge made and nothing lost.
A gate record on a stopped mount has no ceiling (`doc/commit-and-push-branches-of-november-read-against-main-2026-12-15.md:376`) and the repository-location read calls `std::fs::canonicalize` on the caller's thread (`repository_location_without_git.rs:154`) against "nothing should ever wait forever or indefinitely" (`SPEC.md:17007`).
Installed alpha.150 carries alpha.110 and alpha.130 and no record shows a person's real use meeting the loss repairs.
Smallest left is to retry the 2026-12-15 push trial on installed `0.6.1-alpha.150` and file the unbounded reads as tasks or drop them and the loss states need only real use evidence.
```text
# comment for issue 6426, package/git-policy/cli/doc/what-is-left-of-the-issues-whose-branches-were-deleted-2026-12-28.md
The loss states named here are mended on main and carried by installed 0.6.1-alpha.150: F27 by 97de3f20596 (alpha.110) and F18 by 71bd7ac7b1b (alpha.130). F4 is fixed by 3a12c27855 (alpha.61), and the landing, exit-bound and stopped-push branches are on main in another form or replaced. What stays open is the owner's answer that auto merge is wanted also for a typed push of a branch not checked out: the 2026-12-15 trial on alpha.107 saw no merge made and nothing lost, and the built-program control at binary_push_stacking_tests.rs:432 does not cover the trial's linked-worktree state. Also open are the reads with no ceiling on a stopped mount, the gate record and the repository-location read, which lose nothing and wait. Keep open with a new text naming those.
```
Verdict is keep open with a new text.

## Issue 6435

The wish is that the wrapper's container gate and every release workflow build with the dated nightly the lock records.
That is on main since `70cfb45dd6` (release alpha.61 of 2026-12-02) as `.github/actions/rust-toolchain-setup/action.yml:40` runs `package/monorepo-task/core-exec/src/rust-toolchain-setup.ts` which reads `.tools.rust.version` (`rust-toolchain-setup.ts:52`) and writes `RUSTUP_TOOLCHAIN` (`rust-toolchain-setup.ts:82`).
The workflows use it at `.github/workflows/cargo-publish.yml:260` and `:450` and `package/git-policy/cli/native-test-base.Containerfile:41,73,74` requires the argument and installs it.
The note is corrected at `doc/planning/rust-nightly-always-latest.md:116` and controls are `rust-toolchain-setup.unit.test.ts` and `toolchain-lock-workflow-toolchains.unit.test.ts:308,373` and `shared_container_base_controls.rs:305`.
Whole rented gates passed in `f5340fb4e4` and `ced9ff389e` and `86b16aeb2d` and a cross-vendor review is recorded in the issue comment of 2026-12-11 and installed `0.6.1-alpha.150` carries alpha.61.
Still open is issue 1829 which is OPEN on 2026-12-28 and the issue's own done names its closure against the workflow change and the owner chose "Keep open,
name remainder (Recommended)" on 2026-12-15.
Smallest left is to close 1829 against the merged workflow change and then the owner signs off and closes this issue.
```text
# comment for issue 6435, package/git-policy/cli/doc/what-is-left-of-the-issues-whose-branches-were-deleted-2026-12-28.md
Everything the issue asks for is on main since 70cfb45dd6 (alpha.61): the action reads .tools.rust.version and exports RUSTUP_TOOLCHAIN, the workflows use it, the gate image installs the argument it is given, the planning note is corrected, and the whole rented gates pass. A cross-vendor review is recorded in the comment of 2026-12-11, and installed 0.6.1-alpha.150 carries it. Only the issue's own condition remains: issue 1829 is still OPEN, and the owner has not signed off. Keep open with a new text naming 1829 closure and owner sign-off as the only remainder.
```
Verdict is keep open with a new text.

## Issue 6446

The wish is that `native:build` fails rather than leaving another checkout's program at the path while saying `Finished`.
On main today `//package/git-policy/cli:native:build` (`package/git-policy/cli/BUILD:6927`) and `native:build:release` (`package/git-policy/cli/BUILD:7234`) run `build_fresh` in `package/git-policy/cli.container-tests/src/bin/build_fresh.rs`.
The step refuses a foreign target directory (`fresh_build_steps.rs:354`) and builds (`fresh_build_steps.rs:461`) with controls `fresh_build_step_cases.rs:348,376,425` and diagnosis `doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`.
The branch tip `4d20120f3a` is deleted and `git cat-file -t 4d20120f3a` still answers `commit`.
The work landed through `fec9e4e9de` (alpha.61) and the Rust step is at alpha.137 and installed `0.6.1-alpha.150` carries it.
A cross-vendor review and the ZFS check are recorded in the issue comment of 2026-12-11 and real `mise run //package/git-policy/cli:native:build` runs against this crate are recorded at `doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md` lines 81 to 99 (2026-12-13).
Still open is only the owner's sign-off and no code or evidence condition remains.
```text
# comment for issue 6446, package/git-policy/cli/doc/what-is-left-of-the-issues-whose-branches-were-deleted-2026-12-28.md
The symptom is mended on main through fec9e4e9de (alpha.61), and the Rust step at alpha.137 is carried by installed 0.6.1-alpha.150. The step refuses a foreign target directory and builds the crate, with controls at fresh_build_step_cases.rs lines 348, 376 and 425, and the diagnosis is on main. A cross-vendor review and the ZFS check are recorded in the comment of 2026-12-11, and real native:build runs against this crate are recorded at doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md lines 81 to 99. Only the owner's sign-off remains. Keep open with a new text saying so.
```
Verdict is keep open with a new text.
