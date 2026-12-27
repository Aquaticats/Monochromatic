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

/**
 Typographic single quote characters PowerShell 7.7.1 reads as an apostrophe, measured with `pwsh -NoProfile`.
 */
const TYPOGRAPHIC_SINGLE_QUOTES: readonly { readonly character: string; readonly name: string; }[] = [
  { character: '\u2018', name: 'left single quotation mark U+2018', },
  { character: '\u2019', name: 'right single quotation mark U+2019', },
  { character: '\u201A', name: 'single low-9 quotation mark U+201A', },
  { character: '\u201B', name: 'single high-reversed-9 quotation mark U+201B', },
];

/**
 Typographic double quote characters PowerShell 7.7.1 reads as a double quote, measured with `pwsh -NoProfile`.
 */
const TYPOGRAPHIC_DOUBLE_QUOTES: readonly { readonly character: string; readonly name: string; }[] = [
  { character: '\u201C', name: 'left double quotation mark U+201C', },
  { character: '\u201D', name: 'right double quotation mark U+201D', },
  { character: '\u201E', name: 'double low-9 quotation mark U+201E', },
];

/**
 Drives whose `Remove-Item` targets are variables, functions, aliases or environment entries, never files.
 */
const DRIVES_WITHOUT_FILES: readonly string[] = [
  'Alias:',
  'Env:',
  'Function:',
  'Variable:',
];

/**
 Home folder the literal deletion fixtures are judged against.
 */
const FIXTURE_HOME = '/fixture/homedir';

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
        it({
          name: 'refuses a deletion with the shortened -Rec switch',
          fn: async function testShortenedSwitchParameter(): Promise<void> {
            /**
             Deletion check result for a shortened switch parameter.
             */
            const result = await checkPowerShellCommand({
              command: 'Remove-Item -Rec $target',
              cwd: fixtureRoot,
            },);
            expect(result.violation?.kind,).toBe('literal-rm-path',);
          },
        },),
        it({
          name: 'allows a deletion whose shortened -Exc value parameter holds a variable',
          fn: async function testShortenedValueParameter(): Promise<void> {
            /**
             Deletion check result for a shortened value parameter.
             */
            const result = await checkPowerShellCommand({
              command: `Remove-Item -Exc $pattern ${FIXTURE_HOME}/temp/agent/scratch`,
              cwd: fixtureRoot,
              homeFolder: FIXTURE_HOME,
            },);
            expect(result.violation,).toBeUndefined();
          },
        },),
        it({
          name: 'leaves a command alone when a parameter is unknown',
          fn: async function testUnknownParameter(): Promise<void> {
            /**
             Deletion check result for an unknown parameter.
             */
            const result = await checkPowerShellCommand({
              command: 'Remove-Item -NoParameterLikeThis $target',
              cwd: fixtureRoot,
            },);
            expect(result.violation,).toBeUndefined();
          },
        },),
        ...[
          String.raw`C:\Users`,
          'c:/windows/',
          String.raw`'C:\Program Files'`,
          String.raw`'D:\Program Files (x86)'`,
          String.raw`C:\ProgramData`,
        ].map(function windowsFolderCase(folder,) {
          return it({
            name: `refuses to remove ${folder}, a folder of Windows itself`,
            fn: async function testFolderOfWindows(): Promise<void> {
              /**
               Deletion check result for a folder of Windows.
               */
              const result = await checkPowerShellCommand({
                command: `Remove-Item -Recurse ${folder}`,
                cwd: fixtureRoot,
              },);
              expect(result.violation?.kind,).toBe('literal-rm-path',);
            },
          },);
        },),
        ...[
          String.raw`C:\scratch`,
          String.raw`C:\Users\Public\scratch`,
          String.raw`C:\windows-old-copy`,
        ].map(function otherFolderCase(folder,) {
          return it({
            name: `allows removing ${folder}, which is not a folder of Windows itself`,
            fn: async function testOtherFolder(): Promise<void> {
              /**
               Deletion check result for a folder that only stands near one of Windows.
               */
              const result = await checkPowerShellCommand({
                command: `Remove-Item -Recurse ${folder}`,
                cwd: fixtureRoot,
              },);
              expect(result.violation,).toBeUndefined();
            },
          },);
        },),
        ...DRIVES_WITHOUT_FILES.map(function driveCase(drive,) {
          return it({
            name: `allows Remove-Item on the ${drive} drive`,
            fn: async function testDriveWithoutFiles(): Promise<void> {
              /**
               Deletion check result for a computed name on a drive without files.
               */
              const result = await checkPowerShellCommand({
                command: `Remove-Item ${drive}$name`,
                cwd: fixtureRoot,
              },);
              expect(result.violation,).toBeUndefined();
            },
          },);
        },),
        ...TYPOGRAPHIC_SINGLE_QUOTES.map(function singleQuoteCase({ character, name, },) {
          return it({
            name: `treats ${name} as a single quote`,
            fn: async function testTypographicSingleQuote(): Promise<void> {
              /**
               Read of a word wrapped in the typographic quote.
               */
              const read = readPowerShellCommands({
                source: `Write-Output ${character}$target${character}`,
              },);
              /**
               First command of the read.
               */
              const event = read.events.at(0,);
              expect(event?.kind === 'command' ? event.command.words[1]?.value : '',).toBe('$target',);
              expect(event?.kind === 'command' ? event.command.words[1]?.expands : true,).toBe(false,);
              /**
               Deletion check result for the literal target.
               */
              const result = await checkPowerShellCommand({
                command: `Remove-Item -Recurse ${character}$target${character}`,
                cwd: fixtureRoot,
              },);
              expect(result.violation,).toBeUndefined();
            },
          },);
        },),
        ...TYPOGRAPHIC_DOUBLE_QUOTES.map(function doubleQuoteCase({ character, name, },) {
          return it({
            name: `treats ${name} as a double quote`,
            fn: async function testTypographicDoubleQuote(): Promise<void> {
              /**
               Read of a word wrapped in the typographic quote.
               */
              const read = readPowerShellCommands({
                source: `Write-Output ${character}a $name b${character}`,
              },);
              /**
               First command of the read.
               */
              const event = read.events.at(0,);
              expect(event?.kind === 'command' ? event.command.words[1]?.value : '',).toBe('a $name b',);
              expect(event?.kind === 'command' ? event.command.words[1]?.expands : false,).toBe(true,);
              /**
               Deletion check result for the expanding target.
               */
              const result = await checkPowerShellCommand({
                command: `Remove-Item -Recurse ${character}$target${character}`,
                cwd: fixtureRoot,
              },);
              expect(result.violation?.kind,).toBe('literal-rm-path',);
            },
          },);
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
