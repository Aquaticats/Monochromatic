/**
 What a scan says about what it read, on the line a person reads beside the
 findings: how many places it read, how many machines were alive in the listing,
 and how many findings each class holds.

 Every count here is a count, so a line of this report may be pasted anywhere the
 branch itself may not carry a name.

 @module
 */

import type {
  ScannedText,
  ScanLocation,
} from './branch-scan-additions.ts';
import type { Finding, } from './branch-scan.ts';

//region The command line a report names

/**
 What a report names as the range it read.
 */
export type ReportedRange = {
  /**
   What the branch was read against.
   */
  readonly base: string;
  /**
   The side the scan read.
   */
  readonly head: string;
};

//endregion The command line a report names

//region Counting

/**
 Counts a number of things, with the word the count takes.
 
 @param count - how many things there are
 
 @param many - the word for more than one
 
 @param one - the word for exactly one
 
 @returns the count and its word

 @example
 ```ts
 counted({ count: 1, many: 'lines', one: 'line' }); // '1 line'
 ```
 */
export function counted({
  count,
  many,
  one,
}: {
  readonly count: number;
  readonly many: string;
  readonly one: string;
},): string {
  return `${String(count,)} ${(count === 1) ? one : many}`;
}

/**
 How many of a branch's pieces stand at one kind of place.
 
 @param additions - every piece of the branch's text
 
 @param kind - the kind of place to count
 
 @returns how many pieces stand at that kind of place

 @example
 ```ts
 countOf({ additions, kind: 'added-line' }); // 5
 ```
 */
export function countOf({
  additions,
  kind,
}: {
  readonly additions: readonly ScannedText[];
  readonly kind: ScanLocation['kind'];
},): number {
  /**
   The pieces that stand at that kind of place.
   */
  const matching = additions.filter(function isOfTheKind(addition,) {
    /**
     The place the piece stands at.
     */
    const { location, } = addition;
    return location.kind === kind;
  },);
  return matching.length;
}

//endregion Counting

//region The lines a scan reports

/**
 What the scan reports about the places it read, as one line.
 
 @param additions - every piece of the branch's text
 
 @param range - the two sides the branch was read between
 
 @returns the counts of added lines, new file names and message lines, and where
 they stand

 @example
 ```ts
 readReportOf({ additions, range: { base: 'origin/main', head: 'HEAD' } });
 ```
 */
export function readReportOf({
  additions,
  range,
}: {
  readonly additions: readonly ScannedText[];
  readonly range: ReportedRange;
},): string {
  return `branch-scan: ${
    [
      counted({
        count: countOf({
          additions,
          kind: 'added-line',
        },),
        many: 'added lines',
        one: 'added line',
      },),
      counted({
        count: countOf({
          additions,
          kind: 'new-file-name',
        },),
        many: 'new file names',
        one: 'new file name',
      },),
      counted({
        count: countOf({
          additions,
          kind: 'commit-message-line',
        },),
        many: 'commit message lines',
        one: 'commit message line',
      },),
    ].join(', ',)
  } of ${range.base}...${range.head}`;
}

/**
 How many findings one class holds.
 
 @param class - the class to count
 
 @param findings - every finding the scan made
 
 @returns how many of them stand in that class

 @example
 ```ts
 countOfClass({ class: 'address', findings }); // 2
 ```
 */
export function countOfClass({
  class: refusingClass,
  findings,
}: {
  readonly class: Finding['class'];
  readonly findings: readonly Finding[];
},): number {
  /**
   The findings of that class.
   */
  const ofTheClass = findings.filter(function isOfTheClass(finding,) {
    return finding.class === refusingClass;
  },);
  return ofTheClass.length;
}

/**
 What the scan reports about one class it found.
 
 @param class - the class to count
 
 @param findings - every finding the scan made
 
 @returns the class's count line, which names no place

 @example
 ```ts
 classReportOf({ class: 'address', findings: [] }); // 'branch-scan: address: 0'
 ```
 */
export function classReportOf({
  class: refusingClass,
  findings,
}: {
  readonly class: Finding['class'];
  readonly findings: readonly Finding[];
},): string {
  return `branch-scan: ${refusingClass}: ${
    String(countOfClass({
      class: refusingClass,
      findings,
    },),)
  }`;
}

//endregion The lines a scan reports
