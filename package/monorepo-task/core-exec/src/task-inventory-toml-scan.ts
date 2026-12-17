/**
 Reads task declarations and string variables out of one TOML source.

 @module
 */

import {
  ASSIGNMENT,
  parseKeyPath,
  parseTomlString,
  QUOTES,
  skipTomlValue,
} from './task-inventory-toml-strings.ts';

/**
 Reads every task declaration and variable string from one TOML source.

 @param text - TOML file contents

 @returns task names in declaration order and variable strings

 @example
 ```ts
 parseTomlDeclarations({ text: '[tasks.build]\nrun = "x"\n' }).tasks; // ['build']
 ```
 */
export function parseTomlDeclarations({ text, }: { readonly text: string; },): {
  readonly tasks: readonly string[];
  readonly vars: Readonly<Record<string, string>>;
} {
  /**
   The tasks value.
   */
  const tasks: string[] = [];
  /**
   The vars value.
   */
  const vars: Record<string, string> = {};
  /**
   The result value.
   */
  const result = {
    tasks,
    vars,
    currentTable: [] as readonly string[],
    index: 0,
  };
  while (result.index < text.length) {
    /**
     The character value.
     */
    const character = text.charAt(result.index,);
    if ([
      ' ',
      '\t',
      '\n',
      '\r',
    ].includes(character,)) {
      result.index += 1;
      continue;
    }
    if (character === '#') {
      while ((result.index < text.length) && (text.charAt(result.index,) !== '\n'))
        result.index += 1;
      continue;
    }
    if (character === '[') {
      /**
       The array table value.
       */
      const arrayTable = text.charAt(result.index + 1,) === '[';
      /**
       The key start value.
       */
      const keyStart = result.index + (arrayTable ? 2 : 1);
      /**
       The parsed value.
       */
      const parsed = parseKeyPath({
        text,
        start: keyStart,
        terminator: ']',
      },);
      result.currentTable = arrayTable ? [] : parsed.segments;
      result.index = parsed.next;
      while ((result.index < text.length) && (text.charAt(result.index,) !== '\n'))
        result.index += 1;
      if ((!arrayTable) && (result.currentTable
        .length
        === 2)
        && (result.currentTable[0] === 'tasks')) {
        /**
         The anonymous value.
         */
        const [, taskName] = result.currentTable;
        if (taskName !== undefined)
          result.tasks
            .push(taskName,);
      }
      continue;
    }
    /**
     The key value.
     */
    const key = parseKeyPath({
      text,
      start: result.index,
      terminator: ASSIGNMENT,
    },);
    result.index = key.next;
    if (text.charAt(result.index,) !== ASSIGNMENT) {
      while ((result.index < text.length) && (text.charAt(result.index,) !== '\n'))
        result.index += 1;
      continue;
    }
    result.index += 1;
    while ((text.charAt(result.index,) === ' ') || (text.charAt(result.index,) === '\t'))
      result.index += 1;
    if ((result.currentTable
      .length
      === 1) && (result.currentTable[0] === 'vars')
      && (key.segments
        .length
        === 1)) {
      /**
       The anonymous value.
       */
      const [name] = key.segments;
      /**
       The value start value.
       */
      const valueStart = text.charAt(result.index,);
      if ((name !== undefined) && ((valueStart === QUOTES.double) || (valueStart === QUOTES.single))) {
        /**
         The value value.
         */
        const value = parseTomlString({
          text,
          start: result.index,
        },);
        result.vars[name] = value.value;
        result.index = value.next;
        continue;
      }
    }
    result.index = skipTomlValue({
      text,
      start: result.index,
    },);
  }
  return {
    tasks: result.tasks,
    vars: result.vars,
  };
}
