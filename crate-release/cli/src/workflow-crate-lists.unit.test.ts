import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  publishWorkflowPath,
  releaseWorkflowPath,
} from './constants.ts';
import {
  loadCrateRegistry,
  parseCrateRegistry,
} from './crate-registry.ts';
import { CrateReleaseError, } from './error.ts';
import { findRepositoryRoot } from './repository-root.ts';
import { workflowWithCrateLists, } from './workflow-crate-lists.ts';

/**
 Repository root, found from this package like the executables do.
 */
const root = findRepositoryRoot({
  startDirectory: import.meta.dirname,
  exists: existsSync,
});

/**
 The registry this package ships.
 */
const registry = await loadCrateRegistry({
  packageDirectory: join(
    root,
    'package',
    'crate-release',
    'cli'
  ),
  readText: async function readText(path) {
    return await readFile(
      path,
      'utf8'
    );
  },
});

/**
 A registry of two invented crates.
 */
const invented = parseCrateRegistry(JSON.stringify({
  b: {
    crateDir: 'package/b',
    scope: 'b',
  },
  a: {
    crateDir: 'package/a',
    scope: 'a',
  },
}));

/**
 A publish workflow with stale lists, keys after each list, and a comment in the trigger.
 */
const stale = [
  'on:',
  '  workflow_dispatch:',
  '    inputs:',
  '      crate:',
  '        type: choice',
  '        options:',
  '        - old',
  '        default: old',
  '  push:',
  '    # A comment the lists are found past.',
  '    paths:',
  "    - 'package/old/Cargo.toml'",
  'permissions: {}',
  '',
].join('\n');

await describe({
  name: workflowWithCrateLists.name,
  children: [
    it({
      name: 'writes the choices and the push paths of a publish workflow from the registry, in its order',
      fn: async () => {
        expect(workflowWithCrateLists({
          path: publishWorkflowPath,
          text: stale,
          registry: invented,
        })).toBe(stale.replace('        - old', '        - b\n        - a')
          .replace("    - 'package/old/Cargo.toml'", "    - 'package/b/Cargo.toml'\n    - 'package/a/Cargo.toml'"));
      },
    }),
    it({
      name: 'refuses a workflow that holds no place for a list, and a file that is neither workflow',
      fn: async () => {
        const failures = [
          {
            path: releaseWorkflowPath,
            text: 'on:\n  push:\n',
          },
          {
            path: 'other.yml',
            text: stale,
          },
        ].map(function attempt({
          path,
          text,
        }) {
          try {
            workflowWithCrateLists({
              path,
              text,
              registry: invented,
            });
          }
          catch (error) {
            return error;
          }
          return undefined;
        });
        for (const failure of failures)
          expect(failure).toBeInstanceOf(CrateReleaseError);
      },
    }),
    ...[
      publishWorkflowPath,
      releaseWorkflowPath,
    ].map(function committedCase(path) {
      return it({
        name: `finds ${path} already holding what the registry makes, so a crate added without writing the lists fails here`,
        fn: async () => {
          const text = await readFile(
            join(
              root,
              path
            ),
            'utf8'
          );
          expect(workflowWithCrateLists({
            path,
            text,
            registry,
          })).toBe(text);
        },
      });
    }),
  ],
});
