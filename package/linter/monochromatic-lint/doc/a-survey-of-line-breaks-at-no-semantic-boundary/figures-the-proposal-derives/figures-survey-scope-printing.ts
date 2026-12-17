// figures-survey-scope-printing.ts
// Prints the scope and repair-route sections of `figures-for-each-kinds-answer.ts`.

import { commas, } from './figures-survey-format.ts';
import { requiredOf, } from './figures-survey-rows.ts';
import type { SurveyTables, } from './figures-survey-reading.ts';

/**
 Sums a list of numbers.

 @param numbers - numbers to add

 @returns their sum
 */
function sumOf(numbers: readonly number[],): number {
  return numbers.reduce(
    function add(
      total: number,
      value: number,
    ): number {
      return total + value;
    },
    0,
  );
}

/**
 Prints each scope's count in each predicate's unit.

 @param tables - survey rows read from the output

 @internal
 */
export function printScopes(tables: SurveyTables,): void {
  console.log("## each scope's count, in each predicate's unit, at permit none",);
  /**
   Count of families read.
   */
  const familyCount: number = tables.families
    .size;
  /**
   Count of doc families read.
   */
  const docCount: number = tables.docNames
    .length;
  console.log(`families read: ${familyCount} (doc families: ${docCount})`,);
  for (const predicate of [
    'A',
    'B',
    'D',
    'F1',
    'F2',
  ]) {
    /**
     Every doc family's count in this unit.
     */
    const docCounts: readonly number[] = tables.docNames
      .map(
      function countDoc(
        name: string,
      ): number {
        return requiredOf({
          rows: requiredOf({
            rows: tables.families,
            key: name,
          },),
          key: predicate,
        },);
      },
      );
    /**
     Sum of every doc family's count in this unit.
     */
    const docTotal: number = sumOf(docCounts,);
    /**
     Markdown package count in this unit.
     */
    const markdown: number = requiredOf({
      rows: requiredOf({
        rows: tables.families,
        key: 'package (Markdown)',
      },),
      key: predicate,
    },);
    /**
     Rust doc-comment package count in this unit.
     */
    const rustDoc: number = requiredOf({
      rows: requiredOf({
        rows: tables.families,
        key: 'package (Rust doc comments)',
      },),
      key: predicate,
    },);
    /**
     Remaining count in this unit.
     */
    const rest: number = requiredOf({
      rows: requiredOf({
        rows: tables.families,
        key: 'the rest',
      },),
      key: predicate,
    },);
    /**
     Whole-tree count in this unit.
     */
    const whole: number = sumOf([
      docTotal,
      markdown,
      rustDoc,
      rest,
    ],);
    /**
     Printed scope line.
     */
    const line: string = [
      `${predicate}: doc/ ${commas(docTotal,)}`,
      `, package/ ${commas(markdown + rustDoc,)} (Markdown ${commas(markdown,)}, Rust doc ${commas(rustDoc,)})`,
      `, the rest ${commas(rest,)}, whole tree ${commas(whole,)}`,
    ].join('',);
    console.log(line,);
  }
  console.log();
}

/**
 Prints the short-line predicate inside the one package a repair route has run over.

 @param tables - survey rows read from the output

 @internal
 */
export function printRepairRoute(tables: SurveyTables,): void {
  console.log('## the short-line predicate in the one package a repair route has run over',);
  console.log(
    `G findings (F2 inside package/git-policy/cli): ${commas(tables.repairRouteFindings,)} in ${commas(tables.repairRouteFiles,)} files`,
  );
  console.log('no row of output.txt counts another predicate inside one package',);
}
