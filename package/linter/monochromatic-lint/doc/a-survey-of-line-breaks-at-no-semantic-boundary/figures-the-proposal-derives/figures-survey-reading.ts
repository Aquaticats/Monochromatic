// figures-survey-reading.ts
// Reads every survey output row `figures-for-each-kinds-answer.ts` prints figures from.

import {
  DECIMAL_RADIX,
  escapePattern,
  KINDS,
  readFamilies,
  rowOf,
  surveyPattern,
} from './figures-survey-rows.ts';

/**
 One predicate the proposal prints figures for: its rows by class, its own total, and its file count.
 */
export type Predicate = {
  readonly rows: ReadonlyMap<string, number>;
  readonly total: number;
  readonly files: number;
};

/**
 Every survey row the printed figures rest on.
 */
export type SurveyTables = {
  readonly a: ReadonlyMap<string, number>;
  readonly joinable: ReadonlyMap<string, number>;
  readonly predicates: ReadonlyMap<string, Predicate>;
  readonly ordinaryBreaksCovered: ReadonlyMap<string, number>;
  readonly shapeJoinableTotal: ReadonlyMap<string, number>;
  readonly emphasisPopulation: number;
  readonly emphasisShortLine: number;
  readonly durable: readonly (readonly [
    string,
    number
  ])[];
  readonly families: ReadonlyMap<string, ReadonlyMap<string, number>>;
  readonly docNames: readonly string[];
  readonly repairRouteFindings: number;
  readonly repairRouteFiles: number;
};

/**
 Reads every row from the survey output.

 @param output - survey output text

 @returns every table the printed figures use

 @internal
 */
