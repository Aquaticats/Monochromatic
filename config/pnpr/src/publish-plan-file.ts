import {
  fieldOf,
  isJsonRecord,
  isStringArray,
} from './json-shape.ts';

//region What the publish workflow's jobs hand each other

/**
 Why a planned version may not publish now: `red` when the push checks failed it, `waiting` when they have no passed
 result of it yet.
 */
export type PublishHold = 'none' | 'red' | 'waiting';

/**
 One version the plan job found missing from the registry.
 */
export type PlannedVersion = {
  /**
   Package name.
   */
  readonly name: string;
  /**
   Repository-relative package directory.
   */
  readonly folder: string;
  /**
   Manifest version to publish.
   */
  readonly version: string;
  /**
   Whether the push checks passed it.
   */
  readonly hold: PublishHold;
  /**
   Why they did not, or an empty string.
   */
  readonly reason: string;
  /**
   Why no unit test of it runs, or an empty string.
   */
  readonly untested: string;
};

/**
 What the push checks say of one package folder, as
 `package/monorepo-task/core-exec/src/ci-push-checks-passed-packages.ts` writes it.
 */
export type PushResult = {
  /**
   Package folder.
   */
  readonly folder: string;
  /**
   Whether the push checks passed it.
   */
  readonly verdict: 'passed' | 'red' | 'unproven';
  /**
   Why not, or an empty string.
   */
  readonly reason: string;
  /**
   Why no unit test of it runs, or an empty string.
   */
  readonly untested: string;
};

/**
 What the pack job made of one package.
 */
export type PackResult = {
  /**
   Package folder.
   */
  readonly folder: string;
  /**
   File name of its tarball beside the results, or an empty string.
   */
  readonly tarball: string;
  /**
   Why it could not be built and packed, or an empty string.
   */
  readonly reason: string;
};

/**
 Error for text another job was to write and did not.
 */
export class PublishHandoverShapeError extends Error {
  /**
   Creates the error naming what was wrong.

   @param source - Which job's output.

   @param found - What it holds instead.

   @example
   ```ts
   throw new PublishHandoverShapeError({ source: 'PNPR_PLAN', found: 'not an array' });
   ```
   */
  constructor(
    {
      source,
      found,
    }: {
      readonly source: string;
      readonly found: string;
    },
  ) {
    super(`${source} is not what the publish workflow's jobs write (${found})`,);
    this.name = 'PublishHandoverShapeError';
  }
}

/**
 Reads a list whose every entry carries the given text fields.

 @param text - JSON.

 @param source - Which job's output, for the error.

 @param keys - Fields every entry must carry as text.

 @returns The entries' fields, in the order of the keys.

 @throws {@link PublishHandoverShapeError} when the text holds anything else.

 @example
 ```ts
 readRows({ text: '[{"folder":"package/a/b"}]', source: 'x', keys: ['folder'] });
 ```
 */
function readRows(
  {
    text,
    source,
    keys,
  }: {
    readonly text: string;
    readonly source: string;
    readonly keys: readonly string[];
  },
): readonly (readonly string[])[] {
  /**
   Parsed value, untrusted until narrowed.
   */
  const value: unknown = JSON.parse(text,);
  if (!Array.isArray(value,))
    throw new PublishHandoverShapeError({
      source,
      found: 'not an array',
    },);
  return value.map(function toRow(item: unknown,): readonly string[] {
    /**
     The named fields of one entry.
     */
    const fields = keys.map(function read(key,) {
      return fieldOf({
        value: item,
        key,
      },);
    },);
    if ((!isJsonRecord(item,)) || (!isStringArray(fields,)))
      throw new PublishHandoverShapeError({
        source,
        found: `an entry is ${JSON.stringify(item,)}`,
      },);
    return fields;
  },);
}

/**
 Reads the plan job's output.

 @param text - JSON array of planned versions.

 @returns The planned versions.

 @throws {@link PublishHandoverShapeError} when the text holds anything else.

 @example
 ```ts
 readPublishPlan('[]');
 ```
 */
export function readPublishPlan(text: string,): readonly PlannedVersion[] {
  return readRows({
    text,
    source: 'PNPR_PLAN',
    keys: [
      'name',
      'folder',
      'version',
      'hold',
      'reason',
      'untested',
    ],
  },)
    .map(function toPlanned([
      name = '',
      folder = '',
      version = '',
      hold = '',
      reason = '',
      untested = '',
    ],): PlannedVersion {
      if ((hold !== 'none') && (hold !== 'red')
        && (hold !== 'waiting'))
        throw new PublishHandoverShapeError({
          source: 'PNPR_PLAN',
          found: `${name} has the hold ${hold}`,
        },);
      return {
        name,
        folder,
        version,
        hold,
        reason,
        untested,
      };
    },);
}

/**
 Reads what the push checks passed.

 @param text - JSON array the step before the plan wrote.

 @returns The result of each package folder, by folder.

 @throws {@link PublishHandoverShapeError} when the text holds anything else.

 @example
 ```ts
 readPushResults('[]');
 ```
 */
export function readPushResults(text: string,): ReadonlyMap<string, PushResult> {
  return new Map(readRows({
    text,
    source: 'PNPR_RESULTS_FILE',
    keys: [
      'folder',
      'verdict',
      'reason',
      'untested',
    ],
  },)
    .map(function toPair([
      folder = '',
      verdict = '',
      reason = '',
      untested = '',
    ],): readonly [
      string,
      PushResult
    ] {
      if ((verdict !== 'passed') && (verdict !== 'red')
        && (verdict !== 'unproven'))
        throw new PublishHandoverShapeError({
          source: 'PNPR_RESULTS_FILE',
          found: `${folder} has the verdict ${verdict}`,
        },);
      return [
        folder,
        {
          folder,
          verdict,
          reason,
          untested,
        },
      ];
    },),);
}

/**
 Reads what the pack job made.

 @param text - The pack job's results file.

 @returns The result of each packed folder, by folder.

 @throws {@link PublishHandoverShapeError} when the text holds anything else.

 @example
 ```ts
 readPackResults('[]');
 ```
 */
export function readPackResults(text: string,): ReadonlyMap<string, PackResult> {
  return new Map(readRows({
    text,
    source: 'the pack job results',
    keys: [
      'folder',
      'tarball',
      'reason',
    ],
  },)
    .map(function toPair([
      folder = '',
      tarball = '',
      reason = '',
    ],): readonly [
      string,
      PackResult
    ] {
      return [
        folder,
        {
          folder,
          tarball,
          reason,
        },
      ];
    },),);
}

//endregion What the publish workflow's jobs hand each other
