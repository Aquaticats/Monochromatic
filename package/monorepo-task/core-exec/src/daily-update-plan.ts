/**
 The ordered steps of the daily update and the files each group may change.

 Rationale: `doc/planning/toolchain-always-latest.md` ("The daily update") explains why the order is what it is and why
 each group lands or fails as a unit.

 @module
 */

import { dirname, } from 'node:path';

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE: number = MILLISECONDS_PER_SECOND * SECONDS_PER_MINUTE;

/**
 Minutes a lock re-resolution may run.
 Measured at under one minute (`doc/planning/toolchain-always-latest.md`, "Measured run"); the bound only stops a hung registry.
 */
const RESOLVE_MINUTES = 15;

/**
 Minutes an install, dependency update, catalog tightening or file sync may run.
 The measured longest was under one minute on warm caches; a cold toolchain download is the case this bound covers.
 */
const INSTALL_MINUTES = 45;

/**
 Longest a lock re-resolution may run, in milliseconds.
 */
export const RESOLVE_TIMEOUT_MS: number = RESOLVE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Longest an install, a dependency update, a catalog tightening or a file sync may run, in milliseconds.
 */
export const INSTALL_TIMEOUT_MS: number = INSTALL_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Which repository-relative paths a group or step covers: whole paths, and paths that end in a suffix.
 */
export type PathSelector = {
  /**
   Paths covered exactly, for example `pnpm-lock.yaml`.
   */
  readonly exact: readonly string[];
  /**
   Suffixes whose paths are covered at any depth, for example `/Cargo.lock`.
   */
  readonly suffixes: readonly string[];
};

/**
 One command the update runs, always through `mise run` or `mise exec` so the repository's own tasks and shadows apply.
 */
export type UpdateCommand = {
  /**
   Words of the command, kept for the log and for the failure message.
   */
  readonly label: string;
  /**
   Program and arguments, spawned without a shell.
   */
  readonly argv: readonly string[];
  /**
   Longest the command may run before it is stopped, in milliseconds.
   */
  readonly timeoutMs: number;
  /**
   Whether this command can hold a tool whose lookup failed and end with its own held status instead of a failure, so
   the step lands the lock it wrote and names the tools it held. Only a plain `mpm-shadow update` does this
   (`THE_UPDATE_HELD_TOOLS_EXIT_CODE` in `daily-update-update-report.ts`).
   */
  readonly holdsTools?: boolean;
  /**
   Whether a failure of this command is the echo of a hold this step already took: the command that installs refuses a
   plan the held tools left ahead of the lock, and says so in words of its own (see
   `installSaysThePlanIsAhead` in `daily-update-run-steps.ts`).
   */
  readonly refusesAPlanAheadOfTheLock?: boolean;
};

/**
 One step: commands that succeed or fail together.
 */
export type UpdateStep = {
  /**
   Name used in the log, the notification and the commit body.
   */
  readonly name: string;
  /**
   Commands in order; the first failure ends the step.
   */
  readonly commands: readonly UpdateCommand[];
  /**
   Whether a failure of this step still lets the group's later steps run.
   A soft step restores its own files and is reported; a hard step restores the whole group and ends it.
   */
  readonly soft: boolean;
  /**
   Files this step may change, restored after a failure.
   */
  readonly touches: PathSelector;
};

/**
 What a group does when a resolution its steps run is refused over peer dependencies: which file declares the family's
 versions, which file records the version that resolution was resolved from, which file keeps what the run held back, and
 the command that re-records the declarations in the lock once a hold is lifted.
 */
export type PeerHold = {
  /**
   The catalog file whose default catalog a hold writes the held version into, for the length of one retry.
   */
  readonly declarations: string;
  /**
   The lock whose catalog record says which version the family last resolved to.
   */
  readonly lock: string;
  /**
   The file this machine's holds are written down in, outside the files the group commits.
   */
  readonly record: string;
  /**
   The command that makes the lock record the declarations again, which a hold's catalog value leaves out of step.
   */
  readonly refresh: UpdateCommand;
};

/**
 A group: the steps whose files land in one commit, or fail to land together.
 */
export type UpdateGroup = {
  /**
   Name used in the log and the notification.
   */
  readonly name: string;
  /**
   Subject of the commit that lands the group; empty for a group whose files are outside the repository.
   */
  readonly commitSubject: string;
  /**
   Files the group may change and commit.
   */
  readonly owns: PathSelector;
  /**
   Absolute paths outside the repository that the group changes and restores on failure but never commits.
   */
  readonly externalFiles: readonly string[];
  /**
   The external file whose absence means this machine has nothing for the group to do, and the one line the run says
   when it is absent. Such a group runs no step and reports `unchanged`; its absence is not a failure, because a machine
   that never had the toolchain the group maintains owes it nothing.
   */
  readonly absentMeansNothingToDo?: {
    /**
     Absolute path of the file whose absence says there is nothing to do here.
     */
    readonly path: string;
    /**
     One line for the journal, naming the missing file and what makes one.
     */
    readonly line: string;
  };
  /**
   Steps in the order they run.
   */
  readonly steps: readonly UpdateStep[];
  /**
   How a step holds a family back when pnpm refuses its resolution over peers, for a group whose steps run pnpm.
   */
  readonly peerHold?: PeerHold;
};

