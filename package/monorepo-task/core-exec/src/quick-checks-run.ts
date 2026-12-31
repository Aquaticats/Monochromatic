/**
 Running the selected quick checks one after another and reporting what each ended as.

 The checks run in table order rather than side by side in the same instant, because more than one of them starts Pants
 and concurrent `--no-pantsd` runs share the store and its lock. The report still prints one line per check with its
 result and its seconds, and a red check's own output lines below its line.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import type {
  ChangeView,
  QuickCheck,
  QuickCheckAction,
  QuickCheckProgramResult,
  QuickChecksRun,
  QuickCheckResult,
  QuickCheckStatus,
  RunProgram,
} from './quick-checks-types.ts';
import { selectQuickChecks, } from './quick-checks-selection.ts';
import { workflowFolderUnitTestFiles, } from './quick-checks-workflow-test-files.ts';

//region The commands the runner itself starts

/**
 The program that builds a package in its workspace checkout.
 */
const PANTS_PROGRAM = 'pants';

/**
 The arguments that build the core-exec package once before a check that reads its built output.
 */
const CORE_EXEC_BUILD_ARGS: readonly string[] = [
  '--no-pantsd',
  'export-codegen',
  '//package/monorepo-task/core-exec:build',
];

/**
 The program that runs a script or a test discovery.
 */
const NODE_PROGRAM = 'node';

/**
 The repository-relative program that starts named unit-test files with their package folder as the working folder.
 */
const TEST_DISCOVERY_PROGRAM = 'package/monorepo-task/core-exec/src/root-unit-test-discovery.ts';

/**
 How many milliseconds a second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many tenths of a second a second holds.
 */
const TENTHS_PER_SECOND = 10;

//endregion The commands the runner itself starts

//region One action's answer

/**
 What one action of a check ended as, in the words a red check prints.
 */
type ActionOutcome = {
  /**
   Whether the program ran and ended with a non-zero status.
   */
  readonly failed: boolean;
  /**
   Whether the program never started, or a check needing the core-exec build never got it.
   */
  readonly cannotStart: boolean;
  /**
   The lines that say why the action is red.
   */
  readonly reasons: readonly string[];
};

/**
 The non-empty lines of one stream, keeping their order and dropping no text.

 @param text - what the program wrote to one stream

 @returns the lines to print under a red check

 @example
 ```ts
 outputLinesOf('first\n\nsecond\n'); // ['first', 'second']
 ```
 */
function outputLinesOf(text: string,): readonly string[] {
  return text
    .split('\n',)
    .map(function trimEnd(line: string,): string {
      return line.trimEnd();
    },)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
}

/**
 What one program answer means for its check.

 @param program - the program that ran

 @param args - its arguments

 @param result - what it answered

 @returns the action's outcome

 @example
 ```ts
 actionOutcomeOf({
   program: 'node',
   args: ['script.ts'],
   result: { status: 0, stdout: '', stderr: '' },
 });
 ```
 */
function actionOutcomeOf({
  program,
  args,
  result,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly result: QuickCheckProgramResult;
},): ActionOutcome {
  if (result.startErrorCode !== undefined) {
    return {
      failed: false,
      cannotStart: true,
      reasons: [`could not start ${program}: ${result.startErrorCode}`,],
    };
  }
  if (result.status === 0) {
    return {
      failed: false,
      cannotStart: false,
      reasons: [],
    };
  }
  /**
   What the program wrote, each line kept as it is, below the command that wrote it.
   */
  const reasons: string[] = [
    `$ ${[
      program,
      ...args,
    ].join(' ',)}`,
    ...outputLinesOf(result.stdout,),
    ...outputLinesOf(result.stderr,),
  ];
  if (reasons.length === 1) reasons.push(`ended with status ${String(result.status,)}`,);
  return {
    failed: true,
    cannotStart: false,
    reasons,
  };
}

