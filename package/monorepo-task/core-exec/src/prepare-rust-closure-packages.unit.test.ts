/**
 Controls of the Rust closure preparation program with injected commands, a disposable checkout and no network,
 toolchain installation or real compiler run.

 The tests show the commands each of the five package folders receives, that another folder receives none and is named
 in a line, and that a failed command ends the program with that command's status.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  copyFile,
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  readPreparationNeeds,
  readRepositoryPins,
  runPreparationProgram,
  type PreparationCommand,
  type PreparationCommandAnswer,
  type PreparationCommandRunner,
} from '../dist/final/node/rust-closure-preparation.mjs';

//region The fixture checkout and stand-in commands

/**
 The repository root, because a test file runs from its package folder.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The pins of this repository's lock, so test expectations name no version typed here.
 */
const repositoryPins = await readRepositoryPins({ repoRoot: repositoryRoot, },);

/**
 Outcome a stand-in command returns when it does nothing.
 */
const SUCCESS: PreparationCommandAnswer = { status: 0, stdout: '', stderr: '', };

/**
 Exit status a shell reports for a program it cannot find.
 */
const COMMAND_NOT_FOUND_STATUS = 127;

/**
 Fixture checkout with the package manifests copied from the repository.
 */
type Fixture = {
  readonly root: string;
  readonly pathValue: string;
};

/**
 Package folders under test, each copied into the fixture checkout.
 */
const FIXTURE_FOLDERS = [
  'package/ide/app',
  'package/terminal/app',
  'package/windows-firewall/cli',
  'package/windows-firewall/core-rust',
  'package/windows-firewall/windows-service',
  'package/file-manager/app',
] as const;

/**
 Builds a disposable checkout holding the lock and the package prerequisite manifests.

 @param root - Existing disposable directory

 @returns The fixture paths

 @example
 ```ts
 const fixture = await buildFixture(directory.path);
 ```
 */
