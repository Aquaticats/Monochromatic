/**
 Tests for the PowerShell 7 reader and the shared checks over it.
 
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

import {
  checkPowerShellCommand,
  powerShellLiteralRmPathRefusal,
  readPowerShellCommands,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

//region Fixtures

/**
 Disposable folder holding script-file fixtures.
 */
const fixtureRoot = await mkdtemp(join(scratchRoot(), 'powershell-checks-',),);

/**
 Script holding a computed deletion.
 */
const VIOLATING_SCRIPT = join(fixtureRoot, 'deploy.ps1',);

await writeFile(VIOLATING_SCRIPT, 'Remove-Item -Recurse $target\n',);

//endregion Fixtures

await describe({
  name: 'PowerShell checks',
  children: [
    describe({
      name: readPowerShellCommands.name,
      children: [
        it({
          name: 'reads commands, loops and path assignments in order',
          fn: async function testReadsEvents(): Promise<void> {
            /**
             Events read from the source.
             */
            const read = readPowerShellCommands({
              source: '$env:PATH = \'/tools\'; while ($true) { pgrep -f build }',
            },);
            expect(read.unreadReasons,).toEqual([],);
            expect(read.events.map(function kindOf(event,): string {
              return event.kind;
            },),).toEqual([
              'path-assignment',
              'command',
            ],);
            expect(
              (read.events[1]?.kind === 'command') && read.events[1].command.insideLoop,
            ).toBe(true,);
          },
        },),
        it({
          name: 'keeps a here-string body as text and does not report it unread',
          fn: async function testHereString(): Promise<void> {
            /**
             Events read from a here-string assignment.
             */
            const read = readPowerShellCommands({
              source: "$text = @'\nRemove-Item -Recurse $target\n'@\nWrite-Output $text",
            },);
            expect(read.unreadReasons,).toEqual([],);
            expect(read.events.filter(function commandEvent(event,): boolean {
              return event.kind === 'command';
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'reports an unterminated quote as an unread reason',
          fn: async function testUnterminatedQuote(): Promise<void> {
            /**
             Events read from an unterminated string.
             */
            const read = readPowerShellCommands({ source: 'Remove-Item "$target', },);
            expect(read.unreadReasons.length,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: checkPowerShellCommand.name,
      children: [
        it({
          name: 'refuses bun test and a wait loop',
          fn: async function testBunAndWaitLoop(): Promise<void> {
            /**
             Bun test check result.
             */
            const bun = await checkPowerShellCommand({
              command: 'bun test',
              cwd: fixtureRoot,
            },);
            /**
             Wait-loop check result.
             */
            const wait = await checkPowerShellCommand({
              command: 'while ($true) { pgrep -f build }',
              cwd: fixtureRoot,
            },);
            expect(bun.violation?.kind,).toBe('bun-test',);
            expect(wait.violation?.kind,).toBe('process-name-wait',);
          },
        },),
        it({
          name: 'refuses a real-Git commit by literal path and by PATH assignment',
          fn: async function testRealGit(): Promise<void> {
            /**
             Literal path real-Git check result.
             */
            const literal = await checkPowerShellCommand({
              command: "& '/tools/git' commit -m x",
              cwd: fixtureRoot,
              realGitBasenames: ['git',],
              realGitDirectories: ['/tools',],
            },);
            /**
             PATH assignment real-Git check result.
             */
            const assigned = await checkPowerShellCommand({
              command: "$env:PATH = '/tools'; git commit -m x",
              cwd: fixtureRoot,
              realGitBasenames: ['git',],
              realGitDirectories: ['/tools',],
            },);
            /**
             Read-only probe result.
             */
            const status = await checkPowerShellCommand({
              command: "& '/tools/git' status --short",
              cwd: fixtureRoot,
              realGitBasenames: ['git',],
              realGitDirectories: ['/tools',],
            },);
            expect(literal.violation?.kind,).toBe('real-git-mutation',);
            expect(assigned.violation?.kind,).toBe('real-git-mutation',);
            expect(status.violation,).toBeUndefined();
          },
        },),
        it({
          name: 'refuses computed Remove-Item paths and allows literal and single-quoted paths',
          fn: async function testDeletions(): Promise<void> {
            /**
             Variable path check result.
             */
            const computed = await checkPowerShellCommand({
              command: 'Remove-Item -Path:$target -Recurse',
              cwd: fixtureRoot,
            },);
            /**
             Single-quoted path check result.
             */
            const singleQuoted = await checkPowerShellCommand({
              command: "Remove-Item -Recurse -Force '$target'",
              cwd: fixtureRoot,
            },);
            /**
             Windows drive-root check result.
             */
            const root = await checkPowerShellCommand({
              command: 'Remove-Item -Recurse C:\\',
              cwd: fixtureRoot,
            },);
            expect(computed.violation?.kind,).toBe('literal-rm-path',);
            expect(singleQuoted.violation,).toBeUndefined();
            expect(root.violation?.kind,).toBe('literal-rm-path',);
          },
        },),
        it({
          name: 'refuses a deletion inside a script file the command runs',
          fn: async function testScriptFile(): Promise<void> {
            /**
             Script file check result.
             */
            const result = await checkPowerShellCommand({
              command: './deploy.ps1',
              cwd: fixtureRoot,
            },);
            expect(result.violation?.kind,).toBe('literal-rm-path',);
            if ((result.violation !== undefined) && (result.violation.kind === 'literal-rm-path')) {
              expect(result.violation.findings[0]?.file,).toBe(VIOLATING_SCRIPT,);
            }
          },
        },),
        it({
          name: 'keeps unread reasons for a computed command name',
          fn: async function testComputedCommand(): Promise<void> {
            /**
             Computed command check result.
             */
            const result = await checkPowerShellCommand({
              command: '& $command commit -m x',
              cwd: fixtureRoot,
            },);
            expect(result.violation,).toBeUndefined();
            expect(result.unreadReasons.length,).toBeGreaterThan(0,);
          },
        },),
      ],
    },),
    describe({
      name: powerShellLiteralRmPathRefusal.name,
      children: [
        it({
          name: 'names the offending word and the PowerShell example',
          fn: async function testRefusalText(): Promise<void> {
            /**
             Refusal text for one computed finding.
             */
            const text = powerShellLiteralRmPathRefusal({
              findings: [{
                command: 'Remove-Item $target',
                word: '$target',
                check: 'shell-computes-the-path',
              },],
            },);
            expect(text,).toContain('$target',);
            expect(text,).toContain('Remove-Item -Recurse',);
          },
        },),
      ],
    },),
  ],
},);
