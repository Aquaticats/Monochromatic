/**
 Turns a program name or path, or a command line, into the process path and command line OpenSnitch reads.

 A program is resolved the way a shell resolves it:
 a word with a slash is a path,
 a bare word is searched in `PATH`,
 and either is resolved through symbolic links with `realpath`.
 The file is read but never run.
 For a script whose first two bytes are `#!`,
 the kernel runs the interpreter named on the first line,
 so the process path is the interpreter's real path and the command line starts with the interpreter and the script path,
 as Linux replaces them before the interpreter starts.

 @module
 */

import { realpath, } from 'node:fs/promises';
import {
  basename,
  isAbsolute,
  resolve,
} from 'node:path';

import {
  findProgramCandidate,
  type Outcome,
} from './opensnitch-program-candidate.ts';
import {
  isWhitespace,
  parseShebang,
  readScriptPrefix,
} from './opensnitch-script-shebang.ts';

/**
 Resolved program subject or why it could not be resolved.
 */
export type ProgramResolution =
  | {
    /**
     Program was resolved to the process path and command line the daemon reads.
     */
    readonly kind: 'resolved';

    /**
     Executable path OpenSnitch reads from `/proc/<pid>/exe`.
     */
    readonly processPath: string;

    /**
     Whitespace-normalized command line.
     */
    readonly commandLine: string;
  }
    | {
    /**
     Program path was resolved,
     but its process path or command line cannot be decided without running it.
     */
      readonly kind: 'not known';

    /**
     Path to show for the target.
     */
      readonly displayPath: string;

    /**
     Why the daemon's subject is not known here.
     */
      readonly reason: string;
    }
    | {
    /**
     Program could not be resolved to a file that could run.
     */
      readonly kind: 'unresolved';

    /**
     Word the caller gave.
     */
      readonly display: string;

    /**
     Why the word did not resolve.
     */
      readonly reason: string;
    };


/**
 Joins words with single spaces as the daemon joins `/proc/<pid>/cmdline` words.

 @param words - Command line words.

 @returns One command line string.

 @example
 ```ts
 joinWords({ words: ['git', 'status'] }); // 'git status'
 ```
 */
function joinWords({ words, }: { readonly words: readonly string[]; },): string {
  return words.join(' ',);
}

/**
 Resolves a program word, and an optional argument list, to the daemon's subject.

 @param word - Program name or path.

 @param argumentsAfter - Words after the program word when a command line was given,
 absent when only a program was given.

 @param searchPath - `PATH` value searched for a bare word.

 @param cwd - Working directory relative paths resolve against.

 @returns Resolved subject, unknown subject, or unresolved word.

 @example
 ```ts
 await resolveProgramSubject({ word: '/usr/bin/scp' });
 ```
 */
