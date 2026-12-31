import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  publishStageCount,
  sourcePackageTarget,
} from './constants.ts';
import {
  type CrateRegistry,
  loadCrateRegistry,
  parseCrateRegistry,
} from './crate-registry.ts';
import type {
  CratePublishState,
  PublishStateDetection,
} from './detect-publish-state.ts';
import { goesToCratesIo, } from './crates-io-version-label.ts';
import { CrateReleaseError, } from './error.ts';
import {
  foundValue,
  missingValue,
} from './lookup.ts';
import {
  checksumOrder,
  crateDependencies,
  planPublish,
  type PublishPlan,
  publishStagesOf,
} from './publish-plan.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import { findRepositoryRoot } from './repository-root.ts';
import {
  githubTestRunner,
  namespaceTestRunnerLabels,
} from './test-runner-labels.ts';

//region Fixtures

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
const registry: CrateRegistry = await loadCrateRegistry({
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
 The repository snapshot whose pin files name the crates each crate builds on.
 */
const shippedFiles = await readRepositoryReleaseFiles({ root });

/**
 A detection in which the named crates publish at the given versions and every other crate is idle.

 @param publishing - version of each publishing crate

 @param failed - crates whose state could not be computed

 @returns the detection

 @example
 ```ts
 detectionOf({ publishing: { 'monochromatic-lint': '0.2.7' } });
 ```
 */
function detectionOf({
  publishing,
  failed = [],
}: {
  readonly publishing: Readonly<Record<string, string>>;
  readonly failed?: readonly string[];
}): PublishStateDetection {
  return {
    crates: new Map([...registry.keys()].map(function stateOf(crate): readonly [string, CratePublishState] {
      const version = publishing[crate];
      if (failed.includes(crate))
        return [
          crate,
          {
            shouldPublish: false,
            version: '',
            goesToCratesIo: false,
            beforeVersion: '',
            error: 'unreadable',
          },
        ];
      return [
        crate,
        {
          shouldPublish: version !== undefined,
          version: version ?? '1.0.0',
          goesToCratesIo: goesToCratesIo(version ?? '1.0.0'),
          beforeVersion: '',
        },
      ];
    })),
    failedCrates: [...failed],
  };
}

/**
 A tag lookup that finds no tag.

 @returns that the tag is absent
 */
async function absentTag() {
  return foundValue(false);
}

/**
 The plan of a real run over the shipped registry with no tag taken.

 @param publishing - version of each publishing crate

 @param dryRun - whether the run is a rehearsal

 @returns the plan

 @example
 ```ts
 await planOf({ publishing: { 'forbidden-strings': '0.7.1' } });
 ```
 */
async function planOf({
  publishing,
  dryRun = false,
}: {
  readonly publishing: Readonly<Record<string, string>>;
  readonly dryRun?: boolean;
}): Promise<PublishPlan> {
  return await planPublish({
    registry,
    repositoryFiles: shippedFiles,
    detection: detectionOf({ publishing }),
    dryRun,
    tagExists: absentTag,
  });
}

/**
 The crates of each publish stage.

 @param plan - the plan

 @returns crate names by stage

 @example
 ```ts
 stagesOf(plan);
 ```
 */
function stagesOf(plan: PublishPlan): readonly (readonly string[])[] {
  return plan.publishStages.map(function namesOf(legs) {
    return legs.map(function crateOf(leg) {
      return leg.crate;
    });
  });
}

/**
 Every crate of the registry at one plain version, which goes to crates.io.
 */
const everyCrate: Readonly<Record<string, string>> = Object.fromEntries([...registry.keys()].map(function atVersion(crate) {
  return [
    crate,
    '9.9.9',
  ];
}));

/**
 Versions the label rule does not read as alphas: the three it names beside alpha, and forms that only look like one.
 */
const notAlphaVersions: readonly string[] = [
  '1.0.0',
  '1.0.0-rc.1',
  '1.0.0-beta.1',
  '1.0.0-alpha',
  '1.0.0-Alpha.1',
  '1.0.0-alpha.1.2',
  '1.0.0-alphabet.1',
  '1.0.0-dev.alpha.1',
  '1.0.0+alpha.1',
];

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: planPublish.name,
      children: [
        it({
          name: 'gives a crate dispatched alone a publish job of the first stage, whatever it builds on',
          fn: async () => {
            const plan = await planOf({ publishing: { 'monochromatic-file-enforcer-cli': '0.2.0' } });
            expect(stagesOf(plan)).toEqual([
              ['monochromatic-file-enforcer-cli'],
              [],
              [],
            ]);
          },
        }),
        it({
          name: 'uploads a crate after every crate it builds on that the same run uploads',
          fn: async () => {
            const plan = await planOf({
              publishing: {
                'forbidden-regex': '0.1.4',
                'forbidden-strings': '0.7.1',
                'monochromatic-git-policy-cli': '0.7.0',
                'monochromatic-jsonc-edit': '0.2.0',
                'monochromatic-file-enforcer': '0.2.0',
                'monochromatic-file-enforcer-cli': '0.2.0',
              },
            });
            expect(stagesOf(plan)).toEqual([
              [
                'forbidden-regex',
                'monochromatic-jsonc-edit',
              ].toSorted(function byRegistry(left, right) {
                const order = [...registry.keys()];
                return order.indexOf(left) - order.indexOf(right);
              }),
              [
                'forbidden-strings',
                'monochromatic-file-enforcer',
              ],
              [
                'monochromatic-git-policy-cli',
                'monochromatic-file-enforcer-cli',
              ],
            ]);
          },
        }),
        it({
          name: 'orders nothing after a version that does not go to crates.io, which uploads nothing',
          fn: async () => {
            const plan = await planOf({
              publishing: {
                'monochromatic-jsonc-edit': '0.2.0-alpha.1',
                'monochromatic-file-enforcer': '0.2.0',
              },
            });
            expect(stagesOf(plan)).toEqual([
              ['monochromatic-file-enforcer'],
              [],
              [],
            ]);
          },
        }),
        it({
          name: 'plans every crate of the shipped registry at once within the workflow\'s publish jobs',
          fn: async () => {
            const plan = await planOf({ publishing: everyCrate });
            expect(plan.publishStages).toHaveLength(publishStageCount);
            expect(stagesOf(plan).flat().toSorted()).toEqual([...registry.keys()].toSorted());
            // Every crate with a release gets one build per target, one for its source package, and one release.
            const shipping = [...registry].filter(function ships([, entry]) {
              return entry.publishSettings.githubRelease !== undefined;
            });
            expect(plan.releases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(shipping.map(function nameOf([crate]) {
              return crate;
            }));
            expect(plan.builds).toHaveLength(shipping.reduce(
              function count(total, [, entry]) {
                const release = entry.publishSettings.githubRelease;
                return total + (release?.builds.length ?? 0) + (release?.sourcePackage === true ? 1 : 0);
              },
              0,
            ));
          },
        }),
        it({
          name: 'publishes and releases nothing that builds on a crate whose state could not be computed, and still builds it',
          fn: async () => {
            const plan = await planPublish({
              registry,
              repositoryFiles: shippedFiles,
              detection: detectionOf({
                publishing: {
                  'monochromatic-file-enforcer-cli': '0.2.0',
                  'monochromatic-chromapm': '0.4.0',
                },
                failed: ['monochromatic-xml-edit'],
              }),
              dryRun: false,
              tagExists: absentTag,
            });
            expect(plan.held).toEqual([{
              crate: 'monochromatic-file-enforcer-cli',
              unread: ['monochromatic-xml-edit'],
            }]);
            expect(stagesOf(plan).flat()).toEqual(['monochromatic-chromapm']);
            expect(plan.releases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(['monochromatic-chromapm']);
            expect(plan.builds.some(function held(leg) {
              return leg.crate === 'monochromatic-file-enforcer-cli';
            })).toBe(true);
          },
        }),
        it({
          name: 'builds and releases nothing for a version whose tag exists, unless the run is a rehearsal',
          fn: async () => {
            const asked: string[] = [];
            const request = {
              registry,
              repositoryFiles: shippedFiles,
              detection: detectionOf({ publishing: { 'monochromatic-cargo-shadow': '0.1.6' } }),
              tagExists: async function taken(tag: string) {
                asked.push(tag);
                return foundValue(true);
              },
            };
            const real = await planPublish({
              ...request,
              dryRun: false,
            });
            expect(asked).toEqual(['monochromatic-cargo-shadow-v0.1.6']);
            expect(real.builds).toEqual([]);
            expect(real.releases).toEqual([]);
            expect(stagesOf(real).flat()).toEqual(['monochromatic-cargo-shadow']);
            const rehearsal = await planPublish({
              ...request,
              dryRun: true,
            });
            expect(rehearsal.builds).toHaveLength(4);
            expect(rehearsal.releases).toEqual([]);
          },
        }),
        it({
          name: 'asks no tag for a crate whose release is made whatever tag exists',
          fn: async () => {
            const asked: string[] = [];
            const plan = await planPublish({
              registry,
              repositoryFiles: shippedFiles,
              detection: detectionOf({ publishing: { 'forbidden-strings': '0.7.1' } }),
              dryRun: false,
              tagExists: async function taken(tag: string) {
                asked.push(tag);
                return foundValue(true);
              },
            });
            expect(asked).toEqual([]);
            expect(plan.releases).toHaveLength(1);
          },
        }),
        it({
          name: 'builds and releases nothing for a crate whose tag could not be looked up, and reports it',
          fn: async () => {
            const plan = await planPublish({
              registry,
              repositoryFiles: shippedFiles,
              detection: detectionOf({ publishing: { 'monochromatic-before-enter': '0.2.0' } }),
              dryRun: true,
              tagExists: async function failing() {
                return missingValue('rate limited');
              },
            });
            expect(plan.failedTagLookups).toEqual([{
              crate: 'monochromatic-before-enter',
              reason: 'rate limited',
            }]);
            expect(plan.builds).toEqual([]);
            expect(stagesOf(plan).flat()).toEqual(['monochromatic-before-enter']);
          },
        }),
        it({
          name: 'runs the speed check a releasing crate names, in a rehearsal too, and none otherwise',
          fn: async () => {
            const prompt = await planOf({
              publishing: { 'monochromatic-async-prompt': '0.2.0' },
              dryRun: true,
            });
            expect(prompt.speedChecks).toEqual(['async-prompt-speed']);
            const other = await planOf({ publishing: { 'monochromatic-lint': '0.6.0' } });
            expect(other.speedChecks).toEqual([]);
          },
        }),
        it({
          name: 'gives an alpha whose crate has a speed task and no speed check of its own a speed job, and no crate without one',
          fn: async () => {
            const crate = 'monochromatic-before-enter';
            const version = '0.1.0-alpha.17';
            const plan = await planOf({ publishing: { [crate]: version, }, });
            expect(plan.tests,).toEqual([],);
            expect(plan.speedTests,).toEqual([{
              crate,
              version,
              directory: 'package/before-enter/cli',
              runner: githubTestRunner,
              namespaceMachine: false,
            },],);
            expect(plan.alphaPublishes[0]?.requiresSpeedPass,).toBe(true,);
            expect(plan.alphaReleases[0]?.requiresSpeedPass,).toBe(true,);
            const prompt = await planOf({
              publishing: { 'monochromatic-async-prompt': '0.1.0-alpha.16', },
              dryRun: true,
            });
            expect(prompt.speedTests,).toEqual([],);
            expect(prompt.speedChecks,).toEqual(['async-prompt-speed',],);
            const plain = await planOf({ publishing: { 'monochromatic-lint': '0.6.0', }, });
            expect(plain.speedTests,).toEqual([],);
            expect(plain.publishStages.flat()[0]?.requiresSpeedPass,).toBe(false,);
          },
        }),
        it({
          name: 'gives a release the tag, the title and the notes of the crate, saying where the version is',
          fn: async () => {
            const plan = await planOf({
              publishing: {
                'monochromatic-chromapm': '0.4.0-alpha.1',
                'monochromatic-nested-wayland-session': '0.8.0',
              },
            });
            const [chromapm] = plan.alphaReleases;
            const [wayland] = plan.releases;
            expect(chromapm?.tag).toBe('monochromatic-chromapm-v0.4.0-alpha.1');
            expect(chromapm?.title).toBe('chromapm v0.4.0-alpha.1');
            expect(chromapm?.notes).toBe('chromapm v0.4.0-alpha.1, from the monochromatic-chromapm crate. Not published to crates.io: a version labelled alpha or beta goes to GitHub releases only. Linux (x86_64 and aarch64, gnu and static musl) and macOS arm64. Verify an archive with sha256sum --check against the checksums file or with gh attestation verify.');
            expect(wayland?.title).toBe('nested-wayland-session v0.8.0');
            expect(wayland?.notes).toBe('monochromatic-nested-wayland-session v0.8.0. crates.io: https://crates.io/crates/monochromatic-nested-wayland-session/0.8.0. Linux only (x86_64 and aarch64 gnu). Verify an archive with sha256sum --check against the checksums file or with gh attestation verify.');
          },
        }),
        it({
          name: 'plans the alpha of a library as one source package, which its release holds alone, and compiles nothing',
          fn: async () => {
            const crate = 'monochromatic-desktop-notification';
            const version = '0.1.0-alpha.1';
            const plan = await planOf({ publishing: { [crate]: version } });
            expect(plan.tests).toEqual([]);
            expect(plan.alphaPublishes.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([crate]);
            expect(plan.builds).toHaveLength(1);
            const [build] = plan.builds;
            expect(build?.sourcePackage).toBe(true);
            expect(build?.bins).toEqual([]);
            expect(build?.target).toBe(sourcePackageTarget);
            // Cargo names the package and the folder in it, so the program that copies it can only find it by these.
            expect(build?.stage).toBe(`${crate}-${version}`);
            expect(build?.archive).toBe(`${crate}-${version}.crate`);
            const [release] = plan.alphaReleases;
            expect(release?.tag).toBe(`${crate}-v${version}`);
            expect(release?.title).toBe(`${crate} v${version}`);
            expect(release?.archives).toEqual([`${crate}-${version}.crate`]);
            expect(release?.notes).toContain('Not published to crates.io');
            expect(release?.notes).toContain('name its folder as a path dependency');
          },
        }),
        it({
          name: 'says of no program how to take a source package, and packs none for it',
          fn: async () => {
            const plan = await planOf({ publishing: { 'monochromatic-chromapm': '0.4.0-alpha.1' } });
            expect(plan.alphaReleases[0]?.notes).not.toContain('source package');
            expect(plan.builds.some(function packsSource({ sourcePackage }) {
              return sourcePackage;
            })).toBe(false);
          },
        }),
        it({
          name: 'tells a release whether its version goes to crates.io, where the release is made only from the source crates.io holds',
          fn: async () => {
            const plan = await planOf({
              publishing: {
                'monochromatic-chromapm': '0.4.0-alpha.1',
                'monochromatic-nested-wayland-session': '0.8.0',
              },
            });
            const [chromapm] = plan.alphaReleases;
            const [wayland] = plan.releases;
            expect(chromapm?.toCratesIo).toBe(false);
            expect(wayland?.toCratesIo).toBe(true);
          },
        }),
        it({
          name: 'tests every crate it publishes, in a rehearsal too, except those the registry names untested',
          fn: async () => {
            for (const dryRun of [false, true]) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one plan at a time keeps a failure's run named.
              const plan = await planOf({
                publishing: everyCrate,
                dryRun,
              });
              /**
               Every crate with a publish job, in any stage.
               */
              const published = plan.publishStages
                .flat()
                .map(function crateOf(leg) {
                  return leg.crate;
                })
                .toSorted();
              /**
               The crates of those the registry names untested.
               */
              const untested = published.filter(function isNamedUntested(crate) {
                return registry.get(crate)?.publishSettings.notTestedBecause !== '';
              });
              expect(plan.tests
                .map(function crateOf(leg) {
                  return leg.crate;
                })
                .toSorted()).toEqual(published.filter(function isTested(crate) {
                  return !untested.includes(crate);
                }));
              // No crate is one today; the jobs that publish one would hear why from their matrix entry.
              expect(untested).toEqual([]);
              for (const leg of plan.publishStages.flat())
                expect(leg.notTestedBecause).toBe(registry.get(leg.crate)?.publishSettings.notTestedBecause);
              for (const leg of plan.releases)
                expect(leg.notTestedBecause).toBe(registry.get(leg.crate)?.publishSettings.notTestedBecause);
            }
          },
        }),
        it({
          name: 'gives a test job the folder of its crate',
          fn: async () => {
            const plan = await planOf({ publishing: { 'monochromatic-nested-wayland-session': '0.1.0' } });
            expect(plan.tests).toEqual([{
              crate: 'monochromatic-nested-wayland-session',
              version: '0.1.0',
              directory: 'package/nested-wayland-session/cli',
              runner: githubTestRunner,
              namespaceMachine: false,
            }]);
          },
        }),
        it({
          name: 'gives an alpha no test job, and plans its publish and release jobs apart from those that wait for tests',
          fn: async () => {
            const plan = await planOf({ publishing: { 'monochromatic-nested-wayland-session': '0.1.0-alpha.1' } });
            expect(plan.tests).toEqual([]);
            expect(stagesOf(plan).flat()).toEqual([]);
            expect(plan.releases).toEqual([]);
            expect(plan.alphaPublishes.map(function markOf(leg) {
              return [
                leg.crate,
                leg.alpha,
              ];
            })).toEqual([[
              'monochromatic-nested-wayland-session',
              true,
            ]]);
            expect(plan.alphaReleases.map(function markOf(leg) {
              return [
                leg.crate,
                leg.alpha,
              ];
            })).toEqual([[
              'monochromatic-nested-wayland-session',
              true,
            ]]);
          },
        }),
        it({
          name: 'holds no alpha behind the tests of a release of the same push',
          fn: async () => {
            const plan = await planOf({
              publishing: {
                'monochromatic-nested-wayland-session': '0.1.0-alpha.1',
                'monochromatic-chromapm': '0.4.0',
              },
            });
            expect(plan.tests.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(['monochromatic-chromapm']);
            expect(stagesOf(plan).flat()).toEqual(['monochromatic-chromapm']);
            expect(plan.releases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(['monochromatic-chromapm']);
            expect(plan.alphaPublishes.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(['monochromatic-nested-wayland-session']);
            expect(plan.alphaReleases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual(['monochromatic-nested-wayland-session']);
          },
        }),
        it({
          name: 'tests an alpha of a crate whose entry says its alphas need their tests, and puts its release in the tested list',
          fn: async () => {
            const crate = 'monochromatic-git-policy-cli';
            const version = '0.6.1-alpha.150';
            expect(registry.get(crate)?.publishSettings.alphasNeedTests).toBe(true);
            const plan = await planOf({ publishing: { [crate]: version } });
            expect(plan.tests).toEqual([{
              crate,
              version,
              directory: 'package/git-policy/cli',
              runner: namespaceTestRunnerLabels,
              namespaceMachine: true,
            }]);
            expect(plan.alphaPublishes.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([crate]);
            expect(plan.alphaReleases).toEqual([]);
            expect(plan.releases).toEqual([]);
            const [release] = plan.testedAlphaReleases;
            expect(release?.crate).toBe(crate);
            expect(release?.alpha).toBe(true);
            expect(release?.requiresTestPass).toBe(true);
          },
        }),
        it({
          name: 'gives the wrapper\'s test job the Namespace machine and another crate\'s test job GitHub\'s ubuntu-latest',
          fn: async () => {
            const wrapper = 'monochromatic-git-policy-cli';
            const other = 'monochromatic-nested-wayland-session';
            const plan = await planOf({
              publishing: {
                [wrapper]: '0.6.1',
                [other]: '0.1.0',
              },
            });
            expect(plan.tests.map(function runnerOf(leg) {
              return [leg.crate, leg.runner, leg.namespaceMachine];
            })).toEqual([
              [wrapper, namespaceTestRunnerLabels, true],
              [other, githubTestRunner, false],
            ]);
          },
        }),
        it({
          name: 'keeps the release of another alpha out of the wrapper alpha\'s test wait',
          fn: async () => {
            const testedCrate = 'monochromatic-git-policy-cli';
            const otherCrate = 'monochromatic-nested-wayland-session';
            const plan = await planOf({
              publishing: {
                [testedCrate]: '0.6.1-alpha.150',
                [otherCrate]: '0.1.0-alpha.1',
              },
            });
            expect(plan.tests.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([testedCrate]);
            expect(plan.testedAlphaReleases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([testedCrate]);
            expect(plan.alphaReleases.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([otherCrate]);
            expect(plan.alphaReleases[0]?.requiresTestPass).toBe(false);
            expect(plan.testedAlphaReleases[0]?.requiresTestPass).toBe(true);
          },
        }),
        it({
          name: 'tests a tested alpha in a rehearsal too, which plans no release',
          fn: async () => {
            const crate = 'monochromatic-git-policy-cli';
            const plan = await planOf({
              publishing: { [crate]: '0.6.1-alpha.150' },
              dryRun: true,
            });
            expect(plan.tests.map(function crateOf(leg) {
              return leg.crate;
            })).toEqual([crate]);
            expect(plan.builds.length).toBeGreaterThan(0);
            expect(plan.testedAlphaReleases).toEqual([]);
            expect(plan.alphaReleases).toEqual([]);
          },
        }),
        it({
          name: 'never sends a version that is not an alpha the way of an alpha, whatever it looks like',
          fn: async () => {
            for (const version of notAlphaVersions) {
              // oxlint-disable-next-line eslint/no-await-in-loop -- one plan at a time keeps a failure's version named.
              const plan = await planOf({ publishing: { 'monochromatic-nested-wayland-session': version } });
              expect([
                version,
                plan.alphaPublishes.length,
                plan.alphaReleases.length,
              ]).toEqual([
                version,
                0,
                0,
              ]);
              expect(plan.tests.map(function versionOf(leg) {
                return leg.version;
              })).toEqual([version]);
              for (const leg of plan.publishStages.flat())
                expect(leg.alpha).toBe(false);
              for (const leg of plan.releases)
                expect(leg.alpha).toBe(false);
              expect(stagesOf(plan).flat()).toEqual(['monochromatic-nested-wayland-session']);
              expect(plan.releases).toHaveLength(1);
            }
          },
        }),
        it({
          name: 'makes every release but those of forbidden-strings and monochromatic-lint wait for its publish job',
          fn: async () => {
            const plan = await planOf({ publishing: everyCrate });
            const waiting = plan.releases.filter(function free(leg) {
              return !leg.requiresPublishPass;
            }).map(function crateOf(leg) {
              return leg.crate;
            });
            expect(waiting.toSorted()).toEqual([
              'forbidden-strings',
              'monochromatic-lint',
            ]);
          },
        }),
      ],
    }),
    describe({
      name: 'the binaries of a build',
      children: [
        it({
          name: 'are exactly the checkBins of the crate\'s registry entry, in their order, for every build of the shipped registry',
          fn: async () => {
            const plan = await planOf({ publishing: everyCrate });
            expect(plan.builds.length).toBeGreaterThan(0);
            for (const build of plan.builds)
              expect(build.bins).toEqual(registry.get(build.crate)?.checkBins);
          },
        }),
        it({
          name: 'are both of an entry that names two, whose release title takes the first',
          fn: async () => {
            const two = parseCrateRegistry(JSON.stringify({
              a: {
                crateDir: 'package/a',
                scope: 'a',
                checkBins: [
                  'a',
                  'a-helper',
                ],
                githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'ubuntu-24.04' } },
              },
            }));
            const plan = await planPublish({
              registry: two,
              repositoryFiles: shippedFiles,
              detection: {
                crates: new Map([[
                  'a',
                  {
                    shouldPublish: true,
                    version: '1.0.0',
                    goesToCratesIo: true,
                    beforeVersion: '',
                  },
                ]]),
                failedCrates: [],
              },
              dryRun: false,
              tagExists: absentTag,
            });
            expect(plan.builds.map(function binsOfBuild(build) {
              return build.bins;
            })).toEqual([[
              'a',
              'a-helper',
            ]]);
            expect(plan.releases[0]?.title).toBe('a v1.0.0');
          },
        }),
      ],
    }),
    describe({
      name: checksumOrder.name,
      children: [
        it({
          name: 'lists the .tar.gz archives by name and then the .zip ones, or all by name',
          fn: async () => {
            const archives = [
              'c-x86_64.tar.gz',
              'c-aarch64.zip',
              'c-aarch64.tar.gz',
            ];
            expect(checksumOrder({
              archives,
              checksumsByName: false,
            })).toEqual([
              'c-aarch64.tar.gz',
              'c-x86_64.tar.gz',
              'c-aarch64.zip',
            ]);
            expect(checksumOrder({
              archives,
              checksumsByName: true,
            })).toEqual([
              'c-aarch64.tar.gz',
              'c-aarch64.zip',
              'c-x86_64.tar.gz',
            ]);
          },
        }),
      ],
    }),
    describe({
      name: crateDependencies.name,
      children: [
        it({
          name: 'reads through the pin files what each crate builds on, directly or through another',
          fn: async () => {
            expect([...crateDependencies({
              registry,
              repositoryFiles: shippedFiles,
            }).get('monochromatic-file-enforcer-cli') ?? []].toSorted()).toEqual([
              'monochromatic-browserslist',
              'monochromatic-dependency-catalog',
              'monochromatic-desktop-notification',
              'monochromatic-file-enforcer',
              'monochromatic-jsonc-edit',
              'monochromatic-xml-edit',
            ]);
          },
        }),
        it({
          name: 'refuses crates that build on each other, which no upload order satisfies',
          fn: async () => {
            const circular = parseCrateRegistry(JSON.stringify({
              a: {
                crateDir: 'package/a',
                scope: 'a',
              },
              b: {
                crateDir: 'package/b',
                scope: 'b',
              },
            }));
            const repositoryFiles = {
              filesOf: function filesOf({ crateName }: { readonly crateName: string }) {
                const pinFiles = crateName === 'a' ? ['package/b/Cargo.toml'] : ['package/a/Cargo.toml'];
                return {
                  pinFiles,
                  lockDirectories: [],
                };
              },
            };
            let caught: unknown;
            try {
              crateDependencies({
                registry: circular,
                repositoryFiles,
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
          },
        }),
      ],
    }),
    describe({
      name: publishStagesOf.name,
      children: [
        it({
          name: 'refuses a chain longer than the workflow has publish jobs, naming what to add',
          fn: async () => {
            const chain = ['a', 'b', 'c', 'd'];
            const dependencies = new Map(chain.map(function onTheOneBefore(crate, index) {
              return [
                crate,
                new Set(chain.slice(0, index)),
              ];
            }));
            let caught: unknown;
            try {
              publishStagesOf({
                uploading: chain,
                dependencies,
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('publishStageCount');
          },
        }),
      ],
    }),
  ],
});
