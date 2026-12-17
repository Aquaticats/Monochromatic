// figures-survey-printing.ts
// Prints the figures `figures-for-each-kinds-answer.ts` reads from the survey output.

import {
  commas,
  percent,
} from './figures-survey-format.ts';
import {
  ANSWERS,
  KINDS,
  permittedSum,
  requiredOf,
  rowOf,
  rowSum,
} from './figures-survey-rows.ts';
import type {
  Predicate,
  SurveyTables,
} from './figures-survey-reading.ts';
import {
  printRepairRoute,
  printScopes,
} from './figures-survey-scope-printing.ts';

/**
 Number of decimal places shares print with.
 */
const SHARE_DECIMALS = 2;

/**
 One hundred, the multiplier turning a ratio into a percent.
 */
const PERCENT = 100;

/**
 Field width used to align the column figures.
 */
const FIGURE_WIDTH = 12;

/**
 Column width of the kind names.
 */
const KIND_WIDTH = 20;

/**
 Width of the percentage column.
 */
const PERCENT_WIDTH = 5;

/**
 The resulting score of one predicate in the ordinary-share ordering.
 */
type ShareScore = {
  readonly share: number;
  readonly name: string;
  readonly ordinary: number;
  readonly left: number;
};

/**
 Prints the sums that must hold.

 @param tables - survey rows read from the output
 */
function printSums(tables: SurveyTables,): void {
  console.log('## the sums that must hold',);
  for (const [name, predicate,] of tables.predicates) {
    console.log(
      `${name}: per-class rows sum to ${commas(rowSum(predicate.rows,),)}, the predicate's own row says ${commas(predicate.total,)}`,
    );
  }
  /**
   Own-row total of the A predicate, read once for the class-column sum line.
   */
  const predicateTotal: number = requiredOf({
    rows: tables.predicates,
    key: 'A every break',
  },)
    .total;
  console.log(
    `block-marker + conjunction + dash + inline-span + ordinary + parenthesis = ${commas(rowSum(tables.a,),)}; A's row says ${commas(predicateTotal,)}`,
  );
  console.log(
    'the dash row is subtracted once under an answer that permits it, and it is counted in no other row: 20',
  );
  console.log();
}

/**
 Prints each kind's count in each predicate.

 @param tables - survey rows read from the output
 */
function printKinds(tables: SurveyTables,): void {
  console.log("## each kind alone: the breaks it removes from each predicate's findings",);
  /**
   Header cells, starting with the kind column.
   */
  const header: string[] = ['kind',];
  for (const name of tables.predicates
    .keys()) {
    /**
     First word of the predicate name.
     */
    const shortName: string = name.split(' ',)[0] ?? '';
    header.push(shortName.padStart(FIGURE_WIDTH,),);
  }
  console.log(header.join('',),);
  for (const kind of KINDS) {
    /**
     One kind's row, starting with its name.
     */
    const line: string[] = [kind.padEnd(KIND_WIDTH,),];
    for (const predicate of tables.predicates
      .values()) {
      /**
       This predicate's count of the kind.
       */
      const count: string = commas(rowOf({
        rows: predicate.rows,
        kind,
      },),);
      line.push(count.padStart(FIGURE_WIDTH,),);
    }
    console.log(line.join('',),);
  }
  /**
   Total row, starting with its label.
   */
  const totalLine: string[] = ['TOTAL of the six'.padEnd(KIND_WIDTH,),];
  for (const predicate of tables.predicates
    .values()) {
    /**
     Separated sum of the predicate's rows.
     */
    const sum: string = commas(rowSum(predicate.rows,),);
    totalLine.push(sum.padStart(FIGURE_WIDTH,),);
  }
  console.log(totalLine.join('',),);
  console.log();
}

/**
 The one-line summary of one predicate under one kinds answer.

 @param tables - survey rows read from the output

 @param permitted - kinds left in place

 @param name - predicate name

 @param predicate - predicate's rows, total and file count

 @returns the printed line
 */
function answerLine({
  tables,
  permitted,
  name,
  predicate,
}: {
  readonly tables: SurveyTables;
  readonly permitted: ReadonlySet<string>;
  readonly name: string;
  readonly predicate: Predicate;
},): string {
  /**
   Findings left after the permitted kinds' rows are subtracted.
   */
  const left: number = predicate.total - permittedSum({
    rows: predicate.rows,
    permitted,
  },);
  /**
   Ordinary-class findings of this predicate.
   */
  const ordinary: number = rowOf({
    rows: predicate.rows,
    kind: 'ordinary',
  },);
  /**
   Printed prefix naming the findings, files and ordinary shares.
   */
  const line: string =
    `${name}: findings ${commas(left,)} (was ${commas(predicate.total,)})`
      + `, files ${commas(predicate.files,)} at permit none, ordinary findings ${commas(ordinary,)}`
      + `, ordinary share ${percent({
      numerator: ordinary,
      denominator: left,
    },)} percent, ordinary breaks covered ${commas(requiredOf({
      rows: tables.ordinaryBreaksCovered,
      key: name,
    },),)}`;
  if (name === 'D unforced clause') {
    return `${line  }, no command clears a finding of it`;
  }
  if (tables.shapeJoinableTotal
    .has(name,)) {
    return `${line 
      }, cleared by the modeled join ${commas(requiredOf({
        rows: tables.shapeJoinableTotal,
        key: name,
      },),)} of ${commas(predicate.total,)}, which is counted at permit none only`;
  }
  /**
   Joinable breaks left after the permitted kinds' rows are subtracted.
   */
  const cleared: number = rowSum(tables.joinable,) - permittedSum({
    rows: tables.joinable,
    permitted,
  },);
  return `${line  }, cleared by the modeled join ${commas(cleared,)} (${percent({
    numerator: cleared,
    denominator: left,
  },)} percent)`;
}

