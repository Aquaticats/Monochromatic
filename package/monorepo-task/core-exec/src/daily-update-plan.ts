/**
 The ordered steps of the daily update and the files each group may change.

 Rationale: `doc/planning/toolchain-always-latest.md` ("The daily update") explains why the order is what it is and why
 each group lands or fails as a unit.

 This module reads nothing from outside itself, the clock included. The two pnpm metadata-mirror commands ask for the
 instant their step starts, and for the one a second before it, as their fixed reference times
 ({@link atStepStart} in `daily-update-plan-shapes.ts`). A fixed reference time is part of pnpm's verification-cache key
 and no verdict written before it holds one, so those two commands run the lockfile gate instead of answering from a
 record (see the commands' own comments).

 @module
 */

import { dirname, } from 'node:path';

import {
  DEPENDENCY_FILES,
  DEPENDENCY_HOLDS_FILE,
  GLOBAL_PLAN_FILE_NAME,
  GRADLE_CHECKSUM_FILES,
  MIRROR_WRITE_REFERENCE_OFFSET_MS,
  NO_FILES,
  PLAYWRIGHT_DOCKERFILE,
  PNPM_FILES,
  PNPM_FILES_AND_PLAYWRIGHT_IMAGE,
  PNPM_LOCK_FILE,
  RUST_DEPENDENCY_FILES,
  TOOLCHAIN_LOCK,
  WORKSPACE_FILE,
} from './daily-update-plan-paths.ts';

import { cargoUpdateCommands, } from './daily-update-cargo-update-commands.ts';

import {
  ANDROID_NDK_PROGRAM,
  GRADLE_CHECKSUMS_STEP_PROGRAM,
  INSTALL_TIMEOUT_MS,
  MILLISECONDS_PER_SECOND,
  RENTED_CHECKSUM_WRITE_TIMEOUT_MS,
  pantsTask,
  programCommand,
  type PathSelector,
  RESOLVE_TIMEOUT_MS,
  type UpdateGroup,
} from './daily-update-plan-shapes.ts';

export {
  atStepStart,
  GRADLE_CHECKSUMS_STEP_PROGRAM,
  INSTALL_AGAIN_FROM_THE_RESTORED_LOCK,
  INSTALL_TIMEOUT_MS,
  MILLISECONDS_PER_SECOND,
  pantsTask,
  programCommand,
  type PathSelector,
  type PeerHold,
  RESOLVE_TIMEOUT_MS,
  selects,
  type UpdateCommand,
  type UpdateGroup,
  type UpdateStep,
} from './daily-update-plan-shapes.ts';

/**
 The one line the run says on a machine whose global plan is not there.

 @param globalPlanPath - absolute path of the missing plan

 @returns the line, without a newline

 @example
 ```ts
 noGlobalPlanLine('~/.config/monochromatic-dev/toolchain/chromapm.plan.jsonc',);
 ```
 */
export function noGlobalPlanLine(globalPlanPath: string,): string {
  return `machine-global toolchain: no plan at ${globalPlanPath}, so this machine has no machine-global toolchain to `
    + 'update and nothing was changed; a plan is written there by hand or seeded from the tools an older install left, '
    + 'and chromapm only adds tools to a plan that already exists';
}

/**
 Builds the groups for a machine whose global toolchain lock sits at a path.

 @param globalLockPath - absolute path of the machine-global `chromapm.lock.json`

 @returns the groups in the order they run

 @example
 ```ts
 const groups = dailyUpdateGroups({ globalLockPath: '~/.config/monochromatic-dev/toolchain/chromapm.lock.json', },);
 ```
 */
