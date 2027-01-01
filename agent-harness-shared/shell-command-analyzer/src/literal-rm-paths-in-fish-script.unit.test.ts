/**
 Tests for the literal-path deletion guard on fish scripts.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { literalRmPathFindingsAddedToScriptFile, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

//region Fixtures

/**
 Home folder the fixtures are judged against, so no case depends on this account.
 */
const FIXTURE_HOME = '/fixture/homedir';

/**
 Path of the fish script every fixture under test changes.
 */
const FISH_SCRIPT_PATH = '/repo/clean.fish';

/**
 Fish deletions whose targets are computed at run time, with the offending word.
 */
const FISH_COMPUTED_DELETIONS: readonly { readonly source: string; readonly word: string; }[] = [
  { source: 'set -l d /tmp/x\nrm -rf $d\n', word: '$d', },
  { source: 'rm -rf "$d"\n', word: '"$d"', },
  { source: 'rm -rf (pwd)/x\n', word: '(pwd)/x', },
  { source: 'rm -rf $(pwd)/x\n', word: '$(pwd)/x', },
  { source: 'rm -rf $d[1]\n', word: '$d[1]', },
  { source: 'rm -rf {$d}/x\n', word: '{$d}/x', },
  { source: 'rm -rf $$d\n', word: '$$d', },
  { source: 'rm -rf $argv\n', word: '$argv', },
  { source: 'if test -d $d; rm -rf $d; end\n', word: '$d', },
  { source: 'sudo rm -rf $d\n', word: '$d', },
  { source: 'rm -rf /\n', word: '/', },
];

/**
 Fish deletions whose paths are written out, which must stay allowed.
 */
const FISH_LITERAL_DELETIONS: readonly string[] = [
  'rm -rf /fixture/homedir/temp/agent/scratch\n',
  "rm -rf '$d'\n",
  "rm -rf /fixture/homedir/temp/agent/scratch '$d'\n",
  'echo "rm -rf $d"\n',
  '# rm -rf $d\n',
  'rm -rf /fixture/homedir/temp/agent/scratch > $log\n',
  'rm -rf /fixture/homedir/temp/agent/scratch 2> $log\n',
];

//endregion Fixtures

//region Expectations

/**
 Reads the offending words a fish script change adds.

 @param source - fish script text the change leaves

 @param path - file path the change targets

 @returns offending words in order
 */
function addedFishWords(source: string, path: string = FISH_SCRIPT_PATH,): readonly string[] {
  return literalRmPathFindingsAddedToScriptFile({
    path,
    before: '',
    after: source,
    homeFolder: FIXTURE_HOME,
  },)
    .map(function wordOf(finding,): string {
      return finding.word;
    },);
}

//endregion Expectations

await describe({
  name: '',
  children: [
    describe({
      name: 'fish script deletions',
      children: [
        ...FISH_COMPUTED_DELETIONS.map(function computedDeletion(fixture,) {
          return it({
            name: `refuses \`${fixture.source.split('\n').join(String.raw`\n`)}\` naming \`${fixture.word}\``,
            fn: async function testComputedDeletion() {
              expect(addedFishWords(fixture.source,),).toContain(fixture.word,);
            },
          },);
        },),
        ...FISH_LITERAL_DELETIONS.map(function literalDeletion(source,) {
          return it({
            name: `allows \`${source.split('\n').join(String.raw`\n`)}\``,
            fn: async function testLiteralDeletion() {
              expect(addedFishWords(source,),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'reports the line of a fish deletion below another line',
          fn: async function testReportedLine() {
            const findings = literalRmPathFindingsAddedToScriptFile({
              path: FISH_SCRIPT_PATH,
              before: '',
              after: 'set -l d /tmp/x\nrm -rf $d\n',
              homeFolder: FIXTURE_HOME,
            },);
            expect(findings[0]?.line,).toBe(2,);
            expect(findings[0]?.file,).toBe(FISH_SCRIPT_PATH,);
          },
        },),
        it({
          name: 'recognizes a fish script by its first line alone',
          fn: async function testShebang() {
            expect(addedFishWords('#!/usr/bin/env fish\nrm -rf $d\n', '/repo/cleanup',),).toEqual(['$d',],);
          },
        },),
      ],
    },),
  ],
},);