/**
 Whether a selector covers a repository-relative path.

 @param selector - the selector

 @param repositoryPath - repository-relative path

 @returns true when the path is listed or ends with a listed suffix

 @example
 ```ts
 selects({ selector: { exact: ['a',], suffixes: ['/b',], }, repositoryPath: 'x/b', },); // true
 ```
 */
export function selects({
  selector,
  repositoryPath,
}: {
  readonly selector: PathSelector;
  readonly repositoryPath: string;
},): boolean {
  return selector.exact
    .includes(repositoryPath,)
    || selector.suffixes
      .some(function endsWithSuffix(suffix,) {
        return repositoryPath.endsWith(suffix,);
      },);
}

/**
 Builds a mise task command.

 @param task - task name, for example `toolchain:update`

 @param timeoutMs - longest the task may run

 @returns the command

 @example
 ```ts
 miseTask({ task: 'toolchain:update', timeoutMs: RESOLVE_TIMEOUT_MS, },);
 ```
 */
export function miseTask({
  task,
  timeoutMs,
}: {
  readonly task: string;
  readonly timeoutMs: number;
},): UpdateCommand {
  return {
    label: `mise run ${task}`,
    argv: [
      'mise',
      'run',
      task,
    ],
    timeoutMs,
  };
}

/**
 Builds a command that runs inside the mise environment, so the repository's `.cache` shadows are on `PATH`.

 @param words - program and arguments

 @param timeoutMs - longest the command may run

 @returns the command

 @example
 ```ts
 miseExec({ words: ['cargo-shadow', 'update',], timeoutMs: INSTALL_TIMEOUT_MS, },);
 ```
 */
export function miseExec({
  words,
  timeoutMs,
}: {
  readonly words: readonly string[];
  readonly timeoutMs: number;
},): UpdateCommand {
  return {
    label: `mise exec -- ${words.join(' ',)}`,
    argv: [
      'mise',
      'exec',
      '--',
      ...words,
    ],
    timeoutMs,
  };
}

/**
 The repository toolchain group's files: the lock, the plan it is resolved from, and the Dylint library's toolchain file
 the generator writes from the lock's `rust` row.
 */
const TOOLCHAIN_LOCK: PathSelector = {
  exact: [
    'toolchain.lock.json',
    'package/linter/monochromatic-lint-closure/rust-toolchain.toml',
  ],
  suffixes: [],
};

/**
 The file the pnpm catalog is declared in, which a hold writes a family's version into for one retry.
 */
const WORKSPACE_FILE = 'pnpm-workspace.yaml';

/**
 The lock that records what each catalog entry resolved to, which is the version a hold puts a family back to.
 */
const PNPM_LOCK_FILE = 'pnpm-lock.yaml';

/**
 The pnpm files the dependency group changes.
 */
const PNPM_FILES: PathSelector = {
  exact: [
    PNPM_LOCK_FILE,
    WORKSPACE_FILE,
  ],
  suffixes: [],
};

/**
 The Cargo lock files at any depth.
 */
const CARGO_LOCKS: PathSelector = {
  exact: ['Cargo.lock',],
  suffixes: ['/Cargo.lock',],
};

/**
 The Rust catalog, the manifests it renders into and the lock files.
 */
const RUST_DEPENDENCY_FILES: PathSelector = {
  exact: [
    'rust-catalog.toml',
    'Cargo.lock',
    'Cargo.toml',
  ],
  suffixes: [
    '/Cargo.lock',
    '/Cargo.toml',
  ],
};

/**
 The file this machine's dependency holds are written down in, beside the update's other state.
 */
const DEPENDENCY_HOLDS_FILE = '.cache/toolchain-daily-update-holds.json';

/**
 Everything the dependency group may change.
 */
const DEPENDENCY_FILES: PathSelector = {
  exact: [
    ...PNPM_FILES.exact,
    ...RUST_DEPENDENCY_FILES.exact,
  ],
  suffixes: RUST_DEPENDENCY_FILES.suffixes,
};

/**
 Files that no step of a group changes.
 */
const NO_FILES: PathSelector = {
  exact: [],
  suffixes: [],
};

/**
 File name of the machine-global plan, beside the lock in the same scope folder (`scope.rs`, `global_scope`: both files
 are joined onto the profile's `monochromatic-dev/toolchain`).
 */
const GLOBAL_PLAN_FILE_NAME = 'toolchain.plan.jsonc';