export async function resolveProgramSubject(
  {
    word,
    argumentsAfter,
    searchPath = process.env
      .PATH
      ?? '',
    cwd = process.cwd(),
  }: {
    readonly word: string;
    readonly argumentsAfter?: readonly string[];
    readonly searchPath?: string;
    readonly cwd?: string;
  },
): Promise<ProgramResolution> {
  if (word === '')
    return {
      kind: 'unresolved',
      display: word,
      reason: 'program word is empty',
    };
  /**
   Candidate the word names.
   */
  const found = await findProgramCandidate({
    word,
    searchPath,
    cwd,
  },);
  if (!found.ok)
    return {
      kind: 'unresolved',
      display: word,
      reason: found.failure,
    };
  /**
   Candidate with symbolic links resolved to its real file.
   */
  const resolvedPath = await (async function resolveRealPath(): Promise<Outcome<string>> {
    try {
      return {
        ok: true,
        value: await realpath(found.value,),
      };
    }
    catch (error) {
      return {
        ok: false,
        failure: `could not resolve ${word}: ${String(error,)}`,
      };
    }
  })();
  if (!resolvedPath.ok)
    return {
      kind: 'unresolved',
      display: word,
      reason: resolvedPath.failure,
    };
  /**
   First bytes of the resolved file.
   */
  const prefix = await readScriptPrefix({ path: resolvedPath.value, },);
  if ('failure' in prefix)
    return {
      kind: 'not known',
      displayPath: resolvedPath.value,
      reason: prefix.failure,
    };
  /**
   Shebang parts when the file is a script.
   */
  const shebang = parseShebang({ bytes: prefix.bytes, },);
  /**
   Arguments a plain program passes to the kernel.
   */
  const plainArguments = argumentsAfter ?? [];
  if (shebang.kind === 'not script') {
    return {
      kind: 'resolved',
      processPath: resolvedPath.value,
      commandLine: joinWords({
        words: [
          word,
          ...plainArguments,
        ],
      },),
    };
  }
  if (shebang.interpreter === '')
    return {
      kind: 'unresolved',
      display: word,
      reason: `${resolvedPath.value} has an empty interpreter line`,
    };
  /**
   Interpreter path before symbolic links are resolved.
   */
  const interpreterPath = isAbsolute(shebang.interpreter,)
    ? shebang.interpreter
    : resolve(
      cwd,
      shebang.interpreter,
    );
  /**
   Interpreter file with symbolic links resolved.
   */
  const interpreterReal = await (async function resolveInterpreter(): Promise<Outcome<string>> {
    try {
      return {
        ok: true,
        value: await realpath(interpreterPath,),
      };
    }
    catch (error) {
      return {
        ok: false,
        failure: `script interpreter ${shebang.interpreter} could not be resolved: ${String(error,)}`,
      };
    }
  })();
  if (!interpreterReal.ok)
    return {
      kind: 'unresolved',
      display: word,
      reason: interpreterReal.failure,
    };
  if ((basename(shebang.interpreter,) === 'env') || (basename(interpreterReal.value,) === 'env')) {
    return {
      kind: 'not known',
      displayPath: resolvedPath.value,
      reason: `script runs through ${shebang.interpreter}, whose final program is not known without running it`,
    };
  }
  /**
   First bytes of the interpreter file itself.
   */
  const interpreterPrefix = await readScriptPrefix({ path: interpreterReal.value, },);
  if ('failure' in interpreterPrefix)
    return {
      kind: 'not known',
      displayPath: resolvedPath.value,
      reason: interpreterPrefix.failure,
    };
  if (parseShebang({ bytes: interpreterPrefix.bytes, },)
    .kind
    === 'script') {
    return {
      kind: 'not known',
      displayPath: resolvedPath.value,
      reason: `script interpreter ${shebang.interpreter} is itself a script`,
    };
  }
  /**
   Path the kernel receives as the script argument when a bare word was found through `PATH`.
   */
  const scriptArgument = word.includes('/',) ? word : found.value;
  return {
    kind: 'resolved',
    processPath: interpreterReal.value,
    commandLine: joinWords({
      words: [
        shebang.interpreter,
        ...(shebang.argument === '' ? [] : [shebang.argument,]),
        scriptArgument,
        ...plainArguments,
      ],
    },),
  };
}

/**
 Splits a command line string into words the way OpenSnitch reads `/proc/<pid>/cmdline`:
 runs of spaces, tabs, carriage returns and newlines separate words,
 and the daemon joins the words with one space.

 @param text - Command line as a person typed it.

 @returns Its words, empty when the text has none.

 @example
 ```ts
 commandLineWords({ text: '  git   status ' }); // ['git', 'status']
 ```
 */
export function commandLineWords({ text, }: { readonly text: string; },): readonly string[] {
  /**
   Words collected so far.
   */
  const words: string[] = [];
  /**
   Current word characters.
   */
  const current: string[] = [];
  for (const character of text) {
    if (isWhitespace({ character, },)) {
      if (current.length > 0) {
        words.push(current.join('',),);
        current.length = 0;
      }
      continue;
    }
    current.push(character,);
  }
  if (current.length > 0)
    words.push(current.join('',),);
  return words;
}
