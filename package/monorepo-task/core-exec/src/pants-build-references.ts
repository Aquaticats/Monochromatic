/**
 Task references and run-array steps for the Pants BUILD-file generator.

 @module
 */

import { parseShellWords, } from './pants-build-argv.ts';
import { pantsTargetName, } from './pants-build-fields.ts';
import {
  expandVariables,
  isTomlTable,
} from './pants-build-template.ts';
import type {
  TaskPlan,
  TaskReference,
  TaskStep,
  TomlTable,
} from './pants-build-types.ts';

//region Reference resolution

/**
 Convert one mise task reference into a Pants dependency address.

 @param reference - text naming a task

 @param packagePath - package path relative to the repository

 @param taskNames - sibling task names

 @returns resolved reference or the reason it cannot be used

 @example
 ```ts
 referenceOf({ reference: 'build:js', packagePath: 'package/a/b', taskNames: ['build:js'] });
 // { reference: { address: ':build.js', localName: 'build:js' } }
 ```
 */
export function referenceOf({
  reference,
  packagePath,
  taskNames,
}: {
  readonly reference: string;
  readonly packagePath: string;
  readonly taskNames: readonly string[];
},): { readonly reference?: TaskReference; readonly error?: string; } {
  if (reference === '') {
    return { error: 'empty task reference', };
  }
  if (reference.startsWith('//:',)) {
    return { error: `root task "${reference}" is outside a package BUILD file`, };
  }
  if (reference.startsWith('//package/',)) {
    /**
     The reference without the leading `//package/` part.
     */
    const body = reference.slice('//package/'.length,);
    /**
     Where the package path ends and the task name starts.
     */
    const separator = body.indexOf(':',);
    if (separator === (-1)) {
      return { error: `package task reference "${reference}" has no task name`, };
    }
    /**
     The package path this reference names.
     */
    const packagePart = `package/${body.slice(0, separator,)}`;
    /**
     The task name inside that package.
     */
    const taskName = body.slice(separator + 1,);
    if (taskName === '') {
      return { error: `package task reference "${reference}" has no task name`, };
    }
    if (packagePart === packagePath) {
      if (!taskNames.includes(taskName,)) {
        return { error: `reference names missing task "${taskName}"`, };
      }
      return {
        reference: {
          address: `:${pantsTargetName(taskName,)}`,
          localName: taskName,
        },
      };
    }
    return {
      reference: {
        address: `${packagePart}:${pantsTargetName(taskName,)}`,
      },
    };
  }
  if (reference.startsWith('//',)) {
    return { error: `task reference "${reference}" is not a package task`, };
  }
  if (reference.includes(' ',) || reference.includes('\t',) || reference.includes('\n',)) {
    return { error: `task reference "${reference}" carries shell text`, };
  }
  if (!taskNames.includes(reference,)) {
    return { error: `reference names missing task "${reference}"`, };
  }
  return {
    reference: {
      address: `:${pantsTargetName(reference,)}`,
      localName: reference,
    },
  };
}

/**
 Resolve a task `depends` list.

 @param value - raw depends value

 @param packagePath - package path relative to the repository

 @param taskNames - sibling task names

 @param rootVars - root variables

 @param packageVars - package variables

 @returns references or the reason one cannot be resolved

 @example
 ```ts
 dependsOf({ value: ['build'], packagePath: 'package/a/b', taskNames: ['build'], rootVars: {}, packageVars: {} });
 ```
 */
export function dependsOf({
  value,
  packagePath,
  taskNames,
  rootVars,
  packageVars,
}: {
  readonly value: unknown;
  readonly packagePath: string;
  readonly taskNames: readonly string[];
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
},): { readonly references?: readonly TaskReference[]; readonly error?: string; } {
  if ((value === undefined) || (value === null)) {
    return { references: [], };
  }
  if (!Array.isArray(value,)) {
    return { error: 'depends is not a list', };
  }
  /**
   The resolved references in declaration order.
   */
  const references: TaskReference[] = [];
  for (const entry of value) {
    if ((typeof entry) !== 'string') {
      return { error: 'depends has a non-string entry', };
    }
    /**
     The dependency reference with variables expanded.
     */
    const expanded = expandVariables({
      text: entry,
      rootVars,
      packageVars,
    },);
    if (!expanded.ok) {
      return { error: `depends entry "${entry}": ${expanded.reason}`, };
    }
    /**
     The resolved address for this entry.
     */
    const resolved = referenceOf({
      reference: expanded.text,
      packagePath,
      taskNames,
    },);
    if (resolved.reference === undefined) {
      return { error: resolved.error ?? `depends entry "${entry}" could not be resolved`, };
    }
    references.push(resolved.reference,);
  }
  return { references, };
}

/**
 Split a `mise run ...` command into its referenced task name, refusing arguments.

 @param text - trimmed, variable-expanded run text

 @returns the task reference and whether the text was a mise run command

 @example
 ```ts
 miseRunReferenceOf({ text: 'mise run lint:types' }); // { isMiseRun: true, reference: 'lint:types' }
 ```
 */
export function miseRunReferenceOf({ text, }: { readonly text: string; },): {
  readonly reference?: string;
  readonly isMiseRun: boolean;
  readonly error?: string;
} {
  /**
   The command text with outer whitespace removed.
   */
  const trimmed = text.trim();
  if (!trimmed.startsWith('mise ',)) {
    return { isMiseRun: false, };
  }
  /**
   The words of the command text.
   */
  const split = parseShellWords(trimmed,);
  if (!split.ok) {
    return { isMiseRun: true, error: split.reason, };
  }
  if ((split.words[0] !== 'mise') || (split.words[1] !== 'run')) {
    return { isMiseRun: false, };
  }
  if (split.words.length !== 3) {
    return {
      isMiseRun: true,
      error: 'mise run command carries arguments that a Pants target cannot receive',
    };
  }
  /**
   The task name after `mise run`.
   */
  const reference = split.words[2];
  if (reference === undefined) {
    return { isMiseRun: true, error: 'mise run command names no task', };
  }
  return { isMiseRun: true, reference, };
}

