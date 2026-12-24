/**
 Which kinds of tests a package's run test files supply.

 The evidence is what a test does, as far as it can be read without running it: a comment satisfies nothing. What this
 cannot see is whether the program a test starts is reached at run time, or whether it asserts anything.

 @module
 */

import { posix, } from 'node:path';

import {
  commandsOf,
  type PackageCommand,
  type TestKind,
} from './package-test-kinds-needs.ts';
import {
  importedPathOf,
  type PackageFolder,
  type PackageNames,
  type Repository,
} from './package-test-kinds-repository.ts';
import { namedPathsOf, } from './package-test-kinds-tasks.ts';
import {
  isScript,
  packageFolderOf,
} from './package-test-kinds-test-files.ts';

//region Constants

/**
 Sidecar packages whose tests drive their sibling's program or built file.
 */
const DRIVING_SIDECARS: readonly string[] = [
  'container-tests',
  'e2e',
];

/**
 Sidecar packages whose whole work is large or hostile input.
 */
const INPUT_SIDECARS: readonly string[] = [
  'conformance',
  'fuzz',
];

/**
 Modules that start a process.
 */
const PROCESS_MODULES: ReadonlySet<string> = new Set([
  'child_process',
  'execa',
  'nano-spawn',
  'node:child_process',
  'tinyexec',
],);

/**
 How the names of the functions that start a process begin, for a test that imports one through its own package.
 */
const PROCESS_STARTERS: readonly string[] = [
  'execFile',
  'runHookCommand',
  'spawn',
];

/**
 The function that starts a committed Claude Code hook as its manifest does, and so starts the built file users get.
 */
const MANIFEST_RUNNER = 'runAsTheManifestDoes';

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
  'depth',
  'fuzz',
  'growth',
  'hostile',
  'huge',
  'large',
  'malformed',
  'propert',
];

/**
 Entry names too common to name a command by themselves, so their folder has to be named with them.
 */
const COMMON_ENTRY_NAMES: ReadonlySet<string> = new Set([
  'index',
  'main',
],);

/**
 Words in a file's path that make it part of the tests rather than of the package's own code.
 */
const TEST_SIDE_WORDS: readonly string[] = [
  'fixture',
  'harness',
  'stand-in',
  'test',
];

//endregion Constants

//region Shapes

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
 One run test file with what it brings along.
 */
type TestProgram = {
  /**
   The test file.
   */
  readonly file: string;
  /**
   The package whose entry it may name: its own.
   */
  readonly testSide: readonly string[];
  /**
   Every module specifier it and what it imports name.
   */
  readonly specifiers: readonly {
    readonly from: string;
    readonly specifier: string;
  }[];
  /**
   Whether something it imports can start a process.
   */
  readonly startsProcesses: boolean;
};

//endregion Shapes

//region Following one test file

/**
 What the file one specifier names imports.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param importer - the file that names the specifier

 @param specifier - the specifier

 @returns each specifier of the named file, with that file

 @example
 ```ts
 importsOfImported({ repository, names, importer, specifier: './helper.ts' });
 ```
 */
function importsOfImported({
  repository,
  names,
  importer,
  specifier,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly importer: string;
  readonly specifier: string;
},): {
  from: string;
  specifier: string;
}[] {
  /**
   The named file.
   */
  const helper = importedPathOf({
    specifier,
    importer,
    paths: repository.paths,
    names,
    packages: repository.packages,
  },);
  return (repository.scripts
    .get(helper,)
    ?.imports ?? []).map(function named(inner,): {
      from: string;
      specifier: string;
    } {
      return {
        from: helper,
        specifier: inner,
      };
    },);
}

/**
 A run test file, or a script a test task runs, with the test-side files it imports and every specifier those and the
 workspace helpers name.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param file - the test file or driver

 @param isDriver - whether it is a script a test task runs rather than a test file

 @returns the program

 @example
 ```ts
 testProgramOf({ repository, names, file });
 ```
 */
