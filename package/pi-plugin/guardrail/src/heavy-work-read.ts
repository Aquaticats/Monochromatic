/**
 Reads the heavy work a command line starts, with the shell parser the guards use.

 @module
 */

import {
  analyzeShellCommand,
  shellScriptPayloads,
  unwrapWrappers,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer/ts';

import { folderOfWord, } from './heavy-work-paths.ts';
import {
  heavyKindOf,
  NOT_HEAVY,
} from './heavy-work-programs.ts';
import type {
  HeavyWork,
  HeavyWorkFiles,
} from './heavy-work-types.ts';

//region Reading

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
  const pending: {
    readonly source: string;
    readonly cwd: string;
  }[] = [{
    source: command,
    cwd,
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
     What the parser says the line runs.
     */
    const analysis = analyzeShellCommand(line.source,);
    /**
     Folder the next command starts in, moved by each `cd` spelled.
     */
    let folder = line.cwd;
    for (const info of analysis.executedCommands) {
      if (info.name === 'cd') {
        /**
         Folder `cd` names.
         */
        const target = info.args.at(-1,) ?? '~';
        // A computed folder cannot be told before the command runs, so the folder stays.
        if ((target !== '-') && (!target.includes('$',))) {
          folder = folderOfWord({
            word: target,
            cwd: folder,
            home: files.home,
          },);
        }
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
      for (const source of [
        ...wrapped.payloads,
        ...shellScriptPayloads({ words, },),
      ]) {
        pending.push({
          source,
          cwd: folder,
        },);
      }
      /**
       Kind of heavy work, if any.
       */
      const kind = await heavyKindOf({
        words,
        assignments: [
          ...info.envAssignments,
          ...wrapped.assignments,
        ],
        cwd: folder,
        piped: analysis.isPipeline,
        files,
      },);
      if (kind !== NOT_HEAVY) {
        found.push({
          kind,
          words,
          cwd: folder,
        },);
      }
    }
  }
  return found;
}

//endregion Reading

export { readHeavyWork, };
