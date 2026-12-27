/**
 Tests for the literal-path deletion guard on PowerShell scripts.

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
 Path of the PowerShell script every fixture under test changes.
 */
const POWERSHELL_SCRIPT_PATH = '/repo/clean.ps1';

/**
 PowerShell deletions whose targets are computed at run time, with the offending word.
 */
const POWERSHELL_COMPUTED_DELETIONS: readonly { readonly source: string; readonly word: string; }[] = [
  { source: 'Remove-Item -Recurse -Force $d\n', word: '$d', },
  { source: 'Remove-Item -Path $d\n', word: '$d', },
  { source: `Remove-Item -LiteralPath \${d}\n`, word: `\${d}`, },
  { source: 'Remove-Item "$d/x"\n', word: '"$d/x"', },
  { source: 'Remove-Item $env:TEMP/x\n', word: '$env:TEMP/x', },
  { source: 'Remove-Item $(Join-Path $a b)\n', word: '$(Join-Path $a b)', },
  { source: 'Remove-Item (Join-Path $a b)\n', word: '(Join-Path $a b)', },
  { source: 'Remove-Item @($a, $b)\n', word: '@($a, $b)', },
  { source: 'del $d\n', word: '$d', },
  { source: 'erase $d\n', word: '$d', },
  { source: 'rd $d\n', word: '$d', },
  { source: 'ri -Recurse $d\n', word: '$d', },
  { source: 'Remove-Item -Path:$d\n', word: '$d', },
  { source: 'Remove-Item /\n', word: '/', },
  { source: 'if ($ok) { Remove-Item -Recurse $d }\n', word: '$d', },
  { source: 'rm -rf $d\n', word: '$d', },
  { source: 'Remove-Item "$drive:$name"\n', word: '"$drive:$name"', },
  { source: 'Remove-Item "C:/env:$name"\n', word: '"C:/env:$name"', },
];

/**
 PowerShell deletions whose paths are written out, which must stay allowed.
 */
const POWERSHELL_LITERAL_DELETIONS: readonly string[] = [
  'Remove-Item -LiteralPath /fixture/homedir/temp/agent/scratch\n',
  'Remove-Item /fixture/homedir/temp/agent/scratch\n',
  "Remove-Item -LiteralPath 'C:\\lit'\n",
  "Remove-Item -Path '/fixture/homedir/temp/agent/scratch'\n",
  'Write-Output "Remove-Item $d"\n',
  '# Remove-Item $d\n',
  "<#\nRemove-Item $d\n#>\n",
  'Remove-Item -Filter $pattern /fixture/homedir/temp/agent/scratch\n',
  "$script = @'\nrm -rf $d\n'@\n",
  'Remove-Item -Path "Function:$name" -ErrorAction SilentlyContinue\n',
  'Remove-Item Env:$name\n',
  "Remove-Item 'Variable:one'\n",
  'ri alias:$name\n',
];

//endregion Fixtures

//region Expectations

/**
 Reads the offending words a PowerShell script change adds.

 @param source - PowerShell script text the change leaves

 @param path - file path the change targets

 @returns offending words in order
 */
function addedPowerShellWords(source: string, path: string = POWERSHELL_SCRIPT_PATH,): readonly string[] {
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
      name: 'PowerShell script deletions',
      children: [
        ...POWERSHELL_COMPUTED_DELETIONS.map(function computedDeletion(fixture,) {
          return it({
            name: `refuses \`${fixture.source.trim()}\` naming \`${fixture.word}\``,
            fn: async function testComputedDeletion() {
              expect(addedPowerShellWords(fixture.source,),).toContain(fixture.word,);
            },
          },);
        },),
        ...POWERSHELL_LITERAL_DELETIONS.map(function literalDeletion(source,) {
          return it({
            name: `allows \`${source.split('\n').join(String.raw`\n`)}\``,
            fn: async function testLiteralDeletion() {
              expect(addedPowerShellWords(source,),).toEqual([],);
            },
          },);
        },),
        it({
          name: 'refuses a deletion whose paths come from a pipeline',
          fn: async function testPipeline() {
            const findings = literalRmPathFindingsAddedToScriptFile({
              path: POWERSHELL_SCRIPT_PATH,
              before: '',
              after: 'Get-ChildItem build | Remove-Item -Recurse\n',
              homeFolder: FIXTURE_HOME,
            },);
            expect(findings.map(function checkOf(finding,): string {
              return finding.check;
            },),).toContain('another-program-supplies-the-paths',);
          },
        },),
        it({
          name: 'recognizes a PowerShell script by its first line alone',
          fn: async function testShebang() {
            expect(addedPowerShellWords('#!/usr/bin/env pwsh\nRemove-Item $d\n', '/repo/cleanup',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'recognizes a PowerShell module by its ending',
          fn: async function testModule() {
            expect(addedPowerShellWords('function Remove-Old { Remove-Item $d }\n', '/repo/clean.psm1',),).toEqual(['$d',],);
          },
        },),
      ],
    },),
  ],
},);