function testProgramOf({
  repository,
  names,
  file,
  isDriver,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly file: string;
  readonly isDriver: boolean;
},): TestProgram {
  /**
   The package the test belongs to.
   */
  const own = packageFolderOf(file,);
  /**
   The test-side files of the package found so far and the specifiers read.
   */
  const state = {
    testSide: new Set([file,],),
    specifiers: [] as {
      from: string;
      specifier: string;
    }[],
    queue: [file,],
  };
  while (state.queue
    .length > 0) {
    /**
     The next file.
     */
    const path = state.queue
      .pop() ?? '';
    for (const specifier of repository.scripts
      .get(path,)
      ?.imports ?? []) {
      state.specifiers
        .push({
          from: path,
          specifier,
        },);
      /**
       The file it names.
       */
      const imported = importedPathOf({
        specifier,
        importer: path,
        paths: repository.paths,
        names,
        packages: repository.packages,
      },);
      // A driver is a script a test task runs, so all it imports by path is part of the test.
      if ((imported !== '') && (!state.testSide
        .has(imported,))
        && (isDriver
          ? specifier.startsWith('.',)
          : (packageFolderOf(imported,) === own) && TEST_SIDE_WORDS.some(function isTestSide(word,): boolean {
            return imported.slice(own.length,)
              .includes(word,);
          },))) {
        state.testSide
          .add(imported,);
        state.queue
          .push(imported,);
      }
    }
  }
  /**
   What the modules those files import go on to import, through the re-exports of an index too: two steps, the test
   harness aside. A test often starts its program through a helper of this package or of another.
   */
  const helperSpecifiers = [
    ...state.specifiers,
  ].flatMap(function fromHelper({ from, specifier, },): {
    from: string;
    specifier: string;
  }[] {
    if (specifier.startsWith('@monochromatic-dev/test-harness-',)) return [];
    /**
     The helper's file and what it imports.
     */
    const first = importsOfImported({
      repository,
      names,
      importer: from,
      specifier,
    },);
    return [
      ...first,
      ...first.flatMap(function furtherBeside(found,): {
        from: string;
        specifier: string;
      }[] {
        return found.specifier
          .startsWith('.',)
          ? importsOfImported({
            repository,
            names,
            importer: found.from,
            specifier: found.specifier,
          },)
          : [];
      },),
    ];
  },);
  return {
    file,
    testSide: [...state.testSide,],
    specifiers: state.specifiers,
    startsProcesses: [
      ...state.specifiers,
      ...helperSpecifiers,
    ].some(function isProcessModule({ specifier, },): boolean {
      return PROCESS_MODULES.has(specifier,);
    },) || [...state.testSide,].some(function namesStarter(path,): boolean {
      return [...(repository.scripts
        .get(path,)
        ?.identifiers ?? []),].some(function isStarter(name,): boolean {
          return PROCESS_STARTERS.some(function begins(start,): boolean {
            return name.startsWith(start,);
          },);
        },);
    },),
  };
}

//endregion Following one test file

//region Reading the evidence

/**
 Whether a string literal names a command's entry file.

 @param literal - the literal

 @param entry - the entry's path from the package folder

 @returns true when the literal ends in the file's name, with its folder when the name is a common one

 @example
 ```ts
 namesEntry({ literal: '../dist/final/node/index.mjs', entry: 'dist/final/node/index.mjs' }); // true
 ```
 */
function namesEntry({
  literal,
  entry,
}: {
  readonly literal: string;
  readonly entry: string;
},): boolean {
  // An absolute path stands for a made-up file unless it is where a container mounts the package.
  if (literal.includes(' ',) || literal.includes('\n',)
    || (literal.startsWith('/',) && (!literal.startsWith('/package/',)))) return false;
  /**
   The entry's file name.
   */
  const name = posix.basename(entry,);
  /**
   The part a literal has to end with. A built binary's bare name is also its command's name, which help texts and
   process searches spell, so it counts only with the folder cargo builds it into.
   */
  const ending = (entry.startsWith('target/',) || COMMON_ENTRY_NAMES.has(posix.basename(
      entry,
      posix.extname(entry,),
    ),))
    ? posix.join(
      posix.basename(posix.dirname(entry,),),
      name,
    )
    : name;
  return (literal === ending) || literal.endsWith(`/${ending}`,);
}

/**
 Whether a path or literal points into a package's built output.

 @param path - a path from the package folder, or a literal

 @returns true when it stands under `dist/` or `bundle/`

 @example
 ```ts
 isBuiltPath('dist/final/node/index.mjs'); // true
 ```
 */
function isBuiltPath(path: string,): boolean {
  return ['dist', 'bundle',].some(function holds(folder,): boolean {
    return path.startsWith(`${folder}/`,) || path.includes(`/${folder}/`,);
  },);
}

/**
 Whether a test program uses the built file a package's users get: it imports or names a built path of the package, or
 the source file the manifest ships, starts the committed bundle as its manifest does, or imports the package by name.

 @param repository - the loaded repository

 @param names - each workspace package's folder

 @param entry - the package

 @param program - the test program

 @returns true when it does

 @example
 ```ts
 usesBuiltFile({ repository, names, entry, program });
 ```
 */