/**
 One action's request to run, or the problem that gives the action no program to run.
 */
type ResolvedActionRequest =
  | {
    /**
     The program request to run.
     */
    readonly request: {
      /**
       The program's name.
       */
      readonly program: string;
      /**
       The arguments after the program's name.
       */
      readonly args: readonly string[];
      /**
       Environment variables added to this process's own for the child.
       */
      readonly env: Readonly<Record<string, string>>;
    };
  }
    | {
      /**
       Why the action has no program to run.
       */
      readonly problem: string;
    };

/**
 The program request one action makes.

 @param action - the action to resolve

 @param base - the commit the range reads start after

 @param root - the repository root

 @returns the request, or the problem for a workflow-folder check whose discovery found no unit test to run

 @example
 ```ts
 await actionRequestOf({ action, base: 'base', root: '/repo' });
 ```
 */
async function actionRequestOf({
  action,
  base,
  root,
}: {
  readonly action: QuickCheckAction;
  readonly base: string;
  readonly root: string;
},): Promise<ResolvedActionRequest> {
  if (action.kind === 'program') {
    return {
      request: {
        program: action.program,
        args: action.args,
        env: action.setsSince === true ? { SINCE: base, } : {},
      },
    };
  }
  if (action.kind === 'unit-tests') {
    return {
      request: {
        program: NODE_PROGRAM,
        args: [
          TEST_DISCOVERY_PROGRAM,
          ...action.files,
        ],
        env: {},
      },
    };
  }
  /**
   Every core-exec unit test that names the workflow or action folder.
   */
  const files = await workflowFolderUnitTestFiles({ root, },);
  if (files.length === 0) {
    return {
      problem: 'no unit test of package/monorepo-task/core-exec/src names the workflow or action folder',
    };
  }
  return {
    request: {
      program: NODE_PROGRAM,
      args: [
        TEST_DISCOVERY_PROGRAM,
        ...files,
      ],
      env: {},
    },
  };
}

/**
 Run one action of a check and judge what its program answered.

 @param action - the action to run

 @param base - the commit the range reads start after

 @param root - the repository root

 @param runProgram - the program runner

 @returns the action's outcome

 @example
 ```ts
 await runAction({ action, base: 'base', root: '/repo', runProgram });
 ```
 */
async function runAction({
  action,
  base,
  root,
  runProgram,
}: {
  readonly action: QuickCheckAction;
  readonly base: string;
  readonly root: string;
  readonly runProgram: RunProgram;
},): Promise<ActionOutcome> {
  /**
   The request to run, or the problem that gives the action no program to run.
   */
  const resolved = await actionRequestOf({
    action,
    base,
    root,
  },);
  if ('problem' in resolved) {
    return {
      failed: false,
      cannotStart: true,
      reasons: [resolved.problem,],
    };
  }
  /**
   What the program answered.
   */
  /**
   The request the action resolved to.
   */
  const { request, } = resolved;
  /**
   What the program answered.
   */
  const result = await runProgram({
    ...request,
    cwd: root,
  },);
  return actionOutcomeOf({
    program: request.program,
    args: request.args,
    result,
  },);
}

//endregion One action's answer

//region Running the checks

/**
 Run the core-exec build that checks reading its built output need.

 @param root - the repository root

 @param runProgram - the program runner

 @returns what the build ended as

 @example
 ```ts
 await buildCoreExecOf({ root: '/repo', runProgram });
 ```
 */
async function buildCoreExecOf({
  root,
  runProgram,
}: {
  readonly root: string;
  readonly runProgram: RunProgram;
},): Promise<ActionOutcome> {
  /**
   What the build answered.
   */
  const result = await runProgram({
    program: PANTS_PROGRAM,
    args: CORE_EXEC_BUILD_ARGS,
    cwd: root,
    env: {},
  },);
  return actionOutcomeOf({
    program: PANTS_PROGRAM,
    args: CORE_EXEC_BUILD_ARGS,
    result,
  },);
}

