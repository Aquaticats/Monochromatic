/**
 Task resolution and template expansion for the Pants BUILD-file generator.

 @module
 */

import type {
  TaskDefinition,
  TomlTable,
} from './pants-build-types.ts';

//region Result shapes

/**
 Whether a value is a plain TOML table.

 @param value - value to inspect

 @returns true when the value is a non-array object

 @example
 ```ts
 isTomlTable({ run: 'node x.ts' }); // true
 ```
 */
export function isTomlTable(value: unknown,): value is TomlTable {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Expansion outcome, either the expanded text or the reason it cannot be expanded.
 */
export type Expansion =
  | { readonly ok: true; readonly text: string; }
  | { readonly ok: false; readonly reason: string; };

//endregion Result shapes

//region Variable expansion

/**
 Whether one character can stand in a `{{vars.name}}` variable name.

 @param character - character to inspect

 @returns true for ASCII letters, digits, underscore and hyphen

 @example
 ```ts
 isVariableNameCharacter('a'); // true
 ```
 */
function isVariableNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-');
}

/**
 Whether every character of a variable name is allowed.

 @param name - candidate variable name

 @returns true when the name has only allowed characters

 @example
 ```ts
 hasVariableNameCharacters('a-b'); // true
 ```
 */
function hasVariableNameCharacters(name: string,): boolean {
  for (const character of name) {
    if (!isVariableNameCharacter(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Resolve one `{{vars.name}}` placeholder from package and root variables.

 @param name - variable name

 @param rootVars - root `[vars]` table

 @param packageVars - package `[vars]` table

 @param seen - variables already being expanded on this path

 @returns expanded value or the reason it cannot be resolved

 @example
 ```ts
 resolveVariable({ name: 'a', rootVars: { a: 'value' }, packageVars: {}, seen: new Set() });
 ```
 */
function resolveVariable({
  name,
  rootVars,
  packageVars,
  seen,
}: {
  readonly name: string;
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
  readonly seen: ReadonlySet<string>;
},): Expansion {
  if (seen.has(name,)) {
    /**
     The cycle path as a readable chain.
     */
    const chain = [...seen, name,].join(' -> ');
    return { ok: false, reason: `variable expansion cycle: ${chain}`, };
  }
  /**
   The variable's declared value.
   */
  const value = Object.hasOwn(packageVars, name,)
    ? packageVars[name]
    : rootVars[name];
  if ((typeof value) !== 'string') {
    return { ok: false, reason: `variable "${name}" is not a string`, };
  }
  /**
   The expansion path for the value's own placeholders.
   */
  const nextSeen = new Set(seen,);
  nextSeen.add(name,);
  return expandVariables({
    text: value,
    rootVars,
    packageVars,
    seen: nextSeen,
  },);
}

/**
 Expand every `{{vars.name}}` placeholder in a task text.

 @param text - text to expand

 @param rootVars - root `[vars]` table

 @param packageVars - package `[vars]` table

 @param seen - variables already being expanded on this path

 @returns expanded text or the reason it cannot be expanded

 @example
 ```ts
 expandVariables({ text: 'echo {{vars.a}}', rootVars: { a: 'hi' }, packageVars: {}, seen: new Set() });
 ```
 */
export function expandVariables({
  text,
  rootVars,
  packageVars,
  seen = new Set(),
}: {
  readonly text: string;
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
  readonly seen?: ReadonlySet<string>;
},): Expansion {
  /**
   The text assembled so far and the next unread position.
   */
  const state = { result: '', position: 0, };
  while (state.position < text.length) {
    /**
     Where the next placeholder starts.
     */
    const opening = text.indexOf('{{', state.position,);
    if (opening === (-1)) {
      state.result += text.slice(state.position,);
      break;
    }
    state.result += text.slice(state.position, opening,);
    /**
     Where that placeholder ends.
     */
    const closing = text.indexOf('}}', opening + 2,);
    if (closing === (-1)) {
      return {
        ok: false,
        reason: `unresolved template placeholder "${text.slice(opening,)}"`,
      };
    }
    /**
     The placeholder text, with its braces.
     */
    const token = text.slice(opening, closing + 2,);
    /**
     The placeholder's inner name.
     */
    const inner = text.slice(opening + 2, closing,).trim();
    if (inner === 'config_root') {
      state.result += '{{config_root}}';
      state.position = closing + 2;
      continue;
    }
    if (!inner.startsWith('vars.',)) {
      return { ok: false, reason: `unresolved template placeholder "${token}"`, };
    }
    /**
     The variable name the placeholder names.
     */
    const name = inner.slice('vars.'.length,);
    if ((name === '') || !hasVariableNameCharacters(name,)) {
      return { ok: false, reason: `unresolved template placeholder "${token}"`, };
    }
    /**
     The variable's expanded value.
     */
    const resolved = resolveVariable({
      name,
      rootVars,
      packageVars,
      seen,
    },);
    if (!resolved.ok) {
      return resolved;
    }
    state.result += resolved.text;
    state.position = closing + 2;
  }
  return { ok: true, text: state.result, };
}

//endregion Variable expansion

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
    if ((key === 'depends') && Array.isArray(previous,) && Array.isArray(value,)) {
      /**
       The inherited dependency list, named so the spread is a typed array.
       */
      const previousItems: readonly unknown[] = previous;
      /**
       The added dependency list, named so the spread is a typed array.
       */
      const valueItems: readonly unknown[] = value;
      merged[key] = [...previousItems, ...valueItems,];
      continue;
    }
    if ((key === 'env') && isTomlTable(previous,) && isTomlTable(value,)) {
      merged[key] = { ...previous, ...value, };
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
},): { readonly merged?: TomlTable; readonly error?: string; } {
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
      return `extends cycle: ${[...stack, label,].join(' -> ')}`;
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
  const merged = chain.reduce(function mergeOne(accumulated: TomlTable, entry: TomlTable,): TomlTable {
    return mergeFields({ base: accumulated, entry, },);
  }, {},);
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

/**
 Remove trailing line breaks from a node body.

 @param text - body text

 @returns body without trailing line breaks

 @example
 ```ts
 trimTrailingLineBreaks('const x = 1\n'); // 'const x = 1'
 ```
 */
export function trimTrailingLineBreaks(text: string,): string {
  /**
   The exclusive end of the trimmed body.
   */
  const state = { end: text.length, };
  while (state.end > 0) {
    /**
     The last character still included.
     */
    const character = text.charAt(state.end - 1,);
    if ((character !== '\n') && (character !== '\r')) {
      break;
    }
    state.end -= 1;
  }
  return text.slice(0, state.end,);
}

//endregion extends resolution
