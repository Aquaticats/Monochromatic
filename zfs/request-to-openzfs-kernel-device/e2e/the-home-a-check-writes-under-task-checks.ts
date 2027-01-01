// Reading the checks a package task runs from its BUILD target chain.

import { readFile, } from 'node:fs/promises';

//region Constants

/**
 Target name of the gate image build in the package's BUILD chain.
 */
const GATE_IMAGE_BUILD = '_dependency_build.gate-image';

/**
 Prefix a check path inside the package starts with.
 */
const CHECK_PREFIX = 'e2e/';

/**
 Suffix of a check file the task runs.
 */
const CHECK_SUFFIX = '.check.ts';

/**
 The prefix of an internal target dependency inside one BUILD target.
 */
const INTERNAL_DEPENDENCY_PREFIX = ':';

//endregion Constants

//region Types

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
 One Pants target's arguments and its internal execution dependencies, read from its BUILD block.
 */
type BuildTarget = {
  /**
   The words the target's `args` field lists.
   */
  readonly args: readonly string[];
  /**
   The target names its `execution_dependencies` field lists after a colon.
   */
  readonly executionDependencies: readonly string[];
};

/**
 The target fields read so far while walking one BUILD file's lines.
 */
type BuildFields = {
  /**
   The target name field's text, empty while none was read.
   */
  name: string;
  /**
   The arguments of the target whose block is being read.
   */
  args: readonly string[];
  /**
   The internal execution dependencies of the target whose block is being read.
   */
  executionDependencies: readonly string[];
  /**
   Whether the lines read so far are inside a top-level target block.
   */
  insideTarget: boolean;
};

//endregion Types

//region Reading one field

/**
 Whether an unknown array entry is text.

 @param entry - one array entry read from a BUILD field

 @returns whether the entry is text

 @example
 ```ts
 isStringEntry('e2e/a.check.ts'); // true
 ```
 */
function isStringEntry(entry: unknown,): entry is string {
  return (typeof entry) === 'string';
}

/**
 Read one JSON field of a target line, or `undefined` when the line carries another field.

 @param line - one trimmed line inside a target block

 @param field - the field name before its equals sign

 @returns the parsed field value, or `undefined`

 @example
 ```ts
 fieldValue({ line: 'name="test"', field: 'name' }); // 'test'
 ```
 */
function fieldValue({
  line,
  field,
}: {
  readonly line: string;
  readonly field: string;
},): unknown {
  /**
   The field name and equals sign the line starts with for this field.
   */
  const prefix = `${field}=`;
  if (!line.startsWith(prefix,))
    return undefined;
  /**
   The field's value text after its equals sign.
   */
  const raw = line.slice(prefix.length,);
  /**
   The value text without the trailing comma the formatter puts there.
   */
  const textValue = raw.endsWith(',')
    ? raw.slice(
      0,
      (-1),
    )
    : raw;
  return JSON.parse(textValue,);
}

//endregion Reading one field

//region Reading a BUILD file

/**
 Clear the target fields when a target block begins or ends, keeping the walk's state object.

 @param fields - the target fields being read

 @example
 ```ts
 clearFields(fields);
 ```
 */
function clearFields(fields: BuildFields,): void {
  fields.name = '';
  fields.args = [];
  fields.executionDependencies = [];
}

/**
 Read every target of a BUILD file, keyed by its target name.

 @param taskFile - the package's `BUILD` path to read

 @returns every target the file lists, keyed by name

 @example
 ```ts
 await readTargets('/a/package/BUILD');
 ```
 */
