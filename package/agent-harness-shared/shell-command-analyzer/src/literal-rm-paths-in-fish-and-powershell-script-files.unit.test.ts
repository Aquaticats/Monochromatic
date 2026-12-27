/**
 Tests for reading fish and PowerShell script files a shell command runs.

 @module
 */

import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { findLiteralRmPathsInCommand, } from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

//region Fixtures

/**
 Disposable folder every fixture of this file lives in.
 */
const fixtureRoot = await mkdtemp(join(scratchRoot(), 'fish-powershell-script-files-',),);

/**
 Fish script with a computed deletion.
 */
const FISH_SCRIPT_PATH = join(fixtureRoot, 'deploy.fish',);

/**
 PowerShell script with a computed deletion.
 */
const POWERSHELL_SCRIPT_PATH = join(fixtureRoot, 'cleanup.ps1',);

/**
 Fish script recognized only by its first line.
 */
const FISH_SHEBANG_PATH = join(fixtureRoot, 'clean-fish',);

/**
 PowerShell script recognized only by its first line.
 */
const POWERSHELL_SHEBANG_PATH = join(fixtureRoot, 'clean-pwsh',);

await writeFile(FISH_SCRIPT_PATH, '#!/usr/bin/env fish\nrm -rf $d\n',);
await writeFile(POWERSHELL_SCRIPT_PATH, 'Remove-Item -Recurse $d\n',);
await writeFile(FISH_SHEBANG_PATH, '#!/usr/bin/env fish\nrm -rf $d\n',);
await writeFile(POWERSHELL_SHEBANG_PATH, '#!/usr/bin/env pwsh\nRemove-Item $d\n',);

//endregion Fixtures

//region Expectations

/**
 Reads the offending words a command's script files hold.

 @param command - command to read

 @returns offending words in order
 */
async function wordsOfCommand(command: string,): Promise<readonly string[]> {
  return (await findLiteralRmPathsInCommand({
    command,
    cwd: fixtureRoot,
  },))
    .map(function wordOf(finding,): string {
      return finding.word;
    },);
}

//endregion Expectations

await describe({
  name: '',
  children: [
    describe({
      name: 'script files of fish and PowerShell a command runs',
      children: [
        it({
          name: 'reads a fish script a path word names',
          fn: async function testPathWordFish() {
            expect(await wordsOfCommand('./deploy.fish',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'reads a PowerShell script a path word names',
          fn: async function testPathWordPowerShell() {
            expect(await wordsOfCommand('./cleanup.ps1',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'reads a fish script the fish program is handed',
          fn: async function testFishProgram() {
            expect(await wordsOfCommand('fish deploy.fish',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'reads a PowerShell script the pwsh program is handed',
          fn: async function testPowerShellProgram() {
            expect(await wordsOfCommand('pwsh -File cleanup.ps1',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'reads a fish script whose first line asks for fish',
          fn: async function testFishShebang() {
            expect(await wordsOfCommand('./clean-fish',),).toEqual(['$d',],);
          },
        },),
        it({
          name: 'reads a PowerShell script whose first line asks for pwsh',
          fn: async function testPowerShellShebang() {
            expect(await wordsOfCommand('./clean-pwsh',),).toEqual(['$d',],);
          },
        },),
      ],
    },),
  ],
},);
