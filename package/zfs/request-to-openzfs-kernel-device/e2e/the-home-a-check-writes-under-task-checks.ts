// Reading the checks a package task runs from its BUILD target chain.

import { readFile, } from 'node:fs/promises';

//region Reading the task chain

/**
 The checks one task of the package runs and whether that task reaches the gate image build, read from its `BUILD`.
 */
export type TaskChain = {
  /**
   Every check the task runs, in the order its dependency chain runs them, as a path from this folder.
   */
  readonly checks: readonly string[];
  /**
   Whether the task's chain runs `_dependency_build.gate-image`.
   */
  readonly reachesGateImageBuild: boolean;
};

/**
 The checks one task of the package runs and whether its chain builds the gate image, read from its `BUILD` target chain.

 A check added to the task is therefore one this file holds, without this file naming it, and a check this file does not
 find in the task is one nothing here covers.

 @param taskFile - the package's `BUILD`, whose target chain holds the checks

 @param task - the task whose chain is read, such as `test.tooling`

 @returns each check the task runs and whether its chain reaches the gate image build

 @example
 ```ts
 checksTheTaskRuns({ taskFile: '/a/package/BUILD', task: 'test.tooling' }); // { checks: ['e2e/create-the-machine-step.check.ts'], reachesGateImageBuild: false }
 ```
 */
export async function checksTheTaskRuns({ taskFile, task, }: {
  readonly taskFile: string;
  readonly task: string;
},): Promise<TaskChain> {
  /**
   The task file's text, read once.
   The formatter puts each item of a long list on its own line, so each list is put back on one.
   */
  const text = (await readFile(
    taskFile,
    'utf8',
  ))
    .replaceAll(',\n    ]', ']',)
    .replaceAll('\n    ]', ']',)
    .replaceAll('\n        "', ' "',)
    .replaceAll("\n        '", " '",);
  /**
   One Pants target's arguments and its internal execution dependencies.
   */
  type BuildTarget = {
    readonly args: readonly string[];
    readonly executionDependencies: readonly string[];
  };
  /**
   Every target in the file, keyed by its target name.
   */
  const targets = new Map<string, BuildTarget>();
  /**
   Name, arguments and dependencies of the target whose block is being read.
   */
  let name: string | undefined;
  let args: readonly string[] = [];
  let executionDependencies: readonly string[] = [];
  /**
   Whether the lines read so far are inside a top-level target block.
   */
  let insideTarget = false;
  /**
   Clear the fields of the target whose block ended or begins.
   */
  const clearFields = (): void => {
    name = undefined;
    args = [];
    executionDependencies = [];
  };
  /**
   Read one JSON field of a target line, or `undefined` when the line carries another field.

   @param line - one trimmed line inside a target block

   @param field - the field name before its equals sign

   @returns the parsed field value, or `undefined`
   */
  const fieldValue = (line: string, field: string,): unknown => {
    const prefix = `${field}=`;
    if (!line.startsWith(prefix,))
      return undefined;
    const raw = line.slice(prefix.length,);
    const textValue = raw.endsWith(',') ? raw.slice(0, (-1)) : raw;
    return JSON.parse(textValue,);
  };
  for (const line of text.split('\n',)) {
    if (!insideTarget) {
      if ((line === line.trimStart()) && line.endsWith('(',)) {
        insideTarget = true;
        clearFields();
      }
      continue;
    }
    if (line === ')') {
      if (name !== undefined)
        targets.set(name, { args, executionDependencies, },);
      clearFields();
      insideTarget = false;
      continue;
    }
    /**
     The line without its indentation, which is how each target field begins.
     */
    const trimmed = line.trim();
    const parsedName = fieldValue(trimmed, 'name',);
    if (typeof parsedName === 'string') {
      name = parsedName;
      continue;
    }
    const parsedArgs = fieldValue(trimmed, 'args',);
    if (Array.isArray(parsedArgs,) && parsedArgs.every((entry: unknown,): entry is string => typeof entry === 'string'))
      args = parsedArgs;
    const parsedDependencies = fieldValue(trimmed, 'execution_dependencies',);
    if (Array.isArray(parsedDependencies,)
      && parsedDependencies.every((entry: unknown,): entry is string => typeof entry === 'string'))
      executionDependencies = parsedDependencies;
  }
  /**
   Every check the task runs, in the order its dependency chain runs them.
   */
  const checks: string[] = [];
  /**
   Targets still to visit, starting from the task itself.
   */
  const pending: string[] = [task,];
  /**
   Targets already visited.
   */
  const visited = new Set<string>();
  /**
   Whether the chain reached the gate image build.
   */
  let reachesGateImageBuild = false;
  while (pending.length > 0) {
    const targetName = pending.pop();
    if (targetName === undefined || visited.has(targetName))
      continue;
    visited.add(targetName);
    if (targetName === '_dependency_build.gate-image')
      reachesGateImageBuild = true;
    const target = targets.get(targetName,);
    if (target === undefined)
      continue;
    const [check,] = target.args;
    if (check !== undefined && check.startsWith('e2e/',) && check.endsWith('.check.ts',))
      checks.push(check);
    for (const dependency of target.executionDependencies) {
      if (dependency.startsWith(':',))
        pending.push(dependency.slice(1,));
    }
  }
  return {
    checks: checks.reverse(),
    reachesGateImageBuild,
  };
}

//endregion Reading the task chain
