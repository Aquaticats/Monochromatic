/**
 What one program is given, as groups of words: an argument list, one command of a shell line, one array of string
 literals of an inline `node -e` script, or the command an encoded task hands on. A comment of a script is never a word.

 @module
 */

import { tokenizeSource, } from './import-specifier-tokenizer.ts';
import { isScript, } from './package-test-kinds-test-files.ts';

/**
 The program that runs a command encoded as two base64 words.
 */
const ENCODING_PROGRAM = 'run-task-with-forwarded-arguments.ts';

/**
 What a program is given: its word groups, and the inline scripts they came from.
 */
export type Given = {
  /**
   The word groups.
   */
  readonly groups: readonly (readonly string[])[];
  /**
   Each inline `node -e` script.
   */
  readonly scripts: readonly string[];
};

/**
 The commands of one shell line, each as its words, with the quotes taken off.

 @param line - the shell text

 @returns one word list per command

 @example
 ```ts
 shellGroupsOf({ line: "a 'b c' && d" }); // [['a', 'b c'], ['d']]
 ```
 */
export function shellGroupsOf({ line, }: { readonly line: string; },): readonly (readonly string[])[] {
  /**
   The commands, the word being read, and the quote it stands in.
   */
  const state = {
    groups: [[],] as string[][],
    word: [] as string[],
    quote: '',
  };
  /**
   Ends the word being read, if any.
   */
  function endWord(): void {
    if (state.word
      .length
      > 0) state.groups
        .at(-1,)
        ?.push(state.word
          .join('',),);
    state.word = [];
  }
  for (const character of line) {
    if (state.quote !== '') {
      if (character === state.quote) state.quote = '';
      else state.word
        .push(character,);
    }
    else if ((character === '"') || (character === '\'')) state.quote = character;
    else if ((character === ' ') || (character === '\t')
      || (character === '(')
      || (character === ')')) endWord();
    else if ((character === '&') || (character === ';')
      || (character === '|')
      || (character === '\n')) {
      endWord();
      state.groups
        .push([],);
    }
    else state.word
      .push(character,);
  }
  endWord();
  return state.groups
    .filter(function hasWords(group: readonly string[],): boolean {
      return group.length > 0;
    },);
}

/**
 The arrays of string literals of one inline script: strings separated by commas alone are one group.

 @param script - the script's text

 @returns one word list per run of strings

 @example
 ```ts
 scriptGroupsOf({ script: "run(['a', 'b']); c('d')" }); // [['a', 'b'], ['d']]
 ```
 */
export function scriptGroupsOf({ script, }: { readonly script: string; },): readonly (readonly string[])[] {
  /**
   The groups and whether the last group may still grow.
   */
  const state = {
    groups: [] as string[][],
    open: false,
  };
  for (const token of tokenizeSource({ sourceText: script, },)) {
    if (token.kind === 'string') {
      if (!state.open) state.groups
        .push([],);
      state.groups
        .at(-1,)
        ?.push(token.text,);
      state.open = true;
    }
    else if (!((token.kind === 'punctuation') && (token.text === ','))) state.open = false;
  }
  return state.groups;
}

/**
 What one argument vector gives its program, reading an inline script, a shell line or an encoded command.

 @param words - the program followed by its arguments

 @returns the groups and scripts

 @example
 ```ts
 givenByArgumentVector({ words: ['node', 'a.ts'] }); // { groups: [['node', 'a.ts']], scripts: [] }
 ```
 */
export function givenByArgumentVector({ words, }: { readonly words: readonly string[]; },): Given {
  /**
   Where the program that decodes a command stands.
   */
  const encodingAt = words.findIndex(function isEncodingProgram(word,): boolean {
    return word.endsWith(ENCODING_PROGRAM,);
  },);
  if (encodingAt !== (-1)) {
    /**
     The second encoded word is the command.
     */
    const encoded = words[encodingAt + 2];
    if (encoded !== undefined) {
      /**
       The encoded command.
       */
      const command: unknown = JSON.parse(Buffer.from(
        encoded,
        'base64',
      )
        .toString('utf8',),);
      /**
       Its words.
       */
      const items: readonly unknown[] = Array.isArray(command,) ? command : [];
      return givenByArgumentVector({
        words: items.filter(function isWord(word: unknown,): word is string {
          return (typeof word) === 'string';
        },),
      },);
    }
  }
  /**
   Where an inline script or shell line follows its switch.
   */
  const scriptAt = words.findIndex(function isSwitch(word,): boolean {
    return (word === '-e') || (word === '-c');
  },);
  /**
   The text after the switch.
   */
  const script = scriptAt === (-1) ? undefined : words[scriptAt + 1];
  if (script === undefined) return {
    groups: [words,],
    scripts: [],
  };
  /**
   The words without the script itself.
   */
  const rest = words.filter(function isNotScript(
    _word,
    at,
  ): boolean {
    return at !== (scriptAt + 1);
  },);
  /**
   Whether the script is JavaScript rather than a shell line.
   */
  const isJavaScript = words[scriptAt] === '-e';
  return {
    groups: [
      rest,
      ...(isJavaScript ? scriptGroupsOf({ script, },) : shellGroupsOf({ line: script, },)),
    ],
    scripts: isJavaScript ? [script,] : [],
  };
}

/**
 The folder listings of one inline script: each folder it reads with `readdirSync` or `readdir`, paired with each
 literal of it that reads as a test file name ending, as `.test.ts`.

 @param script - the script's text

 @returns the listed folders with their endings

 @example
 ```ts
 listingsOf({ script: "readdirSync('bin').filter(n => n.endsWith('.test.ts'))" }); // [{ folder: 'bin', suffix: '.test.ts' }]
 ```
 */
export function listingsOf({ script, }: { readonly script: string; },): readonly {
  readonly folder: string;
  readonly suffix: string;
}[] {
  /**
   The script's tokens.
   */
  const tokens = tokenizeSource({ sourceText: script, },);
  /**
   The folders read.
   */
  const folders = tokens.flatMap(function folderAt(
    token,
    at,
  ): string[] {
    /**
     The literal two tokens on.
     */
    const argument = tokens[at + 2];
    return ((token.text === 'readdirSync') || (token.text === 'readdir')) && (argument?.kind === 'string')
      ? [argument.text,]
      : [];
  },);
  /**
   The test name endings it names.
   */
  const suffixes = tokens.flatMap(function suffixOf(token,): string[] {
    return (token.kind === 'string')
      && (token.text
        .startsWith('.',)
        || token.text
          .startsWith('-',)
        || token.text
          .startsWith('_',))
      && token.text
        .includes('test',)
      && isScript(token.text,)
      ? [token.text,]
      : [];
  },);
  return folders.flatMap(function paired(folder,): {
    folder: string;
    suffix: string;
  }[] {
    return suffixes.map(function withSuffix(suffix,): {
      folder: string;
      suffix: string;
    } {
      return {
        folder,
        suffix,
      };
    },);
  },);
}
