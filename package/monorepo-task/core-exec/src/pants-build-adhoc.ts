/**
 One `adhoc_tool` target rendering for the Pants BUILD-file generator.

 @module
 */

import {
  starlarkString,
  starlarkStringList,
} from './pants-build-starlark.ts';

//region One adhoc_tool target

/**
 Render the path from the package folder to the repository root.

 @param workdir - target workdir relative to the package folder

 @returns path to the repository root from that workdir

 @example
 ```ts
 monorepoRelativeOf('.'); // '../../..'
 ```
 */
function monorepoRelativeOf(workdir: string,): string {
  /**
   The workdir's path segments, when it is not the package folder itself.
   */
  const segments = workdir === '.' ? [] : workdir.split('/')
    .filter(function notEmpty(segment,) {
      return segment !== '';
    },);
  /**
   The parent steps from the workdir to the repository root.
   */
  const ups = [
    '..',
    '..',
    '..',
    ...segments.map(function parentStep() {
      return '..';
    },),
  ];
  return ups.join('/',);
}

/**
 Render one adhoc_tool target.

 @param name - target name

 @param runnable - runnable address

 @param args - argv words

 @param dependencies - execution dependencies

 @param workdir - workdir relative to the package folder

 @param extraEnvVars - extra environment entries

 @param timeout - timeout in seconds

 @returns Starlark target text

 @example
 ```ts
 renderAdhocTool({ name: 'build', runnable: '//:node', args: ['-e', ''], dependencies: [':sources'], workdir: '.', extraEnvVars: [], timeout: 900 });
 ```
 */
export function renderAdhocTool({
  name,
  runnable,
  args,
  dependencies,
  workdir,
  extraEnvVars,
  timeout,
}: {
  readonly name: string;
  readonly runnable: string;
  readonly args: readonly string[];
  readonly dependencies: readonly string[];
  readonly workdir: string;
  readonly extraEnvVars: readonly string[];
  readonly timeout: number;
},): string {
  /**
   The three shared environment entries.
   */
  const baseEnv = [
    'PATH',
    `MISE_MONOREPO_ROOT=${monorepoRelativeOf(workdir,)}`,
    'MISE_CONFIG_ROOT=.',
  ];
  /**
   Every environment entry the target receives.
   */
  const environmentEntries = [
    ...baseEnv,
    ...extraEnvVars,
  ];
  /**
   Lines of the target block.
   */
  const lines = [
    'adhoc_tool(',
    `    name=${starlarkString(name,)},`,
    `    runnable=${starlarkString(runnable,)},`,
    `    args=${starlarkStringList(args,)},`,
  ];
  if (dependencies.length > 0) {
    lines.push(`    execution_dependencies=${starlarkStringList(dependencies,)},`,);
  }
  lines.push(
    `    workdir=${starlarkString(workdir,)},`,
    '    environment="workspace",',
    '    outputs_match_mode="allow_empty",',
    `    extra_env_vars=${starlarkStringList(environmentEntries,)},`,
    `    timeout=${String(timeout,)},`,
    '    log_output=True,',
    ')',
    '',
  );
  return lines.join('\n',);
}

/**
 Render a noop target that only orders or fans out other targets.

 @param name - target name

 @param dependencies - execution dependencies

 @param workdir - workdir relative to the package folder

 @param extraEnvVars - extra environment entries

 @param timeout - timeout in seconds

 @returns Starlark target text

 @example
 ```ts
 renderNoopTarget({ name: 'lint', dependencies: [':lint.types'], workdir: '.', extraEnvVars: [], timeout: 900 });
 ```
 */
export function renderNoopTarget({
  name,
  dependencies,
  workdir,
  extraEnvVars,
  timeout,
}: {
  readonly name: string;
  readonly dependencies: readonly string[];
  readonly workdir: string;
  readonly extraEnvVars: readonly string[];
  readonly timeout: number;
},): string {
  return renderAdhocTool({
    name,
    runnable: '//:node',
    args: [
      '-e',
      '',
    ],
    dependencies,
    workdir,
    extraEnvVars,
    timeout,
  },);
}

//endregion One adhoc_tool target
