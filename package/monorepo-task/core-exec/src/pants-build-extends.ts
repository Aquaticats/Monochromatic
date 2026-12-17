/**
 `extends` chain resolution for the Pants BUILD-file generator.

 @module
 */

import { isTomlTable, } from './pants-build-template.ts';
import type {
  TaskDefinition,
  TomlTable,
} from './pants-build-types.ts';

//region extends resolution

/**
 Merge one resolved task table over an earlier one.

 @param base - fields inherited so far

 @param entry - task table being merged

 @returns merged fields

 @example
 ```ts
 mergeFields({ base: { run: 'a' }, entry: { depends: ['b'] } });
 ```
 */
function mergeFields({
  base,
  entry,
}: {
  readonly base: TomlTable;
  readonly entry: TomlTable;
},): TomlTable {
  /**
   Fields merged so far.
   */
  const merged: Record<string, unknown> = { ...base, };
  for (const [key, value,] of Object.entries(entry,)) {
    if (key === 'extends') {
      continue;
    }
    /**
     The earlier value of this field, if any.
     */
    const previous = merged[key];
    if ((key === 'depends') && Array.isArray(previous,)
      && Array.isArray(value,)) {
      /**
       The inherited dependency list, named so the spread is a typed array.
       */
      const previousItems: readonly unknown[] = previous;
      /**
       The added dependency list, named so the spread is a typed array.
       */
      const valueItems: readonly unknown[] = value;
      merged[key] = [
        ...previousItems,
        ...valueItems,
      ];
      continue;
    }
    if ((key === 'env') && isTomlTable(previous,)
      && isTomlTable(value,)) {
      merged[key] = {
        ...previous,
        ...value,
      };
      continue;
    }
    merged[key] = value;
  }
  return merged;
}

/**
 Resolve one task's `extends` chain into its effective fields.

 @param name - task name

 @param raw - package task table

 @param templates - root `[task_templates]` table

 @param localTasks - package `[tasks]` table

 @returns merged task table or the reason the chain is invalid

 @example
 ```ts
 resolveTask({ name: 'build', raw: { extends: 'build' }, templates: { build: { run: 'x' } }, localTasks: {} });
 ```
 */
export function resolveTask({
  name,
  raw,
  templates,
  localTasks,
}: {
  readonly name: string;
  readonly raw: TomlTable;
  readonly templates: TomlTable;
  readonly localTasks: TomlTable;
},): {
  readonly merged?: TomlTable;
  readonly error?: string
} {
  /**
   Resolved task tables, parent before child.
   */
  const chain: TomlTable[] = [];
  /**
   Task labels on the current extends walk, for cycle detection.
   */
  const stack: string[] = [];

  /**
   Visit one entry and its parent before appending it to the chain.

   @param entry - task or template table

   @param origin - where the entry came from

   @param entryName - name the entry is stored under

   @returns error text when the chain is broken, empty on success
   */
  function visit({
    entry,
    origin,
    entryName,
  }: {
    readonly entry: TomlTable;
    readonly origin: 'local' | 'template';
    readonly entryName: string;
  },): string {
    /**
     The label identifying this entry in the cycle path.
     */
    const label = `${origin}:${entryName}`;
    if (stack.includes(label,)) {
      return `extends cycle: ${[
        ...stack,
        label,
      ].join(' -> ')}`;
    }
    stack.push(label,);
    /**
     The parent name this entry extends, when it names one.
     */
    const parent = entry.extends;
    if ((typeof parent) === 'string') {
      /**
       The package task the parent name may name, excluding the task itself.
       */
      const localParent = (origin === 'local') && (parent !== entryName)
        ? localTasks[parent]
        : undefined;
      /**
       The root template the parent name may name.
       */
      const templateParent = templates[parent];
      if (isTomlTable(localParent,)) {
        /**
         The error from the local parent's own chain.
         */
        const error = visit({
          entry: localParent,
          origin: 'local',
          entryName: parent,
        },);
        if (error !== '') {
          return error;
        }
      }
      else if (isTomlTable(templateParent,)) {
        /**
         The error from the template parent's own chain.
         */
        const error = visit({
          entry: templateParent,
          origin: 'template',
          entryName: parent,
        },);
        if (error !== '') {
          return error;
        }
      }
      else {
        return `extends unknown task "${parent}"`;
      }
    }
    chain.push(entry,);
    stack.pop();
    return '';
  }

  /**
   The error from resolving the task's own chain.
   */
  const visitError = visit({
    entry: raw,
    origin: 'local',
    entryName: name,
  },);
  if (visitError !== '') {
    return { error: visitError, };
  }
  /**
   The merged fields after the chain.
   */
  const merged = chain.reduce(
    function mergeOne(
      accumulated: TomlTable,
      entry: TomlTable,
    ): TomlTable {
      return mergeFields({
        base: accumulated,
        entry,
      },);
    },
    {},
  );
  return { merged, };
}

/**
 Read the tasks of one mise configuration, resolving their `extends` chains.

 @param config - decoded configuration table

 @param templates - root `[task_templates]` table

 @returns task definitions in declaration order

 @example
 ```ts
 tasksOf({ config: { tasks: { build: { run: 'x' } } }, templates: {} });
 ```
 */
export function tasksOf({
  config,
  templates,
}: {
  readonly config: TomlTable;
  readonly templates: TomlTable;
},): readonly TaskDefinition[] {
  /**
   The configuration's `[tasks]` table.
   */
  const tasksTable = config.tasks;
  if (!isTomlTable(tasksTable,)) {
    return [];
  }
  /**
   Definitions collected in declaration order.
   */
  const definitions: TaskDefinition[] = [];
  for (const [name, raw,] of Object.entries(tasksTable,)) {
    if (!isTomlTable(raw,)) {
      definitions.push({
        name,
        raw: {},
        merged: {},
        resolutionError: 'task declaration is not a table',
      },);
      continue;
    }
    /**
     The task's resolved fields.
     */
    const resolved = resolveTask({
      name,
      raw,
      templates,
      localTasks: tasksTable,
    },);
    if (resolved.merged === undefined) {
      definitions.push({
        name,
        raw,
        merged: {},
        resolutionError: resolved.error ?? 'task extends chain failed',
      },);
      continue;
    }
    definitions.push({
      name,
      raw,
      merged: resolved.merged,
    },);
  }
  return definitions;
}

//endregion extends resolution
