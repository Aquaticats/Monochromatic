/**
 Tests the lock selection `lint:monochromatic-lint` makes before it fetches crates for the linter's closure check.

 Each fixture is a disposable tree under the harness scratch root, outside any Git repository, so directory cases exercise
 the module's own walk. One case drives the real checkout so the Git listing path is proven too.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { rustLockDirectoriesForLint, } from '../dist/final/node/lint-monochromatic-lint-rust-locks.mjs';

/**
 The repository root, for the one case that proves the Git listing path over the real checkout.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Writes one file below a fixture root, creating its folder first.

 @param root - fixture root

 @param path - repository-relative path to write

 @param text - file content
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(join(root, path, '..',), { recursive: true, },);
  await writeFile(join(root, path,), text,);
}

/**
 Writes a complete Cargo package with a lock file and one Rust source file.

 @param root - fixture root

 @param directory - package directory relative to the root

 @param source - source path relative to the package directory

 @returns the source path relative to the root
 */
async function writePackage({
  root,
  directory,
  source,
}: {
  readonly root: string;
  readonly directory: string;
  readonly source: string;
},): Promise<string> {
  await writeFixtureFile({ root, path: `${directory}/Cargo.toml`, text: '[package]\nname = "fixture"\n', },);
  await writeFixtureFile({ root, path: `${directory}/Cargo.lock`, text: 'version = 4\n', },);
  await writeFixtureFile({ root, path: `${directory}/${source}`, text: 'pub fn fixture() {}\n', },);
  return `${directory}/${source}`;
}

await describe({
  name: '',
  children: [
    describe({
      name: rustLockDirectoriesForLint.name,
      children: [
        it({
          name: 'asks for every tracked lock when no path is given, with or without options',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            const bare = await rustLockDirectoriesForLint({ args: [], cwd: directory.path, },);
            expect(bare.fetchAll,).toBe(true,);
            expect(bare.directories,).toEqual([],);
            const withOptions = await rustLockDirectoriesForLint({
              args: [ '--max-warnings', '0', '--quiet', ],
              cwd: directory.path,
            },);
            expect(withOptions.fetchAll,).toBe(true,);
          },
        },),
        it({
          name: 'asks for no lock for a Markdown file or a directory holding no Rust',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            await writeFixtureFile({ root: directory.path, path: 'doc/note.md', text: '# Note\n', },);
            const file = await rustLockDirectoriesForLint({ args: [ 'doc/note.md', ], cwd: directory.path, },);
            expect(file.fetchAll,).toBe(false,);
            expect(file.directories,).toEqual([],);
            const folder = await rustLockDirectoriesForLint({ args: [ 'doc', ], cwd: directory.path, },);
            expect(folder.directories,).toEqual([],);
          },
        },),
        it({
          name: 'asks for the package lock of a Rust file and of a package directory, once for both files',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            const first = await writePackage({
              root: directory.path,
              directory: 'package/demo',
              source: 'src/lib.rs',
            },);
            const second = 'package/demo/src/other.rs';
            await writeFixtureFile({ root: directory.path, path: second, text: 'pub fn other() {}\n', },);
            const file = await rustLockDirectoriesForLint({ args: [ first, ], cwd: directory.path, },);
            expect(file.fetchAll,).toBe(false,);
            expect(file.directories,).toEqual([ 'package/demo', ],);
            const both = await rustLockDirectoriesForLint({
              args: [ first, second, 'package/demo', ],
              cwd: directory.path,
            },);
            expect(both.directories,).toEqual([ 'package/demo', ],);
          },
        },),
        it({
          name: 'uses the nearest manifest and lock for a nested package',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            await writePackage({
              root: directory.path,
              directory: 'package/outer',
              source: 'src/lib.rs',
            },);
            const nested = await writePackage({
              root: directory.path,
              directory: 'package/outer/src/inner',
              source: 'src/lib.rs',
            },);
            const result = await rustLockDirectoriesForLint({ args: [ nested, ], cwd: directory.path, },);
            expect(result.directories,).toEqual([ 'package/outer/src/inner', ],);
          },
        },),
        it({
          name: 'asks for no lock for a Rust file with no manifest, and one for a sidecar crate',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            await writeFixtureFile({ root: directory.path, path: 'tools/snippet.rs', text: 'pub fn snippet() {}\n', },);
            const loose = await rustLockDirectoriesForLint({ args: [ 'tools/snippet.rs', ], cwd: directory.path, },);
            expect(loose.directories,).toEqual([],);
            const sidecar = await writePackage({
              root: directory.path,
              directory: 'package/demo.fuzz',
              source: 'src/lib.rs',
            },);
            const fuzz = await rustLockDirectoriesForLint({ args: [ sidecar, ], cwd: directory.path, },);
            expect(fuzz.directories,).toEqual([ 'package/demo.fuzz', ],);
          },
        },),
        it({
          name: 'asks for no lock in modes that read no file and refuses an unknown option',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            const source = await writePackage({
              root: directory.path,
              directory: 'package/demo',
              source: 'src/lib.rs',
            },);
            const stdin = await rustLockDirectoriesForLint({
              args: [ '--stdin', '--stdin-filename', source, ],
              cwd: directory.path,
            },);
            expect(stdin.fetchAll,).toBe(false,);
            expect(stdin.directories,).toEqual([],);
            const printed = await rustLockDirectoriesForLint({
              args: [ '--print-config', source, ],
              cwd: directory.path,
            },);
            expect(printed.directories,).toEqual([],);
            const rules = await rustLockDirectoriesForLint({ args: [ '--rules', ], cwd: directory.path, },);
            expect(rules.fetchAll,).toBe(false,);
            const unknown = await rustLockDirectoriesForLint({
              args: [ '--not-an-option', source, ],
              cwd: directory.path,
            },);
            expect(unknown.fetchAll,).toBe(false,);
            expect(unknown.directories,).toEqual([],);
          },
        },),
        it({
          name: 'reads an option value instead of taking it as a path, and expands an input glob',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            const source = await writePackage({
              root: directory.path,
              directory: 'package/demo',
              source: 'src/lib.rs',
            },);
            const configured = await rustLockDirectoriesForLint({
              args: [ '--config', 'monochromatic-lint.config.jsonc', source, ],
              cwd: directory.path,
            },);
            expect(configured.directories,).toEqual([ 'package/demo', ],);
            const globbed = await rustLockDirectoriesForLint({
              args: [ 'package/*/src/*.rs', ],
              cwd: directory.path,
            },);
            expect(globbed.directories,).toEqual([ 'package/demo', ],);
          },
        },),
        it({
          name: 'excludes a directory Rust file matched by --ignore-pattern',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'lint-rust-locks-',),);
            await writePackage({
              root: directory.path,
              directory: 'package/demo',
              source: 'src/lib.rs',
            },);
            const result = await rustLockDirectoriesForLint({
              args: [ 'package/demo', '--ignore-pattern', '**/lib.rs', ],
              cwd: directory.path,
            },);
            expect(result.directories,).toEqual([],);
          },
        },),
        it({
          name: 'finds the real package lock through the Git listing of the checkout',
          fn: async () => {
            const result = await rustLockDirectoriesForLint({
              args: [ 'package/wg/cli-quicker-exempt', ],
              cwd: repositoryRoot,
            },);
            expect(result.fetchAll,).toBe(false,);
            expect(result.directories,).toEqual([ 'package/wg/cli-quicker-exempt', ],);
          },
        },),
      ],
    },),
  ],
},);
