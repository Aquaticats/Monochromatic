/**
 The `rustfmt` run that leaves every Rust file a move rewrote with its imports in order, before the check command and the
 commit.
 */

import { execFile, } from 'node:child_process';
import {
  join,
  resolve,
} from 'node:path';
import { promisify, } from 'node:util';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  NO_FILE_AT_THE_PATH,
  SourceFolderMoveRefusalError,
  type MoveOptions,
  type WritePlan,
} from './native-source-folder-move-types.ts';
import type {
  UndoLog,
} from './native-source-folder-move-undoing-a-stopped-move.ts';

/**
 `execFile` with a promise result, typed through Node's own adapter contract, as `bin/native-gate-run.ts` runs its own
 commands.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Largest stdout or stderr the formatter may print before it is cut off: 64 MiB, the bound this step carried before the
 Oxlint round, as `package/test-container/core/src/native-verification-process.ts` bounds its own captured commands.
 */
const OUTPUT_LIMIT_BYTES = 67_108_864;

/**
 How many lines of the formatter's own output a refusal names.
 */
const OUTPUT_TAIL_LINES = 20;

/**
 Runs the crate's formatter over every Rust file the move rewrote or renamed, so no move leaves an import out of order.

 The formatter is `rustfmt`, the program the package's own `format:rust` task runs, given the crate's edition and only
 the files this move wrote: a whole-crate format would rewrite files the move did not touch, and a stop would then have
 to put back paths the move never planned. `skip_children` keeps it on those files alone, because the tree a move stands
 in the middle of is no module tree: a target folder's index is written by the round that splits a folder's re-exports,
 and a formatter that walked into a rewritten crate root would refuse the parent module it cannot yet resolve.

 @param options - the move's own words

 @param edition - the Rust edition the formatting step knows

 @param plan - everything the move writes, worked out before anything on disk changes

 @param undo - the record of what a stop must put back

 @returns every Rust file the formatter was given, in code unit order

 @throws SourceFolderMoveRefusalError when the formatter exits nonzero, naming it and the last lines it wrote

 @example
 ```ts
 const formatted = await formatRewrittenRust({ options, edition: '2024', plan, undo });
 ```
 */
export async function formatRewrittenRust({
  options,
  edition,
  plan,
  undo,
}: {
  readonly options: MoveOptions;
  readonly edition: string;
  readonly plan: WritePlan;
  readonly undo: UndoLog;
},): Promise<readonly string[]> {
  /**
   Every Rust file the move wrote: each renamed Rust file, each rewritten one, and each index a split wrote.

   A path the same move removes is no file the formatter is handed: the index a split replaces is unlinked, and the
   formatter would refuse the whole move over a path that no longer stands.
   */
  const files: readonly string[] = [...new Set([
    ...plan.moved
      .map(function renamed(moved): string {
        return moved.to;
      },),
    ...plan.rewritten
      .map(function rewritten(file): string {
        return file.path;
      },),
    ...plan.texts
      .keys(),
  ],),].filter(function isRust(path): boolean {
    return path.endsWith('.rs',);
  },)
    .filter(function stillStands(path): boolean {
      return !plan.removed
        .includes(path,);
    },)
    .toSorted();
  if (files.length === 0) return files;
  for (const path of files) {
    /**
     The file's text as it stands, or the sentinel of one the move created.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file's own text is read before it is formatted
    const before = await textOrNothing({ path: join(
      options.crateRoot,
      path,
    ), },);
    undo.write({
      path,
      ...(before === NO_FILE_AT_THE_PATH ? {} : { before, }),
    },);
  }
  /**
   The command a refusal names, as the formatter is started with it.
   */
  const command: string = `rustfmt --edition ${edition} --config skip_children=true ${files.join(' ',)}`;
  try {
    await execFileAsync(
      'rustfmt',
      [
        '--edition',
        edition,
        '--config',
        'skip_children=true',
        ...files.map(function absolute(path): string {
          return join(
            options.crateRoot,
            path,
          );
        },),
      ],
      {
        cwd: options.crateRoot,
        maxBuffer: OUTPUT_LIMIT_BYTES,
      },
    );
  }
  catch (caught) {
    throw new SourceFolderMoveRefusalError(
      `the formatter '${command}' exited ${String(exitCodeOf({ caught, },),)} after the move wrote its files and before the check command:\n${printedTailOf({ caught, },)}`,
    );
  }
  return files;
}

/**
 One field of a value the kernel or Node answered with.

 @param value - the value to read

 @param name - the field's own name

 @returns the field, or nothing when the value carries none

 @example
 ```ts
 fieldOf({ value: caught, name: 'code' });
 ```
 */
function fieldOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    name,
  ) : undefined;
}

/**
 The status one finished formatter run exited with, and 1 for a start that never happened.

 @param caught - the value `execFileAsync` rejected with

 @returns the status the value carries, or 1 when it carries none

 @example
 ```ts
 exitCodeOf({ caught });
 ```
 */
function exitCodeOf({ caught, }: { readonly caught: unknown; },): number {
  /**
   The status the value carries, when it carries one.
   */
  const code: unknown = fieldOf({
    value: caught,
    name: 'code',
  },);
  return (typeof code) === 'number' ? code : 1;
}

/**
 The last lines one finished formatter run printed, which a refusal names instead of its whole answer.

 @param caught - the value `execFileAsync` rejected with

 @returns the last lines of both streams, joined

 @example
 ```ts
 printedTailOf({ caught });
 ```
 */
function printedTailOf({ caught, }: { readonly caught: unknown; },): string {
  /**
   The error stream the value carries, when it carries one.
   */
  const stderr: unknown = fieldOf({
    value: caught,
    name: 'stderr',
  },);
  /**
   What the value printed on its standard output stream.
   */
  const stdout: unknown = fieldOf({
    value: caught,
    name: 'stdout',
  },);
  return `${(typeof stdout) === 'string' ? stdout : ''}\n${(typeof stderr) === 'string' ? stderr : ''}`.split('\n',)
    .slice(-OUTPUT_TAIL_LINES,)
    .join('\n',);
}
