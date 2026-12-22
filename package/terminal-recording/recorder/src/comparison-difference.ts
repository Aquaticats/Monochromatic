/**
 One differing line of the comparable text, used by cast comparison.
 */

/**
 One differing line of the comparable text.

 `region` says whether the difference is in the header or the session.
 */
export type CastDifference = {
  readonly region: 'header' | 'session';
  readonly line: number;
  readonly left: string;
  readonly right: string;
};
