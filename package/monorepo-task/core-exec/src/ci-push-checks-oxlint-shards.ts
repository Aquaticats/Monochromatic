/**
 Sharding for the Oxlint package check: how many matrix jobs a run starts from the measured package times, which
 packages each shard lints, and how the shards' record states join into one state token.

 The measurements come from GitHub Actions job log of run 50496832081 on 2026-12-19: its 206 selected packages finished
 one after another between 14:12:44.762Z and 14:40:45.212Z, which is 1,680.5 seconds of package work, and the job
 spent 81.8 seconds from its start until the first package's work began. The round-robin assignment over that measured
 list gives a largest shard of 508.1 seconds, so four shards fit under ten minutes of work and leave room under the
 job's 30-minute limit. The second run, 50503325331, finished 189 of its 205 selected packages in 1,737.8 seconds before
 the 30-minute limit ended the job, a mean of 9.2 seconds per package against the first run's 8.2.

 @module
 */

import {
  decodeOxlintRecordState,
  encodeOxlintRecordState,
} from './ci-push-checks-oxlint-record-state.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region The measured shard sizing

/**
 The wall time one shard aims for, which is a third of the job's 30-minute limit.

 The package work one shard gets is this target less {@link OXLINT_MEASURED_SETUP_MILLISECONDS}.
 */
export const OXLINT_SHARD_TARGET_MILLISECONDS: number = 600_000;

/**
 The time one shard spends before its first package starts, measured from run 50496832081's job log.
 */
export const OXLINT_MEASURED_SETUP_MILLISECONDS: number = 82_000;

/**
 The package work of run 50496832081's whole 206-package selection, measured from its job log.
 */
export const OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS: number = 1_680_500;

/**
 The number of packages run 50496832081 selected, from its job log's first lint line.
 */
const OXLINT_MEASURED_PACKAGE_COUNT: number = 206;

/**
 The mean package work per package from run 50496832081's job log.
 */
export const OXLINT_MEASURED_PACKAGE_MILLISECONDS: number = Math.round(
  OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS
    / OXLINT_MEASURED_PACKAGE_COUNT,
);

//endregion The measured shard sizing

//region Parsing and building one shard's name

/**
 One shard of the Oxlint package check: its one-based number and how many shards the matrix has.
 */
export type OxlintShard = {
  /**
   The shard's one-based number.
   */
  readonly index: number;
  /**
   How many shards the matrix has.
   */
  readonly total: number;
};

/**
 A shard value that cannot name a leg of a matrix.
 */
export class OxlintShardError extends Error {
  /**
   Creates the failure.

   @param message - what was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'OxlintShardError';
  }
}

/**
 Whether text is a positive whole number in decimal digits.

 @param text - the text to read

 @returns whether every character is a digit and the number is at least one

 @example
 ```ts
 isPositiveWholeNumber('4'); // true
 ```
 */
function isPositiveWholeNumber(text: string,): boolean {
  if (text === '') return false;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if ((character < '0') || (character > '9')) return false;
  }
  return Number(text,) >= 1;
}

/**
 The shard one `<index>/<total>` value names, or nothing when the value is malformed.

 @param text - the value, as `1/4`

 @returns the shard, or nothing when the value names none

 @example
 ```ts
 shardOfText({ text: '1/4' }); // present({ index: 1, total: 4 })
 ```
 */
export function shardOfText({ text, }: { readonly text: string; },): Absence<OxlintShard> {
  /**
   Where the index ends and the total begins.
   */
  const slashAt = text.indexOf('/',);
  if (slashAt <= 0) return NOTHING_FOUND;
  /**
   The index and total texts around the slash.
   */
  const indexText = text.slice(
    0,
    slashAt,
  );
  /**
   The total text after the slash.
   */
  const totalText = text.slice(slashAt + 1,);
  if ((!isPositiveWholeNumber(indexText,)) || (!isPositiveWholeNumber(totalText,))) return NOTHING_FOUND;
  /**
   The parsed index and total.
   */
  const index = Number(indexText,);
  /**
   The parsed shard count.
   */
  const total = Number(totalText,);
  if (!Number.isSafeInteger(index,)) return NOTHING_FOUND;
  if (!Number.isSafeInteger(total,)) return NOTHING_FOUND;
  if (index > total) return NOTHING_FOUND;
  return present({
    index,
    total,
  },);
}

/**
 The shard a workflow's `SHARD` value names, which defaults to the only shard when the value is empty.

 @param text - the `SHARD` value, as `1/4`, or empty when unset

 @returns the shard

 @throws {@link OxlintShardError} When the value is not a `<index>/<total>` pair

 @example
 ```ts
 parseOxlintShard({ text: '2/4' }); // { index: 2, total: 4 }
 ```
 */
