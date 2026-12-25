/**
 Reads the heavy work a command line starts, with the shell parser the guards use.

 @module
 */

import { analyzeShellCommand, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';
import { unwrapWrappers, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/command-wrapper-words.ts';
import { shellScriptPayloads, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/shell-script-payloads.ts';
import type { ShellCommandInfo, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts/types.ts';

import { folderOfWord, } from './heavy-work-paths.ts';
import {
  heavyKindOf,
  NOT_HEAVY,
} from './heavy-work-programs.ts';
import { quotedWhereNeeded, } from './heavy-work-quoting.ts';
import type {
  HeavyWork,
  HeavyWorkFiles,
} from './heavy-work-types.ts';

//region Constants

/**
 Characters that stand between a pipe and the command it feeds.
 */
const BEFORE_A_COMMAND: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '\n',
  '\\',
]);

//endregion Constants

//region Words

/**
 Folder a command line is in while it is read.
 */
type Folder = {
  readonly cwd: string;
  readonly folderKnown: boolean;
};

/**
 One command of a line, with what its words alone tell.
 */
type ReadCommand = {
  readonly info: ShellCommandInfo;
  /**
   Command line it stands in.
   */
  readonly source: string;
  /**
   Folder it starts in.
   */
  readonly folder: Folder;
  /**
   Words with the wrappers around them taken off.
   */
  readonly wrapped: ReturnType<typeof unwrapWrappers>;
  /**
   Words of the program that runs.
   */
  readonly words: readonly string[];
};

/**
 Takes off `mise exec [tools] --`, which the wrapper table of the analyzer does not list.

 @param words - program words

 @returns the words `mise` runs, or the words as given

 @example
 ```ts
 withoutMiseExec(['mise', 'exec', '--', 'cargo', 'test']); // ['cargo', 'test']
 ```
 */
function withoutMiseExec(words: readonly string[],): readonly string[] {
  /**
   Position of the word that ends `mise`'s own words.
   */
  const end = words.indexOf('--',);
  /**
   First word, which may spell `mise` by a path.
   */
  const [first = '',] = words;
  if ((end === (-1)) || (!first.endsWith('mise',)))
    return words;
  return ((words[1] === 'exec') || (words[1] === 'x'))
    ? words.slice(end + 1,)
    : words;
}

/**
 Tells whether a pipe feeds the command that starts at an offset.

 @param source - command line

 @param offset - where the command starts

 @returns whether the nearest thing before it is a single `|` or `|&`

 @example
 ```ts
 readsAPipe({ source: 'a | rg x', offset: 4 }); // true
 ```
 */
function readsAPipe({
  source,
  offset,
}: {
  readonly source: string;
  readonly offset: number;
},): boolean {
  for (let at = offset - 1; at >= 0; at -= 1) {
    /**
     Character before the command.
     */
    const character = source.charAt(at,);
    if (BEFORE_A_COMMAND.has(character,))
      continue;
    if (character === '|')
      return source.charAt(at - 1,) !== '|';
    return (character === '&') && (source.charAt(at - 1,) === '|');
  }
  return false;
}

/**
 Moves the folder a `cd` names.

 @param info - the `cd` command

 @param from - folder before it

 @param home - folder `cd` alone and `~` name

 @returns folder after it, unknown when the shell computes it

 @example
 ```ts
 folderAfterCd({ info, from: { cwd: '/repo', folderKnown: true }, home: '/home/me' });
 ```
 */
function folderAfterCd({
  info,
  from,
  home,
}: {
  readonly info: ShellCommandInfo;
  readonly from: Folder;
  readonly home: string;
},): Folder {
  /**
   Folder `cd` names, its own options left out.
   */
  const target = info.args
    .findLast(function isFolder(word,) {
      return (word === '-') || (!word
        .startsWith('-',));
    },)
    ?? '~';
  /**
   Whether only the running shell can tell the folder.
   */
  const isComputed = (target === '-')
    || target.includes('$',)
    || target
      .includes('`',);
  if (isComputed) {
    return {
      cwd: from.cwd,
      folderKnown: false,
    };
  }
  /**
   Whether the target names the folder whatever the folder before was.
   */
  const isWhole = target.startsWith('/',)
    || target
      .startsWith('~',);
  return {
    cwd: folderOfWord({
      word: target,
      cwd: from.cwd,
      home,
    },),
    folderKnown: from.folderKnown || isWhole,
  };
}

/**
 Lists the commands of a line and of the scripts it hands to a shell, each in its folder.

 Commands inside a function body are left out, and so is what runs on another host.

 @param command - command line of the call

 @param cwd - folder the call starts in

 @param home - folder `cd` alone and `~` name

 @returns the commands in the order they are read

 @example
 ```ts
 commandsOf({ command: 'cd x && cargo test', cwd: '/repo', home: '/home/me' });
 ```
 */
function commandsOf({
  command,
  cwd,
  home,
}: {
  readonly command: string;
  readonly cwd: string;
  readonly home: string;
},): readonly ReadCommand[] {
  /**
   Commands found so far.
   */
  const commands: ReadCommand[] = [];
  /**
   Command lines to read: the call's own first, then the scripts handed to a shell, added while this walks.
   */
  const pending: (Folder & { readonly source: string; })[] = [{
    source: command,
    cwd,
    folderKnown: true,
  },];
  /**
   Command lines already read, so a script repeating its own text ends the walk.
   */
  const read = new Set<string>();

  for (const line of pending) {
    if (read.has(line.source,))
      continue;
    read.add(line.source,);
    /**
     Folder the next command starts in, moved by each `cd` spelled.
     */
    const folder: { current: Folder; } = {
      current: {
        cwd: line.cwd,
        folderKnown: line.folderKnown,
      },
    };
    for (const info of analyzeShellCommand(line.source,)
      .executedCommands) {
      if (info.name === 'cd') {
        folder.current = folderAfterCd({
          info,
          from: folder.current,
          home,
        },);
        continue;
      }
      /**
       Program words with the wrappers around them taken off.
       */
      const wrapped = unwrapWrappers({
        words: [
          info.name,
          ...info.args,
        ],
      },);
      if (wrapped.reachesAnotherHost)
        continue;
      /**
       Words of the program that runs.
       */
      const words = withoutMiseExec(wrapped.words,);
      commands.push({
        info,
        source: line.source,
        folder: folder.current,
        wrapped,
        words,
      },);
      for (const source of [
        ...wrapped.payloads,
        ...shellScriptPayloads({ words, },),
      ]) {
        pending.push({
          source,
          ...folder.current,
        },);
      }
    }
  }
  return commands;
}

/**
 Spells a command's settings and program words as the source does, so a copied command means the same.

 @param info - the command

 @param wrapped - its words with the wrappers taken off

 @returns settings first, then the program's words

 @example
 ```ts
 spelledWords({ info, wrapped });
 ```
 */
function spelledWords({
  info,
  wrapped,
}: {
  readonly info: ShellCommandInfo;
  readonly wrapped: ReturnType<typeof unwrapWrappers>;
},): readonly string[] {
  /**
   Command name and arguments as the shell passes them.
   */
  const input = [
    info.name,
    ...info.args,
  ];
  /**
   How many words the command has, and how many of them are the program's.
   */
  const [
    given,
    unwrapped,
  ] = [
    input.length,
    wrapped.words
      .length,
  ];
  /**
   Where the program words begin; wrappers keep the program's own words at the end.
   */
  const start = given - unwrapped;
  /**
   Whether the start is one of the command's words.
   */
  const fits = start >= 0;
  /**
   Whether the unwrapped words are the last words of the command, so their source spellings can be taken.
   */
  const areTheLastWords = fits
    && wrapped.words
      .every(function same(
        word,
        at,
      ) {
        return input[start + at] === word;
      },);
  /**
   Command words as the source spells them.
   */
  const sourceWords = [
    info.nameSourceText ?? info.name,
    ...info.argSources
      .map(function spelling(word,) {
        return word.sourceText;
      },),
  ];
  /**
   Settings the command line and the wrappers give the program.
   */
  const settings = [
    ...info.envAssignments,
    ...wrapped.assignments,
  ]
    .map(function setting({
      name,
      value,
    },) {
      return `${name}=${quotedWhereNeeded(value,)}`;
    },);
  /**
   Program words.
   */
  const programWords = areTheLastWords
    ? sourceWords.slice(start,)
    : wrapped.words
      .map(function quoted(word,) {
        return quotedWhereNeeded(word,);
      },);
  return [
    ...settings,
    ...programWords,
  ];
}

//endregion Words

//region Reading

/**
 Judges one command.

 @param command - command with what its words tell

 @param files - file system questions

 @returns the heavy work it starts, in a list of one, or of none

 @example
 ```ts
 await heavyWorkOf({ command, files });
 ```
 */
async function heavyWorkOf({
  command,
  files,
}: {
  readonly command: ReadCommand;
  readonly files: HeavyWorkFiles;
},): Promise<readonly HeavyWork[]> {
  /**
   What the words told.
   */
  const {
    info,
    source,
    folder,
    wrapped,
    words,
  } = command;
  /**
   Whether the program is handed its input or its paths, so it walks no folder for them.
   */
  const inputIsGiven = wrapped.wrapperNames
    .includes('xargs',)
    || readsAPipe({
      source,
      offset: info.sourceOffset ?? 0,
    },)
    || info.redirects
      .some(function feedsInput(redirect,) {
        return redirect.readsFile
          || (redirect.kind === 'hereString')
          || (redirect.kind === 'heredoc');
      },);
  /**
   Kind of heavy work, if any.
   */
  const kind = await heavyKindOf({
    words,
    assignments: [
      ...info.envAssignments,
      ...wrapped.assignments,
    ],
    cwd: folder.cwd,
    folderKnown: folder.folderKnown,
    inputIsGiven,
    files,
  },);
  if (kind === NOT_HEAVY)
    return [];
  return [{
    kind,
    words,
    spelled: spelledWords({
      info,
      wrapped,
    },),
    cwd: folder.cwd,
    folderKnown: folder.folderKnown,
  },];
}

/**
 Lists the heavy work a command line starts, in the order it is spelled.

 A command the parser rejects yields nothing: the note is advice, and no guess is worth giving.

 @param command - command line of a shell tool call

 @param cwd - folder the call starts in

 @param files - file system questions, asked only for a search or a Pants lint

 @returns every heavy work found

 @example
 ```ts
 await readHeavyWork({ command: 'cd x && cargo test', cwd: '/repo', files });
 ```
 */
async function readHeavyWork({
  command,
  cwd,
  files,
}: {
  readonly command: string;
  readonly cwd: string;
  readonly files: HeavyWorkFiles;
},): Promise<readonly HeavyWork[]> {
  /**
   Heavy work of each command.
   */
  const found = await Promise.all(commandsOf({
    command,
    cwd,
    home: files.home,
  },)
    .map(async function judged(one,) {
      return await heavyWorkOf({
        command: one,
        files,
      },);
    },),);
  return found.flat();
}

//endregion Reading

export { readHeavyWork, };