async function buildFixture(root: string,): Promise<Fixture> {
  /**
   This repository's lock text.
   */
  const lockText = await readFile(
    join(
      repositoryRoot,
      'chromapm.lock.json',
    ),
    'utf8',
  );
  await writeFile(
    join(
      root,
      'chromapm.lock.json',
    ),
    lockText,
    'utf8',
  );
  for (const folder of FIXTURE_FOLDERS) {
    /**
     Fixture package folder.
     */
    const destination = join(
      root,
      folder,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each package folder needs its own manifest copied before the test starts
    await mkdir(
      destination,
      { recursive: true, },
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each package folder needs its own manifest copied before the test starts
    await copyFile(
      join(
        repositoryRoot,
        folder,
        'monochromatic-lint.prerequisites.jsonc',
      ),
      join(
        destination,
        'monochromatic-lint.prerequisites.jsonc',
      ),
    );
  }
  /**
   Fixture IDE package folder.
   */
  const ideFolder = join(
    root,
    'package/ide/app',
  );
  await copyFile(
    join(
      repositoryRoot,
      'package/ide/app/Cargo.toml',
    ),
    join(
      ideFolder,
      'Cargo.toml',
    ),
  );
  return {
    root,
    pathValue: [
      '/usr/bin',
      '/bin',
    ].join(delimiter,),
  };
}

/**
 Creates a runner that records every command, writes a placeholder file for `cc`, reports the locked Zig version for a
 `zig version` command and reports `zig` missing when asked to.

 @param request - The command list to fill, the Zig version to print and optional overrides

 @returns The injected runner

 @example
 ```ts
 const run = recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, });
 ```
 */
function recordingRunner({
  commands,
  zigVersion,
  failsWhen,
  zigMissing = false,
}: {
  readonly commands: PreparationCommand[];
  readonly zigVersion: string;
  readonly failsWhen?: (command: PreparationCommand,) => boolean;
  readonly zigMissing?: boolean;
}): PreparationCommandRunner {
  return async function run(command: PreparationCommand,): Promise<PreparationCommandAnswer> {
    commands.push(command,);
    if ((command.file === 'zig') && zigMissing) {
      return { status: COMMAND_NOT_FOUND_STATUS, stdout: '', stderr: '', };
    }
    if (failsWhen?.(command,) === true) {
      return { status: 9, stdout: '', stderr: 'stand-in command failure', };
    }
    if (command.file === 'cc') {
      /**
       Index of the compiler's output flag.
       */
      const outputFlag = command.args.indexOf('-o',);
      /**
       Output path after `-o`.
       */
      const outputPath = command.args[outputFlag + 1];
      if (outputPath === undefined) throw new Error('cc command has no output path',);
      await writeFile(
        outputPath,
        '',
      );
      return SUCCESS;
    }
    if ((command.file === 'zig') && (command.args[0] === 'version')) {
      return { status: 0, stdout: `${zigVersion}\n`, stderr: '', };
    }
    return SUCCESS;
  };
}

/**
 Reads the `grammars` list of a manifest text, refusing a shape the build script would refuse.

 @param manifestText - IDE runtime manifest JSON

 @returns The grammar file names it lists
 */
function grammarFilesOf(manifestText: string,): readonly string[] {
  /**
   Parsed manifest value.
   */
  const parsed: unknown = JSON.parse(manifestText,);
  if ((typeof parsed) !== 'object') throw new Error('manifest is not an object',);
  if (parsed === null) throw new Error('manifest is null',);
  if (!('grammars' in parsed)) throw new Error('manifest has no grammars',);
  /**
   Raw grammar list value.
   */
  const { grammars, } = parsed;
  if (!Array.isArray(grammars,)) throw new Error('manifest grammars is not a list',);
  /**
   Validated grammar file names.
   */
  const names: string[] = [];
  for (const entry of grammars) {
    if ((typeof entry) !== 'string') throw new Error('manifest grammar is not a string',);
    names.push(entry,);
  }
  return names;
}

/**
 Runs one folder's preparation through the program entry with collected output.

 @param request - Fixture, folder, command runner, clock and optional `GITHUB_ACTIONS` value

 @returns Output lines, error lines and the folder's exit status

 @example
 ```ts
 const prepared = await prepareOne({ fixture, folder: 'package/ide/app', run, now: fixedNow, });
 ```
 */
async function prepareOne({
  fixture,
  folder,
  run,
  now,
  githubActions,
}: {
  readonly fixture: Fixture;
  readonly folder: string;
  readonly run: PreparationCommandRunner;
  readonly now?: () => number;
  readonly githubActions?: string;
}): Promise<{
  readonly status: number;
  readonly lines: readonly string[];
  readonly errors: readonly string[];
}> {
  /**
   Standard output lines.
   */
  const lines: string[] = [];
  /**
   Standard error lines.
   */
  const errors: string[] = [];
  /**
   The program's exit status.
   */
  const status = await runPreparationProgram({
    folders: [folder,],
    repoRoot: fixture.root,
    environment: {
      PATH: fixture.pathValue,
      ...(githubActions === undefined ? {} : { GITHUB_ACTIONS: githubActions, }),
    },
    run,
    ...(now === undefined ? {} : { now, }),
    say: function recordLine(line: string,) {
      lines.push(line,);
    },
    sayError: function recordError(line: string,) {
      errors.push(line,);
    },
  },);
  return { status, lines, errors, };
}

//endregion The fixture checkout and stand-in commands

//region Each of the five folders

await describe({
  name: 'prepareRustClosurePackages',
  children: [
    ...([undefined, 'false',] as const).map(function nonRunnerCase(githubActions,) {
      return it({
        name: `writes no IDE placeholder artifacts and ends red with the runtime and notices tasks when GITHUB_ACTIONS is ${githubActions === undefined ? 'unset' : `'${githubActions}'`}`,
        fn: async function refusesIdePlaceholdersOffRunner() {
          await using directory = await usingTempDirectory({ prefix: 'rust-closure-ide-off-runner-', },);
          /**
           Fixture checkout.
           */
          const fixture = await buildFixture(directory.path,);
          /**
           Recorded commands.
           */
          const commands: PreparationCommand[] = [];
          /**
           Failure outcome of the program entry.
           */
          const prepared = await prepareOne({
            fixture,
            folder: 'package/ide/app',
            run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
            ...(githubActions === undefined ? {} : { githubActions, }),
          },);
          expect(prepared.status,).toBe(1,);
          expect(commands,).toEqual([],);
          expect(prepared.errors[0],).toContain('runtime');
          expect(prepared.errors[0],).toContain('notices');
          expect(prepared.errors[0],).toContain('//package/ide/app:runtime');
          expect(prepared.errors[0],).toContain('//package/ide/app:notices');
          expect(prepared.errors[0],).toContain('GITHUB_ACTIONS');
          expect(prepared.lines,).toEqual([],);
          expect(await stat(join(fixture.root, 'package/ide/app/target',), { throwIfNoEntry: false, },),).toBeUndefined();
        },
      },);
    },),
    it({
      name: 'writes the placeholder IDE runtime and crate-license artifacts on a GitHub runner after compiling the shared object with cc',
      fn: async function preparesIdeRuntime() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-ide-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Prepared result.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/ide/app',
          run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
          githubActions: 'true',
          now: function fixedNow(): number {
            return 1_000;
          },
        },);
        expect(prepared.status,).toBe(0,);
        expect(commands,).toHaveLength(1,);
        expect(commands[0]?.file,).toBe('cc',);
        expect(commands[0]?.cwd,).toBe(join(fixture.root, 'package/ide/app',),);
        expect(commands[0]?.input,).toContain('monochromatic_closure_check_placeholder',);
        /**
         Runtime directory the build script embeds.
         */
        const runtimeDirectory = join(fixture.root, 'package/ide/app/target/debug/runtime',);
        /**
         Manifest text.
         */
        const manifestText = await readFile(join(runtimeDirectory, 'manifest.json',), 'utf8',);
        /**
         Grammar file names the manifest lists.
         */
        const grammars = grammarFilesOf(manifestText,);
        expect(grammars,).toHaveLength(1,);
        /**
         The listed grammar file name.
         */
        const [grammarFile,] = grammars;
        if (grammarFile === undefined) throw new Error('manifest lists no grammar',);
        expect(grammarFile.endsWith('.so',),).toBe(true,);
        expect(commands[0]?.args.at(-1,),).toBe(join(runtimeDirectory, 'grammars', grammarFile,),);
        expect((await stat(join(runtimeDirectory, 'grammars', grammarFile,),)).isFile(),).toBe(true,);
        expect((await readFile(join(runtimeDirectory, 'Helix-LICENSE',), 'utf8',)).length,).toBeGreaterThan(0,);
        expect((await stat(join(runtimeDirectory, 'queries',),)).isDirectory(),).toBe(true,);
        expect((await readFile(join(
          runtimeDirectory,
          'licenses',
          grammarFile.slice(
            0,
            -'.so'.length,
          ),
          'LICENSE',
        ), 'utf8',)).length,).toBeGreaterThan(0,);
        /**
         Crate license list text.
         */
        const crateLicensesText = await readFile(join(fixture.root, 'package/ide/app/target/crate-licenses.json',), 'utf8',);
        expect(JSON.parse(crateLicensesText,),).toEqual({ licenses: [], },);
        expect(prepared.lines,).toHaveLength(1,);
        expect(prepared.lines[0],).toContain('package/ide/app');
        expect(prepared.lines[0],).toContain(' s)');
      },
    },),
    it({
      name: 'checks the locked Zig on PATH, fetches the terminal package Cargo dependencies first, then runs its Ghostty fetch',
      fn: async function preparesTerminal() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-terminal-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Prepared result.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/terminal/app',
          run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
        },);
        expect(prepared.status,).toBe(0,);
        expect(commands.map(function commandWords(command,) {
          return [command.file, ...command.args,];
        },),).toEqual([
          [
            'zig',
            'version',
          ],
          [
            'cargo',
            'fetch',
            '--locked',
            '--manifest-path',
            'package/terminal/app/Cargo.toml',
          ],
          [
            'node',
            'bin/fetch-ghostty-offline-inputs.ts',
          ],
        ],);
        expect(commands[0]?.cwd,).toBe(fixture.root,);
        expect(commands[0]?.env?.PATH,).toBe(fixture.pathValue,);
        expect(commands[1]?.cwd,).toBe(fixture.root,);
        expect(commands[2]?.cwd,).toBe(join(fixture.root, 'package/terminal/app',),);
        expect(commands[2]?.env?.PATH,).toBe(fixture.pathValue,);
        expect(prepared.lines[0],).toContain('found Zig',);
        expect(prepared.lines[0],).toContain('package/terminal/app');
      },
    },),
    ...(['package/windows-firewall/cli', 'package/windows-firewall/core-rust', 'package/windows-firewall/windows-service'] as const)
      .map(function windowFolderCase(folder,) {
        return it({
          name: `adds the Rust target ${folder} names to the lock's toolchain`,
          fn: async function preparesRustTarget() {
            await using directory = await usingTempDirectory({ prefix: 'rust-closure-windows-', },);
            /**
             Fixture checkout.
             */
            const fixture = await buildFixture(directory.path,);
            /**
             Target named by the package's own prerequisite manifest.
             */
            const needs = await readPreparationNeeds(join(repositoryRoot, folder,),);
            if (needs.rustTarget === undefined) throw new Error(`${folder} names no rust-target`,);
            /**
             Recorded commands.
             */
            const commands: PreparationCommand[] = [];
            /**
             Prepared result.
             */
            const prepared = await prepareOne({
              fixture,
              folder,
              run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
            },);
            expect(prepared.status,).toBe(0,);
            expect(commands,).toHaveLength(1,);
            expect(commands[0]?.file,).toBe('rustup',);
            expect(commands[0]?.args,).toEqual([
              'target',
              'add',
              needs.rustTarget,
              '--toolchain',
              repositoryPins.rustToolchain,
            ],);
            expect(commands[0]?.cwd,).toBe(fixture.root,);
            expect(prepared.lines[0],).toContain(folder);
          },
        },);
      },),
  ],
},);