function usesBuiltFile({
  repository,
  names,
  entry,
  program,
}: {
  readonly repository: Repository;
  readonly names: PackageNames;
  readonly entry: PackageFolder;
  readonly program: TestProgram;
},): boolean {
  /**
   The source files the manifest ships as they are: a Pi extension or the package's own export that is tracked.
   */
  const shipped = new Set([
    ...(entry.node
      ?.piExtensions ?? []),
    ...(entry.node
      ?.exports['.'] ?? []),
  ].map(function inFolder(path,): string {
    return posix.join(
      entry.folder,
      path,
    );
  },),);
  return program.specifiers
    .some(function importsBuilt({ from, specifier, },): boolean {
      if (specifier === entry.node
        ?.name) return Object.values(entry.node
        .exports,)
        .flat()
        .some(isBuiltPath,);
      if (specifier.startsWith('.',)) {
        /**
         The path as written, resolved.
         */
        const written = posix.join(
          posix.dirname(from,),
          specifier,
        );
        if (written.startsWith(`${entry.folder}/`,) && isBuiltPath(written.slice(entry.folder
          .length + 1,),)) return true;
      }
      return shipped.has(importedPathOf({
        specifier,
        importer: from,
        paths: repository.paths,
        names,
        packages: repository.packages,
      },),);
    },)
    || program.testSide
      .some(function namesBuilt(path,): boolean {
        /**
         The file's facts.
         */
        const facts = repository.scripts
          .get(path,);
        return (facts?.identifiers
          .has(MANIFEST_RUNNER,) === true)
          || (facts?.literals
            .some(isBuiltPath,) === true);
      },);
}

/**
 The commands a test program starts.

 @param repository - the loaded repository

 @param commands - the package's commands

 @param program - the test program

 @returns the names of the commands it starts

 @example
 ```ts
 startedBy({ repository, commands, program });
 ```
 */
