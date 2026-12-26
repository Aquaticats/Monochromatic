/**
 What each Pants target of a `BUILD` file runs. The committed layout is read directly; nothing is evaluated.

 A file list a target only watches for changes is no argument, so it cannot make a test file look run.

 @module
 */

import { posix, } from 'node:path';

import {
  givenByArgumentVector,
  listingsOf,
  shellGroupsOf,
  type Given,
} from './package-test-kinds-given.ts';

/**
 One target that runs something.
 */
export type TaskTarget = {
  /**
   The `BUILD` file's folder, empty for the repository root.
   */
  readonly folder: string;
  /**
   The target's name.
   */
  readonly name: string;
  /**
   What the target's programs are given.
   */
  readonly groups: readonly (readonly string[])[];
  /**
   The folders an inline script lists, each with the file name endings it keeps.
   */
  readonly listings: readonly {
    readonly folder: string;
    readonly suffix: string;
  }[];
};

/**
 The target kinds that run a program.
 */
const RUNNING_TARGETS = [
  'adhoc_tool(',
  'run_shell_command(',
  'shell_command(',
] as const;

/**
 The string literal that starts at a quote of a `BUILD` file, with its escapes read.

 @param text - the text holding the literal

 @param at - where its opening quote is

 @returns the value and where the literal ends

 @example
 ```ts
 buildLiteralAt({ text: '"a"', at: 0 }); // { value: 'a', end: 3 }
 ```
 */
function buildLiteralAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly value: string;
  readonly end: number;
} {
  /**
   The quote that closes the literal.
   */
  const quote = text.charAt(at,);
  /**
   The value's pieces and the cursor.
   */
  const state = {
    pieces: [] as string[],
    at: at + 1,
  };
  while ((state.at < text.length) && (text.charAt(state.at,) !== quote)) {
    if (text.charAt(state.at,) === '\\') {
      /**
       The character after the backslash.
       */
      const escaped = text.charAt(state.at + 1,);
      state.pieces
        .push(escaped === 'n' ? '\n' : escaped === 't' ? '\t' : escaped,);
      state.at += 2;
      continue;
    }
    state.pieces
      .push(text.charAt(state.at,),);
    state.at += 1;
  }
  return {
    value: state.pieces
      .join('',),
    end: state.at + 1,
  };
}

/**
 Where a field's value begins in one target block, or -1 when the block has no such field.

 @param block - the target's text

 @param opening - the field with what opens its value, as `args=[`

 @returns the index after the opening

 @example
 ```ts
 valueStartOf({ block: 'x(\n    name="a",\n)', opening: 'name=' });
 ```
 */
function valueStartOf({
  block,
  opening,
}: {
  readonly block: string;
  readonly opening: string;
},): number {
  /**
   The field opens a line or follows the target's parenthesis or a comma.
   */
  const found = [
    `\n    ${opening}`,
    `(${opening}`,
    `, ${opening}`,
  ]
    .map(function placeOf(spelled,): number {
      /**
       Where this spelling stands.
       */
      const at = block.indexOf(spelled,);
      return at === (-1) ? (-1) : at + spelled.length;
    },)
    .find(function isFound(at,): boolean {
      return at !== (-1);
    },);
  return found ?? (-1);
}

/**
 The strings of the list that starts after an opening bracket.

 @param block - the target's text

 @param at - the index after `[`

 @returns each string of the list

 @example
 ```ts
 listAt({ block: '["a", "b"]', at: 1 }); // ['a', 'b']
 ```
 */
function listAt({
  block,
  at,
}: {
  readonly block: string;
  readonly at: number;
},): readonly string[] {
  /**
   The strings read and the cursor.
   */
  const state = {
    values: [] as string[],
    at,
  };
  while ((state.at < block.length) && (block.charAt(state.at,) !== ']')) {
    if ((block.charAt(state.at,) === '"') || (block.charAt(state.at,) === '\'')) {
      /**
       The literal at the cursor.
       */
      const literal = buildLiteralAt({
        text: block,
        at: state.at,
      },);
      state.values
        .push(literal.value,);
      state.at = literal.end;
      continue;
    }
    state.at += 1;
  }
  return state.values;
}

