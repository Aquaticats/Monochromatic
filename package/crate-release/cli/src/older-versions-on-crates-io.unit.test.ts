import { readFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  loadCrateRegistry,
  parseCrateRegistry,
} from './crate-registry.ts';
import { indexLine, } from './fixture/crates-io-index-stand-in.ts';
import {
  olderOfferedVersions,
  olderVersionsRuleOf,
  parseCrateIndex,
  pinOnYankedVersion,
} from './older-versions-on-crates-io.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';

/**
 The registry this package ships.
 */
const shipped = await loadCrateRegistry({
  packageDirectory: resolve(import.meta.dirname, '..'),
  readText: async function readText(path) {
    return await readFile(path, 'utf8');
  },
});

/**
 The repository snapshot whose pin files name the dependents of the shipped registry.
 */
const shippedFiles = await readRepositoryReleaseFiles({
  root: resolve(import.meta.dirname, '..', '..', '..', '..'),
});

/**
 The versions of an index answer, which the test needs readable.

 @param body - the answer
 @returns the versions
 */
function versionsOf(body: string) {
  const index = parseCrateIndex(body);
  if (!index.found)
    throw new Error(index.reason);
  return index.value;
}

await describe({
  name: '',
  children: [
    describe({
      name: olderVersionsRuleOf.name,
      children: [
        it({
          name: 'keeps the older versions of forbidden-strings and forbidden-regex alone, as the owner asked',
          fn: async () => {
            const kept = [...shipped.keys()].filter(function stays(crateName) {
              return !olderVersionsRuleOf({
                registry: shipped,
                crateName,
                repositoryFiles: shippedFiles,
              }).yanked;
            });
            expect(kept.toSorted()).toEqual(['forbidden-regex', 'forbidden-strings']);
          },
        }),
        it({
          name: 'names the crates of the registry that pin the released one, and no manifest that is no released crate',
          fn: async () => {
            const registry = parseCrateRegistry(JSON.stringify({
              base: { crateDir: 'package/base', scope: 'base' },
              user: { crateDir: 'package/user', scope: 'user' },
              stranger: { crateDir: 'package/stranger', scope: 'stranger' },
            }));
            const repositoryFiles = {
              filesOf: function filesOf() {
                return {
                  pinFiles: ['package/user/Cargo.toml', 'package/base.fuzz/Cargo.toml'],
                  lockDirectories: [],
                };
              },
            };
            expect(olderVersionsRuleOf({
              registry,
              crateName: 'base',
              repositoryFiles,
            })).toEqual({ yanked: true, dependents: ['user'] });
          },
        }),
        it({
          name: 'refuses to say who builds on a listed crate when nobody read the repository',
          fn: async () => {
            expect(function withoutTheRepository() {
              return olderVersionsRuleOf({
                registry: shipped,
                crateName: 'monochromatic-jsonc-edit',
              });
            }).toThrow('Nobody read which manifests pin monochromatic-jsonc-edit');
          },
        }),
        it({
          name: 'yanks nothing of a crate the registry does not list, or when no registry is known',
          fn: async () => {
            for (const rule of [olderVersionsRuleOf({ registry: shipped, crateName: 'serde', repositoryFiles: shippedFiles }), olderVersionsRuleOf({ crateName: 'serde' })]) {
              expect(rule.yanked).toBe(false);
              expect(rule.yanked ? '' : rule.reason).toContain('does not list the crate');
            }
          },
        }),
      ],
    }),
    describe({
      name: parseCrateIndex.name,
      children: [
        it({
          name: 'reads what crates.io answered about monochromatic-catalog-specifier on 2026-12-25',
          fn: async () => {
            const body = await readFile(resolve(import.meta.dirname, 'fixture', 'crates-io-index-of-monochromatic-catalog-specifier.txt'), 'utf8');
            const versions = versionsOf(body);
            expect(versions.map(function told({ version, yanked }) {
              return `${version} ${yanked ? 'yanked' : 'offered'}`;
            })).toEqual(['0.1.0 yanked', '0.1.1 offered']);
            expect(versions.at(-1)?.requirements).toContainEqual({ crate: 'monochromatic-jsonc-edit', requirement: '=0.1.3' });
          },
        }),
        it({
          name: 'takes the crate name of a renamed dependency, and leaves out a dependency that names neither',
          fn: async () => {
            const [version] = versionsOf(JSON.stringify({
              vers: '1.0.0',
              yanked: false,
              deps: [{ name: 'alias', package: 'real', req: '=2.0.0' }, { req: '^1' }, 'text'],
            }));
            expect(version?.requirements).toEqual([{ crate: 'real', requirement: '=2.0.0' }]);
          },
        }),
        ...[
          ['an empty answer', ''],
          ['text that is no JSON', '<html>'],
          ['a line without a yanked state', '{"vers":"1.0.0","deps":[]}'],
          ['a version cargo could not read', '{"vers":"--undo","yanked":false,"deps":[]}'],
        ].map(function refuses([what, line]) {
          return it({
            name: `refuses ${String(what)} after a good line as before one, so no yank rests on part of an answer`,
            fn: async () => {
              expect(parseCrateIndex(line ?? '').found).toBe(false);
              if (line !== '')
                expect(parseCrateIndex(`${indexLine({ version: '0.1.0' })}\n${String(line)}`).found).toBe(false);
            },
          });
        }),
      ],
    }),
    describe({
      name: olderOfferedVersions.name,
      children: [
        it({
          name: 'lists what is older by number and still offered, the oldest first, whatever order the index has',
          fn: async () => {
            const versions = versionsOf([
              indexLine({ version: '0.10.0' }),
              indexLine({ version: '0.9.0' }),
              indexLine({ version: '0.8.0', yanked: true }),
              indexLine({ version: '0.11.0-rc.2' }),
              indexLine({ version: '0.11.0-rc.10' }),
              indexLine({ version: '0.11.0' }),
            ].join('\n'));
            expect(olderOfferedVersions({ versions, released: '0.11.0' })).toEqual(['0.9.0', '0.10.0', '0.11.0-rc.2', '0.11.0-rc.10']);
          },
        }),
        ...[
          {
            what: 'a candidate leaves the newest stable version and yanks older ones and older candidates',
            offered: ['0.1.0', '0.2.0', '0.3.0-rc.1', '0.3.0-rc.2'],
            released: '0.3.0-rc.2',
            yanked: ['0.1.0', '0.3.0-rc.1'],
          },
          {
            what: 'the stable release after it yanks that version and the candidates',
            offered: ['0.2.0', '0.3.0-rc.1', '0.3.0-rc.2', '0.3.0'],
            released: '0.3.0',
            yanked: ['0.2.0', '0.3.0-rc.1', '0.3.0-rc.2'],
          },
          {
            what: 'a candidate of an old line leaves nothing of that line, because a newer stable version is on offer',
            offered: ['0.2.0', '0.3.0', '0.2.1-rc.1'],
            released: '0.2.1-rc.1',
            yanked: ['0.2.0'],
          },
          {
            what: 'a first candidate has no stable version to leave',
            offered: ['0.1.0-rc.1', '0.1.0-rc.2'],
            released: '0.1.0-rc.2',
            yanked: ['0.1.0-rc.1'],
          },
        ].map(function candidateCase({ what, offered, released, yanked }) {
          return it({
            name: what,
            fn: async () => {
              const versions = versionsOf(offered.map(function lineOf(version) {
                return indexLine({ version });
              })
                .join('\n'));
              expect(olderOfferedVersions({ versions, released })).toEqual(yanked);
            },
          });
        }),
        it({
          name: 'leaves a higher version alone when an old line is mended',
          fn: async () => {
            const versions = versionsOf([
              indexLine({ version: '0.1.0' }),
              indexLine({ version: '0.2.0' }),
              indexLine({ version: '0.1.1' }),
            ].join('\n'));
            expect(olderOfferedVersions({ versions, released: '0.1.1' })).toEqual(['0.1.0']);
          },
        }),
      ],
    }),
    describe({
      name: pinOnYankedVersion.name,
      children: [
        it({
          name: 'finds the exact pin of the newest offered version, and looks at no older or yanked one',
          fn: async () => {
            const versions = versionsOf([
              indexLine({ version: '0.3.0', needs: { base: '=0.1.0' } }),
              indexLine({ version: '0.2.0', needs: { base: '=0.0.1' } }),
              indexLine({ version: '0.4.0', yanked: true, needs: { base: '=0.0.2' } }),
            ].join('\n'));
            const yanked = new Set(['0.0.1', '0.0.2', '0.1.0']);
            expect(pinOnYankedVersion({ versions, crateName: 'base', yanked })).toEqual({
              found: true,
              value: { holder: '0.3.0', pinned: '0.1.0' },
            });
          },
        }),
        ...[
          { what: 'a pin on the released version', needs: { base: '=0.2.0' } },
          { what: 'a range that other versions satisfy', needs: { base: '^0.1.0' } },
          { what: 'the same pin on another crate', needs: { other: '=0.1.0' } },
        ].map(function findsNone({ what, needs }) {
          return it({
            name: `finds nothing for ${what}`,
            fn: async () => {
              const versions = versionsOf(indexLine({ version: '1.0.0', needs }));
              expect(pinOnYankedVersion({ versions, crateName: 'base', yanked: new Set(['0.1.0']) }).found).toBe(false);
            },
          });
        }),
        it({
          name: 'finds nothing for a crate whose every version is yanked',
          fn: async () => {
            const versions = versionsOf(indexLine({ version: '1.0.0', yanked: true, needs: { base: '=0.1.0' } }));
            expect(pinOnYankedVersion({ versions, crateName: 'base', yanked: new Set(['0.1.0']) }).found).toBe(false);
          },
        }),
      ],
    }),
  ],
});
