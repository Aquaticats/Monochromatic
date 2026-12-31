/**
 The five drift checks of `.github/workflows/push-checks.yml`, run as one step each.

 A drift check compares what a tool renders with what the commit holds, and a reader of the run needs the command that
 repairs it: the replaced `advisory-core.yml` printed that `::error::` line from its own shell step. A new workflow file's
 step budget is two code lines and no shell construct, and four copies of the same "run, then say what to do" shape belong
 in one place, so this program is that place.

 The entry beside this module, `ci-push-checks-drift-check.ts`, reads `DRIFT_CHECK` and turns the failing command's
 status into the step's. Nothing here reads the environment, so a case drives every check without a runner.

 @module
 */

import {
  PANTS_PROGRAM,
  pantsCommandLineOf,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region The five checks

/**
 One program a drift check runs, and what a failure of it tells the reader to do.
 */
export type DriftCommand = {
  /**
   The program's name, found on `PATH`.
   */
  readonly file: string;
  /**
   The arguments, as the replaced step spelled them.
   */
  readonly args: readonly string[];
};

/**
 One drift check: the programs it runs, in order, and the sentence a failure prints.
 */
export type DriftCheck = {
  /**
   The name the workflow gives the check in `DRIFT_CHECK`.
   */
  readonly name: string;
  /**
   What the check compares, in words a person reads.
   */
  readonly title: string;
  /**
   The programs it runs, in the order the replaced step ran them.
   */
  readonly commands: readonly DriftCommand[];
  /**
   What a reader does about a failure, naming the task that repairs it.
   */
  readonly remedy: string;
};

/**
 The five drift checks, by the name the workflow gives each one.
 */
export const DRIFT_CHECKS: readonly DriftCheck[] = [
  {
    name: 'committed-file-outputs',
    title: 'the committed file-enforcer outputs',
    commands: [{
      file: 'file-enforcer',
      args: [
        'check',
        '--outputs',
        'committed',
      ],
    },],
    remedy: `A committed file differs from what file-enforcer renders; run \`${
      pantsCommandLineOf({ task: '//:sync.files', },)
    }\` and commit the result (doc/runbook/rust-dependencies.md).`,
  },
  {
    name: 'toolchain-plan-and-lock',
    title: 'the toolchain plan against the toolchain lock',
    commands: [{
      file: 'chromapm',
      args: [
        'install',
        '--lockfile-only',
        '--frozen-lockfile',
      ],
    },],
    remedy: `chromapm.lock.json does not match chromapm.plan.jsonc; run \`${
      pantsCommandLineOf({ task: '//:chromapm.update', },)
    }\` and commit the result.`,
  },
  {
    name: 'local-file-outputs',
    title: 'the local file-enforcer outputs',
    commands: [
      {
        file: 'file-enforcer',
        args: [
          'check',
          '--outputs',
          'local',
        ],
      },
      {
        file: 'file-enforcer',
        args: ['check',],
      },
    ],
    remedy: `A gitignored output file-enforcer renders is missing or stale; run \`${
      pantsCommandLineOf({ task: '//:prepare.pnpm', },)
    }\` and \`${
      pantsCommandLineOf({ task: '//:sync.files', },)
    }\`, then commit anything of them the tree tracks.`,
  },
  {
    name: 'pnpr-server-config',
    title: 'the pnpr server configuration',
    commands: [{
      file: PANTS_PROGRAM,
      args: pantsExportCodegenArgsOf({ task: '//package/config/pnpr:check:config', },),
    },],
    remedy: `package/config/pnpr/config.yaml differs from what pnpr's generator renders; run \`${
      pantsCommandLineOf({ task: '//package/config/pnpr:generate:config', },)
    }\` and commit the result (package/config/pnpr/README.md).`,
  },
  {
    name: 'sandbox-deps-manifest',
    title: 'the sandbox dependency manifest against pnpm-lock.yaml',
    commands: [{
      file: 'node',
      args: [
        'package/monorepo-task/pants-build/src/generate.ts',
        '--check',
      ],
    },],
    remedy: `sandbox-deps.json does not match the manifest built from pnpm-lock.yaml; run \`${
      pantsCommandLineOf({ task: '//package/monorepo-task/pants-build:write:sandbox-deps', },)
    }\` and commit the result (package/monorepo-task/pants-build/README.md).`,
  },
];

/**
 The check one name stands for.

 @param name - the workflow's `DRIFT_CHECK` value

 @returns the check

 @throws {@link Error} When no check carries that name, which is a workflow that drifted from this program

 @example
 ```ts
 checkNamed({ name: 'pnpr-server-config' });
 ```
 */
export function checkNamed({ name, }: { readonly name: string; },): DriftCheck {
  for (const check of DRIFT_CHECKS) {
    if (check.name === name) return check;
  }
  throw new Error(`no drift check is named ${name}; the workflow may name one of ${DRIFT_CHECKS.map(function nameOf(
    candidate: DriftCheck,
  ): string {
    return candidate.name;
  },)
    .join(', ')}`,);
}

//endregion The five checks

//region Running one check

/**
 Runs one drift check's commands, in order, and stops at the first that fails.

 @param check - the drift check to run
 
 @param cwd - the checkout
 
 @param run - what runs one command

 @returns 0 when every command passed, and the first failing command's status otherwise

 @example
 ```ts
 const status = await runDriftCheck({ check, cwd, run });
 ```
 */
export async function runDriftCheck({
  check,
  cwd,
  run,
}: {
  readonly check: DriftCheck;
  readonly cwd: string;
  readonly run: (
    command: DriftCommand,
    cwd: string,
  ) => Promise<number>;
},): Promise<number> {
  /* oxlint-disable eslint/no-await-in-loop -- the commands are ordered: the second compares what the first has just left in the tree. */
  for (const command of check.commands) {
    /**
     The status this command ended with.
     */
    const status = await run(
      command,
      cwd,
    );
    if (status !== 0) return status;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return 0;
}

//endregion Running one check
