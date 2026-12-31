/**
 The one definition of `format.rust` and `format.rust.check`: a crate that is laid out passes, one with a line spaced
 differently fails and stays byte for byte as it was, and the writing run leaves what the check accepts.

 Each case runs the program as its Pants targets do, from a repository top level of its own that holds the real lock and
 the real `rustfmt.toml`, so the toolchain and the layout are the ones the repository pins.
 */

import {
  describe,
  expect,
  it,
  realHomePath,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  copyFile,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

//region Fixtures

/**
 The repository top level, whose lock and layout settings each case copies.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The program under test.
 */
const PROGRAM = fileURLToPath(new URL('cargo-fmt-of-the-locked-toolchain.ts', import.meta.url,),);

/**
 A source file as the repository's settings lay it out: one parameter to a line, which a stable `rustfmt` would join.
 */
const LAID_OUT = 'pub fn sum(\n    left: u8,\n    right: u8,\n) -> u8 {\n    left + right\n}\n';

/**
 The same file with one line spaced differently.
 */
const SPACED_DIFFERENTLY = LAID_OUT.replace('left + right', 'left  +  right',);

/**
 Runs the program over a fixture crate.

 @param source - the crate's one source file before the run

 @param args - words after the package folder

 @param environment - variables added to this process's own

 @returns the exit status, what was printed, and the source file after the run
 */
async function runOverCrate({
  source,
  args,
  environment = {},
}: {
  readonly source: string;
  readonly args: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<{
  readonly status: number | 'ended-by-a-signal';
  readonly output: string;
  readonly after: string;
}> {
  /**
   The repository top level of this case.
   */
  await using folder = await mkdtempDisposable(join(scratchRoot(), 'cargo-fmt-of-the-locked-toolchain-',),);
  /**
   Its path.
   */
  const top = folder.path;
  await Promise.all([
    copyFile(join(repositoryRoot, 'chromapm.lock.json',), join(top, 'chromapm.lock.json',),),
    copyFile(join(repositoryRoot, 'rustfmt.toml',), join(top, 'rustfmt.toml',),),
    mkdir(join(top, 'crate', 'src',), { recursive: true, },),
  ],);
  await Promise.all([
    writeFile(
      join(top, 'crate', 'Cargo.toml',),
      '[package]\nname = "fixture"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n',
    ),
    writeFile(join(top, 'crate', 'src', 'lib.rs',), source,),
  ],);
  /**
   The program, started from the top level as a target with `workdir="/"` starts it.
   */
  const child = spawn(
    process.execPath,
    [PROGRAM, ...args,],
    {
      cwd: top,
      env: {
        ...process.env,
        ...environment,
        // The locked toolchain lives in rustup's and cargo's real home folders, which the empty home does not have.
        CARGO_HOME: realHomePath('.cargo',),
        RUSTUP_HOME: realHomePath('.rustup',),
      },
    },
  );
  /**
   Both streams' pieces as they arrive.
   */
  const pieces: string[] = [];
  for (const stream of [child.stdout, child.stderr,]) {
    stream.setEncoding('utf8',).on('data', function collect(piece: string,) {
      pieces.push(piece,);
    },);
  }
  await once(child, 'close',);
  return {
    status: child.exitCode ?? 'ended-by-a-signal',
    output: pieces.join('',),
    after: await readFile(join(top, 'crate', 'src', 'lib.rs',), 'utf8',),
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    it({
      name: 'accepts a laid out crate and names the toolchain it took rustfmt from',
      fn: async () => {
        const ran = await runOverCrate({
          source: LAID_OUT,
          args: ['crate', '--check',],
        },);
        expect(ran.output,).toContain('rustfmt of the toolchain chromapm.lock.json names, nightly-',);
        expect(ran.status,).toBe(0,);
      },
      timeout: 120_000,
    },),
    it({
      name: 'refuses one line spaced differently and leaves the file as it was',
      fn: async () => {
        const ran = await runOverCrate({
          source: SPACED_DIFFERENTLY,
          args: ['crate', '--check',],
        },);
        expect(ran.output,).toContain('left  +  right',);
        expect(ran.status,).toBe(1,);
        expect(ran.after,).toBe(SPACED_DIFFERENTLY,);
      },
      timeout: 120_000,
    },),
    it({
      name: 'without --check writes what the check accepts',
      fn: async () => {
        const ran = await runOverCrate({
          source: SPACED_DIFFERENTLY,
          args: ['crate',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.after,).toBe(LAID_OUT,);
      },
      timeout: 120_000,
    },),
    it({
      name: 'takes rustfmt from the locked toolchain, whatever RUSTFMT the caller has',
      fn: async () => {
        const ran = await runOverCrate({
          source: SPACED_DIFFERENTLY,
          args: ['crate', '--check',],
          environment: { RUSTFMT: '/usr/bin/true', },
        },);
        expect(ran.output,).toContain('left  +  right',);
        expect(ran.status,).toBe(1,);
      },
      timeout: 120_000,
    },),
    it({
      name: 'names what it needs when no package folder is given',
      fn: async () => {
        const ran = await runOverCrate({
          source: LAID_OUT,
          args: [],
        },);
        expect(ran.output,).toContain('name the package folder',);
        expect(ran.status,).not.toBe(0,);
      },
      timeout: 120_000,
    },),
  ],
},);
