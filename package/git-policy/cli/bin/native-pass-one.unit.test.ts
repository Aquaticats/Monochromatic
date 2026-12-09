import {
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CargoMutantsToolingError } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

import {
  passOneFor,
  slowTestTargets,
} from './native-pass-one.ts';
import { rustSourceFileOfModule } from './rust-source-file-of-module.ts';

/**
 The crate under test: this package.
 */
const crateDirectory = join(
  import.meta.dirname,
  '..',
);

/**
 The campaign command the cases extend; its contents do not matter to the selection.
 */
const command = ['cargo', 'mutants', '--', '--', '--skip', 'x'];

/**
 Library modules whose tests killed the mutants of three files in the campaigns of 2026-11-02, read from each mutant's
 first failing test (`doc/planning/mutation-campaign-per-mutant-cost.md`), by the mutated file's module.
 Modules of the binary suite are left out: pass 1 does not run that suite.
 */
const measuredKillers: Readonly<Record<string, readonly string[]>> = {
  repo_read_query: [
    'repo_read_hook',
    'candidate_known_content',
    'commit_convergence',
    'config_snapshot',
    'repo_read_config_typed',
  ],
  object_abbreviation: ['object_abbreviation', 'landed_summary'],
  repo_read_layout: [
    'repo_read_layout',
    'git_system_config',
    'capture_invocation',
    'lfs_object_plan',
  ],
};

/**
 What:
  The file each module this file mutates or names as a killer stands in, and the module path that names it.
 Why:
  The crate's source split moves every folder into the tree the placement data names, and a table of folders goes stale
  behind it while the modules keep their names. The reader finds each module through the crate's own `mod` declarations,
  which the split rewrites, so the scope a campaign mutates follows the file (`bin/rust-source-file-of-module.ts`).
 A module named here twice is read once.
 */
const modulesByName = new Map(
  await Promise.all([
    ...Object.keys(measuredKillers),
    ...Object.values(measuredKillers)
      .flat(),
  ]
    .map(async function read(name: string) {
      return [name, await rustSourceFileOfModule({
        crateDirectory,
        module: name,
      })] as const;
    })),
);

/**
 The module path that names a module this file names.

 @param module - module name

 @returns the module's path from the crate's root, whose first segment is the top-level module that holds its file
 */
function modulePathOf(module: string): readonly string[] {
  const read = modulesByName.get(module);
  if (read === undefined)
    throw new Error(`No reading stands for module ${module}.`);
  return read.path;
}

/**
 The file of a module this file names, as the campaign's `--file` scope.

 @param module - module name

 @returns the file's path from the crate's own folder

 @example
 ```ts
 fileOf('repo_read_layout'); // 'src/a_folder/repo_read_layout.rs'
 ```
 */
function fileOf(module: string): string {
  const read = modulesByName.get(module);
  if (read === undefined)
    throw new Error(`No reading stands for module ${module}.`);
  return relative(
    crateDirectory,
    read.file,
  );
}

/**
 The top-level module that holds a module this file names, which is the folder its file stands in.
 The library's top-level modules are the folders a split gives, so pass 1 selects the tests of the mutated file's
 folder and of every folder that imports it, which contains the tests that killed the measured mutants.

 @param module - module name

 @returns the first segment of the module's own path

 @example
 ```ts
 folderOf('repo_read_query');
 ```
 */
function folderOf(module: string): string {
  const [top] = modulePathOf(module);
  if (top === undefined)
    throw new Error(`Module ${module} is a target root, so no folder holds it.`);
  return top;
}

await describe({
  name: passOneFor.name,
  children: [
    ...Object.entries(measuredKillers)
      .map(function killersCase([module, killers]) {
        return it({
          name: `selects the tests that killed the measured mutants of ${module}`,
          fn: async () => {
            /**
             Pass 1 of a campaign over the module's file.
             */
            const passOne = await passOneFor({
              crateDirectory,
              scopes: [fileOf(module)],
              command,
            });
            expect(passOne.scope.mutatedModules).toEqual([folderOf(module)]);
            for (const killer of killers)
              expect(passOne.scope.libraryModules).toContain(folderOf(killer));
            expect(passOne.filterset).toContain('kind(lib) & test(/^(?:');
          },
          timeout: 60_000,
        });
      }),
    it({
      name: 'leaves out the binary suite, which exercises everything and is the slowest',
      fn: async () => {
        /**
         Pass 1 of a campaign over a module that most of the library reaches.
         */
        const passOne = await passOneFor({
          crateDirectory,
          scopes: [fileOf('repo_read_layout')],
          command,
        });
        for (const target of slowTestTargets) {
          expect(passOne.scope.testTargets).not.toContain(target);
          expect(passOne.filterset).not.toContain(`binary(=${target})`);
        }
      },
      timeout: 60_000,
    }),
    it({
      name: 'puts the test selection into the campaign command and leaves the rest of it alone',
      fn: async () => {
        /**
         Pass 1 of a campaign over a small module.
         */
        const passOne = await passOneFor({
          crateDirectory,
          scopes: [fileOf('object_abbreviation')],
          command,
        });
        expect(passOne.command.slice(0, 2)).toEqual(['cargo', 'mutants']);
        expect(passOne.command.slice(-4)).toEqual(['--', '--', '--skip', 'x']);
        expect(passOne.command).toContain(`--cargo-test-arg=--filterset=${passOne.filterset}`);
      },
      timeout: 60_000,
    }),
    it({
      name: 'refuses a campaign without a file, a glob scope, and a file the library does not declare',
      fn: async () => {
        await expect(passOneFor({
          crateDirectory,
          scopes: [],
          command,
        })).rejects.toThrow(CargoMutantsToolingError);
        await expect(passOneFor({
          crateDirectory,
          scopes: ['src/repo_read_*.rs'],
          command,
        })).rejects.toThrow('literal --file paths');
        await expect(passOneFor({
          crateDirectory,
          scopes: ['src/no_such_module.rs'],
          command,
        })).rejects.toThrow('found no library module');
      },
      timeout: 60_000,
    }),
  ],
});
