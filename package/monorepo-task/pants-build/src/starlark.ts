/**
 Small Starlark render helpers for the Pants BUILD-file generator.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */
/* oxlint-disable unicorn/no-array-sort -- scoped suppression justified in README.md */

import type {
  TaskDefinition,
} from './types.ts';

//region Starlark helpers

/**
 Render a Starlark string list.

 @param values - raw string values

 @returns Starlark list literal

 @example
 ```ts
 stringList(['a', 'b']); // '["a", "b"]'
 ```
 */
export function stringList(values: readonly string[],): string {
  return `[${values.map(function quote(value,) {
    return JSON.stringify(value,);
  },)
    .join(', ',)}]`;
}

/**
 Render a target header comment naming the source task.

 @param task - owning task

 @param packagePath - package path

 @returns Starlark comment line
 */
export function taskComment({
  task,
  packagePath,
}: {
  readonly task: TaskDefinition;
  readonly packagePath: string;
},): string {
  /**
   Spec value computed for this task.
   */
  const spec = packagePath === '' ? `//:${task.name}` : `//${packagePath}:${task.name}`;
  return `# mise task ${spec}`;
}

/**
 Render one adhoc_tool target block.

 @param fields - target fields

 @returns Starlark target text
 */
export function adhocBlock(fields: {
  readonly name: string;
  readonly runnable: string;
  readonly args: readonly string[];
  readonly dependencies: readonly string[];
  readonly workdir: string;
  readonly environment?: string | undefined;
  readonly cacheScope: string;
  readonly extraEnv: readonly string[];
  readonly timeout: number;
  readonly outputs: readonly string[];
  readonly outputDependencies?: readonly string[];
  readonly workspaceInvalidation?: readonly string[];
},): string {
  /**
   Lines value computed for this task.
   */
  const lines = [
    'adhoc_tool(',
    `    name=${JSON.stringify(fields.name,)},`,
    `    runnable=${JSON.stringify(fields.runnable,)},`,
    `    args=${stringList(fields.args,)},`,
    `    execution_dependencies=${stringList([...new Set(fields.dependencies,)],)},`,
    `    workdir=${JSON.stringify(fields.workdir,)},`,
  ];
  if (fields.environment !== undefined) {
    lines.push(`    environment=${JSON.stringify(fields.environment,)},`,);
  }
  lines.push(
    `    cache_scope=${JSON.stringify(fields.cacheScope,)},`,
    '    outputs_match_mode="allow_empty",'
  );
  if (fields.outputs
    .length
    > 0) {
    lines.push(`    output_directories=${stringList(fields.outputs,)},`,);
  }
  if ((fields.outputDependencies !== undefined) && (fields.outputDependencies
    .length
    > 0)) {
    lines.push(`    output_dependencies=${stringList(fields.outputDependencies,)},`,);
  }
  if ((fields.workspaceInvalidation !== undefined) && (fields.workspaceInvalidation
    .length
    > 0)) {
    lines.push(`    workspace_invalidation_sources=${stringList(fields.workspaceInvalidation,)},`,);
  }
  lines.push(
    `    extra_env_vars=${stringList(fields.extraEnv,)},`,
    `    timeout=${String(fields.timeout)},`,
    '    log_output=True,',
    ')',
    ''
  );
  return lines.join('\n',);
}

/**
 Build the `extra_env_vars` entries for one plan.

 @param env - plan environment overrides

 @returns entries, starting with bare PATH, HOME, CARGO_HOME and RUSTUP_HOME
 */
export function envList(env: Readonly<Record<string, string>>,): string[] {
  return [
    'PATH',
    'HOME',
    'CARGO_HOME',
    'RUSTUP_HOME',
    ...Object.entries(env,)
      .sort(function compareEntries(
        left: readonly [
          string,
          string
        ],
        right: readonly [
          string,
          string
        ],
      ) {
        return left[0]
          .localeCompare(right[0],);
      },)
      .map(function formatEntry(entry: readonly [
        string,
        string
      ],) {
        return `${entry[0]}=${entry[1]}`;
      },),
  ];
}

/**
 Dependency addresses written in a task's `depends` field.

 @param task - owning task

 @param repo - repository task index

 @param notices - notice sink for unknown dependencies

 @returns addresses, and whether any dependency was unknown
 */
