import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  attemptDirectories,
  mergeScoredNames,
  readScoredNames,
  reportDirectoryName,
  scoredCount,
  scoredListNames,
  type ScoredNames,
} from './campaign-ledger.ts';
import {
  copyMutantList,
  copySubdirectory,
  mutantNameOf,
  outcomeEntries,
  readAttemptOutcomes,
  succeededCount,
} from './campaign-report-attempts.ts';
import {
  missedExitStatus,
  timeoutExitStatus,
} from './constants.ts';
import { isMissing } from './fs-guards.ts';

/**
 Lay the scores of a later pass over those of an earlier one, so each mutant counts as the later pass scored it.

 A mutant the later pass scored takes the later outcome. A mutant it did not score keeps the earlier one, which is how
 a report composed before the later pass finished still lists every survivor.

 @param earlier - names the earlier pass scored

 @param later - names the later pass scored

 @returns the names of the whole campaign

 @example
 ```ts
 overlayScoredNames({ earlier, later });
 ```
 */
export function overlayScoredNames({
  earlier,
  later,
}: {
  readonly earlier: ScoredNames;
  readonly later: ScoredNames;
}): ScoredNames {
  /**
   Every mutant the later pass scored.
   */
  const rescored = new Set([
    ...later.caught,
    ...later.missed,
    ...later.timeout,
    ...later.unviable,
  ]);
  /**
   Keep the names the later pass did not score.

   @param names - names of one outcome in the earlier pass

   @returns those the later pass left alone
   */
  function untouched(names: readonly string[]): readonly string[] {
    return names.filter(function notRescored(name) {
      return !rescored.has(name);
    });
  }
  return mergeScoredNames([
    {
      caught: untouched(earlier.caught),
      missed: untouched(earlier.missed),
      timeout: untouched(earlier.timeout),
      unviable: untouched(earlier.unviable),
    },
    later,
  ]);
}

/**
 Count the mutants the first attempt of a campaign set out to score, from the `mutants.json` of its composed report.

 @param evidence - the campaign's evidence directory, whose `mutants.out` was composed

 @returns the length of the list as the only element, or no element when no attempt wrote one or it is not a list

 @example
 ```ts
 await plannedMutantCount('/e/native-mutation-0123456789ab/pass-1');
 ```
 */
export async function plannedMutantCount(evidence: string): Promise<readonly number[]> {
  try {
    /**
     The parsed list.
     */
    const parsed: unknown = JSON.parse(await readFile(
      join(
        evidence,
        reportDirectoryName,
        'mutants.json',
      ),
      'utf8',
    ));
    return Array.isArray(parsed) ? [parsed.length] : [];
  }
  catch (error) {
    // No attempt wrote the list, or a kill tore it: the plan is unknown.
    if (!isMissing(error))
      console.error(`No complete mutants.json in ${evidence}: ${String(error)}`);
    return [];
  }
}

/**
 Write the campaign's whole report where callers read a finished campaign: `<evidence>/mutants.out`.

 The four list files are the union over every attempt, so the report is complete however many times the campaign was
 interrupted and resumed. `outcomes.json` takes the last readable attempt's fields, every readable attempt's outcome
 entries and counts recomputed from the lists, which a kill cannot tear. `log`, `diff` and `mutants.json` are copied
 from the attempts.

 A campaign whose first pass ran in another evidence directory passes that directory as `earlier`: its attempts come
 first, and the later pass's result replaces the earlier one for each mutant the later pass scored (its list entries,
 its outcome entry, its log and its diff), so the report reads as one campaign.

 @param evidence - the campaign's evidence directory

 @param earlier - evidence directory of the pass that ran first in a two-pass campaign, absent in a one-pass campaign

 @returns the scored names the report holds

 @example
 ```ts
 await composeReport({ evidence: '/e/native-mutation-0123456789ab' });
 ```
 */
