/**
 The record step's name grammar and the marks it carries: the check id, marker, state token and carried pass.

 @module
 */

import {
  decodePackageRecordState,
  mergePackageRecordStates,
  PACKAGE_RECORD_STATE_PREFIX,
} from './ci-push-checks-per-package-record-state.ts';
import { STATE_MERGE_OF_CHECK, } from './ci-push-checks-per-package-state-checks.ts';
import {
  shardOfText,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type PushCheck,
} from './ci-push-checks-types.ts';
import type { JobStep, } from './ci-push-checks-records-runs.ts';

//region The record of one check

/**
 The prefix every record step's name starts with, which is how a step is told from the runner's own steps.
 */
export const RECORD_STEP_PREFIX = 'record ';

/**
 The state one successful record step declares beyond its check id and marker.

 `state` is the per-package Oxlint state token; `passed` and `passedAt` are what a plan-job carry step writes to name
 the earlier commit whose pass it carries forward, and the moment of the run that observed that pass.
 */
export type RecordMark = {
  /**
   The per-package state token a record step carries after its marker.
   */
  readonly state?: string;
  /**
   The commit a carry record step names as the last observed pass.
   */
  readonly passed?: string;
  /**
   The moment of the run that observed that pass, as seconds since the epoch.
   */
  readonly passedAt?: number;
  /**
   The matrix shard a record step carries after its marker.
   */
  readonly part?: PackageShard;
  /**
   The package folders a manual run's record step names as the ones it looked at. A manual run tests what it was asked
   and carries nothing over, so its record says nothing of any other package.
   */
  readonly looked?: readonly string[];
};

/**
 How many hexadecimal characters one commit identifier holds.
 */
const COMMIT_HEX_LENGTH = 40;

/**
 Whether text is one whole lowercase hexadecimal commit identifier.

 @param text - the candidate text

 @returns whether it is forty hexadecimal characters

 @example
 ```ts
 isCommitText('a'.repeat(40)); // true
 ```
 */
function isCommitText(text: string,): boolean {
  if (text.length !== COMMIT_HEX_LENGTH) return false;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if (((character < '0') || (character > '9')) && ((character < 'a') || (character > 'f'))) return false;
  }
  return true;
}

/**
 Whether text is a whole number in decimal digits.

 @param text - the text to read

 @returns whether every character is a digit and there is at least one

 @example
 ```ts
 isWholeNumberText('1797463945'); // true
 ```
 */
function isWholeNumberText(text: string,): boolean {
  if (text === '') return false;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if ((character < '0') || (character > '9')) return false;
  }
  return true;
}

/**
 The marks a record step name's trailing tokens declare, or nothing when one token is malformed or unknown.

 @param tokens - every word after the check id and marker

 @returns the marks, or nothing when any token is not one this contract knows

 @example
 ```ts
 marksOfTokens(['state=0', 'passed=' + 'a'.repeat(40)]);
 ```
 */