//endregion Reference resolution

//region Sequence steps

/**
 Reject argv commands that would invoke a shell, mise or a path.

 @param argv - command words

 @returns refusal reason, or an empty string when the words are a plain system binary

 @example
 ```ts
 commandErrorOf({ argv: ['node', 'script.ts'] }); // ''
 ```
 */
export function commandErrorOf({ argv, }: { readonly argv: readonly string[]; },): string {
  /**
   The executable word.
   */
  const binary = argv[0];
  if (binary === undefined) {
    return 'empty command';
  }
  if ((binary === 'sh') || (binary === 'bash') || (binary === 'dash') || (binary === 'zsh')
    || (binary === 'pwsh') || (binary === 'powershell') || (binary === 'cmd')) {
    return `body invokes shell "${binary}" and cannot be expressed as an argv list`;
  }
  if (binary === 'mise') {
    return 'body invokes mise, which Pants targets replace';
  }
  if (binary.includes('/',) || binary.includes('\\',) || (binary === '.') || (binary === '..')) {
    return `command "${binary}" is a path, not a system binary Pants can address`;
  }
  if (binary.includes('{{',) || binary.includes('}}',)) {
    return `command "${binary}" has an unresolved template placeholder`;
  }
  return '';
}

/**
 Turn one item of a `run` array into one sequence step.

 @param item - raw run-array item

 @param packagePath - package path relative to the repository

 @param taskNames - sibling task names

 @param rootVars - root variables

 @param packageVars - package variables

 @returns step or the reason it cannot be expressed

 @example
 ```ts
 stepOf({ item: 'mise run build', packagePath: 'package/a/b', taskNames: ['build'], rootVars: {}, packageVars: {} });
 ```
 */
export function stepOf({
  item,
  packagePath,
  taskNames,
  rootVars,
  packageVars,
}: {
  readonly item: unknown;
  readonly packagePath: string;
  readonly taskNames: readonly string[];
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
},): { readonly step?: TaskStep; readonly error?: string; } {
  if ((typeof item) === 'string') {
    /**
     The item text with variables expanded.
     */
    const expanded = expandVariables({
      text: item,
      rootVars,
      packageVars,
    },);
    if (!expanded.ok) {
      return { error: expanded.reason, };
    }
    /**
     The `mise run` reference the item names, when it is one.
     */
    const miseRun = miseRunReferenceOf({ text: expanded.text, },);
    if (miseRun.isMiseRun) {
      if (miseRun.reference === undefined) {
        return { error: miseRun.error ?? 'mise run command names no task', };
      }
      /**
       The resolved reference for the mise task.
       */
      const resolved = referenceOf({
        reference: miseRun.reference,
        packagePath,
        taskNames,
      },);
      if (resolved.reference === undefined) {
        return { error: resolved.error ?? 'mise run reference could not be resolved', };
      }
      return { step: { kind: 'task', reference: resolved.reference, }, };
    }
    if (expanded.text.includes('{{',)) {
      return { error: 'array run item has an unresolved template placeholder', };
    }
    /**
     The argv words of the shell text.
     */
    const split = parseShellWords(expanded.text,);
    if (!split.ok) {
      return { error: split.reason, };
    }
    /**
     The refusal reason when the command names a shell, mise or a path.
     */
    const commandError = commandErrorOf({ argv: split.words, },);
    if (commandError !== '') {
      return { error: commandError, };
    }
    return { step: { kind: 'command', argv: split.words, }, };
  }
  if (!isTomlTable(item,)) {
    return { error: 'array run item is not a string or table', };
  }
  /**
   The `tasks` field of an object run item.
   */
  const tasksField = item.tasks;
  if (Array.isArray(tasksField,) && tasksField.every(function isString(value,) {
    return (typeof value) === 'string';
  },)) {
    /**
     The resolved references in the group.
     */
    const references: TaskReference[] = [];
    for (const entry of tasksField) {
      if ((typeof entry) !== 'string') {
        return { error: 'array run task group has a non-string member', };
      }
      /**
       The resolved reference for one group member.
       */
      const resolved = referenceOf({
        reference: entry,
        packagePath,
        taskNames,
      },);
      if (resolved.reference === undefined) {
        return { error: resolved.error ?? 'array run task reference could not be resolved', };
      }
      references.push(resolved.reference,);
    }
    return { step: { kind: 'tasks', references, }, };
  }
  return { error: 'array run object is not a { tasks = [...] } group', };
}

/**
 Name the refused reference that blocks a plan, if any.

 @param current - plan being checked

 @param plansByName - plans indexed by task name

 @returns refusal reason, or an empty string when every reference is usable

 @example
 ```ts
 refusalReasonOf({ current: plan, plansByName });
 ```
 */
export function refusalReasonOf({
  current,
  plansByName,
}: {
  readonly current: TaskPlan;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
},): string {
  if (current.kind === 'refused') {
    return current.reason;
  }
  for (const localName of current.localReferences) {
    /**
     The plan of the local task this plan references.
     */
    const dependency = plansByName.get(localName,);
    if (dependency === undefined) {
      return `references missing task "${localName}"`;
    }
    if (dependency.kind === 'refused') {
      return `uses refused task "${localName}": ${dependency.reason}`;
    }
  }
  return '';
}

//endregion Sequence steps