async function readTargets(taskFile: string,): Promise<Map<string, BuildTarget>> {
  /**
   The task file's text, read once.
   The formatter puts each item of a long list on its own line, so each list is put back on one.
   */
  const fileText = await readFile(
    taskFile,
    'utf8',
  );
  /**
   The file text with the formatter's long lists put back on one line.
   */
  const text = fileText
    .replaceAll(
    ',\n    ]',
    ']',
    )
    .replaceAll(
    '\n    ]',
    ']',
    )
    .replaceAll(
    '\n        "',
    ' "',
    )
    .replaceAll(
    "\n        '",
    " '",
    );
  /**
   Every target in the file, keyed by its target name.
   */
  const targets = new Map<string, BuildTarget>();
  /**
   The target fields the lines read so far have filled.
   */
  const fields: BuildFields = {
    name: '',
    args: [],
    executionDependencies: [],
    insideTarget: false,
  };
  for (const line of text.split('\n',)) {
    if (!fields.insideTarget) {
      if ((line === line.trimStart()) && line.endsWith('(',)) {
        fields.insideTarget = true;
        clearFields(fields,);
      }
      continue;
    }
    if (line === ')') {
      if (fields.name !== '') {
        targets.set(
          fields.name,
          {
            args: fields.args,
            executionDependencies: fields.executionDependencies,
          },
        );
      }
      clearFields(fields,);
      fields.insideTarget = false;
      continue;
    }
    /**
     The line without its indentation, which is how each target field begins.
     */
    const trimmed = line.trim();
    /**
     The target name field's value, or `undefined` for another field.
     */
    const parsedName = fieldValue({
      line: trimmed,
      field: 'name',
    },);
    if ((typeof parsedName) === 'string') {
      fields.name = parsedName;
      continue;
    }
    /**
     The target arguments field's value, or `undefined` for another field.
     */
    const parsedArgs = fieldValue({
      line: trimmed,
      field: 'args',
    },);
    if (Array.isArray(parsedArgs,) && parsedArgs.every(isStringEntry,))
      fields.args = parsedArgs;
    /**
     The target execution dependencies field's value, or `undefined` for another field.
     */
    const parsedDependencies = fieldValue({
      line: trimmed,
      field: 'execution_dependencies',
    },);
    if (Array.isArray(parsedDependencies,)
      && parsedDependencies.every(isStringEntry,))
      fields.executionDependencies = parsedDependencies;
  }
  return targets;
}

//endregion Reading a BUILD file

//region Walking a task chain

/**
 Walk one task's dependency chain from its BUILD targets and collect its checks and whether it builds the gate image.

 @param targets - every target the BUILD file lists, keyed by name

 @param task - the task whose chain is walked

 @returns each check the task runs in chain order and whether the chain reaches the gate image build

 @example
 ```ts
 checksReachedByTask({ targets, task: 'test.tooling' });
 ```
 */
function checksReachedByTask({
  targets,
  task,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly task: string;
},): TaskChain {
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
   Whether the chain reached the gate image build so far.
   */
  const reached = { gateImageBuild: false, };
  while (pending.length > 0) {
    /**
     The next target name this walk visits.
     */
    const targetName = pending.pop();
    if ((targetName === undefined) || visited.has(targetName))
      continue;
    visited.add(targetName,);
    if (targetName === GATE_IMAGE_BUILD)
      reached.gateImageBuild = true;
    /**
     The target the BUILD file lists under that name, or `undefined` when it lists none.
     */
    const target = targets.get(targetName,);
    if (target === undefined)
      continue;
    /**
     The check path the target's first argument names, or `undefined` when it names none.
     */
    const [check,] = target.args;
    if ((check !== undefined)
      && check.startsWith(CHECK_PREFIX,)
      && check.endsWith(CHECK_SUFFIX,))
      checks.push(check,);
    for (const dependency of target.executionDependencies) {
      if (dependency.startsWith(INTERNAL_DEPENDENCY_PREFIX,))
        pending.push(dependency.slice(INTERNAL_DEPENDENCY_PREFIX.length,),);
    }
  }
  return {
    checks: checks.toReversed(),
    reachesGateImageBuild: reached.gateImageBuild,
  };
}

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
export async function checksTheTaskRuns({
  taskFile,
  task,
}: {
  readonly taskFile: string;
  readonly task: string;
},): Promise<TaskChain> {
  /**
   Every target the BUILD file lists, keyed by name.
   */
  const targets = await readTargets(taskFile,);
  return checksReachedByTask({
    targets,
    task,
  },);
}

//endregion Walking a task chain
