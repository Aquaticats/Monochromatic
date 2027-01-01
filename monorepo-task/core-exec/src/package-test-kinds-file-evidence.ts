/**
 The kinds one run test file supplies to a package, by its language.

 @module
 */

import { posix, } from 'node:path';

import {
  namesEntry,
  startedBy,
  usesBuiltFile,
} from './package-test-kinds-command-evidence.ts';
import type { PackageNames, } from './package-test-kinds-imports.ts';
import type {
  PackageCommand,
  TestKind,
} from './package-test-kinds-needs.ts';
import type {
  PackageFolder,
  Repository,
} from './package-test-kinds-repository.ts';
import {
  rustFactsUseSpeedHelper,
  scriptUsesSpeedHelper,
} from './package-test-kinds-speed-helpers.ts';
import {
  testProgramOf,
  type TestProgram,
} from './package-test-kinds-test-programs.ts';

/**
 Modules that drive a browser.
 */
const BROWSER_MODULES: ReadonlySet<string> = new Set([
  '@monochromatic-dev/electron-infra-core/ts/wayland-test.ts',
  '@playwright/test',
  'playwright',
  'puppeteer',
],);

/**
 The browser program a test may start.
 */
const BROWSER_PROGRAM = 'agent-browser';

/**
 Endings of the test files a Playwright config runs.
 */
const BROWSER_TEST_ENDINGS: readonly string[] = [
  '.browser.test.ts',
  '.e2e.test.ts',
];

/**
 Words of a test file's name that say it gives large or hostile input.
 */
const HARD_INPUT_WORDS: readonly string[] = [
  'adversarial',
  'broken',
  'deep',
  'fuzz',
  'growth',
  'hostile',
  'huge',
  'large',
  'malformed',
];

/**
 One kind a package's tests supply, with the test file that supplies it.
 */
export type Supplied = {
  /**
   The kind.
   */
  readonly kind: TestKind;
  /**
   The command started, empty for every other kind.
   */
  readonly command: string;
  /**
   The test file.
   */
  readonly by: string;
};

/**
 What one run Rust file supplies. `CARGO_BIN_EXE_` and `cargo_bin` only compile into tests, so any compiled file may use
 them; a path to a built binary counts in a test file only.

 @param repository - the loaded repository

 @param commands - the package's commands

 @param path - the file

 @returns each kind it supplies

 @example
 ```ts
 suppliedByRust({ repository, commands, path });
 ```
 */
export function suppliedByRust({
  repository,
  commands,
  path,
}: {
  readonly repository: Repository;
  readonly commands: readonly PackageCommand[];
  readonly path: string;
},): readonly Supplied[] {
  /**
   The file's facts.
   */
  const facts = repository.rust
    .get(path,);
  if (facts === undefined) return [];
  /**
   Whether the file uses a shared speed-test helper.
   */
  const isSpeedTest = repository.testFiles
    .has(path,)
    && rustFactsUseSpeedHelper(facts,);
  return [
    ...commands
      .filter(function isStarted(command,): boolean {
        return facts.strings
          .includes(`CARGO_BIN_EXE_${command.name}`,)
          || facts.cargoBinaries
            .includes(command.name,)
          || (repository.testFiles
            .has(path,)
            && facts.startsCommands
            && facts.strings
              .some(function namesBuiltBinary(text,): boolean {
                return command.entries
                  .some(function isBinaryPath(binaryPath,): boolean {
                    return binaryPath.startsWith('target/',) && namesEntry({
                      literal: text,
                      entry: binaryPath,
                    },);
                  },);
              },));
      },)
      .flatMap(function started(command,): Supplied[] {
        return [
          {
            kind: 'starts-the-command',
            command: command.name,
            by: path,
          },
          {
            kind: 'uses-the-built-file',
            command: '',
            by: path,
          },
        ];
      },),
    ...(facts.generatesInputs
      ? [{
        kind: 'large-or-hostile-input',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
    ...(isSpeedTest
      ? [{
        kind: 'speed-test',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
  ];
}

/**
 Whether a script file's name, or a library it uses, says it gives large or hostile input.

 @param path - the test file

 @param program - its program

 @returns true when it does

 @example
 ```ts
 givesHardInput({ path: 'a/large-input.unit.test.ts', program });
 ```
 */
function givesHardInput({
  path,
  program,
}: {
  readonly path: string;
  readonly program: TestProgram;
},): boolean {
  return isHardInputName(path,)
    || program.specifiers
      .some(function isGenerator({ specifier, },): boolean {
        return specifier === 'fast-check';
      },);
}

/**
 Whether a file's name says it gives large or hostile input.

 @param path - a test file

 @returns true when a word of the name says so

 @example
 ```ts
 isHardInputName('tests/adversarial.rs'); // true
 ```
 */
export function isHardInputName(path: string,): boolean {
  /**
   The name in lower case.
   */
  const name = posix.basename(path,)
    .toLowerCase();
  return HARD_INPUT_WORDS.some(function says(word,): boolean {
    return name.includes(word,);
  },);
}

/**
 What one run script test, or driver, supplies.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param entry - the package

 @param commands - the package's commands

 @param path - the test file or driver

 @param isDriver - whether it is a driver

 @returns each kind it supplies

 @example
 ```ts
 suppliedByScript({ repository, names, entry, commands, path, isDriver: false });
 ```
 */
export function suppliedByScript({
  repository,
  names,
  entry,
  commands,
  path,
  isDriver,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly entry: PackageFolder;
  readonly commands: readonly PackageCommand[];
  readonly path: string;
  readonly isDriver: boolean;
},): readonly Supplied[] {
  /**
   The test with what it brings along.
   */
  const program = testProgramOf({
    repository,
    names,
    file: path,
    isDriver,
  },);
  /**
   Whether the test drives a browser.
   */
  const inBrowser = BROWSER_TEST_ENDINGS.some(function ends(ending,): boolean {
    return path.endsWith(ending,);
  },)
    || program.specifiers
      .some(function drivesBrowser({ specifier, },): boolean {
        return BROWSER_MODULES.has(specifier,);
      },)
    || (program.startsProcesses
      && program.testSide
        .some(function startsBrowser(file,): boolean {
          return repository.scripts
            .get(file,)
            ?.literals
            .includes(BROWSER_PROGRAM,)
            === true;
        },));
  return [
    ...startedBy({
      repository,
      commands,
      program,
    },)
      .map(function started(command,): Supplied {
        return {
          kind: 'starts-the-command',
          command,
          by: path,
        };
      },),
    ...(usesBuiltFile({
      repository,
      names,
      entry,
      program,
    },)
      ? [{
        kind: 'uses-the-built-file',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
    ...(inBrowser
      ? [{
        kind: 'runs-in-a-browser',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
    ...((!isDriver) && givesHardInput({
      path,
      program,
    },)
      ? [{
        kind: 'large-or-hostile-input',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
    ...(scriptUsesSpeedHelper({
      repository,
      program,
    },)
      ? [{
        kind: 'speed-test',
        command: '',
        by: path,
      } satisfies Supplied,]
      : []),
  ];
}
