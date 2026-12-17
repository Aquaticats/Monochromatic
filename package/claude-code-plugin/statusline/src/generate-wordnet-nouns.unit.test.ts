import { spawnSync, } from 'node:child_process';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 Generator under test, run as the process its mise task starts, because no build holds it.
 */
const GENERATOR = fileURLToPath(new URL(
  'generate-wordnet-nouns.ts',
  import.meta.url,
),);

/**
 One rule case: lines of a sense index in, the word kept out of the status line or not.
 */
type RuleCase = {
  /**
   What the case proves about the rule.
   */
  readonly name: string;
  /**
   Word the case is about.
   */
  readonly word: string;
  /**
   Lines in the form of WordNet's `index.sense`.
   */
  readonly lines: readonly string[];
  /**
   Whether the written list holds the word.
   */
  readonly listed: boolean;
};

/**
 Rule cases covering each spelling of a verb, each part of speech, and ties.
 */
const RULE_CASES: readonly RuleCase[] = [
  {
    name: 'lists a noun whose verb is never used',
    word: 'evening',
    lines: ['evening%1:28:00:: 15191509 1 38', 'even%2:35:00:: 01309802 1 0',],
    listed: true,
  },
  {
    name: 'lists a noun no verb stands behind',
    word: 'ceiling',
    lines: ['ceiling%1:06:00:: 02993828 1 12',],
    listed: true,
  },
  {
    name: 'leaves out a noun whose verb is used more, adding up every sense',
    word: 'building',
    lines: ['building%1:06:00:: 02916498 1 5', 'build%2:36:00:: 01658171 1 3', 'build%2:36:09:: 01659048 3 4',],
    listed: false,
  },
  {
    name: 'finds the verb that dropped its final e',
    word: 'closing',
    lines: ['closing%1:04:00:: 00000001 1 2', 'close%2:35:00:: 00000002 1 9',],
    listed: false,
  },
  {
    name: 'finds the verb whose last letter doubled',
    word: 'setting',
    lines: ['setting%1:26:00:: 00000001 1 2', 'set%2:35:00:: 00000002 1 9',],
    listed: false,
  },
  {
    name: 'finds the verb whose ie became y',
    word: 'dying',
    lines: ['dying%1:11:00:: 00000001 1 3', 'dye%2:30:00:: 00000002 1 1', 'die%2:30:00:: 00000003 1 9',],
    listed: false,
  },
  {
    name: 'leaves out a tie, since the word may be an activity',
    word: 'substring',
    lines: ['substring%1:10:00:: 00000001 1 0',],
    listed: false,
  },
  {
    name: 'lists an adjective no verb stands behind',
    word: 'upcoming',
    lines: ['upcoming%5:00:00:future:00 00000001 1 1',],
    listed: true,
  },
  {
    name: 'leaves out an adjective that has a verb',
    word: 'regenerating',
    lines: ['regenerating%3:00:00:: 00000001 1 1', 'regenerate%2:30:00:: 00000002 1 0',],
    listed: false,
  },
  {
    name: 'leaves out an exception, though WordNet counts it as a noun',
    word: 'grouping',
    lines: ['grouping%1:14:00:: 00000001 1 6', 'group%2:31:00:: 00000002 1 5',],
    listed: false,
  },
  {
    name: 'leaves out a phrase, which the scanner never reports as one word',
    word: 'living_thing',
    lines: ['living_thing%1:03:00:: 00000001 1 4',],
    listed: false,
  },
  {
    name: 'leaves out a noun without the suffix',
    word: 'table',
    lines: ['table%1:14:00:: 00000001 1 4',],
    listed: false,
  },
];

/**
 Line every index holds besides its case, so an index whose case lists nothing is still accepted.
 */
const ALWAYS_LISTED = 'morning';

/**
 Runs the generator over one index in a folder of its own.

 @param lines - lines of the index

 @returns whether the run succeeded, what it said, and the text it wrote, empty when it wrote none
 */
async function generate(lines: readonly string[],): Promise<{
  readonly succeeded: boolean;
  readonly said: string;
  readonly written: string;
}> {
  /**
   Folder of this run.
   */
  await using folder = await mkdtempDisposable(join(
    scratchRoot(),
    'statusline-wordnet-nouns-',
  ),);
  /**
   Index this run reads.
   */
  const index = join(
    folder.path,
    'index.sense',
  );
  /**
   List this run writes, in place of the tracked one.
   */
  const output = join(
    folder.path,
    'nouns.json',
  );
  await Promise.all([
    writeFile(
      index,
      `${lines.join('\n',)}\n`,
    ),
    writeFile(
      output,
      '',
    ),
  ],);
  /**
   Finished run.
   */
  const run = spawnSync(
    process.execPath,
    [GENERATOR, index, '--output', output,],
    { encoding: 'utf8', },
  );
  return {
    succeeded: run.status === 0,
    said: run.stderr,
    written: await readFile(
      output,
      'utf8',
    ),
  };
}

//endregion Fixtures

await describe({
  name: 'generate-wordnet-nouns',
  children: [
    ...RULE_CASES.map(function mapRuleCase({
      name,
      word,
      lines,
      listed,
    },) {
      return it({
        name,
        fn: async function testRuleCase(): Promise<void> {
          const { succeeded, written, } = await generate([
            ...lines,
            `${ALWAYS_LISTED}%1:28:00:: 00000009 1 1`,
          ],);
          expect(succeeded,).toBe(true,);
          expect(JSON.parse(written,),).toEqual((listed ? [word, ALWAYS_LISTED,] : [ALWAYS_LISTED,]).toSorted(),);
        },
      },);
    },),
    it({
      name: 'writes nothing when the file is not a sense index',
      fn: async function testForeignFile(): Promise<void> {
        const { said, succeeded, written, } = await generate(['evening n 3 5 @ ~',],);
        expect(succeeded,).toBe(false,);
        expect(said,).toContain('is not WordNet\'s index.sense',);
        expect(written,).toBe('',);
      },
    },),
    it({
      name: 'names the missing argument',
      fn: async function testMissingArgument(): Promise<void> {
        const run = spawnSync(
          process.execPath,
          [GENERATOR,],
          { encoding: 'utf8', },
        );
        expect(run.status,).not.toBe(0,);
        expect(run.stderr,).toContain('index.sense',);
      },
    },),
  ],
},);
