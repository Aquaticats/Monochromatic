import { readFileSync, } from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  classifySymbolDescription,
  classifySymbolDescriptionWithoutRepetitionTest,
} from './rule/no-low-information-symbol-description/classify.ts';

//region The classifier with its repetition test left out

/**
 The table the Git wrapper's name policy and this rule's classifier are both held to.

 It is written by {@link classifySymbolDescriptionWithoutRepetitionTest} over this rule's own labeled data files
 (every passing, failing and borderline Symbol description) and over the names of the kind the wrapper's policy
 judges: branch names, worktree folder names, the names programs of this repository give a branch or a worktree, and
 the two names the owner's answer exempts. One row per name, `<verdict>\t<name>`.

 The wrapper's own control (`package/git-policy/cli/src/native/running_every_check_in_order/the_built_in_policies/name_description_agreement_tests.rs`) reads the
 same file and requires its Rust classifier to answer the same verdict for every row, so a threshold that moves on
 either side stops the other side. The file lives in that crate because `include_str!` must find it in the published
 archive; this file reads it where it stands.
 */
const AGREEMENT_TABLE = resolve(
  import.meta.dirname,
  '../../../git-policy/cli/src/native/running_every_check_in_order/the_built_in_policies/name_description_agreement/verdict-per-name.tsv',
);

/**
 One row of the agreement table: the verdict word and the name.
 */
type AgreementRow = {
  readonly verdict: string;
  readonly name: string;
};

/**
 Reads the agreement table into rows.

 @returns every row, with the verbatim name

 @example
 ```ts
 readAgreementTable()[0]; // { verdict: 'pass', name: 'absent because it was eaten by cat' }
 ```
 */
function readAgreementTable(): readonly AgreementRow[] {
  return readFileSync(AGREEMENT_TABLE, 'utf8',)
    .split('\n',)
    .filter(function nonEmpty(line,): boolean {
      return line.length > 0;
    },)
    .map(function rowOf(line,): AgreementRow {
      const [verdict = '', name = '',] = line.split('\t',);
      return { verdict, name, };
    },);
}

/**
 The verdict word of the rule itself, as the table spells it.

 @param description - name or Symbol description to classify

 @returns `pass` or the rule's message id, repetition test included

 @example
 ```ts
 ruleVerdictWord('file file exists'); // 'repeatedMeaningfulWord'
 ```
 */
function ruleVerdictWord(description: string,): string {
  const verdict = classifySymbolDescription({ description, },);
  return verdict.status === 'pass' ? 'pass' : verdict.messageId;
}

/**
 The verdict word of a description, as the table spells it.

 @param description - name or Symbol description to classify

 @returns `pass` or the rule's message id

 @example
 ```ts
 verdictWord('feat/ccc-push'); // 'shortNamespacedTail'
 ```
 */
function verdictWord(description: string,): string {
  const verdict = classifySymbolDescriptionWithoutRepetitionTest({ description, },);
  return verdict.status === 'pass' ? 'pass' : verdict.messageId;
}

await describe({
  name: 'no-low-information-symbol-description without its repetition test',
  children: [
    it({
      name: 'passes a name that only the repetition test refused, and the rule still refuses it',
      fn: async () => {
        expect(verdictWord('fix/a-fix-of-the-fix-of-the-parser',),).toBe('pass',);
        expect(classifySymbolDescription({ description: 'fix/a-fix-of-the-fix-of-the-parser', },),).toEqual({
          status: 'fail',
          messageId: 'repeatedMeaningfulWord',
        },);
      },
    },),
    it({
      name: 'leaves the repetition test out rather than setting its verdict aside',
      fn: async () => {
        // `my-namespace/push-push` repeats `push` and also holds a tail of two words. A classifier that mapped the
        // repetition verdict to a pass would answer `pass`; one that left the test out reaches the tail check.
        expect(verdictWord('my-namespace/push-push',),).toBe('shortNamespacedTail',);
        expect(classifySymbolDescription({ description: 'my-namespace/push-push', },),).toEqual({
          status: 'fail',
          messageId: 'repeatedMeaningfulWord',
        },);
      },
    },),
    it({
      name: 'answers every other branch as the rule answers it',
      fn: async () => {
        const differs = [
          'meow',
          'STATE IS UNKNOWN',
          'runWithContext',
          'tsdoc/no-tag',
          'no refs here',
          'not-a-data-row',
          'plain old value',
          'github token expired',
          'feat/git-policy-cli-btrfs-worktree-add',
        ].filter(function unlikeTheRule(description,): boolean {
          return verdictWord(description,) !== ruleVerdictWord(description,);
        },);
        expect(differs,).toEqual([],);
      },
    },),
    it({
      name: 'answers the table\'s verdict for every one of its names',
      fn: async () => {
        const rows = readAgreementTable();
        // A table that arrived empty would pass a loop that never ran.
        expect(rows.length > 390,).toBe(true,);
        const wrong = rows
          .map(function judge(row,): string {
            const answered = verdictWord(row.name,);
            return answered === row.verdict ? '' : `${row.name}: the table says ${row.verdict}, this rule says ${answered}`;
          },)
          .filter(function differs(line,): boolean {
            return line.length > 0;
          },);
        expect(wrong,).toEqual([],);
      },
    },),
  ],
},);