export async function composeReport({
  evidence,
  earlier,
}: {
  readonly evidence: string;
  readonly earlier?: string;
}): Promise<ScoredNames> {
  /**
   Attempts of the earlier pass, in order.
   */
  const earlierAttempts = earlier === undefined ? [] : await attemptDirectories(earlier);
  /**
   Attempts in order, the earlier pass's first.
   */
  const attempts = [
    ...earlierAttempts,
    ...await attemptDirectories(evidence)
  ];
  /**
   Names scored by the attempts of this directory.
   */
  const own = await readScoredNames(evidence);
  /**
   Scored names over all attempts, each mutant as the last pass that scored it left it.
   */
  const names = earlier === undefined ? own : overlayScoredNames({
    earlier: await readScoredNames(earlier),
    later: own,
  });
  /**
   Mutants this directory's attempts scored, whose earlier outcome entries are replaced.
   */
  const rescored = new Set([
    ...own.caught,
    ...own.missed,
    ...own.timeout,
    ...own.unviable,
  ]);
  /**
   Composed report directory.
   */
  const composed = join(
    evidence,
    reportDirectoryName,
  );
  await mkdir(
    composed,
    { recursive: true },
  );
  /**
   Names per list file name.
   */
  const byList: Readonly<Record<(typeof scoredListNames)[number], readonly string[]>> = {
    'caught.txt': names.caught,
    'missed.txt': names.missed,
    'timeout.txt': names.timeout,
    'unviable.txt': names.unviable,
  };
  await Promise.all(scoredListNames.map(function writeList(listName) {
    return writeFile(
      join(
        composed,
        listName,
      ),
      byList[listName]
        .map(function withNewline(name) {
          return `${name}\n`;
        })
        .join(''),
    );
  }));
  /**
   Readable outcome files of the attempts, in attempt order.
   */
  const outcomesByAttempt = await Promise.all(attempts.map(function readOutcomes(attempt) {
    return readAttemptOutcomes(attempt);
  },),);
  /**
   The same, flattened.
   */
  const outcomes = outcomesByAttempt.flat();
  /**
   Outcome entries over all attempts, without those of the earlier pass for a mutant the later pass scored.
   */
  const entries = outcomesByAttempt.flatMap(function keptEntries(
    attemptOutcomes,
    index
  ) {
    return attemptOutcomes.flatMap(function entriesOf(outcomeFile) {
      return outcomeEntries(outcomeFile);
    },)
      .filter(function isCurrent(entry) {
        return (index >= earlierAttempts.length) || (!rescored.has(mutantNameOf(entry)));
      });
  });
  /**
   Mutants that succeeded over all attempts.
   */
  const success = outcomes.reduce(
    function addSuccess(
      total,
      outcome
    ) {
      return total + succeededCount(outcome);
    },
    0,
  );
  await writeFile(
    join(
      composed,
      'outcomes.json',
    ),
    `${JSON.stringify(
      {
        ...outcomes.at(-1),
        outcomes: entries,
        total_mutants: scoredCount(names) + success,
        missed: names.missed
          .length,
        caught: names.caught
          .length,
        timeout: names.timeout
          .length,
        unviable: names.unviable
          .length,
        success,
        start_time: outcomes.at(0)
          ?.start_time,
        end_time: outcomes.at(-1)
          ?.end_time,
      },
      null,
      2,
    )}\n`,
  );
  await copySubdirectory({
    attempts,
    composed,
    name: 'log',
  });
  await copySubdirectory({
    attempts,
    composed,
    name: 'diff',
  });
  await copyMutantList({
    attempts,
    composed,
  });
  return names;
}

/**
 Work out the exit status of a campaign from everything it scored.

 cargo-mutants reports only the attempt it ran, and an attempt that was handed no mutants to score reports success; a
 finished campaign's status must follow the whole report. A timeout wins over missed mutants, as in cargo-mutants.
 Any other status (a failed baseline, an out-of-memory kill, a signal, cargo-mutants' own interrupted exit) is the
 attempt's own and stays.

 @param attemptStatus - exit status of the last attempt's container

 @param names - scored names of the whole campaign

 @returns the status the campaign ends with

 @example
 ```ts
 cumulativeStatus({ attemptStatus: 0, names });
 ```
 */
export function cumulativeStatus({
  attemptStatus,
  names,
}: {
  readonly attemptStatus: number;
  readonly names: ScoredNames;
}): number {
  if (![
    0,
    missedExitStatus,
    timeoutExitStatus
  ].includes(attemptStatus))
    return attemptStatus;
  if (names.timeout
    .length
    > 0)
    return timeoutExitStatus;
  return names.missed
    .length
    > 0 ? missedExitStatus : 0;
}