function marksOfTokens(tokens: readonly string[],): Absence<RecordMark> {
  /**
   The marks read so far, by their own token names.
   */
  const marks: {
    state?: string;
    passed?: string;
    passedAt?: number;
    part?: PackageShard;
    looked?: readonly string[]
  } = {};
  /**
   Every token name already seen, so a duplicate is refused instead of one silently winning.
   */
  const seen = new Set<string>();
  for (const token of tokens) {
    /**
     Where the token's name ends and its value begins.
     */
    const equalsAt = token.indexOf('=',);
    if (equalsAt <= 0) return NOTHING_FOUND;
    /**
     The token's name.
     */
    const key = token.slice(
      0,
      equalsAt,
    );
    /**
     The text after the first equals sign.
     */
    const value = token.slice(equalsAt + 1,);
    if ((value === '') || seen.has(key,)) return NOTHING_FOUND;
    seen.add(key,);
    if (key === 'state') {
      // The state token is kept as the step spells it, `state=...`, which is what `decodeOxlintRecordState` reads.
      marks.state = token;
      continue;
    }
    if (key === 'passed') {
      if (!isCommitText(value,)) return NOTHING_FOUND;
      marks.passed = value;
      continue;
    }
    if (key === 'passedAt') {
      if (!isWholeNumberText(value,)) return NOTHING_FOUND;
      /**
       The moment the token spells, in milliseconds since the epoch.
       */
      const parsed = Number(value,);
      if ((!Number.isSafeInteger(parsed,)) || (parsed <= 0)) return NOTHING_FOUND;
      marks.passedAt = parsed;
      continue;
    }
    if (key === 'part') {
      /**
       The shard the token names, or nothing when the token is malformed.
       */
      const part = shardOfText({ text: value, },);
      if (!part.present) return NOTHING_FOUND;
      marks.part = part.value;
      continue;
    }
    if (key === 'looked') {
      /**
       The folders the token lists, spelled like a red list so that the count tells a cut name from a whole one.
       */
      const looked = decodePackageRecordState(present(`${PACKAGE_RECORD_STATE_PREFIX}${value}`,),);
      if (!looked.present) return NOTHING_FOUND;
      marks.looked = looked.value;
      continue;
    }
    return NOTHING_FOUND;
  }
  return present(marks,);
}

/**
 The check id and marker one record step's name declares.

 @param name - one step's name

 @returns the check id and marker the name declares, with any state tokens, or an empty list for a name that is not a
 record step's

 @example
 ```ts
 recordedOf('record lint ci-push-checks-static-changed-v1');
 // [{ id: 'lint', marker: 'ci-push-checks-static-changed-v1' }]
 ```
 */
export function recordedOf(name: string,): readonly ({
  readonly id: string;
  readonly marker: string
} & RecordMark)[] {
  if (!name.startsWith(RECORD_STEP_PREFIX,)) return [];
  /**
   The words after the prefix: the check id, its marker, then any state tokens.
   */
  const words = name.slice(RECORD_STEP_PREFIX.length,)
    .trim()
    .split(' ',)
    .filter(function hasText(word: string,): boolean {
      return word !== '';
    },);
  if (words.length < 2) return [];
  /**
   The check id and the marker the name declares.
   */
  const [id, marker] = words;
  if ((id === undefined) || (marker === undefined)
    || (id === '')
    || (marker === '')) return [];
  /**
   The marks its trailing tokens declare, or nothing when one is malformed.
   */
  const marks = marksOfTokens(words.slice(2,),);
  if (!marks.present) return [];
  return [{
    id,
    marker,
    ...marks.value,
  },];
}

/**
 Which checks one run holds a successful record for, under the marker each check carries today.

 @param jobs - the steps of one run's jobs

 @param checks - the checks whose records this run may hold

 @returns each check id the run recorded

 @example
 ```ts
 recordsInJobsOf({ jobs: stepsOf({ answer }), checks: CHECK_CATALOGUE });
 ```
 */
export function recordsInJobsOf({
  jobs,
  checks,
}: {
  readonly jobs: readonly (readonly JobStep[])[];
  readonly checks: readonly PushCheck[];
},): ReadonlySet<string> {
  return new Set(recordEntriesInJobsOf({
    jobs,
    checks,
  },)
    .keys(),);
}

/**
 Which checks one run holds a successful record for, with the state token each record step carries when it carries one.

 @param jobs - the steps of one run's jobs

 @param checks - the checks whose records this run may hold

 @returns each check id and its state token, or undefined when the step carries none

 @example
 ```ts
 recordEntriesInJobsOf({ jobs: stepsOf({ answer }), checks: CHECK_CATALOGUE });
 ```
 */
