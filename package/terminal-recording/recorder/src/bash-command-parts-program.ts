/**
 Asking `bash-command-colors` which parts typed bash commands have.

 The program is `package/terminal-recording/bash-command-colors`, which reads
 bash with a real grammar.
 */

import { spawn, } from 'node:child_process';
import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  BASH_COMMAND_COLORS,
  type BashCommandPart,
  type BashCommandPartKind,
  type BashCommandPartsReader,
} from './bash-command-coloring.ts';
import { RecordingBuildError, } from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Path of the built program inside the repository.
 */
const PROGRAM_PATH = 'package/terminal-recording/bash-command-colors/target/release/bash-command-colors';

/**
 Exit status of a program that did its work.
 */
const SUCCESS_STATUS = '0';

/**
 Task that builds it.
 */
const BUILD_COMMAND =
  'pants --no-pantsd export-codegen //package/terminal-recording/bash-command-colors:build';

/**
 Whether a value names a kind of part this recorder has a color for.

 @param value - unknown kind

 @returns whether it is a {@link BashCommandPartKind}
 */
function isPartKind(value: unknown,): value is BashCommandPartKind {
  return ((typeof value) === 'string') && Object.hasOwn(
    BASH_COMMAND_COLORS,
    value,
  );
}

/**
 Checks one part the program printed.

 @param value - unknown part

 @returns checked part

 @throws RecordingBuildError when it has another shape
 */
function checkedPart(value: unknown,): BashCommandPart {
  if (isUnknownRecord(value,)) {
    /**
     Fields of the part before their types are known.
     */
    const {
      start,
      end,
      kind,
    } = value;
    if (((typeof start) === 'number') && ((typeof end) === 'number')
      && isPartKind(kind,))
      return {
        start,
        end,
        kind,
      };
  }
  throw new RecordingBuildError(
    `bash-command-colors printed a part this recorder does not know: ${JSON.stringify(value,)}; rebuild it with \`${BUILD_COMMAND}\``,
  );
}

/**
 Reads the program's answer.

 @param output - standard output of the program

 @param count - number of commands it was asked about

 @returns parts of each command

 @throws RecordingBuildError when the answer has another shape

 @internal
 */
export function bashCommandPartsOf({
  output,
  count,
}: {
  readonly output: string;
  readonly count: number;
},): readonly (readonly BashCommandPart[])[] {
  /**
   Answer before its shape is known.
   */
  const answer: unknown = JSON.parse(output,);
  if ((!Array.isArray(answer,)) || (answer.length !== count)) {
    throw new RecordingBuildError(
      `bash-command-colors must print one list for each of ${String(count,)} commands; rebuild it with \`${BUILD_COMMAND}\``,
    );
  }
  return answer.map(function checkedParts(parts: unknown,): readonly BashCommandPart[] {
    if (!Array.isArray(parts,)) {
      throw new RecordingBuildError(
        `bash-command-colors must print a list of parts for each command, got ${JSON.stringify(parts,)}`,
      );
    }
    return parts.map(checkedPart,);
  },);
}

/**
 Finds the built program in the checkout that holds a file.

 @param filePath - absolute path of a file in the checkout

 @returns absolute path of the program

 @throws RecordingBuildError when no folder above the file holds it
 */
async function builtProgramAbove(filePath: string,): Promise<string> {
  for (let folder = dirname(filePath,); ; folder = dirname(folder,)) {
    /**
     Where the program stands when this folder is the repository root.
     */
    const candidate = join(
      folder,
      PROGRAM_PATH,
    );
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- each folder is asked only when the one below it has no program.
      await access(candidate,);
      return candidate;
    }
    catch (error) {
      if (dirname(folder,) === folder) {
        throw new RecordingBuildError(
          `no built bash-command-colors stands above ${filePath}; build it with \`${BUILD_COMMAND}\` (${caughtValueText(error,)})`,
        );
      }
    }
  }
}

/**
 Creates the reader that asks the built program.

 @param checkoutFilePath - absolute path of a file in the checkout whose
   program is asked, such as the scenario that is recorded

 @returns reader of bash command parts

 @example
 ```ts
 const readParts = createBashCommandPartsReader({ checkoutFilePath: scenarioFilePath });
 ```
 */
export function createBashCommandPartsReader({ checkoutFilePath, }: {
  readonly checkoutFilePath: string;
},): BashCommandPartsReader {
  return async function readBashCommandParts(commands,): ReturnType<BashCommandPartsReader> {
    if (commands.length === 0)
      return [];
    /**
     Running program.
     */
    const child = spawn(
      await builtProgramAbove(checkoutFilePath,),
      [],
      { stdio: [
        'pipe',
        'pipe',
        'pipe',
      ], },
    );
    /**
     Exit status in words, once the program ended.
     */
    const ended = Promise.withResolvers<string>();
    child.once(
      'error',
      ended.reject,
    );
    child.once(
      'close',
      function onClose(status,): void {
        ended.resolve(String(status,),);
      },
    );
    child.stdin
      .end(JSON.stringify(commands,),);
    /**
     What the program printed, what it said and how it ended.
     */
    const [output, message, status,] = await Promise.all([
      text(child.stdout,),
      text(child.stderr,),
      ended.promise,
    ],);
    if (status !== SUCCESS_STATUS) {
      throw new RecordingBuildError(
        `bash-command-colors ended with status ${status}: ${message.trim()}`,
      );
    }
    return bashCommandPartsOf({
      output,
      count: commands.length,
    },);
  };
}