/**
 The one line the run says on a machine whose global plan is not there.

 @param globalPlanPath - absolute path of the missing plan

 @returns the line, without a newline

 @example
 ```ts
 noGlobalPlanLine('/home/x/.config/monochromatic-dev/toolchain/toolchain.plan.jsonc',);
 ```
 */
export function noGlobalPlanLine(globalPlanPath: string,): string {
  return `machine-global toolchain: no plan at ${globalPlanPath}, so this machine has no machine-global toolchain to `
    + 'update and nothing was changed; a plan is written there by hand or seeded from the tools an older install left, '
    + 'and mpm-shadow only adds tools to a plan that already exists';
}

/**
 Builds the groups for a machine whose global toolchain lock sits at a path.

 @param globalLockPath - absolute path of the machine-global `toolchain.lock.json`

 @returns the groups in the order they run

 @example
 ```ts
 const groups = dailyUpdateGroups({ globalLockPath: '/home/user/.config/monochromatic-dev/toolchain/toolchain.lock.json', },);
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
          'toolchain.plan.jsonc',
        ],
        suffixes: [],
      },
      externalFiles: [],
      steps: [
        {
          name: 'update and install the repository toolchain',
          commands: [
            {
              ...miseTask({
                task: 'toolchain:update',
                timeoutMs: RESOLVE_TIMEOUT_MS,
              },),
              // A plain `update` holds the tool whose lookup failed, moves the rest and ends with its held status, so the
              // step lands the lock it wrote and the owner reads which tool is held instead of losing the whole night.
              holdsTools: true,
            },
            {
              ...miseTask({
                task: 'toolchain:install',
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              // A held tool the lock has no row for leaves the plan ahead of the lock, and `install` refuses exactly that
              // (`package/mpm-shadow/cli/README.md`, "Installing a plan that is ahead of the lock"): the refusal is the
              // hold's echo and never costs the night the lock the update just wrote.
              refusesAPlanAheadOfTheLock: true,
            },
            // The Dylint library `rust/avoidable-closure` reads its compiler from a generated toolchain file, so a lock
            // move and the file that follows it are one commit; a run that skipped this would leave the file naming
            // last night's nightly, which the file's own control refuses.
            miseTask({
              task: 'toolchain:rust-toolchain-file',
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
              ...miseTask({
                task: 'toolchain:update:global',
                timeoutMs: RESOLVE_TIMEOUT_MS,
              },),
              holdsTools: true,
            },
            {
              ...miseTask({
                task: 'toolchain:install:global',
                timeoutMs: INSTALL_TIMEOUT_MS,
              },),
              refusesAPlanAheadOfTheLock: true,
            },
          ],
          soft: false,
          touches: NO_FILES,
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
        refresh: miseExec({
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
          commands: [miseTask({
            task: 'deps:update',
            timeoutMs: INSTALL_TIMEOUT_MS,
          },),],
          soft: true,
          touches: PNPM_FILES,
        },
        {
          name: 'update the Cargo locks',
          commands: [miseExec({
            words: [
              'cargo-shadow',
              'update',
            ],
            timeoutMs: INSTALL_TIMEOUT_MS,
          },),],
          soft: true,
          touches: CARGO_LOCKS,
        },
        {
          name: 'tighten the catalogs, render the manifests, make every lock satisfy them',
          commands: [
            miseTask({
              task: 'catalog:tighten',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            miseTask({
              task: 'sync:files',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            miseExec({
              words: [
                'pnpm',
                'install',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The proof that the lock records the catalog and the manifest edits this step just wrote: the frozen
            // install the release workflows run, so a lock left out of step fails here and the tail lands nothing
            // instead of failing a release days later (doc/troubleshooting/pnpm-frozen-install-validation-drift.md).
            miseExec({
              words: [
                'pnpm',
                'install',
                '--frozen-lockfile',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            miseExec({
              words: [
                'cargo-shadow',
                'install',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            // The proof that every Cargo.lock satisfies the manifests `sync:files` just rendered: the frozen install the
            // repository's CI gate runs on every push (`.github/workflows/advisory-core.yml`, "Rust lockfile frozen
            // install"), so a lock left stale after the catalog floor moved fails here and the tail lands nothing
            // instead of landing the floor with a lock that refuses it (issue 6398). `sync:files` and
            // `cargo-shadow install` are the writers; `check:files` and this command are their frozen checks, and no
            // rule in `file-enforcer.config.jsonc` covers a `Cargo.lock`, so `check:files` cannot see one.
            // The plain install already refuses and restores a stale lock, so this gate adds no verdict it could not
            // reach; what it adds is the verdict before the push, from the same command the gate would run after it.
            miseExec({
              words: [
                'cargo-shadow',
                'install',
                '--frozen-lockfile',
              ],
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
            miseTask({
              task: 'check:files',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
          ],
          soft: false,
          touches: DEPENDENCY_FILES,
        },
      ],
    },
  ];
}
