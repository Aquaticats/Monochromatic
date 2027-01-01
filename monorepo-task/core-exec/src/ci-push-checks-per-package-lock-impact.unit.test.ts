/**
 Cases for which packages a change of `pnpm-lock.yaml` can have changed, and a comparison of the line reading of the
 repository's own lock with a YAML parser's reading of it, which fails when pnpm changes its layout.

 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { parse, } from 'yaml';

import {
  lockFileOf,
  lockImpactOf,
  type LockImpact,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 A lock of two packages: `package/a/core` declares `left`, which depends on `deep`, and `package/b/core` declares `other`.
 */
const BEFORE = [
  "lockfileVersion: '9.0'",
  'settings:',
  '  autoInstallPeers: true',
  'importers:',
  '  .:',
  '    devDependencies:',
  "      '@scope/tool':",
  "        specifier: 'catalog:'",
  '        version: 1.0.0',
  '  package/a/core:',
  '    dependencies:',
  '      left:',
  "        specifier: 'catalog:'",
  '        version: 1.0.0',
  '  package/b/core:',
  '    devDependencies:',
  '      renamed:',
  "        specifier: 'npm:other@^2'",
  '        version: other@2.0.0',
  'packages:',
  "  '@scope/tool@1.0.0':",
  '    resolution: {integrity: tool}',
  '  deep@1.0.0:',
  '    resolution: {integrity: deep}',
  '  left@1.0.0:',
  '    resolution: {integrity: left}',
  '  other@2.0.0:',
  '    resolution: {integrity: other}',
  'snapshots:',
  "  '@scope/tool@1.0.0': {}",
  '  deep@1.0.0: {}',
  '  left@1.0.0:',
  '    dependencies:',
  '      deep: 1.0.0',
  '  other@2.0.0: {}',
  '',
].join('\n',);

/**
 The impact of replacing one text of the fixture with another.

 @param from - the text to replace

 @param to - what replaces it

 @returns what the change reaches

 @example
 ```ts
 impactOfReplacing({ from: 'deep}', to: 'changed}' });
 ```
 */
function impactOfReplacing({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): LockImpact {
  return lockImpactOf({
    before: BEFORE,
    after: BEFORE.replace(
      from,
      to,
    ),
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: lockImpactOf.name,
      children: [
        it({
          name: 'reaches the package whose dependency of a dependency changed, and no other',
          fn: async () => {
            expect(impactOfReplacing({
              from: 'integrity: deep',
              to: 'integrity: republished',
            },),).toStrictEqual({
              all: false,
              folders: ['package/a/core',],
            },);
          },
        },),
        it({
          name: 'reaches the package that declares an aliased dependency whose snapshot changed',
          fn: async () => {
            expect(impactOfReplacing({
              from: '  other@2.0.0: {}',
              to: '  other@2.0.0:\n    dependencies:\n      deep: 1.0.0',
            },),).toStrictEqual({
              all: false,
              folders: ['package/b/core',],
            },);
          },
        },),
        it({
          name: 'reaches only a new package when a change adds one',
          fn: async () => {
            expect(impactOfReplacing({
              from: 'packages:',
              to: '  package/c/core:\n    dependencies:\n      left:\n        specifier: \'catalog:\'\n        version: 1.0.0\npackages:',
            },),).toStrictEqual({
              all: false,
              folders: ['package/c/core',],
            },);
          },
        },),
        it({
          name: 'reaches every package when the settings or a dependency of the repository root changed, or nothing can be read',
          fn: async () => {
            expect(impactOfReplacing({
              from: 'autoInstallPeers: true',
              to: 'autoInstallPeers: false',
            },).all,).toBe(true,);
            expect(impactOfReplacing({
              from: '        version: 1.0.0\n  package/a/core:',
              to: '        version: 1.0.1\n  package/a/core:',
            },).all,).toBe(true,);
            expect(lockImpactOf({
              before: BEFORE,
              after: '',
            },).all,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: lockFileOf.name,
      children: [
        it({
          name: 'reads the dependencies of every importer and snapshot of this repository\'s lock as a YAML parser does',
          fn: async () => {
            /**
             The repository's own lock.
             */
            const text = readFileSync(
              join(
                REPOSITORY_ROOT,
                'pnpm-lock.yaml',
              ),
              'utf8',
            );
            /**
             One list of an entry: a version by name, or a specifier and version by name.
             */
            type Dependencies = Readonly<Record<string, string | { readonly version: string; }>>;
            /**
             One entry of a section as the parser reads it.
             */
            type Entry = {
              readonly dependencies?: Dependencies;
              readonly devDependencies?: Dependencies;
              readonly optionalDependencies?: Dependencies;
            };
            /**
             The lock as the parser reads it.
             */
            const parsed = parse(text,) as Readonly<Record<'importers' | 'snapshots', Readonly<Record<string, Entry>>>>;
            /**
             The lock as this check reads it.
             */
            const read = lockFileOf(text,);
            for (const section of [
              'importers',
              'snapshots',
            ] as const) {
              /**
               Each entry's declared dependencies, spelled alike by both readings.
               */
              const expected = Object.entries(parsed[section],)
                .map(function spelledEntry([key, entry,],): string {
                  return `${key} ${[
                    'dependencies',
                    'devDependencies',
                    'optionalDependencies',
                  ].flatMap(function namesOfList(list: string,): readonly string[] {
                    return Object.entries(entry[list as keyof Entry] ?? {},)
                      .map(function spelled([name, value,],): string {
                        return `${name}@${(typeof value) === 'string' ? value : value.version}`;
                      },);
                  },)
                    .toSorted()
                    .join(' ',)}`;
                },)
                .toSorted();
              /**
               The same from the line reading.
               */
              const actual = [...read[section],]
                .map(function spelledEntry([key, entry,],): string {
                  return `${key} ${entry.dependencies
                    .map(function spelled(dependency,): string {
                      return `${dependency.name}@${dependency.value}`;
                    },)
                    .toSorted()
                    .join(' ',)}`;
                },)
                .toSorted();
              expect(actual,).toStrictEqual(expected,);
              expect(actual.length,).toBeGreaterThan(0,);
            }
          },
        },),
      ],
    },),
  ],
},);
