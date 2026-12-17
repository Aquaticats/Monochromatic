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
  | {
    readonly ok: true;
    readonly text: string
  }
    | {
      readonly ok: false;
      readonly reason: string
    };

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
    const chain = [
      ...seen,
      name,
    ].join(' -> ');
    return {
      ok: false,
      reason: `variable expansion cycle: ${chain}`,
    };
  }
  /**
   The variable's declared value.
   */
  const value = Object.hasOwn(
    packageVars,
    name,
  )
    ? packageVars[name]
    : rootVars[name];
  if ((typeof value) !== 'string') {
    return {
      ok: false,
      reason: `variable "${name}" is not a string`,
    };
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
  const state = {
    result: '',
    position: 0,
  };
  while (state.position < text.length) {
    /**
     Where the next placeholder starts.
     */
    const opening = text.indexOf(
      '{{',
      state.position,
    );
    if (opening === (-1)) {
      state.result += text.slice(state.position,);
      break;
    }
    state.result += text.slice(
      state.position,
      opening,
    );
    /**
     Where that placeholder ends.
     */
    const closing = text.indexOf(
      '}}',
      opening + 2,
    );
    if (closing === (-1)) {
      return {
        ok: false,
        reason: `unresolved template placeholder "${text.slice(opening,)}"`,
      };
    }
    /**
     The placeholder text, with its braces.
     */
    const token = text.slice(
      opening,
      closing + 2,
    );
    /**
     The placeholder's inner name.
     */
    const inner = text.slice(
      opening + 2,
      closing,
    )
      .trim();
    if (inner === 'config_root') {
      state.result += '{{config_root}}';
      state.position = closing + 2;
      continue;
    }
    if (!inner.startsWith('vars.',)) {
      return {
        ok: false,
        reason: `unresolved template placeholder "${token}"`,
      };
    }
    /**
     The variable name the placeholder names.
     */
    const name = inner.slice('vars.'.length,);
    if ((name === '') || (!hasVariableNameCharacters(name,))) {
      return {
        ok: false,
        reason: `unresolved template placeholder "${token}"`,
      };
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
  return {
    ok: true,
    text: state.result,
  };
}

//endregion Variable expansion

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
  return text.slice(
    0,
    state.end,
  );
}