export function recordEntriesInJobsOf({
  jobs,
  checks,
}: {
  readonly jobs: readonly (readonly JobStep[])[];
  readonly checks: readonly PushCheck[];
},): ReadonlyMap<string, RecordMark> {
  /**
   Every check by its own id, so a step's declared id is matched without searching the catalogue.

   The marker cannot be the key: checks that read the same thing on purpose carry the same marker, and only the id says
   which of them a record belongs to.
   */
  const checkOfId = new Map<string, PushCheck>();
  for (const check of checks) checkOfId.set(
    check.id,
    check,
  );
  /**
   The checks this run recorded, with the marks each successful step carries.
   */
  const recorded = new Map<string, RecordMark>();
  /**
   Each sharded check's record steps by shard index, for the checks whose matrix legs write one record each.
   */
  const sharded = new Map<string, {
    readonly total: number;
    readonly steps: Map<number, RecordMark>;
    broken: boolean;
  }>();
  for (const steps of jobs) {
    for (const step of steps) {
      if (!step.succeeded) continue;
      for (const declared of recordedOf(step.name,)) {
        /**
         The check this id belongs to, or no check at all for an id the catalogue no longer carries.
         */
        const check = checkOfId.get(declared.id,);
        if (check === undefined) continue;
        if (check.marker !== declared.marker) continue;
        /**
         The marks this step declares beyond its id and marker.
         */
        const mark: RecordMark = {
          ...(declared.state === undefined ? {} : { state: declared.state, }),
          ...(declared.passed === undefined ? {} : { passed: declared.passed, }),
          ...(declared.passedAt === undefined ? {} : { passedAt: declared.passedAt, }),
          ...(declared.part === undefined ? {} : { part: declared.part, }),
          ...(declared.looked === undefined ? {} : { looked: declared.looked, }),
        };
        /**
         The shard this record step names, when it names one.
         */
        const { part, } = declared;
        if (part !== undefined) {
          /**
           What this run already holds for this check's shards.
           */
          const held = sharded.get(check.id,)
            ?? {
              total: part.total,
              steps: new Map<number, RecordMark>(),
              broken: false,
            };
          /**
           The shards already recorded for this check in this run.
           */
          const stepsByIndex = held.steps;
          if (held.total !== part.total) held.broken = true;
          if (stepsByIndex.has(part.index,)) held.broken = true;
          stepsByIndex.set(
            part.index,
            mark,
          );
          sharded.set(
            check.id,
            held,
          );
          continue;
        }
        /**
         What an earlier step in this same run already declared for this check.
         */
        const earlier = recorded.get(check.id,);
        // A check that actually passed at this run's head (a step without a carried pass, or one naming this head)
        // beats the check chooser job's carry of an older pass; within one run the actual pass is the newest
        // evidence.
        if ((earlier !== undefined) && (earlier.passed === undefined)
          && (mark.passed !== undefined)) continue;
        recorded.set(
          check.id,
          mark,
        );
      }
    }
  }
  for (const [id, held,] of sharded) {
    if (held.broken) continue;
    /**
     Every shard's state token, in shard index order.
     */
    const states: string[] = [];
    /**
     The shard marks already recorded for this check in this run.
     */
    const { steps: stepsByIndex, } = held;
    /**
     Whether every shard part of this record is present.
     */
    let complete = true;
    for (let index = 1; index <= held.total; index += 1) {
      /**
       The record mark of this shard index, when the run holds it.
       */
      const shardMark = stepsByIndex.get(index,);
      if (shardMark === undefined) {
        complete = false;
        break;
      }
      if (shardMark.state === undefined) {
        complete = false;
        break;
      }
      states.push(shardMark.state,);
    }
    if (!complete) continue;
    /**
     Every folder a shard of a manual run looked at.
     */
    const looked = [...stepsByIndex.values(),].flatMap(function lookedByShard(shardMark: RecordMark,): readonly string[] {
      return shardMark.looked ?? [];
    },);
    /**
     The combined record mark for this complete sharded check.
     */
    const mark: RecordMark = {
      state: (STATE_MERGE_OF_CHECK.get(id,) ?? mergePackageRecordStates)({ states, },),
      ...(looked.length === 0 ? {} : { looked, }),
    };
    /**
     What an earlier whole record, such as the check chooser job's carried pass, declared for this check.
     */
    const earlier = recorded.get(id,);
    if ((earlier !== undefined) && (earlier.passed === undefined)) continue;
    recorded.set(
      id,
      mark,
    );
  }
  return recorded;
}

//endregion The record of one check