/**
 Prints the figures under each kinds answer.

 @param tables - survey rows read from the output
 */
function printAnswers(tables: SurveyTables,): void {
  for (const [answer, permitted,] of ANSWERS) {
    console.log(`## under: ${  answer}`,);
    /**
     Sorted permitted kinds.
     */
    const kinds: readonly string[] = [...permitted,].toSorted();
    console.log(
      `the kinds permitted: ${  permitted.size === 0 ? 'none' : `['${kinds.join("', '",)}']`}`,
    );
    for (const [name, predicate,] of tables.predicates) {
      console.log(answerLine({
        tables,
        permitted,
        name,
        predicate,
      },),);
    }
    console.log();
  }
}

/**
 Scores each predicate under one kinds answer.

 @param tables - survey rows read from the output

 @param permitted - kinds left in place

 @returns scores in predicate order
 */
function scoresUnder({
  tables,
  permitted,
}: {
  readonly tables: SurveyTables;
  readonly permitted: ReadonlySet<string>;
},): readonly ShareScore[] {
  return [...tables.predicates,].map(function score([name, predicate,]: readonly [
    string,
    Predicate,
  ]): ShareScore {
    /**
     Findings left after the permitted kinds' rows are subtracted.
     */
    const left: number = predicate.total - permittedSum({
      rows: predicate.rows,
      permitted,
    },);
    /**
     Ordinary-class findings of this predicate.
     */
    const ordinary: number = rowOf({
      rows: predicate.rows,
      kind: 'ordinary',
    },);
    return {
      share: (ordinary / left) * PERCENT,
      name,
      ordinary,
      left,
    };
  },);
}

/**
 Orders scores by descending ordinary share.

 @param scores - scores in predicate order

 @returns scores sorted by descending share
 */
function orderByShare(scores: readonly ShareScore[],): readonly ShareScore[] {
  /**
   Copied scores, to sort without touching the input.
   */
  const copy: ShareScore[] = [...scores,];
  return copy.toSorted(
    function byShareDescending(
      first: ShareScore,
      second: ShareScore,
    ): number {
      return second.share - first.share;
    },
  );
}

/**
 Prints the predicates ordered by ordinary share under each answer.

 @param tables - survey rows read from the output
 */
function printOrder(tables: SurveyTables,): void {
  console.log('## the order by ordinary share, under each answer',);
  for (const [answer, permitted,] of ANSWERS) {
    /**
     Scores in predicate order before sorting.
     */
    const unsorted: readonly ShareScore[] = scoresUnder({
      tables,
      permitted,
    },);
    /**
     Predicate scores, ordered by descending ordinary share.
     */
    const scored: readonly ShareScore[] = orderByShare(unsorted,);
    console.log(answer,);
    for (const entry of scored) {
      /**
       Share printed with fixed decimals.
       */
      const share: string = entry.share
        .toFixed(SHARE_DECIMALS,)
        .padStart(PERCENT_WIDTH,);
      console.log(
        `  ${share} percent  ${entry.name}  = ${commas(entry.ordinary,)} / ${commas(entry.left,)}`,
      );
    }
    console.log();
  }
}

/**
 Prints what the emphasis climb at the tree's tip can move.

 @param tables - survey rows read from the output
 */
function printEmphasis(tables: SurveyTables,): void {
  console.log("## what the emphasis climb at the tree's tip can move",);
  // fc679b9392 makes the boundary test climb * _ and ~, so a break ending inside emphasis is no longer
  // counted at no boundary. A, B and F2 have a durable row that takes it out; D and F1 have none.
  console.log(
    `quiet emphasis endings in the population: ${  commas(tables.emphasisPopulation,)}`,
  );
  console.log(
    `emphasis endings the short-line predicate counts: ${  commas(tables.emphasisShortLine,)}`,
  );
  for (const [name, left,] of tables.durable) {
    /**
     Ordinary findings of this predicate.
     */
    const ordinary: number = rowOf({
      rows: requiredOf({
        rows: tables.predicates,
        key: name,
      },)
        .rows,
      kind: 'ordinary',
    },);
    /**
     Share of the durable findings that are ordinary.
     */
    const share: string = percent({
      numerator: ordinary,
      denominator: left,
    },);
    console.log(
      `${name}: with the emphasis endings out, at most ${share} percent (${commas(ordinary,)} / ${commas(left,)})`,
    );
  }
  console.log('D and F1 have no durable row, so neither of their shares can be moved here',);
  console.log();
}

/**
 Prints every section of the figures.

 @param tables - survey rows read from the output

 @internal
 */
export function printFigures(tables: SurveyTables,): void {
  printSums(tables,);
  printKinds(tables,);
  printAnswers(tables,);
  printOrder(tables,);
  printEmphasis(tables,);
  printScopes(tables,);
  printRepairRoute(tables,);
}
