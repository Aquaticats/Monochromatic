/**
 Reads and copies the per-attempt files a campaign report is composed from.

 @module
 */

import {
  cp,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  reportDirectoryName,
} from './campaign-ledger.ts';
import {
  isMissing,
  isRecord,
} from './fs-guards.ts';
import { mapInSequence } from './in-sequence.ts';

/**
 Parsed `outcomes.json` of one attempt.
 */
type AttemptOutcomes = Readonly<Record<string, unknown>>;

/**
 Parse one attempt's `outcomes.json`, which a kill can leave torn.

 @param attempt - attempt directory

 @returns the parsed object alone, or nothing when the file is absent or not complete JSON

 @example
 ```ts
 await readAttemptOutcomes('/e/attempt-001');
 ```
 */
export async function readAttemptOutcomes(attempt: string): Promise<readonly AttemptOutcomes[]> {
  try {
    /**
     Parsed file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      join(
        attempt,
        reportDirectoryName,
        'outcomes.json',
      ),
      'utf8',
    ));
    return isRecord(parsed) ? [parsed] : [];
  }
  catch (error) {
    // A missing file means the attempt never scored; a torn file means a kill landed mid-write.
    console.error(`No complete outcomes.json in ${attempt}: ${String(error)}`);
    return [];
  }
}

/**
 Read the outcome entries of one attempt's `outcomes.json`.

 @param outcomes - parsed file

 @returns the entries, or none when the field is not a list

 @example
 ```ts
 outcomeEntries({ outcomes: [] });
 ```
 */
export function outcomeEntries(outcomes: AttemptOutcomes): readonly unknown[] {
  /**
   The field before it is known to be a list.
   */
  const entries: unknown = outcomes.outcomes;
  return Array.isArray(entries)
    ? entries.map(function keep(entry: unknown) {
      return entry;
    })
    : [];
}

/**
 Read the count of succeeded mutants of one attempt's `outcomes.json`, which only a check-only run produces.

 @param outcomes - parsed file

 @returns the count, or zero when the field is absent

 @example
 ```ts
 succeededCount({ success: 2 });
 ```
 */
export function succeededCount(outcomes: AttemptOutcomes): number {
  /**
   The field before it is known to be a number.
   */
  const success: unknown = outcomes.success;
  return (typeof success) === 'number' ? success : 0;
}

/**
 Copy files of one report subdirectory from every attempt into the composed report, later attempts overwriting.

 @param attempts - attempt directories in order

 @param composed - composed report directory

 @param name - subdirectory name

 @example
 ```ts
 await copySubdirectory({ attempts, composed: '/e/mutants.out', name: 'log' });
 ```
 */
export async function copySubdirectory({
  attempts,
  composed,
  name,
}: {
  readonly attempts: readonly string[];
  readonly composed: string;
  readonly name: string;
}): Promise<void> {
  await mkdir(
    join(
      composed,
      name,
    ),
    { recursive: true },
  );
  await mapInSequence({
    items: attempts,
    run: async function copyAttempt(attempt) {
      try {
        await cp(
          join(
            attempt,
            reportDirectoryName,
            name,
          ),
          join(
            composed,
            name,
          ),
          {
            recursive: true,
            force: true,
          },
        );
      }
      catch (error) {
        if (!isMissing(error))
          throw error;
      }
    },
  });
}

/**
 Copy the list of mutants the first attempt that wrote one found, which holds every mutant of the scope.

 @param attempts - attempt directories in order

 @param composed - composed report directory

 @example
 ```ts
 await copyMutantList({ attempts, composed: '/e/mutants.out' });
 ```
 */
export async function copyMutantList({
  attempts,
  composed,
}: {
  readonly attempts: readonly string[];
  readonly composed: string;
}): Promise<void> {
  /**
   Texts of the attempts' lists, the first of which is kept.
   */
  const texts = await Promise.all(attempts.map(async function readList(attempt) {
    try {
      return [await readFile(
        join(
          attempt,
          reportDirectoryName,
          'mutants.json',
        ),
        'utf8',
      )];
    }
    catch (error) {
      if (isMissing(error))
        return [];
      throw error;
    }
  }));
  /**
   The kept text, or none when no attempt wrote one.
   */
  const [first] = texts.flat();
  if (first !== undefined) {
    await writeFile(
      join(
        composed,
        'mutants.json',
      ),
      first,
    );
  }
}

/**
 Read the name of the mutant an `outcomes.json` entry scored.

 @param entry - one element of the `outcomes` list

 @returns the mutant's name as the list files spell it, or the empty text for the baseline entry or an unreadable entry

 @example
 ```ts
 mutantNameOf({ scenario: { Mutant: { name: 'src/a.rs:1:1: replace f' } } });
 ```
 */
export function mutantNameOf(entry: unknown): string {
  if (!isRecord(entry))
    return '';
  /**
   The scenario field before it is known to be a mutant.
   */
  const {scenario} = entry;
  if ((!isRecord(scenario)) || (!isRecord(scenario.Mutant)))
    return '';
  /**
   The mutant's name field.
   */
  const {name} = scenario.Mutant;
  return (typeof name) === 'string' ? name : '';
}
