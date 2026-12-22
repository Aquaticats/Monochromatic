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

/**
 A known-defect line that appeared fewer times in the compared right side.

 @example
 ```ts
 const absent = {
  issue: 7184,
  text: 'logger internal error',
  maxOccurrences: 1,
  presentInLeft: 1,
  presentInRight: 0,
  absentOccurrences: 1,
 };
 ```
 */
export type DefectLineAbsence = {
  readonly issue: number;
  readonly text: string;
  readonly maxOccurrences: number;
  readonly presentInLeft: number;
  readonly presentInRight: number;
  readonly absentOccurrences: number;
};
