/**
 A disposable copy of what the scanner's two verification commands read, for the tests that start them.

 Both commands work on the repository that holds their own file and write their evidence inside it, so starting a
 copy of `bin/` beside stand-in crate files keeps this checkout's evidence, build contexts and containers untouched.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';

/**
 Bound of one started command.
 */
const COMMAND_DEADLINE_MS = 120_000;

/**
 Permission bits of a stand-in program: its owner alone runs it.
 */
const PROGRAM_MODE = 0o700;

/**
 Repository-relative folder of the scanner.
 */
export const SCANNER = 'package/forbidden-strings/cli';

/**
 Repository-relative folder of the engine.
 */
export const ENGINE = 'package/forbidden-strings/core';

/**
 Repository-relative folder of the source files the commands load to find the crates a crate depends on by path.
 */
const CRATE_PATH_READER = 'package/container-limit/core/src';

/**
 Stand-in files by repository-relative path: the compiled inputs both commands copy or hash. None holds the text of
 the real file.
 */
export const COMPILED_INPUTS: Readonly<Record<string, string>> = {
  [`${SCANNER}/Cargo.toml`]: '[package]\nname = "stand-in"\n',
  [`${SCANNER}/Cargo.lock`]: 'stand-in lock\n',
  [`${SCANNER}/src/lib.rs`]: '// stand-in scanner\n',
  [`${SCANNER}/tests/sample.rs`]: '// stand-in test\n',
  [`${SCANNER}/data/sample.txt`]: 'stand-in data\n',
  [`${ENGINE}/Cargo.toml`]: '[package]\nname = "stand-in-engine"\n',
  [`${ENGINE}/Cargo.lock`]: 'stand-in engine lock\n',
  [`${ENGINE}/src/lib.rs`]: '// stand-in engine\n',
  'package/test-harness/empty-home-rust/Cargo.toml': '[package]\nname = "stand-in-empty-home"\n',
  'package/test-harness/empty-home-rust/Cargo.lock': 'stand-in empty-home lock\n',
  'package/test-harness/empty-home-rust/src/lib.rs': '// stand-in empty home\n',
  'package/test-harness/empty-home-rust/tests/sample.rs': '// stand-in empty home test\n',
  'package/test-harness/empty-home-rust/README.md': 'stand-in empty home readme\n',
  'package/test-harness/empty-home-rust/LICENSES/LICENSE.txt': 'stand-in empty home license\n',
  'forbidden-strings.append.txt': 'stand-in rule\n',
  'clippy.toml': '# stand-in\n',
  '.github/workflows/push-checks.yml': '# stand-in\n',
};

/**
 Write one file, making the folders above it.

 @param path - file to write

 @param content - its text

 @example
 ```ts
 await writeInto({ path: '/a/folder/file', content: 'text' });
 ```
 */
export async function writeInto({
  path,
  content,
}: {
  readonly path: string;
  readonly content: string;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
  );
}

/**
 A copy that removes itself at the end of an `await using` scope.
 */
export type RepositoryCopy = AsyncDisposable & {
  /**
   Root of the copy.
   */
  readonly root: string;
};

/**
 Make the copy below this package's ignored test scratch folder, where its imports still resolve.

 @param label - start of the folder's name

 @returns the copy

 @example
 ```ts
 await using copy = await makeRepositoryCopy('verify-evidence');
 ```
 */
