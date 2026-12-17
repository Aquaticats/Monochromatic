/**
 Holds this package's `task.ts` to the task list its `mise.toml` declares.

 The task file is the surface the mise-free task CLI loads, so a task the package's `mise.toml` defines and the task
 file omits is lost to CI and to every `task-run` caller without an error naming the omission until they ask for it.
 `mise.toml` stays the source of truth, so the derived list may neither drop a task nor add one it does not declare.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Whether every character of one unquoted task name is allowed.

 @param name - candidate task name

 @returns true when the name is non-empty and every character is a letter, digit, colon, underscore or hyphen
 */
function isUnquotedTaskName(name: string,): boolean {
  if (name === '')
    return false;
  for (const character of name) {
    const allowed = ((character >= 'A') && (character <= 'Z'))
      || ((character >= 'a') && (character <= 'z'))
      || ((character >= '0') && (character <= '9'))
      || (character === ':')
      || (character === '_')
      || (character === '-');
    if (!allowed)
      return false;
  }
  return true;
}

/**
 Top-level task names declared by one task file, in sorted order.

 @param taskFile - contents of the package task file

 @returns each top-level task key
 */
function taskNames(taskFile: string,): readonly string[] {
  /**
   Task names found in the file.
   */
  const names: string[] = [];
  for (const line of taskFile.split('\n',)) {
    if (!line.startsWith('  ',))
      continue;
    /**
     Line text after the two-space indent.
     */
    const rest = line.slice(2,);
    /**
     Quote character that opens the task key.
     */
    const quote = rest.at(0,);
    if ((quote !== "'") && (quote !== '"'))
      continue;
    /**
     Closing quote of the task key.
     */
    const close = rest.indexOf(
      quote,
      1,
    );
    if ((close === (-1)) || (!rest.startsWith(': {', close + 1,)))
      continue;
    names.push(rest.slice(
      1,
      close,
    ),);
  }
  return names.toSorted();
}

/**
 Task names declared by one mise configuration, in sorted order.

 @param miseFile - contents of the package mise.toml

 @returns each declared task name
 */
function miseTaskNames(miseFile: string,): readonly string[] {
  /**
   Task names found in the file.
   */
  const names: string[] = [];
  for (const line of miseFile.split('\n',)) {
    if (!line.startsWith('[tasks.',))
      continue;
    /**
     Header text after `[tasks.`.
     */
    const rest = line.slice('[tasks.'.length,);
    if (rest.startsWith('"',)) {
      /**
       Closing double quote of the quoted task name.
       */
      const close = rest.indexOf(
        '"',
        1,
      );
      if ((close === (-1)) || (rest.at(close + 1,) !== ']'))
        continue;
      names.push(rest.slice(
        1,
        close,
      ),);
      continue;
    }
    /**
     Closing bracket of the unquoted task name.
     */
    const close = rest.indexOf(']',);
    if (close === (-1))
      continue;
    /**
     Unquoted task name before the closing bracket.
     */
    const name = rest.slice(
      0,
      close,
    );
    if (isUnquotedTaskName(name,))
      names.push(name,);
  }
  return names.toSorted();
}

await describe({
  name: 'task.ts declarations',
  children: [
    it({
      name: 'names every task the package mise.toml declares and nothing else',
      fn: async () => {
        /**
         Task file the mise-free task CLI loads for this package and the mise source of truth beside it.
         */
        const [taskFile, miseFile,] = await Promise.all([
          readFile(new URL('../task.ts', import.meta.url,), 'utf8',),
          readFile(new URL('../mise.toml', import.meta.url,), 'utf8',),
        ],);
        expect(taskNames(taskFile,),).toEqual(miseTaskNames(miseFile,),);
      },
    },),
  ],
},);
