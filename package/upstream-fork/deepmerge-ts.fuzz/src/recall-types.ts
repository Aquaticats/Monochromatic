/**
 In-container historical-recall run for result-type bugs
 (`doc/audit/deepmerge-ts-recall-2026-09-24.md`), in `node:<major>-slim` with
 this repo read-only and `dist/recall/types` writable at their host paths,
 and extracted npm releases read-only at `RECALL_NPM_DIR/<version>/package`.

 `corpus <seed> <size>` draws a fresh declared-type corpus (the declared-type
 campaign's generator, run against the installed v8.0.2 runtime).
 `check <version>...` type-checks the whole sidecar plus that corpus with
 `deepmerge-ts` mapped to each release's declarations, and
 `control <id>` type-checks one ledger row's control against its buggy and
 fixed releases. Each job writes its diagnostics to `results/<job>.json`.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { emitModule, } from './declared-type-check.ts';
import { drawCases, } from './declared-type-generate.ts';
import { TYPE_BUGS, } from './recall-ledger-type.ts';
import {
  checkJob,
  OUT_DIR,
  PACKAGE_ROOT,
  RecallTypesError,
  typesEntry,
} from './recall-tsc.ts';

/**
 Smallest number of cases a corpus draw may request.
 */
const MINIMUM_CORPUS_SIZE = 1;

/**
 Parsed positional arguments of corpus mode.
 */
export type CorpusArguments = {
  readonly seed: number;
  readonly size: number;
};

/**
 Parses one required integer positional argument.

 @param name - Argument name reported in the refusal.

 @param raw - Raw positional argument, empty when absent.

 @param minimum - Smallest accepted value.

 @returns Parsed integer.

 @throws {@link RecallTypesError} When the argument is missing, non-integer,
   or below the minimum.

 @example
 ```ts
 const seed = parseIntegerArgument({ name: 'seed', raw: '20260930', minimum: 0, });
 ```
 */
function parseIntegerArgument(
  {
    name,
    raw,
    minimum,
  }: {
    readonly name: string;
    readonly raw: string;
    readonly minimum: number;
  },
): number {
  if (raw.trim() === '') {
    throw new RecallTypesError(`corpus mode needs a numeric ${name} argument, got ${JSON.stringify(raw,)}`,);
  }
  /**
   Numeric reading of the argument.
   */
  const parsed = Number(raw,);
  if (!Number.isSafeInteger(parsed,)) {
    throw new RecallTypesError(`corpus mode needs an integer ${name} argument, got ${JSON.stringify(raw,)}`,);
  }
  if (parsed < minimum) {
    throw new RecallTypesError(`corpus mode needs a ${name} of at least ${String(minimum,)}, got ${JSON.stringify(raw,)}`,);
  }
  return parsed;
}

/**
 Parses corpus mode's seed and size arguments.

 @param args - Positional arguments after the mode word.

 @returns Validated seed and case count.

 @throws {@link RecallTypesError} When either argument is missing,
   non-integer, or the size asks for zero cases.

 @example
 ```ts
 parseCorpusArguments(['20260930', '1500']);
 ```
 */
export function parseCorpusArguments(args: readonly string[],): CorpusArguments {
  /**
   Validated fast-check seed.
   */
  const seed = parseIntegerArgument({
    minimum: Number.MIN_SAFE_INTEGER,
    name: 'seed',
    raw: args[0] ?? '',
  },);
  /**
   Validated positive case count.
   */
  const size = parseIntegerArgument({
    minimum: MINIMUM_CORPUS_SIZE,
    name: 'size',
    raw: args[1] ?? '',
  },);
  return {
    seed,
    size,
  };
}

if (import.meta.main) {
  /**
   Mode and its arguments.
   */
  const [mode, ...args] = process.argv
    .slice(2,);
  /**
   Fresh corpus file.
   */
  const corpusFile = join(
    OUT_DIR,
    'fresh',
    'cases.ts',
  );
  if (mode === 'corpus') {
    /**
     Validated seed and case count for the fresh draw.
     */
    const corpusArguments = parseCorpusArguments(args,);
    await mkdir(
      join(
        OUT_DIR,
        'fresh',
      ),
      { recursive: true, },
    );
    await writeFile(
      corpusFile,
      emitModule({
        cases: await drawCases({
          seed: corpusArguments.seed,
          size: corpusArguments.size,
          unions: true,
        },),
        exportName: 'RECALL_CASES',
      },)
        .source,
    );
  } else if (mode === 'check') {
    if (args.length === 0)
      throw new RecallTypesError('check mode needs at least one version argument, got none',);
    for (const version of args) {
      if (version.trim() === '')
        throw new RecallTypesError('check mode needs a version name for every argument, got an empty one',);
      // oxlint-disable-next-line eslint/no-await-in-loop -- one compiler at a time inside the 2 GiB cap.
      await checkJob({
        // oxlint-disable-next-line eslint/no-await-in-loop -- same.
        entry: await typesEntry(version,),
        include: [
          join(
            PACKAGE_ROOT,
            'src',
            '**',
            '*.ts',
          ),
          corpusFile,
        ],
        job: `sidecar-${version}`,
      },);
    }
  } else if (mode === 'control') {
    /**
     Requested ids that name no row with a control, which would otherwise run nothing silently.
     */
    const unmatched = args.filter(function noControl(id,) {
      return !TYPE_BUGS.some(function hasControl(row,) {
        return (row.id === id) && (row.control !== '');
      },);
    },);
    if (unmatched.length > 0)
      throw new RecallTypesError(`no type ledger row with a control for: ${unmatched.join(', ',)}`,);
    for (const bug of TYPE_BUGS.filter(function wanted(row,) {
      return (row.control !== '') && ((args.length === 0) || args.includes(row.id,));
    },)) {
      /**
       Control module path.
       */
      const file = join(
        OUT_DIR,
        'controls',
        `${bug.id}.ts`,
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- one compiler at a time inside the 2 GiB cap.
      await mkdir(
        join(
          OUT_DIR,
          'controls',
        ),
        { recursive: true, },
      );
      // oxlint-disable-next-line eslint/no-await-in-loop -- same.
      await writeFile(
        file,
        bug.control,
      );
      for (const side of [
        'buggy',
        'fixed',
      ] as const) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- same.
        await checkJob({
          // oxlint-disable-next-line eslint/no-await-in-loop -- same.
          entry: await typesEntry(bug[side],),
          include: [file,],
          job: `control-${bug.id}-${side}`,
        },);
      }
    }
  } else {
    throw new RecallTypesError(`unknown mode ${String(mode,)}; expected corpus, check, or control`,);
  }
}
