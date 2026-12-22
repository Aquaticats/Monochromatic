import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  basename,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  compileRefusalLine,
  describeCompileProblem,
  sidecarCompileProblems,
  type SidecarCompileProblem,
} from './native-sidecar-compile-check.ts';
import { runCommand, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 Private scratch parent outside the repository, whose backing device is known.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Create the scratch parent and one disposable tree under it.

 @param name - prefix of the tree's directory name

 @returns the tree, removed when the caller's scope ends

 @example
 ```ts
 await using tree = await scratchTree({ name: 'sidecar-compile-test-' });
 ```
 */
async function scratchTree({ name, }: {
  readonly name: string;
},) {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  return mkdtempDisposable(join(
    scratchParent,
    name,
  ));
}

/**
 Write a package directory holding named siblings, of which the named crates hold a manifest and one source file.

 @param root - tree receiving the package

 @param names - package directory and its siblings

 @param crates - the siblings that hold a `Cargo.toml`, each mapped to the text of its `src/lib.rs`

 @returns package directory
 */
async function packageWith({
  root,
  names,
  crates,
}: {
  readonly root: string;
  readonly names: readonly string[];
  readonly crates: ReadonlyMap<string, string>;
},): Promise<string> {
  await Promise.all(names.map(function created(name) {
    return mkdir(join(
      root,
      name,
    ));
  }));
  await Promise.all([...crates].map(async function manifest([name, source]) {
    const directory = join(
      root,
      name,
    );
    await mkdir(join(
      directory,
      'src',
    ));
    await writeFile(
      join(
        directory,
        'Cargo.toml',
      ),
      // An empty `[workspace]` table makes this crate its own workspace, as the sidecars of this package are.
      '[package]\nname = "sidecar"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n',
    );
    await writeFile(
      join(
        directory,
        'src',
        'lib.rs',
      ),
      source,
    );
    // `--locked` refuses a crate that holds no lock, so the fixture resolves its own first, with cargo's own writer.
    const locked = await runCommand({
      command: 'cargo',
      args: [
        'generate-lockfile',
        '--offline',
        '--manifest-path',
        join(
          directory,
          'Cargo.toml',
        ),
      ],
      capture: true,
      allowFailure: true,
      cwd: directory,
    },);
    if (locked.status !== 0)
      throw new Error(`cargo generate-lockfile failed in the fixture: ${locked.stderr}`);
  },));
  return join(
    root,
    'cli',
  );
}

/**
 Source text of a crate that compiles.
 */
const COMPILING_SOURCE = 'pub fn compiled() {}\n';

/**
 Source text of a crate that does not compile, whose refusal is the subject of one control.
 */
const BROKEN_SOURCE = 'pub fn broken( {\n';

await describe({
  name: 'the sidecar compile check',
  children: [
    describe({
      name: compileRefusalLine.name,
      children: [
        it({
          name: 'names the first error line after the progress a compile prints first',
          fn: async () => {
            expect(compileRefusalLine({
              output: [
                '    Checking git-policy-cli-fuzz v0.0.0 (/repo/package/git-policy/cli.fuzz)',
                'error[E0063]: missing field `commit_correction` in initializer of `FindingEvent`',
                'error: could not compile `git-policy-cli-fuzz` (lib) due to 1 previous error',
                '',
              ].join('\n',),
            },)).toBe('error[E0063]: missing field `commit_correction` in initializer of `FindingEvent`');
          },
        }),
        it({
          name: 'falls back to the last line a compile wrote when none of them names an error',
          fn: async () => {
            expect(compileRefusalLine({ output: '\nBlocking waiting for file lock on build directory\n' },)).toBe('Blocking waiting for file lock on build directory');
            expect(compileRefusalLine({ output: '' },)).toBe('');
          },
        }),
      ],
    }),
    describe({
      name: sidecarCompileProblems.name,
      children: [
        it({
          name: 'names no problem when the package has no sidecar crate',
          fn: async () => {
            await using tree = await scratchTree({ name: 'sidecar-compile-none-test-', });
            const packageDirectory = await packageWith({
              root: tree.path,
              names: ['cli', 'cli.notes'],
              crates: new Map(),
            });
            expect(await sidecarCompileProblems({ packageDirectory, },)).toEqual([]);
          },
        }),
        it({
          name: 'leaves a sidecar that compiles out of the report',
          fn: async () => {
            await using tree = await scratchTree({ name: 'sidecar-compile-green-test-', });
            const packageDirectory = await packageWith({
              root: tree.path,
              names: ['cli', 'cli.fuzz'],
              crates: new Map([['cli.fuzz', COMPILING_SOURCE,],],),
            });
            expect(await sidecarCompileProblems({ packageDirectory, },)).toEqual([]);
          },
        }),
        it({
          name: 'reports a sidecar whose sources no longer compile, with the line cargo refused',
          fn: async () => {
            await using tree = await scratchTree({ name: 'sidecar-compile-red-test-', });
            const packageDirectory = await packageWith({
              root: tree.path,
              names: ['cli', 'cli.fuzz'],
              crates: new Map([['cli.fuzz', BROKEN_SOURCE,],],),
            });
            const problems = await sidecarCompileProblems({ packageDirectory, },);
            expect(problems).toHaveLength(1);
            expect(problems[0]?.sidecar).toBe('cli.fuzz');
            expect(basename(problems[0]?.directory ?? '')).toBe('cli.fuzz');
            expect(problems[0]?.refusal).toContain('error');
          },
        }),
      ],
    }),
    describe({
      name: describeCompileProblem.name,
      children: [
        it({
          name: 'names the sidecar, cargo\'s own error line and the task that shows the whole compile',
          fn: async () => {
            const problem: SidecarCompileProblem = {
              sidecar: 'cli.fuzz',
              directory: '/repo/package/git-policy/cli.fuzz',
              refusal: 'error[E0063]: missing field `commit_correction` in initializer of `FindingEvent`',
            };
            const described = describeCompileProblem({ problem, },);
            expect(described).toContain('cli.fuzz: no longer compiles against the types this package publishes');
            expect(described).toContain('error[E0063]: missing field `commit_correction`');
            expect(described).toContain('`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:lint.types`');
          },
        }),
      ],
    }),
  ],
});
