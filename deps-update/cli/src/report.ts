/**
 Formats the diagnosis shown when pnpm's strict `minimumReleaseAge` gate
 refuses `pnpm update --no-save`.

 @module
 */

import {
  NO_MINIMUM_RELEASE_AGE,
} from './exclude-list.ts';

//region Types

/**
 Registry publish instant of a pick, or why it could not be read.
 */
export type PublishTimeOfPick =
  | {
    readonly publishedAt: Date;
  }
    | {
      readonly publishTimeFailure: string;
    };

/**
 Direct dependents of a pick, or why they could not be read.
 */
export type DependentsOfPick =
  | {
    readonly dependents: readonly string[];
  }
    | {
      readonly dependentsFailure: string;
    };

/**
 One version the age gate would block, with the facts needed to decide and the reason any lookup failed.
 */
export type ImmaturePick = {
  /**
   npm package name.
   */
  readonly name: string;
  /**
   Exact version pnpm picked.
   */
  readonly version: string;
} & PublishTimeOfPick & DependentsOfPick;

//endregion Types

//region Format

/**
 Milliseconds per minute, for converting `minimumReleaseAge`.
 */
const MS_PER_MINUTE = 60_000;

/**
 Computes when a pick passes the age gate.

 @param publishedAt - registry publish instant

 @param minutes - configured `minimumReleaseAge`

 @returns instant the pick stops being immature

 @example
 ```ts
 matureAt({ publishedAt: new Date(0), minutes: 1 }); // 1970-01-01T00:01:00.000Z
 ```
 */
export function matureAt({
  publishedAt,
  minutes,
}: {
  readonly publishedAt: Date;
  readonly minutes: number;
},): Date {
  return new Date(publishedAt.getTime() + (minutes
    * MS_PER_MINUTE),);
}

/**
 Renders the report for immature picks, including both remediation paths.

 @param picks - immature picks, already sorted by caller preference

 @param minutes - configured `minimumReleaseAge`, or its absence sentinel

 @param followUp - pnpm diagnostic the resolution hit after the age check, when it hit one

 @returns multi-line report text

 @example
 ```ts
 formatImmatureReport({ picks, minutes: 1440 });
 ```
 */
export function formatImmatureReport({
  picks,
  minutes,
  followUp,
}: {
  readonly picks: readonly ImmaturePick[];
  readonly minutes: number | typeof NO_MINIMUM_RELEASE_AGE;
  readonly followUp?: string;
},): string {
  if (picks.length === 0) {
    return [
      'pnpm refused `update --no-save` under minimumReleaseAgeStrict,',
      'but a loose-mode resolution of the same workspace appended no minimumReleaseAgeExclude entries.',
      'Rerun `pnpm update --recursive` in a terminal to see pnpm\'s approval prompt.',
    ].join('\n',);
  }
  /**
   One block per pick: spec, publish time, maturity, and who pulls it in.
   */
  const blocks = picks.map(function formatPick(pick,): string {
    /**
     Published instant, or why it is unknown.
     */
    const published = 'publishTimeFailure' in pick
      ? `unknown (${pick.publishTimeFailure})`
      : pick.publishedAt
        .toISOString();
    /**
     Maturity line; omitted detail when the age or publish time is unknown.
     */
    const maturity = minutes === NO_MINIMUM_RELEASE_AGE
      ? '  passes the age gate: unknown (minimumReleaseAge unset)'
      : 'publishTimeFailure' in pick
        ? '  passes the age gate: unknown (publish time unknown)'
        : `  passes the age gate: ${matureAt({
          publishedAt: pick.publishedAt,
          minutes,
        },)
          .toISOString()}`;
    /**
     Dependents line; unknown explains the failed lookup, and a pick with none is a direct workspace dependency.
     */
    const pulledBy = 'dependentsFailure' in pick
      ? `  pulled in by: unknown (${pick.dependentsFailure})`
      : pick.dependents
        .length
        === 0
        ? '  pulled in by: a workspace package directly'
        : `  pulled in by: ${pick.dependents
          .join(', ',)}`;
    return [
      `${pick.name}@${pick.version}`,
      `  published: ${published}`,
      maturity,
      pulledBy,
    ].join('\n',);
  },);
  /**
   Maturity instants of picks whose publish time was read; unknown ones offer no false retry date.
   */
  const maturityTimes = minutes === NO_MINIMUM_RELEASE_AGE
    ? []
    : picks.flatMap(function maturityOf(pick,): readonly number[] {
      return 'publishTimeFailure' in pick
        ? []
        : [matureAt({
          publishedAt: pick.publishedAt,
          minutes,
        },)
          .getTime()];
    },);
  /**
   Latest maturity instant across picks; rerunning after it succeeds only when every publish time was read.
   */
  const retryAfter = maturityTimes.length === picks.length
    ? new Date(Math.max(...maturityTimes,),)
    : undefined;
  return [
    `pnpm update refused ${String(picks.length,)} version(s) younger than minimumReleaseAge:`,
    '',
    ...blocks,
    '',
    'Choose one:',
    '  - Trust the publisher: add the package name (or its scope glob) to',
    '    minimumReleaseAgeExclude in pnpm-workspace.yaml, then rerun.',
    retryAfter === undefined
      ? '  - Wait until every pick above passes the age gate, then rerun.'
      : `  - Wait: rerun after ${retryAfter.toISOString()}.`,
    ...(followUp === undefined
      ? []
      : [
        '',
        'The update will then stop on a separate failure the scratch resolution also hit:',
        `  ${followUp}`,
      ]),
  ].join('\n',);
}

//endregion Format
