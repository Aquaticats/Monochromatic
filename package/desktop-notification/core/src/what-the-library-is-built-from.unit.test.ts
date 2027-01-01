/**
 Checks what decides whether the Rust library is compiled again.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  environmentWithOnly,
  LIBRARY_CRATES,
  VARIABLES_OF_THE_BUILD_TASK,
  whatTheLibraryIsBuiltFrom,
} from '../dist/final/node/testing.mjs';

/**
 Runs a program and reads what it prints.

 @param program - name or path of the program

 @param args - words after it

 @param environment - its environment

 @returns what it printed

 @throws when it fails
 */
async function outputOf({
  program,
  args,
  environment = process.env,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
},): Promise<string> {
  /**
   The running program.
   */
  const child = spawn(
    program,
    [...args,],
    {
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   What it prints and its end.
   */
  const [printed,] = await Promise.all([
    text(child.stdout,),
    once(
      child,
      'close',
    ),
  ],);
  if (child.exitCode !== 0) throw new Error(`${program} ${args.join(' ',)} failed`,);
  return printed;
}

/**
 Root folder of this package.
 */
const PACKAGE_DIR = join(
  import.meta.dirname,
  '..',
);

/**
 The environment without any setting for Cargo.
 */
const PLAIN_ENVIRONMENT = environmentWithOnly({
  environment: process.env,
  names: VARIABLES_OF_THE_BUILD_TASK,
},);

/**
 A made-up crate in a folder of its own.

 @returns the folder, which goes away with the test, and the crate in it
 */
async function madeUpCrate(): Promise<{
  readonly crate: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The test's own folder.
   */
  const folder = await mkdtempDisposable(join(
    scratchRoot(),
    'desktop-notification-library-inputs-',
  ),);
  /**
   The crate.
   */
  const crate = join(
    folder.path,
    'crate',
  );
  await mkdir(
    join(
      crate,
      'src',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      crate,
      'src',
      'lib.rs',
    ),
    'pub fn one() {}\n',
  );
  return {
    crate,
    [Symbol.asyncDispose]: async function removeFolder(): Promise<void> {
      await folder.remove();
    },
  };
}

/**
 The digest for one crate.

 @param crate - folder of the crate

 @param settings - settings for Cargo in the environment

 @returns the digest
 */
async function digestFor(
  crate: string,
  settings: Readonly<Record<string, string>> = {},
): Promise<string> {
  /**
   What a library of this crate is built from.
   */
  const { digest, } = await whatTheLibraryIsBuiltFrom({
    packageFolder: PACKAGE_DIR,
    crates: [crate,],
    environment: {
      ...PLAIN_ENVIRONMENT,
      ...settings,
    },
  },);
  return digest;
}

await describe({
  name: whatTheLibraryIsBuiltFrom.name,
  children: [
    it({
      name: 'gives the same digest while nothing changes, and names the compiler',
      fn: async () => {
        await using made = await madeUpCrate();
        expect(await digestFor(made.crate,),).toBe(await digestFor(made.crate,),);
        /**
         The compiler's own short answer, which holds its release.
         */
        const answer = await outputOf({
          program: 'rustc',
          args: ['--version',],
          environment: PLAIN_ENVIRONMENT,
        },);
        /**
         What the function calls it.
         */
        const { compiler, } = await whatTheLibraryIsBuiltFrom({
          packageFolder: PACKAGE_DIR,
          crates: [made.crate,],
          environment: PLAIN_ENVIRONMENT,
        },);
        expect(answer,).toContain(`rustc ${compiler} `,);
      },
    },),
    it({
      name: 'gives another digest for changed text, a new file, and a file with another name',
      fn: async () => {
        await using made = await madeUpCrate();
        /**
         The crate's one source file.
         */
        const source = join(
          made.crate,
          'src',
          'lib.rs',
        );
        /**
         The digest after each change.
         */
        const digests = [await digestFor(made.crate,),];
        await writeFile(
          source,
          'pub fn two() {}\n',
        );
        digests.push(await digestFor(made.crate,),);
        await rename(
          source,
          join(
            made.crate,
            'src',
            'other.rs',
          ),
        );
        digests.push(await digestFor(made.crate,),);
        await writeFile(
          source,
          '',
        );
        digests.push(await digestFor(made.crate,),);
        expect(new Set(digests,).size,).toBe(digests.length,);
      },
    },),
    it({
      name: 'gives another digest for another compiler setting, and the same one wherever Cargo puts its files',
      fn: async () => {
        await using made = await madeUpCrate();
        /**
         The digest without settings.
         */
        const plain = await digestFor(made.crate,);
        expect(await digestFor(
          made.crate,
          { RUSTFLAGS: '-C debuginfo=0', },
        ),).not.toBe(plain,);
        expect(await digestFor(
          made.crate,
          { CARGO_PROFILE_RELEASE_LTO: 'off', },
        ),).not.toBe(plain,);
        expect(await digestFor(
          made.crate,
          { CARGO_TARGET_DIR: '/somewhere/else', },
        ),).toBe(plain,);
      },
    },),
    it({
      name: 'leaves out what Cargo wrote into the crate',
      fn: async () => {
        await using made = await madeUpCrate();
        /**
         The digest before Cargo wrote anything.
         */
        const before = await digestFor(made.crate,);
        /**
         Where Cargo puts its files.
         */
        const written = join(
          made.crate,
          'target',
          'release',
        );
        await mkdir(
          written,
          { recursive: true, },
        );
        await writeFile(
          join(
            written,
            'library.so',
          ),
          'built',
        );
        expect(await digestFor(made.crate,),).toBe(before,);
      },
    },),
    it({
      name: 'knows every crate of this repository the library is compiled from',
      fn: async () => {
        /**
         One line for each crate that goes into the library, and for a crate of this repository its folder in brackets.
         */
        const crates = await outputOf({
          program: 'cargo',
          args: [
            'tree',
            '--locked',
            '--manifest-path',
            join(
              PACKAGE_DIR,
              '..',
              'c-library',
              'Cargo.toml',
            ),
            '--edges',
            'normal,build',
            '--target',
            'all',
            '--prefix',
            'none',
            '--format',
            '{p}',
          ],
        },);
        /**
         The folders of this repository's crates.
         */
        const folders = new Set(crates.split('\n',)
          .filter(function isOurs(line,): boolean {
            return line.includes('(/',) && (!line.includes('(proc-macro)',));
          },)
          .map(function folderOf(line,): string {
            return basename(line.slice(
              line.indexOf('(/',) + 1,
              line.indexOf(')',),
            ),);
          },),);
        expect([...folders,].toSorted(),).toStrictEqual([...LIBRARY_CRATES,].toSorted(),);
      },
    },),
  ],
},);

await describe({
  name: 'the step that names the library',
  children: [
    it({
      name: 'writes digest and compiler for GitHub, and a setting the build task does not get changes neither',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'desktop-notification-library-name-',
        ),);
        /**
         File GitHub would read.
         */
        const output = join(
          folder.path,
          'output.txt',
        );
        /**
         What the task's own environment gives.
         */
        const {
          digest,
          compiler,
        } = await whatTheLibraryIsBuiltFrom({
          packageFolder: PACKAGE_DIR,
          environment: PLAIN_ENVIRONMENT,
        },);
        await outputOf({
          program: process.execPath,
          args: [join(
            PACKAGE_DIR,
            'bin',
            'name-what-the-library-is-built-from.ts',
          ),],
          environment: {
            ...process.env,
            GITHUB_OUTPUT: output,
            RUSTFLAGS: '-C debuginfo=0',
          },
        },);
        expect(await readFile(
          output,
          'utf8',
        ),).toBe(`digest=${digest}\ncompiler=${compiler}\n`,);
      },
    },),
  ],
},);

await describe({
  name: 'the program that builds the library',
  children: [
    it({
      name: 'keeps a library that is built from exactly this',
      fn: async () => {
        /**
         The build program, run twice: the first run may have to compile, the second may not.
         */
        const build = join(
          PACKAGE_DIR,
          'bin',
          'build-rust-library.ts',
        );
        await outputOf({
          program: process.execPath,
          args: [build,],
          environment: PLAIN_ENVIRONMENT,
        },);
        /**
         What the second run says.
         */
        const second = await outputOf({
          program: process.execPath,
          args: [build,],
          environment: PLAIN_ENVIRONMENT,
        },);
        expect(second,).toContain('nothing it is built from has changed',);
      },
    },),
  ],
},);
