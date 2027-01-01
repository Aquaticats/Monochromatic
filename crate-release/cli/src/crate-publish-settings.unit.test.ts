import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseCrateRegistry, } from './crate-registry.ts';
import { CrateReleaseError, } from './error.ts';

/**
 The registry text of one crate with the given publishing fields.

 @param fields - publishing fields of the entry

 @returns the file's text

 @example
 ```ts
 registryWith({ publishCache: 'a' });
 ```
 */
function registryWith(fields: Readonly<Record<string, unknown>>): string {
  return JSON.stringify({
    a: {
      crateDir: 'package/a',
      scope: 'a',
      checkBins: ['a'],
      ...fields,
    },
  });
}

/**
 What the parser says to a registry it refuses.

 @param fields - publishing fields of the entry

 @returns the refusal's message, empty when the parser accepted the file

 @throws Error when the parser fails in another way

 @example
 ```ts
 refusalOf({ githubRelease: {} });
 ```
 */
function refusalOf(fields: Readonly<Record<string, unknown>>): string {
  try {
    parseCrateRegistry(registryWith(fields));
  }
  catch (error) {
    if (!(error instanceof CrateReleaseError))
      throw error;
    return error.message;
  }
  return '';
}

/**
 One build, the least a release needs.
 */
const builds = { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' };

await describe({
  name: parseCrateRegistry.name,
  children: [
    it({
      name: 'fills every release field an entry leaves out with what the newest crates do',
      fn: async () => {
        const entry = parseCrateRegistry(registryWith({ githubRelease: { builds } })).get('a');
        expect(entry?.publishSettings).toEqual({
          systemPackages: [],
          publishCache: '',
          lockedPublish: false,
          publishWaitsFor: [],
          heldWhenADependencyStateFails: false,
          notTestedBecause: '',
          alphasNeedTests: false,
          testsOnNamespaceMachine: false,
          keepsOlderVersions: false,
          githubRelease: {
            builds: [{
              target: 'x86_64-unknown-linux-gnu',
              runner: 'ubuntu-24.04',
            }],
            sourcePackage: false,
            platforms: '',
            title: '',
            notesSubject: '',
            skipWhenTagExists: true,
            waitsForPublish: true,
            checksumsByName: false,
            smoke: 'version-line',
            licenses: true,
            readmeOptional: false,
            lockedBuild: true,
            muslCompiler: true,
            checksStaticMusl: true,
            checksNoVisualCppRuntime: false,
            speedCheck: '',
          },
        });
      },
    }),
    it({
      name: 'reads the switch that makes an alpha wait for its tests, and defaults it off',
      fn: async () => {
        expect(parseCrateRegistry(registryWith({ alphasNeedTests: true })).get('a')?.publishSettings.alphasNeedTests).toBe(true);
        expect(parseCrateRegistry(registryWith({})).get('a')?.publishSettings.alphasNeedTests).toBe(false);
      },
    }),
    it({
      name: 'reads the switch that gives the crate\'s release tests the Namespace machine, defaults it off, and refuses a non-boolean',
      fn: async () => {
        expect(parseCrateRegistry(registryWith({ testsOnNamespaceMachine: true })).get('a')?.publishSettings.testsOnNamespaceMachine).toBe(true);
        expect(parseCrateRegistry(registryWith({})).get('a')?.publishSettings.testsOnNamespaceMachine).toBe(false);
        expect(refusalOf({ testsOnNamespaceMachine: 'yes' })).toContain('crate "a" "testsOnNamespaceMachine" needs true or false; got "yes".');
      },
    }),
    it({
      name: 'lets a release hold the source package alone, or beside the archives of binaries',
      fn: async () => {
        const alone = parseCrateRegistry(registryWith({ githubRelease: { sourcePackage: true } })).get('a')?.publishSettings.githubRelease;
        expect(alone?.sourcePackage).toBe(true);
        expect(alone?.builds).toEqual([]);
        const both = parseCrateRegistry(registryWith({ githubRelease: { sourcePackage: true, builds } })).get('a')?.publishSettings.githubRelease;
        expect(both?.sourcePackage).toBe(true);
        expect(both?.builds).toHaveLength(1);
      },
    }),
    it({
      name: 'gives a crate whose entry names none no release',
      fn: async () => {
        expect(parseCrateRegistry(registryWith({})).get('a')?.publishSettings.githubRelease).toBeUndefined();
      },
    }),
    ...[
      {
        what: 'an Intel Mac target',
        fields: { githubRelease: { builds: { 'x86_64-apple-darwin': 'macos-latest' } } },
        names: 'x86_64-apple-darwin',
      },
      {
        what: 'a release with no build',
        fields: { githubRelease: { builds: {} } },
        names: '"builds"',
      },
      {
        what: 'a runner that is no label',
        fields: { githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu latest' } } },
        names: 'ubuntu latest',
      },
      {
        what: 'a misspelled release field',
        fields: {
          githubRelease: {
            builds,
            licences: false,
          },
        },
        names: 'licences',
      },
      {
        what: 'an unknown smoke check',
        fields: {
          githubRelease: {
            builds,
            smoke: 'none',
          },
        },
        names: '"smoke"',
      },
      {
        what: 'a switch that is text',
        fields: {
          githubRelease: {
            builds,
            waitsForPublish: 'no',
          },
        },
        names: 'waitsForPublish',
      },
      {
        what: 'a title over two lines',
        fields: {
          githubRelease: {
            builds,
            title: 'a\nb',
          },
        },
        names: 'title',
      },
      {
        what: 'a system package that is no package name',
        fields: { systemPackages: ['a; rm'] },
        names: 'systemPackages',
      },
      {
        what: 'a cache name that is no plain name',
        fields: { publishCache: 'a b' },
        names: 'publishCache',
      },
    ].map(function refusalCase({
      what,
      fields,
      names,
    }) {
      return it({
        name: `refuses ${what}, naming it`,
        fn: async () => {
          expect(refusalOf(fields)).toContain(names);
        },
      });
    }),
  ],
});
