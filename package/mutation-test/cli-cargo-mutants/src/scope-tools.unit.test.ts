import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CargoMutantsToolingError } from './error.ts';
import { mapInSequence } from './in-sequence.ts';
import {
  checkScopeCoverage,
  coverageSummary,
  takeMutantRegex,
  takeShard,
} from './scope-tools.ts';

/**
 Run a parser that must fail and return the message.

 @param run - the call under test
 @returns the message of the thrown tooling error
 */
function failureOf(run: () => unknown): string {
  try {
    run();
  } catch (error) {
    expect(error).toBeInstanceOf(CargoMutantsToolingError);
    return (error as Error).message;
  }
  return '';
}

/**
 Run a coverage proof that must fail and return what it threw.

 @param run - the call under test
 @returns the caught value

 @example
 ```ts
 const caught = await rejectionOf(() => checkScopeCoverage({ scopes: [], unscopedSelect: [], additionalExclusions: [], evidenceRoot: '/e' }));
 ```
 */
async function rejectionOf(run: () => Promise<void>): Promise<unknown> {
  try {
    await run();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Create a disposable directory under the agent scratch parent.

 @returns the disposable directory; declare it with `await using`

 @example
 ```ts
 await using directory = await scratchDirectory();
 ```
 */
async function scratchDirectory(): Promise<AsyncDisposable & { readonly path: string }> {
  const parent = join(
    homedir(),
    'temp',
    'agent',
  );
  await mkdir(
    parent,
    { recursive: true },
  );
  return await mkdtempDisposable(join(
    parent,
    'scope-tools-evidence-',
  ));
}

/**
 Run `run` with a stand-in `cargo` first on PATH that prints fixed mutant names per scope.

 The stand-in is not a copy of cargo-mutants' output: it prints the opaque names `a` and `b`, which are all these cases need
 to tell the unscoped listing from each scope's listing.

 @param directory - throwaway directory that holds the stand-in

 @param run - the case, called with the evidence root below `directory`

 @throws whatever the case throws
 */
async function withFakeCargo(
  directory: string,
  run: (evidenceRoot: string) => Promise<void>,
): Promise<void> {
  const bin = join(
    directory,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true },
  );
  await writeFile(
    join(
      bin,
      'cargo',
    ),
    [
      '#!/bin/sh',
      'case "$*" in',
      String.raw`  *src/rules.rs*) printf 'b\n' ;;`,
      String.raw`  *src/core.rs*) printf 'a\n' ;;`,
      String.raw`  *) printf 'a\nb\n' ;;`,
      'esac',
      '',
    ].join('\n'),
    { mode: 0o700 },
  );
  const previous = process.env.PATH;
  process.env.PATH = `${bin}:${previous ?? ''}`;
  {
    using _restore = {
      [Symbol.dispose](): void {
        if (previous === undefined)
          delete process.env.PATH;
        else
          process.env.PATH = previous;
      },
    };
    await run(join(
      directory,
      'evidence',
    ));
  }
}

await describe({
  name: '',
  // The coverage cases put a stand-in `cargo` first on PATH and restore it when they end; no sibling case may spawn
  // against that PATH in the meantime, and all cases of this file are fast.
  concurrency: 1,
  children: [
    describe({
      name: takeShard.name,
      children: [
        it({
          name: 'leaves the arguments alone when there is no shard',
          fn: async () => {
            expect(takeShard(['--core'])).toEqual({ rest: ['--core'] });
          },
        }),
        it({
          name: 'takes the shard and its value out, wherever they stand',
          fn: async () => {
            expect(takeShard(['--core', '--shard', '1/3', '--re', 'x'])).toEqual({
              shard: '1/3',
              rest: ['--core', '--re', 'x'],
            });
            expect(takeShard(['--shard', '0/1', '--core'])).toEqual({
              shard: '0/1',
              rest: ['--core'],
            });
          },
        }),
        it({
          name: 'rejects a second --shard, naming the flag, instead of leaving its value in the rest',
          fn: async () => {
            expect(failureOf(() => takeShard(['--shard', '1/3', '--core', '--shard', '2/3'])))
              .toBe('--shard is given more than once; pass it once.');
          },
        }),
        ...[
          [['--shard', '3/3'], '3/3'],
          [['--shard', '4/3'], '4/3'],
          [['--shard', '0/0'], '0/0'],
          [['--shard', '1'], '1'],
          [['--shard', '1/2/3'], '1/2/3'],
          [['--shard', 'a/3'], 'a/3'],
          [['--shard', '1/'], '1/'],
          [['--shard', '-1/3'], '-1/3'],
          [['--shard'], 'undefined'],
        ].map(function rejection([options, shown]) {
          return it({
            name: `rejects ${JSON.stringify(options)} naming the value`,
            fn: async () => {
              expect(failureOf(() => takeShard(options as readonly string[])))
                .toBe(`--shard needs k/n with k from 0 to n - 1, not ${String(shown)}.`);
            },
          });
        }),
      ],
    }),
    describe({
      name: takeMutantRegex.name,
      children: [
        it({
          name: 'leaves the arguments alone when there is no pattern',
          fn: async () => {
            expect(takeMutantRegex(['--core'])).toEqual({ rest: ['--core'] });
          },
        }),
        it({
          name: 'takes the pattern and its value out',
          fn: async () => {
            expect(takeMutantRegex(['--core', '--re', 'Foo::bar'])).toEqual({
              examine: 'Foo::bar',
              rest: ['--core'],
            });
          },
        }),
        it({
          name: 'rejects an empty pattern and a missing one',
          fn: async () => {
            expect(failureOf(() => takeMutantRegex(['--re', '']))).toBe('--re needs a mutant-name regex.');
            expect(failureOf(() => takeMutantRegex(['--re']))).toBe('--re needs a mutant-name regex.');
          },
        }),
        it({
          name: 'rejects a second --re, naming the flag, instead of leaving its pattern in the rest',
          fn: async () => {
            expect(failureOf(() => takeMutantRegex(['--re', 'Foo::bar', '--core', '--re', 'Baz::qux'])))
              .toBe('--re is given more than once; pass it once.');
          },
        }),
      ],
    }),
    describe({
      name: coverageSummary.name,
      children: [
        it({
          name: 'reports no difference when the scopes hold exactly the unscoped mutants',
          fn: async () => {
            expect(coverageSummary({
              all: ['a', 'b', 'c'],
              listings: [['--one', ['a', 'b']], ['--two', ['b', 'c']]],
            })).toEqual({
              unscoped: 3,
              unscopedDistinct: 3,
              union: 3,
              perScope: { '--one': 2, '--two': 2 },
              outside: [],
              unknown: [],
            });
          },
        }),
        it({
          name: 'names the mutants outside every scope and the ones only a scope lists',
          fn: async () => {
            expect(coverageSummary({
              all: ['a', 'b', 'c'],
              listings: [['--one', ['a', 'z']]],
            })).toEqual({
              unscoped: 3,
              unscopedDistinct: 3,
              union: 2,
              perScope: { '--one': 2 },
              outside: ['b', 'c'],
              unknown: ['z'],
            });
          },
        }),
        it({
          name: 'counts a repeated unscoped name once as distinct',
          fn: async () => {
            expect(coverageSummary({
              all: ['a', 'a'],
              listings: [['--one', ['a']]],
            })).toMatchObject({
              unscoped: 2,
              unscopedDistinct: 1,
            });
          },
        }),
      ],
    }),
    describe({
      name: checkScopeCoverage.name,
      concurrency: 1,
      children: [
        it({
          name: 'names each scope\'s evidence file after its option without the leading --',
          fn: async () => {
            await using directory = await scratchDirectory();
            await withFakeCargo(directory.path, async (evidenceRoot) => {
              await checkScopeCoverage({
                scopes: [
                  ['--core', ['--file', 'src/core.rs']],
                  ['--rules', ['--file', 'src/rules.rs']],
                ],
                unscopedSelect: [],
                additionalExclusions: [],
                evidenceRoot,
              });
              const [coverage] = await readdir(evidenceRoot);
              expect(await readFile(join(evidenceRoot, coverage ?? '', 'core.txt'), 'utf8')).toBe('a\n');
              expect(await readFile(join(evidenceRoot, coverage ?? '', 'rules.txt'), 'utf8')).toBe('b\n');
            });
          },
        }),
        ...[
          ['core', 'A scope option name must be -- followed by letters, digits, hyphens or underscores, got "core".'],
          ['--../escape', 'A scope option name must be -- followed by letters, digits, hyphens or underscores, got "--../escape".'],
          ['--', 'A scope option name must be -- followed by letters, digits, hyphens or underscores, got "--".'],
          ['xxcore', 'A scope option name must be -- followed by letters, digits, hyphens or underscores, got "xxcore".'],
        ].map(function invalidName([option, message]) {
          return it({
            name: `rejects scope option name ${JSON.stringify(option)} before listing or writing evidence`,
            fn: async () => {
              await using directory = await scratchDirectory();
              await withFakeCargo(directory.path, async (evidenceRoot) => {
                const caught = await rejectionOf(() => checkScopeCoverage({
                  scopes: [[option as string, ['--file', 'src/a.rs']]],
                  unscopedSelect: [],
                  additionalExclusions: [],
                  evidenceRoot,
                }));
                expect(caught).toBeInstanceOf(CargoMutantsToolingError);
                expect((caught as Error).message).toBe(message);
              });
            },
          });
        }),
        it({
          name: 'rejects a scope option listed twice, whose evidence file would be overwritten',
          fn: async () => {
            await using directory = await scratchDirectory();
            await withFakeCargo(directory.path, async (evidenceRoot) => {
              const caught = await rejectionOf(() => checkScopeCoverage({
                scopes: [
                  ['--core', ['--file', 'src/a.rs']],
                  ['--core', ['--file', 'src/b.rs']],
                ],
                unscopedSelect: [],
                additionalExclusions: [],
                evidenceRoot,
              }));
              expect(caught).toBeInstanceOf(CargoMutantsToolingError);
              expect((caught as Error).message).toBe('Scope option --core is listed more than once; both would write core.txt.');
            });
          },
        }),
      ],
    }),
    describe({
      name: mapInSequence.name,
      children: [
        it({
          name: 'starts each item only after the one before finished and keeps the order',
          fn: async () => {
            const events: string[] = [];
            const results = await mapInSequence({
              items: [3, 1, 2],
              run: async (item) => {
                events.push(`start ${item}`);
                await new Promise<void>((resolve) => {
                  setTimeout(resolve, item);
                });
                events.push(`end ${item}`);
                return item * 10;
              },
            });
            expect(results).toEqual([30, 10, 20]);
            expect(events).toEqual(['start 3', 'end 3', 'start 1', 'end 1', 'start 2', 'end 2']);
          },
        }),
        it({
          name: 'gives an empty list for no items',
          fn: async () => {
            expect(await mapInSequence({
              items: [],
              run: async (item: number) => item,
            })).toEqual([]);
          },
        }),
      ],
    }),
  ],
});