/**
 Run every check the change calls for, naming the rest as not needed, and answer each one's result.

 @param checks - the quick-checks table

 @param change - what the change touches and holds

 @param graph - the dependency graph the path coverage closes over

 @param base - the commit the range reads start after

 @param root - the repository root

 @param runProgram - the program runner

 @returns one result per check in table order and whether any was red

 @throws {@link SelectionError} when a changed-paths selector names a push-checks catalogue check the catalogue lacks

 @example
 ```ts
 await runQuickChecks({ checks: QUICK_CHECKS, change, graph, base, root, runProgram });
 ```
 */
export async function runQuickChecks({
  checks,
  change,
  graph,
  base,
  root,
  runProgram,
}: {
  readonly checks: readonly QuickCheck[];
  readonly change: ChangeView;
  readonly graph: DependencyGraph;
  readonly base: string;
  readonly root: string;
  readonly runProgram: RunProgram;
},): Promise<QuickChecksRun> {
  /**
   The checks this change selects.
   */
  const selected = selectQuickChecks({
    checks,
    change,
    graph,
  },);
  /**
   The ids that run, for the checks the change does not call for to be named as not needed.
   */
  const selectedIds = new Set(selected.map(function idOf(check,): string {
    return check.id;
  },),);
  /**
   Whether a selected check reads core-exec's built output and needs the one build first.
   */
  const needsBuild = selected.some(function readsBuild(check,): boolean {
    return check.buildsCoreExecFirst === true;
  },);
  /**
   What the core-exec build ended as, when one ran.
   */
  const buildOutcome = needsBuild
    ? await buildCoreExecOf({
      root,
      runProgram,
    },)
    : undefined;
  /**
   One result per check, in table order.
   */
  const results: QuickCheckResult[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- checks and their actions run one after another so two Pants processes never overlap. */
  for (const check of checks) {
    if (!selectedIds.has(check.id,)) {
      results.push({
        id: check.id,
        name: check.name,
        status: 'not-needed',
        seconds: 0,
        reasons: [],
      },);
      continue;
    }
    if ((check.buildsCoreExecFirst === true)
      && (buildOutcome !== undefined)
      && (buildOutcome.failed || buildOutcome.cannotStart)) {
      results.push({
        id: check.id,
        name: check.name,
        status: buildOutcome.cannotStart ? 'cannot-start' : 'failed',
        seconds: 0,
        reasons: buildOutcome.reasons,
      },);
      continue;
    }
    /**
     When this check started, in milliseconds on a monotonic clock.
     */
    const startedAt = performance.now();
    /**
     Whether one action of this check ran and refused.
     */
    let failed = false;
    /**
     Whether one action of this check could not start.
     */
    let cannotStart = false;
    /**
     The reasons each red action gave.
     */
    const reasons: string[] = [];
    for (const action of check.runs) {
      /**
       What this action ended as.
       */
      const outcome = await runAction({
        action,
        base,
        root,
        runProgram,
      },);
      failed ||= outcome.failed;
      cannotStart ||= outcome.cannotStart;
      reasons.push(...outcome.reasons,);
    }
    /**
     The check's whole run in seconds, rounded to tenths.
     */
    const seconds = Math.round(
      ((performance.now() - startedAt) / MILLISECONDS_PER_SECOND) * TENTHS_PER_SECOND,
    ) / TENTHS_PER_SECOND;
    /**
     What this check ended as.
     */
    const status: QuickCheckStatus = cannotStart
      ? 'cannot-start'
      : failed
        ? 'failed'
        : 'passed';
    results.push({
      id: check.id,
      name: check.name,
      status,
      seconds,
      reasons,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    results,
    failed: results.some(function isRed(result: QuickCheckResult,): boolean {
      return (result.status === 'failed') || (result.status === 'cannot-start');
    },),
  };
}

//endregion Running the checks