function startedBy({
  repository,
  commands,
  program,
}: {
  readonly repository: Repository;
  readonly commands: readonly PackageCommand[];
  readonly program: TestProgram;
},): readonly string[] {
  /**
   The facts of the test-side files.
   */
  const facts = program.testSide
    .flatMap(function factsOf(path,) {
      /**
       The file's facts.
       */
      const found = repository.scripts
        .get(path,);
      return found === undefined ? [] : [found,];
    },);
  /**
   Whether it starts a committed bundle as the manifest does, which starts every command of that bundle.
   */
  const runsManifest = facts.some(function calls(one,): boolean {
    return one.identifiers
      .has(MANIFEST_RUNNER,);
  },);
  if ((!program.startsProcesses) && (!runsManifest)) return [];
  /**
   Whether it builds a script's file name from a command's name.
   */
  const buildsFileNames = facts.some(function builds(one,): boolean {
    return one.buildsFileNames;
  },);
  return commands
    .filter(function isStarted(command,): boolean {
      return (program.startsProcesses && buildsFileNames && facts.some(function namesCommand(one,): boolean {
        return one.literals
          .includes(command.name,);
      },)) || command.entries
        .some(function isNamed(path,): boolean {
          return (runsManifest && isBuiltPath(path,))
            || (program.startsProcesses && facts.some(function names(one,): boolean {
              return one.literals
                .some(function namesPath(literal,): boolean {
                  return namesEntry({
                    literal,
                    entry: path,
                  },);
                },);
            },));
        },);
    },)
    .map(function nameOf(command,): string {
      return command.name;
    },);
}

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
function suppliedByRust({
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
  return [
    ...commands
      .filter(function isStarted(command,): boolean {
        return facts.strings
          .includes(`CARGO_BIN_EXE_${command.name}`,) || facts.cargoBinaries
          .includes(command.name,)
          || (repository.testFiles
            .has(path,) && facts.startsCommands && facts.strings
            .some(function namesBuiltBinary(text,): boolean {
              return command.entries
                .some(function isBinaryPath(path,): boolean {
                  return path.startsWith('target/',) && namesEntry({
                    literal: text,
                    entry: path,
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
  return isHardInputName(path,) || program.specifiers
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
function suppliedByScript({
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
  },) || program.specifiers
    .some(function drivesBrowser({ specifier, },): boolean {
      return BROWSER_MODULES.has(specifier,);
    },) || (program.startsProcesses && program.testSide
    .some(function startsBrowser(file,): boolean {
      return repository.scripts
        .get(file,)
        ?.literals
        .includes(BROWSER_PROGRAM,) === true;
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
  ];
}

/**
 What a package's run test files, and those of its sidecars, supply.

 @param repository - the loaded repository

 @param run - the task by run file

 @param entry - the package

 @param names - each workspace package's folder

 @returns every kind supplied, with the file that supplies it

 @example
 ```ts
 suppliedTo({ repository, run, entry });
 ```
 */
export function suppliedTo({
  repository,
  run,
  entry,
  names,
}: {
  readonly repository: Repository;
  readonly run: ReadonlyMap<string, string>;
  readonly entry: PackageFolder;
  readonly names: PackageNames;
},): readonly Supplied[] {
  /**
   The run test files of the package and of a sidecar.

   @param folder - the package or sidecar

   @returns its run test files

   @example
   ```ts
   runIn('package/a/b');
   ```
   */
  function runIn(folder: string,): readonly string[] {
    return (repository.packages
      .get(folder,)
      ?.files ?? []).filter(function isRunTest(path,): boolean {
        return run.has(path,) && repository.testFiles
          .has(path,);
      },);
  }
  /**
   The package's own run test files.
   */
  const own = runIn(entry.folder,);
  /**
   Those of the sidecars that drive it.
   */
  const driving = DRIVING_SIDECARS.flatMap(function ofSidecar(kind,): readonly string[] {
    return runIn(`${entry.folder}.${kind}`,);
  },);
  /**
   What the statement says gives large or hostile input, when every file it names is run.
   */
  const stated = entry.statement
    .largeOrHostileInputTests
    .map(function inFolder(path,): string {
      return posix.join(
        entry.folder,
        path,
      );
    },);
  /**
   The package's own folder and those of the sidecars that drive it.
   */
  const driven = [
    entry.folder,
    ...DRIVING_SIDECARS.map(function sidecarFolder(kind,): string {
      return `${entry.folder}.${kind}`;
    },),
  ];
  /**
   The package's commands, read once.
   */
  const commands = commandsOf(entry,);
  /**
   The scripts the test tasks of those folders run, which are not test files themselves.
   */
  const drivers = repository.targets
    .filter(function isTestTask(target,): boolean {
      return driven.includes(target.folder,) && target.name
        .split('.',)
        .flatMap(function words(part,): string[] {
          return part.split('_',);
        },)
        .includes('test',);
    },)
    .flatMap(function scriptsOf(target,): readonly string[] {
      return namedPathsOf({ target, },)
        .filter(function isDriverScript(path,): boolean {
          return repository.scripts
            .has(path,) && (!repository.testFiles
            .has(path,));
        },);
    },);
  return [
    ...own.map(function ownTest(path,): Supplied {
      return {
        kind: 'own-tests',
        command: '',
        by: path,
      };
    },),
    // Rust: every file compiled into a test, helpers included, may name the built binary or generate inputs.
    ...driven.flatMap(function compiledIn(folder,): readonly string[] {
      return (repository.packages
        .get(folder,)
        ?.files ?? []).filter(function isRunRust(path,): boolean {
          return run.has(path,) && path.endsWith('.rs',);
        },);
    },)
      .flatMap(function ofRustFile(path,): readonly Supplied[] {
        return suppliedByRust({
          repository,
          commands,
          path,
        },);
      },),
    ...[
      ...own,
      ...driving,
      ...drivers,
    ].filter(function isScriptProgram(path,): boolean {
      return isScript(path,);
    },)
      .flatMap(function ofFile(path,): readonly Supplied[] {
        return suppliedByScript({
          repository,
          names,
          entry,
          commands,
          path,
          isDriver: drivers.includes(path,),
        },);
      },),
    ...[
      ...own,
      ...driving,
    ].filter(function isHardByName(path,): boolean {
      return (path.endsWith('.rs',) || path.endsWith('.kt',)) && isHardInputName(path,);
    },)
      .map(function hard(path,): Supplied {
        return {
          kind: 'large-or-hostile-input',
          command: '',
          by: path,
        };
      },),
    ...INPUT_SIDECARS.flatMap(function ofSidecar(kind,): readonly Supplied[] {
      return runIn(`${entry.folder}.${kind}`,)
        .slice(
          0,
          1,
        )
        .map(function sidecarTest(path,): Supplied {
          return {
            kind: 'large-or-hostile-input',
            command: '',
            by: path,
          };
        },);
    },),
    ...((stated.length > 0) && stated.every(function isRunFile(path,): boolean {
      return run.has(path,) && entry.files
        .includes(path,);
    },)
      ? [{
        kind: 'large-or-hostile-input',
        command: '',
        by: stated[0] ?? '',
      } satisfies Supplied,]
      : []),
  ];
}

//endregion Reading the evidence
