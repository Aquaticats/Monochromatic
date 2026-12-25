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
  ' ', '\t', '\n', '\\',
]);

//endregion Constants

//region Reading

/**
 Folder a command line is in while it is read.
 */
type Folder = {
  readonly cwd: string;
  readonly folderKnown: boolean;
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
  return (words[0]?.endsWith('mise',) && ((words[1] === 'exec') || (words[1] === 'x')) && (end !== (-1)))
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
  const target = info.args.findLast(function isFolder(word,) {
    return (word === '-') || (!word.startsWith('-',));
  },) ?? '~';
  if ((target === '-') || target.includes('$',) || target.includes('`',)) {
    return {
      cwd: from.cwd,
      folderKnown: false,
    };
  }
  return {
    cwd: folderOfWord({
      word: target,
      cwd: from.cwd,
      home,
    },),
    folderKnown: from.folderKnown || target.startsWith('/',) || target.startsWith('~',),
  };
}

/**
 Judges one parsed command.

 @param info - the command

 @param source - command line it was parsed from

 @param folder - folder it starts in

 @param files - file system questions

 @returns heavy work it starts, and the script strings it hands to a shell

 @example
 ```ts
 await readOneCommand({ info, source: 'cargo test', folder, files });
 ```
 */
async function readOneCommand({
  info,
  source,
  folder,
  files,
}: {
  readonly info: ShellCommandInfo;
  readonly source: string;
  readonly folder: Folder;
  readonly files: HeavyWorkFiles;
},): Promise<{
  readonly work: readonly HeavyWork[];
  readonly scripts: readonly string[];
}> {
  /**
   Command name and arguments as the shell passes them.
   */
  const input = [
    info.name,
    ...info.args,
  ];
  /**
   Program words with the wrappers around them taken off.
   */
  const wrapped = unwrapWrappers({ words: input, },);
  if (wrapped.reachesAnotherHost) {
    return {
      work: [],
      scripts: [],
    };
  }
  /**
   Words of the program that runs.
   */
  const words = withoutMiseExec(wrapped.words,);
  /**
   Script strings handed to a shell.
   */
  const scripts = [
    ...wrapped.payloads,
    ...shellScriptPayloads({ words, },),
  ];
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
    inputIsGiven: wrapped.wrapperNames.includes('xargs',)
      || readsAPipe({
        source,
        offset: info.sourceOffset ?? 0,
      },)
      || info.redirects.some(function feedsInput(redirect,) {
        return redirect.readsFile || (redirect.kind === 'hereString') || (redirect.kind === 'heredoc');
      },),
    files,
  },);
  if (kind === NOT_HEAVY) {
    return {
      work: [],
      scripts,
    };
  }
  /**
   Where the program words begin among the command's words; wrappers keep the program's own words at the end.
   */
  const start = input.length - wrapped.words.length;
  /**
   Whether the unwrapped words are the last words of the command, so their source spellings can be taken.
   */
  const areTheLastWords = (start >= 0) && wrapped.words.every(function same(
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
    ...info.argSources.map(function spelling(word,) {
      return word.sourceText;
    },),
  ];
  return {
    work: [{
      kind,
      words,
      spelled: [
        ...[
          ...info.envAssignments,
          ...wrapped.assignments,
        ].map(function setting({ name, value, },) {
          return `${name}=${quotedWhereNeeded(value,)}`;
        },),
        ...(areTheLastWords
          ? sourceWords.slice(start,)
          : wrapped.words.map(quotedWhereNeeded,)),
      ],
      cwd: folder.cwd,
      folderKnown: folder.folderKnown,
    },],
    scripts,
  };
}

/**
 Lists the heavy work a command line starts, in the order it is spelled.

 Commands inside a function body are left out, and so is what runs on another host.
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
   Heavy work found so far.
   */
  const found: HeavyWork[] = [];
  /**
   Command lines still to read: the call's own first, then the scripts it hands to a shell.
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

  for (let at = 0; at < pending.length; at += 1) {
    /**
     Command line being read.
     */
    const line = pending[at];
    if ((line === undefined) || read.has(line.source,))
      continue;
    read.add(line.source,);
    /**
     Folder the next command starts in, moved by each `cd` spelled.
     */
    let folder: Folder = line;
    for (const info of analyzeShellCommand(line.source,)
      .executedCommands) {
      if (info.name === 'cd') {
        folder = folderAfterCd({
          info,
          from: folder,
          home: files.home,
        },);
        continue;
      }
      /**
       Heavy work and nested scripts of this command.
       */
      const one = await readOneCommand({
        info,
        source: line.source,
        folder,
        files,
      },);
      found.push(...one.work,);
      for (const source of one.scripts) {
        pending.push({
          source,
          cwd: folder.cwd,
          folderKnown: folder.folderKnown,
        },);
      }
    }
  }
  return found;
}

//endregion Reading

export { readHeavyWork, };
