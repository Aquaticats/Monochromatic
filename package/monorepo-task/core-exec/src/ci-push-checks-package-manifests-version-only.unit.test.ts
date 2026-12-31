/**
 Controls for comparing two `package.json` texts at the ends of a range: only a top-level `version` change is no change,
 while a new or removed file, a text that cannot be parsed and any other difference stay changes.

 Every case calls the built seam with its own range and texts, so no case needs a checkout or a network.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  manifestsDifferOnlyInVersion,
  type ChangedPaths,
  versionOnlyPackageManifestPathsOfRange,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 The commit a range starts at.
 */
const RECORDED = 'a'.repeat(40,);

/**
 The commit the range under test validates.
 */
const HEAD = 'f'.repeat(40,);

/**
 One range of changed paths.

 @param paths - the changed paths

 @returns the range

 @example
 ```ts
 rangeOf(['package/a/b/package.json']);
 ```
 */
function rangeOf(paths: readonly string[],): ChangedPaths {
  return {
    start: RECORDED,
    paths: new Set(paths,),
  };
}

/**
 A manifest text with a name, version and one other field.

 @param version - the manifest's version

 @param other - one other field's value

 @returns the manifest as JSON text

 @example
 ```ts
 manifestOf({ version: '1.0.0', other: 'a' });
 ```
 */
function manifestOf({
  version,
  other,
}: {
  readonly version: string;
  readonly other: string;
}): string {
  return JSON.stringify({
    name: '@example/core',
    version,
    description: other,
  },);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: manifestsDifferOnlyInVersion.name,
      children: [
        it({
          name: 'accepts two manifests that differ only in the value of their top-level version',
          fn: async () => {
            expect(manifestsDifferOnlyInVersion({
              before: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              after: manifestOf({
                version: '1.0.1',
                other: 'same',
              }),
            },),).toBe(true,);
            expect(manifestsDifferOnlyInVersion({
              before: '{"name":"@example/core","version":"1.0.0"}\n',
              after: '{\n  "name": "@example/core",\n  "version": "2.0.0"\n}\n',
            },),).toBe(true,);
            expect(manifestsDifferOnlyInVersion({
              before: '{"name":"@example/core"}',
              after: '{"name":"@example/core","version":"1.0.0"}',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'counts any other difference, a nested version field, a new or gone file and a text that is not JSON as a change',
          fn: async () => {
            expect(manifestsDifferOnlyInVersion({
              before: manifestOf({
                version: '1.0.0',
                other: 'before',
              }),
              after: manifestOf({
                version: '1.0.1',
                other: 'after',
              }),
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: '{"name":"@example/core","version":"1.0.0","nested":{"version":"1"}}',
              after: '{"name":"@example/core","version":"1.0.1","nested":{"version":"2"}}',
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: '',
              after: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              after: '',
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: 'not json',
              after: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              after: 'not json',
            },),).toBe(false,);
            expect(manifestsDifferOnlyInVersion({
              before: '[]',
              after: '[]',
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: versionOnlyPackageManifestPathsOfRange.name,
      children: [
        it({
          name: 'reads each changed manifest at both ends and returns only the paths whose texts differ in version alone',
          fn: async () => {
            const texts: Readonly<Record<string, string>> = {
              [`${RECORDED}:package.json`]: '{"version":"1.0.0","name":"root"}',
              [`${HEAD}:package.json`]: '{"version":"1.0.1","name":"root"}',
              [`${RECORDED}:package/a/only/package.json`]: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              [`${HEAD}:package/a/only/package.json`]: manifestOf({
                version: '1.0.1',
                other: 'same',
              }),
              [`${RECORDED}:package/a/real/package.json`]: manifestOf({
                version: '1.0.0',
                other: 'before',
              }),
              [`${HEAD}:package/a/real/package.json`]: manifestOf({
                version: '1.0.1',
                other: 'after',
              }),
              [`${RECORDED}:package/a/new/package.json`]: '',
              [`${HEAD}:package/a/new/package.json`]: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              [`${RECORDED}:package/a/bad/package.json`]: 'not json',
              [`${HEAD}:package/a/bad/package.json`]: manifestOf({
                version: '1.0.0',
                other: 'same',
              }),
              [`${RECORDED}:package/a/only/src/index.ts`]: 'before',
              [`${HEAD}:package/a/only/src/index.ts`]: 'after',
            };
            async function textAt({
              commit,
              path,
            }: {
              readonly commit: string;
              readonly path: string;
            },): Promise<string> {
              const text = texts[`${commit}:${path}`];
              if (text === undefined) throw new Error(`unexpected read of ${commit}:${path}`,);
              return text;
            }
            expect(await versionOnlyPackageManifestPathsOfRange({
              changed: rangeOf([
                'package.json',
                'package/a/only/package.json',
                'package/a/real/package.json',
                'package/a/new/package.json',
                'package/a/bad/package.json',
                'package/a/only/src/index.ts',
              ],),
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual(new Set(['package.json', 'package/a/only/package.json',],),);
          },
        },),
        it({
          name: 'reads both ends of every changed manifest in one batch when the check chooser supplies a many-file reader',
          fn: async () => {
            /**
             Each commit the batch reader was asked for.
             */
            const asked: string[] = [];
            /**
             The batch texts by commit and path.
             */
            const texts: Record<string, Record<string, string>> = {
              [RECORDED]: {
                'package/a/only/package.json': manifestOf({
                  version: '1.0.0',
                  other: 'same',
                }),
                'package/a/real/package.json': manifestOf({
                  version: '1.0.0',
                  other: 'before',
                }),
              },
              [HEAD]: {
                'package/a/only/package.json': manifestOf({
                  version: '1.0.1',
                  other: 'same',
                }),
                'package/a/real/package.json': manifestOf({
                  version: '1.0.1',
                  other: 'after',
                }),
              },
            };
            async function textAt(): Promise<string> {
              throw new Error('a batch reader was supplied, so no single-file read may run',);
            }
            async function textsAt({ commit, paths, }: { readonly commit: string; readonly paths: readonly string[]; },): Promise<ReadonlyMap<string, string>> {
              asked.push(commit,);
              const at = texts[commit] ?? {};
              return new Map(paths.filter((path) => path in at).map((path) => [
                path,
                at[path] ?? '',
              ] as const,),);
            }
            expect(await versionOnlyPackageManifestPathsOfRange({
              changed: rangeOf([
                'package/a/only/package.json',
                'package/a/real/package.json',
              ],),
              headCommit: HEAD,
              textAt,
              textsAt,
            },),).toStrictEqual(new Set(['package/a/only/package.json',],),);
            expect(asked.toSorted(),).toStrictEqual([RECORDED, HEAD,],);
          },
        },),
        it({
          name: 'reads nothing when the range changed no package manifest',
          fn: async () => {
            async function textAt(): Promise<string> {
              throw new Error('no manifest was changed, so no text may be read',);
            }
            expect(await versionOnlyPackageManifestPathsOfRange({
              changed: rangeOf(['package/a/only/src/index.ts',],),
              headCommit: HEAD,
              textAt,
            },),).toStrictEqual(new Set(),);
          },
        },),
      ],
    },),
  ],
},);