export async function makeRepositoryCopy(label: string,): Promise<RepositoryCopy> {
  /**
   The package's ignored scratch folder.
   */
  const scratch = join(
    import.meta.dirname,
    '..',
    'target',
    'test-scratch',
  );
  await mkdir(
    scratch,
    { recursive: true, },
  );
  /**
   Root of this copy, by the spelling the commands resolve it to.
   */
  const root = await realpath(
    await mkdtemp(join(
      scratch,
      `${label}-`,
    ),),
  );
  await cp(
    import.meta.dirname,
    join(
      root,
      SCANNER,
      'bin',
    ),
    { recursive: true, },
  );
  await cp(
    join(
      import.meta.dirname,
      '../../../..',
      CRATE_PATH_READER,
    ),
    join(
      root,
      CRATE_PATH_READER,
    ),
    { recursive: true, },
  );
  await Promise.all(
    Object.keys({
      ...COMPILED_INPUTS,
      [`${SCANNER}/BUILD`]: '# stand-in\n',
    },)
      .map(async function writeOne(path,) {
        await writeInto({
          path: join(
            root,
            path,
          ),
          content: COMPILED_INPUTS[path] ?? '# stand-in\n',
        },);
      },),
  );
  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Write stand-in programs as CommonJS Node scripts into a folder of their own, which becomes the whole `PATH`. Each
 body finds `args` and `record(entry)`, which appends one JSON line to the record.

 @param folder - folder the programs are written in

 @param record - file the starts are recorded in

 @param bodies - program bodies by name

 @example
 ```ts
 await writeStandIns({ folder: '/a/programs', record: '/a/asked.jsonl', bodies: {} });
 ```
 */
export async function writeStandIns({
  folder,
  record,
  bodies,
}: {
  readonly folder: string;
  readonly record: string;
  readonly bodies: Readonly<Record<string, string>>;
},): Promise<void> {
  await writeInto({
    path: join(
      folder,
      'package.json',
    ),
    content: '{"type":"commonjs"}\n',
  },);
  await writeFile(
    record,
    '',
  );
  await Promise.all(
    Object.keys(bodies,)
      .map(async function writeProgram(name,) {
        await writeFile(
          join(
            folder,
            name,
          ),
          `#!${process.execPath}
const fs = require('node:fs')
const args = process.argv.slice(2)
const record = (entry) => fs.appendFileSync(${JSON.stringify(record,)}, JSON.stringify(entry) + '\\n')
${bodies[name] ?? ''}
`,
          { mode: PROGRAM_MODE, },
        );
      },),
  );
}

/**
 Every entry the stand-ins recorded, in order.

 @param record - file the starts are recorded in

 @returns the parsed lines

 @example
 ```ts
 await recordedIn('/a/asked.jsonl');
 ```
 */
export async function recordedIn(record: string,): Promise<readonly unknown[]> {
  return (await readFile(
    record,
    'utf8',
  )).split('\n',)
    .filter(function holdsAnEntry(line,) {
      return line !== '';
    },)
    .map(function parsed(line,): unknown {
      return JSON.parse(line,);
    },);
}

/**
 How one started command ended.
 */
export type Ending = {
  /**
   Exit status.
   */
  readonly status: unknown;
  /**
   Standard output.
   */
  readonly stdout: string;
  /**
   Standard error.
   */
  readonly stderr: string;
};

/**
 Start one command of the copy with `programs` as its whole `PATH` and the copy as its home.

 @param repository - root of the copy

 @param script - command file below the copied scanner

 @param args - command-line arguments

 @param programs - folder of stand-in programs

 @returns exit status and both streams

 @example
 ```ts
 await startIn({ repository: '/a/copy', script: 'bin/verify-evidence.ts', args: [], programs: '/a/programs' });
 ```
 */
export async function startIn({
  repository,
  script,
  args,
  programs,
}: {
  readonly repository: string;
  readonly script: string;
  readonly args: readonly string[];
  readonly programs: string;
},): Promise<Ending> {
  /**
   The started command.
   */
  const child = spawn(
    process.execPath,
    [
      join(
        repository,
        SCANNER,
        script,
      ),
      ...args,
    ],
    {
      cwd: repository,
      env: {
        HOME: repository,
        PATH: programs,
        TMPDIR: repository,
        // The host's disk weight is not what these tests are about: on a host without `io.weight`, as a hosted runner is,
        // the command would say so on stderr, which they hold empty.
        CONTAINER_LIMIT_DISK_WEIGHT: 'off',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout: COMMAND_DEADLINE_MS,
    },
  );
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(
    child,
    'close',
  );
  /**
   What it printed and how it ended.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}