export function parseOxlintShard({ text, }: { readonly text: string; },): OxlintShard {
  if (text === '') return {
    index: 1,
    total: 1,
  };
  /**
   The shard the value names, or nothing when it is malformed.
   */
  const shard = shardOfText({ text, },);
  if (!shard.present) throw new OxlintShardError(`SHARD is not <index>/<total>: ${text}`,);
  return shard.value;
}

/**
 The record step token one shard carries, or an empty string for a run with one shard.

 @param shard - the shard

 @returns `part=<index>/<total>` for a matrix with more than one shard, and empty otherwise

 @example
 ```ts
 shardTokenOf({ shard: { index: 1, total: 4 } }); // 'part=1/4'
 ```
 */
export function shardTokenOf({ shard, }: { readonly shard: OxlintShard; },): string {
  if (shard.total === 1) return '';
  return `part=${String(shard.index,)}/${String(shard.total,)}`;
}

//endregion Parsing and building one shard's name

//region Sizing and assigning the shards

/**
 How many shards one run's selected packages need, from the measured package times.

 An empty list gets one placeholder shard, because GitHub refuses an empty matrix before the job's condition can skip
 it. Every package selection uses the measured full-selection total, and a named list uses the measured mean per
 package.

 @param packages - the plan's package list, `*` for every package, or empty when nothing is selected

 @returns at least one shard

 @example
 ```ts
 shardCountOf({ packages: '*' }); // 4
 ```
 */
export function shardCountOf({ packages, }: { readonly packages: string; },): number {
  /**
   The package list without surrounding whitespace.
   */
  const trimmed = packages.trim();
  if (trimmed === '') return 1;
  /**
   The listed words of a named selection.
   */
  const listed = trimmed.split(' ',)
    .filter(function hasText(folder: string,): boolean {
      return folder !== '';
    },);
  /**
   The package work this selection is estimated to take.
   */
  const estimated = trimmed === '*'
    ? OXLINT_MEASURED_FULL_SELECTION_MILLISECONDS
    : listed.length * OXLINT_MEASURED_PACKAGE_MILLISECONDS;
  /**
   The package work one shard may take beside its setup time.
   */
  const budget = Math.max(
    1,
    OXLINT_SHARD_TARGET_MILLISECONDS - OXLINT_MEASURED_SETUP_MILLISECONDS,
  );
  return Math.max(
    1,
    Math.ceil(estimated / budget,),
  );
}

/**
 The matrix a workflow's `fromJSON` reads for the Oxlint shards.

 @param packages - the plan's package list, `*` for every package, or empty when nothing is selected

 @returns one JSON line holding the matrix's `include` legs

 @example
 ```ts
 oxlintShardMatrixOf({ packages: 'package/a/core' });
 // '{"include":[{"shard":1,"shards":1}]}'
 ```
 */
export function oxlintShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  /**
   How many shards the matrix has.
   */
  const shards = shardCountOf({ packages, },);
  return JSON.stringify({
    include: Array.from(
      { length: shards, },
      function legAt(
        _value: unknown,
        index: number,
      ) {
        return {
          shard: index + 1,
          shards,
        };
      },
    ),
  },);
}

/**
 The packages one shard lints, taken round-robin from the sorted selection.

 @param folders - every selected package folder, sorted

 @param shard - the shard to take

 @returns this shard's folders, in their original order

 @example
 ```ts
 shardFoldersOf({ folders: ['a', 'b', 'c'], shard: { index: 1, total: 2 } }); // ['a', 'c']
 ```
 */
export function shardFoldersOf({
  folders,
  shard,
}: {
  readonly folders: readonly string[];
  readonly shard: OxlintShard;
},): readonly string[] {
  if (shard.total === 1) return folders;
  return folders.filter(function belongsToThisShard(
    _folder: string,
    at: number,
  ): boolean {
    return ((at % shard.total) + 1) === shard.index;
  },);
}

//endregion Sizing and assigning the shards

//region Joining the shards' record states

/**
 The red packages every shard's state token names, as one state token.

 A shard state that cannot be decoded is returned as it stands, so the plan's own decode treats the whole record as
 unreadable and lints every package rather than dropping a shard's red packages.

 @param states - each shard's state token

 @returns one state token naming every red package

 @example
 ```ts
 mergeOxlintRecordStates({ states: ['state=0', 'state=1:package/a/core'] });
 // 'state=1:package/a/core'
 ```
 */
export function mergeOxlintRecordStates({ states, }: {
  readonly states: readonly string[];
},): string {
  /**
   The red folders seen in the shard states so far.
   */
  const red = new Set<string>();
  for (const state of states) {
    /**
     What this shard's state token says.
     */
    const decoded = decodeOxlintRecordState(present(state,),);
    if (!decoded.present) return state;
    for (const folder of decoded.value) red.add(folder,);
  }
  return encodeOxlintRecordState([...red,],);
}

//endregion Joining the shards' record states