export function readSurvey(output: string,): SurveyTables {
  /**
   Finds one survey row, or stops when the output lacks it.

   @param pattern - survey row pattern

   @returns the first matching row
   */
  function matchRow(pattern: string,): RegExpExecArray {
    /**
     First line matching the pattern.
     */
    const match = surveyPattern(pattern,)
      .exec(output,);
    if (match === null) {
      throw new Error(`row not found: ${  pattern}`,);
    }
    return match;
  }

  /**
   The first number captured by a pattern over the whole survey output.

   @param pattern - survey row pattern

   @returns the captured number
   */
  function one(pattern: string,): number {
    /**
     First captured text of the row.
     */
    const [, captured,] = matchRow(pattern,);
    if (captured === undefined) {
      throw new Error(`row captured no number: ${pattern}`,);
    }
    return Number.parseInt(
      captured,
      DECIMAL_RADIX,
    );
  }

  /**
   One number per kind from the rows a prefix labels, zero where the survey prints no such row.

   @param prefix - row label prefix

   @returns each kind's count
   */
  function byKind(prefix: string,): Map<string, number> {
    /**
     Counts found for each kind.
     */
    const found: Map<string, number> = new Map<string, number>();
    for (const kind of KINDS) {
      /**
       Row pattern for one kind under one prefix.
       */
      const pattern: string = String.raw`^${escapePattern(prefix)} class ${escapePattern(kind)}: (\d+)$`;
      /**
       First matching row.
       */
      const match = surveyPattern(pattern,)
        .exec(output,);
      if (match === null) {
        found.set(
          kind,
          0,
        );
      }
      else {
        /**
         First captured text of the row.
         */
        const [, captured,] = match;
        if (captured === undefined) {
          throw new Error(`row captured no number: ${pattern}`,);
        }
        found.set(
          kind,
          Number.parseInt(
            captured,
            DECIMAL_RADIX,
          ),
        );
      }
    }
    return found;
  }

  /**
   Every break row by class.
   */
  const a: Map<string, number> = new Map<string, number>();
  /**
   Joinable breaks row by class.
   */
  const joinable: Map<string, number> = new Map<string, number>();
  for (const kind of KINDS) {
    /**
     Row pattern for one class block.
     */
    const pattern: string = String.raw`^class ${escapePattern(kind)}: (\d+); clause at or over 120: (\d+); shipped join removes: (\d+)$`;
    /**
     Class row captures: all breaks, forced clause breaks, joinable breaks.
     */
    const [, breaks, , joinableCount,] = matchRow(pattern,);
    if ((breaks === undefined) || (joinableCount === undefined)) {
      throw new Error(`class row missing a count: ${  kind}`,);
    }
    a.set(
      kind,
      Number.parseInt(
        breaks,
        DECIMAL_RADIX,
      ),
    );
    joinable.set(
      kind,
      Number.parseInt(
        joinableCount,
        DECIMAL_RADIX,
      ),
    );
  }
  /**
   Each predicate's rows, total and file count.
   */
  const predicates: ReadonlyMap<string, Predicate> = new Map<string, Predicate>([
    [
      'A every break',
      {
        rows: a,
        total: one(String.raw`A findings \(quiet non-hard breaks at no boundary\): (\d+)`,),
        files: one(String.raw`A files: (\d+)`,),
      },
    ],
    [
      'B every joinable break',
      {
        rows: joinable,
        total: one(String.raw`B findings \(A findings the shipped join removes\): (\d+)`,),
        files: one(String.raw`B files: (\d+)`,),
      },
    ],
    [
      'D unforced clause',
      {
        rows: byKind("D (clause's first break)",),
        total: one(String.raw`D findings \(quiet clauses under the limit\): (\d+)`,),
        files: one(String.raw`D files: (\d+)`,),
      },
    ],
    [
      'F1 short next line',
      {
        rows: byKind('F1',),
        total: one(String.raw`F1 findings \(break before a one-or-two-word line\): (\d+)`,),
        files: one(String.raw`F1 files: (\d+)`,),
      },
    ],
    [
      'F2 short line',
      {
        rows: byKind('F2',),
        total: one(String.raw`F2 findings \(one-or-two-word line at no boundary\): (\d+)`,),
        files: one(String.raw`F2 files: (\d+)`,),
      },
    ],
  ],);
  /**
   The ordinary breaks a predicate reports, in the break unit, so that coverage is comparable across predicates even where a predicate reports one finding per clause.
   */
  const ordinaryBreaksCovered: ReadonlyMap<string, number> = new Map<string, number>([
    [
      'A every break',
      rowOf({
        rows: a,
        kind: 'ordinary',
      },),
    ],
    [
      'B every joinable break',
      rowOf({
        rows: joinable,
        kind: 'ordinary',
      },),
    ],
    [
      'D unforced clause',
      one(String.raw`D \(every break of a reported clause\) class ordinary: (\d+)`,),
    ],
    [
      'F1 short next line',
      rowOf({
        rows: byKind('F1',),
        kind: 'ordinary',
      },),
    ],
    [
      'F2 short line',
      rowOf({
        rows: byKind('F2',),
        kind: 'ordinary',
      },),
    ],
  ],);
  /**
   How many of each predicate's findings the modeled join clears, printed for the shape predicates at permit none.
   */
  const shapeJoinableTotal: ReadonlyMap<string, number> = new Map<string, number>([
    [
      'F1 short next line',
      one(String.raw`F1 of those the shipped join removes: (\d+)`,),
    ],
    [
      'F2 short line',
      one(String.raw`F2 of those the shipped join removes: (\d+)`,),
    ],
  ],);
  /**
   The families counted by scope.
   */
  const families: Map<string, Map<string, number>> = readFamilies(output,);
  /**
   Family names that start with `doc`.
   */
  const docNames: readonly string[] = [...families.keys(),].filter(function startsWithDoc(name: string,): boolean {
    return name.startsWith('doc',);
  },);
  return {
    a,
    joinable,
    predicates,
    ordinaryBreaksCovered,
    shapeJoinableTotal,
    emphasisPopulation: one(String.raw`  of the quiet, ending inside emphasis: (\d+)`,),
    emphasisShortLine: one(String.raw`F2 of those that end inside emphasis, removable or not: (\d+)`,),
    durable: [
      [
        'A every break',
        one(String.raw`A durable findings \(A minus the quiet emphasis ending\): (\d+)`,),
      ],
      [
        'B every joinable break',
        one(String.raw`B durable findings \(B minus the emphasis ending\): (\d+)`,),
      ],
      [
        'F2 short line',
        one(String.raw`F2 durable findings \(F2 minus the emphasis ending\): (\d+)`,),
      ],
    ],
    families,
    docNames,
    repairRouteFindings: one(String.raw`G findings \(F2 inside package/git-policy/cli\): (\d+)`,),
    repairRouteFiles: one(String.raw`G files: (\d+)`,),
  };
}