export function dailyUpdateGroups({
  globalLockPath,
}: {
  readonly globalLockPath: string;
},): readonly UpdateGroup[] {
  /**
   Absolute path of the machine-global plan, beside its lock.
   */
  const globalPlanPath = `${dirname(globalLockPath,)}/${GLOBAL_PLAN_FILE_NAME}`;
  return [
    {
      name: 'repository toolchain',
      commitSubject: 'chore(toolchain): daily update of the repository toolchain lock',
      owns: {
        exact: [
          ...TOOLCHAIN_LOCK.exact,
          'chromapm.plan.jsonc',
        ],
        suffixes: [],
      },
      externalFiles: [],
      steps: [
        {
          name: 'update and install the repository toolchain',
          commands: [
            {
              ...pantsTask({
                task: 'chromapm:update',
                timeoutMs: RESOLVE_TIMEOUT_MS,
              },),
              // A plain `update` holds the tool whose lookup failed, moves the rest and ends with its held status, so the
              // step lands the lock it wrote and the owner reads which tool is held instead of losing the whole night.
              holdsTools: true,
            },
            {
              ...pantsTask({
                task: 'chromapm:install',
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              // A held tool the lock has no row for leaves the plan ahead of the lock, and `install` refuses exactly that
              // (`package/chromapm/cli/README.md`, "Installing a plan that is ahead of the lock"): the refusal is the
              // hold's echo and never costs the night the lock the update just wrote.
              refusesAPlanAheadOfTheLock: true,
              // A row whose install failed goes back to the lock's old row alone, while every row that installed keeps
              // its new version.
              putsFailedToolsBackIn: 'chromapm.lock.json',
            },
            // No lock row names the Android NDK: it is the highest one GitHub's machines carry, so this command asks which
            // that is and installs it when this computer has another. Without a network the one it has stays.
            programCommand({
              words: [
                'node',
                ANDROID_NDK_PROGRAM,
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The Dylint library `rust/avoidable-closure` reads its compiler from a generated toolchain file, so a lock
            // move and the file that follows it are one commit; a run that skipped this would leave the file naming
            // last night's nightly, which the file's own control refuses.
            pantsTask({
              task: 'chromapm:rust-toolchain-file',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // `playwright.Dockerfile` restates the lock's `bun` row in three `ARG` lines because a Docker build of a
            // repository-root file cannot read the lock, and the owner chose that each nightly move of bun rewrites them
            // in the same commit as the lock (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
            // section "The owner's answers on `playwright.Dockerfile`"). The `FROM` line's Playwright version follows
            // `pnpm-lock.yaml` in the dependency group below. The file is in `touches`, so a step that fails puts it
            // back with the lock.
            pantsTask({
              task: 'chromapm:playwright-dockerfile-bun-pin',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
          ],
          soft: false,
          touches: TOOLCHAIN_LOCK,
        },
      ],
    },
    {
      name: 'machine-global toolchain',
      commitSubject: '',
      owns: NO_FILES,
      externalFiles: [globalLockPath,],
      absentMeansNothingToDo: {
        path: globalPlanPath,
        line: noGlobalPlanLine(globalPlanPath,),
      },
      steps: [
        {
          name: 'update and install the machine-global toolchain',
          commands: [
            {
              ...pantsTask({
                task: 'chromapm:update:global',
                timeoutMs: RESOLVE_TIMEOUT_MS,
              },),
              holdsTools: true,
            },
            {
              ...pantsTask({
                task: 'chromapm:install:global',
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              refusesAPlanAheadOfTheLock: true,
              putsFailedToolsBackIn: globalLockPath,
            },
          ],
          soft: false,
          touches: NO_FILES,
        },
      ],
    },
    // A group of its own, so that a repository that refuses a library, or content that changed under a version, holds
    // back nothing else. Writing a file builds its project, so it happens on a rented machine and the file is brought
    // back. The step rents nothing when each build's declarations are those its file was written from; the owner asked
    // the daily update to write the files by itself
    // (`doc/decision/gradle-builds-switch-to-the-other-library-site-by-themselves-and-check-every-library.md`).
    {
      name: 'Gradle library checksums',
      commitSubject: 'chore(*): daily update of the Gradle library checksum files',
      owns: GRADLE_CHECKSUM_FILES,
      externalFiles: [],
      steps: [
        {
          name: 'write the checksum file of each Gradle build whose library declarations changed',
          commands: [programCommand({
            words: [
              'node',
              GRADLE_CHECKSUMS_STEP_PROGRAM,
            ],
            timeoutMs: RENTED_CHECKSUM_WRITE_TIMEOUT_MS,
          },),],
          soft: false,
          touches: GRADLE_CHECKSUM_FILES,
        },
      ],
    },
    {
      name: 'dependency locks',
      commitSubject: 'chore(*): daily update of the pnpm and Cargo dependency locks',
      owns: DEPENDENCY_FILES,
      externalFiles: [],
      peerHold: {
        declarations: WORKSPACE_FILE,
        lock: PNPM_LOCK_FILE,
        record: DEPENDENCY_HOLDS_FILE,
        refresh: programCommand({
          words: [
            'pnpm',
            'install',
          ],
          timeoutMs: INSTALL_TIMEOUT_MS,
        },),
      },
      steps: [
        {
          name: 'update the pnpm lock',
          commands: [{
            ...pantsTask({
              task: 'deps:update',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // `pnpm update --recursive --no-save` (`package/deps-update/cli/src/update.ts:51-55`) lays the tree down before
            // it can fail, so a night that fails here leaves an install the files put back do not name.
            installsDependencies: true,
            // An exact-version patch entry would make pnpm refuse the whole update once a newer version resolves, so
            // each patched package stays at the version its patch names for this run.
            holdsPatchedVersions: true,
          },],
          soft: true,
          touches: PNPM_FILES,
        },
        {
          name: 'update the Cargo locks',
          commands: cargoUpdateCommands(),
          soft: true,
          touches: RUST_DEPENDENCY_FILES,
        },
        {
          name: 'tighten the catalogs, render the manifests, make every lock satisfy them',
          commands: [
            pantsTask({
              task: 'catalog:tighten',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            pantsTask({
              task: 'sync:files',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            {
              ...programCommand({
                words: [
                  'pnpm',
                  'install',
                ],
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              // The plain install lays the tree down, so a failure after it leaves an install the files put back do
              // not name.
              installsDependencies: true,
            },
            // The proof that the lock records the catalog and the manifest edits this step just wrote: the frozen
            // install the release workflows run, so a lock left out of step fails here and the tail lands nothing
            // instead of failing a release days later (doc/troubleshooting/pnpm-frozen-install-validation-drift.md).
            {
              ...programCommand({
                words: [
                  'pnpm',
                  'install',
                  '--frozen-lockfile',
                ],
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              // It lays the tree down from the lock it finds before it refuses a lock that does not match the catalog.
              installsDependencies: true,
            },
            programCommand({
              words: [
                'cargo-shadow',
                'install',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The proof that every Cargo.lock satisfies the manifests `sync:files` just rendered: the frozen install the
            // repository's CI gate runs on a push that touches a Cargo file (`rust-frozen-lockfile` in
            // `.github/workflows/push-checks.yml`, whose step was `advisory-core.yml`'s "Rust lockfile frozen install"
            // until 2026-12-06), so a lock left stale after the catalog floor moved fails here and the tail lands nothing
            // instead of landing the floor with a lock that refuses it (issue 6398). `sync:files` and
            // `cargo-shadow install` are the writers; `check:files` and this command are their frozen checks, and no
            // rule in `file-enforcer.config.jsonc` covers a `Cargo.lock`, so `check:files` cannot see one.
            // The plain install already refuses and restores a stale lock, so this gate adds no verdict it could not
            // reach; what it adds is the verdict before the push, from the same command the gate would run after it.
            programCommand({
              words: [
                'cargo-shadow',
                'install',
                '--frozen-lockfile',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            pantsTask({
              task: 'check:files',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The Pants sandbox manifest records the store entries of the installed dependencies, so it follows the
            // lock and node_modules the step above just left final; it is in `DEPENDENCY_FILES`, so a later failure
            // restores it with the lock and the commit lands both together.
            pantsTask({
              task: '//package/monorepo-task/pants-build:write:sandbox-deps',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
          ],
          soft: false,
          touches: DEPENDENCY_FILES,
        },
        {
          name: 'fill the metadata mirror the offline lockfile regeneration reads, and prove the lock against it',
          commands: [
            // The metadata mirror a merge owner's offline lockfile regeneration reads is not the namespace this group's
            // resolutions write. With the trust policy and the release age this repository sets (pnpm-workspace.yaml), a
            // resolution reads the full packument and stores it filtered, in `v12/metadata-full-filtered`, while the
            // offline read answers the tarball-URL binding from `v12/metadata` and the trust check from
            // `v12/metadata-full` (doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md). An
            // entry the same process has just resolved is answered from memory, so a night that moves entries writes no
            // file into either slot the offline read uses, and a merge owner's offline regeneration then refuses the
            // moved entries until something online fetches them. This command is that fetch, and it writes the two slots
            // without touching a lock the two `pnpm install` commands of the tail left satisfying the manifests and the
            // catalog. pnpm's
            // repeat-install shortcut returns before it reads the verifier or the verification cache when nothing has
            // changed since the last install (pnpm/crates/package-manager/src/install/run/fast_path.rs:69-74, tag
            // v12.26.0), which is exactly the state this command runs in; the fixed reference time is what makes its
            // verification a cache entry of its own, since no record written before it holds one, so the gate runs and
            // fetches instead of answering from the verdict those two installs recorded
            // (pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier.rs:438-497).
            // The time is the start of this step: the steps before it resolved the lock, so what was old enough for the
            // release age then is old enough now.
            {
              ...programCommand({
                words: [
                  'pnpm',
                  'install',
                  '--lockfile-only',
                  '--config.optimisticRepeatInstall=false',
                ],
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              referenceTimeFromStepStartMs: 0,
            },
            // `playwright.Dockerfile`'s `FROM` line names the Playwright version `pnpm-lock.yaml` resolves and the digest
            // the registry answers for that release's tag. The owner chose that the daily update rewrites it in the same
            // commit as the dependency lock move
            // (`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
            // section "The daily update moves the Playwright image"). It runs after the lock is final and before the
            // proof that stays the group's last word; when the registry has no image yet or does not answer, it says so,
            // leaves the line alone and succeeds so the night goes on. The file is in `touches`, so a step that fails
            // puts it back with the lock.
            pantsTask({
              task: 'chromapm:playwright-dockerfile-image-pin',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The proof, and the group's last word: the command a merge owner runs in a tree whose lock is current and
            // which has no `node_modules`, so what the group lands is a state that command passes in. Its reference time
            // is one second before the writer's, because the verdict cache answers a run with a record
            // checked no later than the reader's (pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/
            // policy_snapshot.rs:140-171) and a proof answered from a record is evidence of nothing
            // (doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md, "What does not work").
            // `--reporter=ndjson` is what puts the gate's own answer in the journal: the default reporter prints the same
            // "passes supply-chain policies" line for a run that verified and for one that answered from a record, while
            // ndjson prints `"status":"done"` with the entry count or `"status":"cached"` with the record's instant.
            {
              ...programCommand({
                words: [
                  'pnpm',
                  'install',
                  '--lockfile-only',
                  '--offline',
                  '--config.optimisticRepeatInstall=false',
                  '--reporter=ndjson',
                ],
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              referenceTimeFromStepStartMs: -MIRROR_WRITE_REFERENCE_OFFSET_MS,
            },
          ],
          soft: false,
          touches: PNPM_FILES_AND_PLAYWRIGHT_IMAGE,
        },
      ],
    },
  ];
}