/**
 What one target block runs, or no groups when it runs nothing this reads.

 @param block - the target's text

 @returns the groups and scripts

 @example
 ```ts
 givenByBlock({ block: 'adhoc_tool(\n    runnable="//:cargo",\n    args=["nextest", "run"],\n)' });
 ```
 */
export function givenByBlock({ block, }: { readonly block: string; },): Given {
  /**
   Where the shell line of a command target begins.
   */
  const commandAt = valueStartOf({
    block,
    opening: 'command=',
  },);
  if (commandAt !== (-1)) {
    /**
     What each command of the line is given.
     */
    const given = shellGroupsOf({
      line: buildLiteralAt({
        text: block,
        at: commandAt,
      },)
        .value,
    },)
      .map(function ofCommand(words,): Given {
        return givenByArgumentVector({ words, },);
      },);
    return {
      groups: given.flatMap(function groupsOf(one,): readonly (readonly string[])[] {
        return one.groups;
      },),
      scripts: given.flatMap(function scriptsOf(one,): readonly string[] {
        return one.scripts;
      },),
    };
  }
  /**
   Where the runnable's name begins.
   */
  const runnableAt = valueStartOf({
    block,
    opening: 'runnable=',
  },);
  /**
   Where the argument list begins.
   */
  const argumentsAt = valueStartOf({
    block,
    opening: 'args=[',
  },);
  /**
   The runnable's target name, which is the program's name.
   */
  const program = runnableAt === (-1)
    ? ''
    : buildLiteralAt({
      text: block,
      at: runnableAt,
    },)
      .value
      .slice('//:'.length,);
  return givenByArgumentVector({
    words: [
      program,
      ...(argumentsAt === (-1)
        ? []
        : listAt({
          block,
          at: argumentsAt,
        },)),
    ],
  },);
}

/**
 Every target of one `BUILD` file that runs something.

 @param folder - the file's folder, empty for the repository root

 @param buildText - the file's text

 @returns the targets in file order

 @example
 ```ts
 taskTargetsOf({ folder: 'package/a/b', buildText });
 ```
 */
export function taskTargetsOf({
  folder,
  buildText,
}: {
  readonly folder: string;
  readonly buildText: string;
},): readonly TaskTarget[] {
  /**
   The file's lines.
   */
  const lines = buildText.split('\n',);
  return lines.flatMap(function targetAt(
    line,
    at,
  ): TaskTarget[] {
    if (!RUNNING_TARGETS.some(function opens(opening,): boolean {
      return line.startsWith(opening,);
    },)) return [];
    /**
     Where the target closes: its own line when written on one.
     */
    const endAt = line.endsWith(')',) ? at : lines.indexOf(
      ')',
      at,
    );
    /**
     The target's text.
     */
    const block = lines.slice(
      at,
      endAt === (-1) ? lines.length : endAt + 1,
    )
      .join('\n',);
    /**
     Where the name begins.
     */
    const nameAt = valueStartOf({
      block,
      opening: 'name=',
    },);
    /**
     What the target's programs are given.
     */
    const {
      groups,
      scripts,
    } = givenByBlock({ block, },);
    return [{
      folder,
      name: nameAt === (-1)
        ? ''
        : buildLiteralAt({
          text: block,
          at: nameAt,
        },)
          .value,
      groups,
      listings: scripts.flatMap(function listedBy(script,): readonly {
        readonly folder: string;
        readonly suffix: string;
      }[] {
        return listingsOf({ script, },);
      },),
    },];
  },);
}

/**
 The paths from the repository root that the words of a target may stand for.

 @param target - the target

 @returns each word that looks like a file, resolved from the target's folder

 @example
 ```ts
 namedPathsOf({ target }); // ['package/a/b/src/c.test.ts']
 ```
 */
export function namedPathsOf({ target, }: { readonly target: TaskTarget; },): readonly string[] {
  return target.groups
    .flat()
    .flatMap(function pathsOf(word,): string[] {
      /**
       The word without a `--switch=` before it.
       */
      const value = word.slice(word.lastIndexOf('=',) + 1,);
      if (!value.includes('.',)) return [];
      return value.startsWith('package/',)
        ? [posix.normalize(value,),]
        : [posix.join(
          target.folder,
          value,
        ),];
    },);
}