//endregion Each of the five folders

//region Folders with nothing to prepare and failing commands

await describe({
  name: 'folders with nothing to prepare and failing commands',
  children: [
    it({
      name: 'runs no command for another folder and says nothing was prepared for it',
      fn: async function leavesOtherFolderAlone() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-other-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Prepared result.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/file-manager/app',
          run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
        },);
        expect(prepared.status,).toBe(0,);
        expect(commands,).toEqual([],);
        expect(prepared.lines,).toHaveLength(1,);
        expect(prepared.lines[0],).toContain('nothing to prepare for package/file-manager/app');
      },
    },),
    it({
      name: 'says how to install Zig and runs no later command when zig is not on PATH',
      fn: async function refusesMissingZig() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-zig-missing-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Failure outcome of the program entry.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/terminal/app',
          run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, zigMissing: true, },),
        },);
        expect(prepared.status,).toBe(1,);
        expect(commands.map(function commandFile(command,) {
          return command.file;
        },),).toEqual(['zig',],);
        expect(prepared.errors[0],).toContain('zig is not on PATH');
        expect(prepared.errors[0],).toContain('repo-tools-setup');
        expect(prepared.errors[0],).toContain('//:chromapm.install');
        expect(prepared.lines,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a zig on PATH whose version differs from the lock and runs no later command',
      fn: async function refusesWrongZigVersion() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-zig-version-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         A version other than the one the lock pins, used as the boundary input.
         */
        const otherVersion = '0.0.0-not-locked';
        /**
         Failure outcome of the program entry.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/terminal/app',
          run: recordingRunner({ commands, zigVersion: otherVersion, },),
        },);
        expect(prepared.status,).toBe(1,);
        expect(commands.map(function commandFile(command,) {
          return command.file;
        },),).toEqual(['zig',],);
        expect(prepared.errors[0],).toContain(otherVersion);
        expect(prepared.errors[0],).toContain(repositoryPins.zigVersion);
        expect(prepared.lines,).toEqual([],);
      },
    },),
    it({
      name: 'refuses a Rust target the lock does not list and runs no command',
      fn: async function refusesUnlistedTarget() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-target-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         A target triple absent from this repository's lock, used as the boundary input.
         */
        const unlistedTarget = 'riscv64gc-unknown-linux-gnu';
        await writeFile(
          join(fixture.root, 'package/windows-firewall/cli/monochromatic-lint.prerequisites.jsonc',),
          `${JSON.stringify({ 'rust-target': unlistedTarget, },)}\n`,
          'utf8',
        );
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Failure outcome of the program entry.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/windows-firewall/cli',
          run: recordingRunner({ commands, zigVersion: repositoryPins.zigVersion, },),
        },);
        expect(prepared.status,).toBe(1,);
        expect(commands,).toEqual([],);
        expect(prepared.errors[0],).toContain(unlistedTarget);
        expect(prepared.errors[0],).toContain('rustTargets');
      },
    },),
    it({
      name: 'ends red with the failed command status and runs no later command',
      fn: async function endsRedOnFailure() {
        await using directory = await usingTempDirectory({ prefix: 'rust-closure-failure-', },);
        /**
         Fixture checkout.
         */
        const fixture = await buildFixture(directory.path,);
        /**
         Recorded commands.
         */
        const commands: PreparationCommand[] = [];
        /**
         Failure outcome of the program entry.
         */
        const prepared = await prepareOne({
          fixture,
          folder: 'package/terminal/app',
          run: recordingRunner({
            commands,
            zigVersion: repositoryPins.zigVersion,
            failsWhen: function failsOnCargoFetch(command,) {
              return command.file === 'cargo';
            },
          },),
        },);
        expect(prepared.status,).toBe(9,);
        expect(commands.map(function commandFile(command,) {
          return command.file;
        },),).toEqual([
          'zig',
          'cargo',
        ],);
        expect(prepared.errors,).toHaveLength(1,);
        expect(prepared.errors[0],).toContain('preparing package/terminal/app failed');
        expect(prepared.errors[0],).toContain('status 9');
        expect(prepared.lines,).toEqual([],);
      },
    },),
  ],
},);

//endregion Folders with nothing to prepare and failing commands
