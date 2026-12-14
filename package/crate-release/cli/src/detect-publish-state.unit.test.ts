import { spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve as resolvePath,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CrateEntry,
  type CrateRegistry,
  loadCrateRegistry,
  registryCrateNames,
} from './crate-registry.ts';
import {
  alreadyOnCratesIoNotice,
  detectionErrorSeparator,
  detectionOutputFields,
  detectProgramPath,
  dispatchEventName,
  maximumShaLength,
  publishStateFields,
  pushEventName,
} from './constants.ts';
import {
  type CratePublishState,
  declaredOutputNames,
  type DetectionEffects,
  type DetectionInputs,
  detectCrateState,
  detectPublishState,
  hasPrePushHead,
  indexPathOf,
  manifestOf,
  outputName,
  type PublishStateDetection,
} from './detect-publish-state.ts';
import {
  describeCrateState,
  outputFileText,
  publishStateOutputs,
} from './detect-publish-outputs.ts';
import { CrateReleaseError } from './error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { findRepositoryRoot } from './repository-root.ts';
import { createStubFixture } from './stub-tools-fixture.ts';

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
 The crate whose manifest every arm of this file writes first, named because it is a crate of the registry and not
 because anything about it is special.
 */
const crate = 'monochromatic-lint';

/**
 A version that goes to crates.io, which is the label the index question is asked for.
 */
const plainVersion = '0.2.7';

/**
 A release candidate, which also goes to crates.io.
 */
const releaseCandidateVersion = '0.2.7-rc.1';

/**
 An alpha version, which never goes to crates.io, so the index is not asked.
 */
const alphaVersion = '0.2.7-alpha.1';

/**
 The crate whose whole chain stays idle for a version the crates.io index already lists, which is the only crate the
 index is asked about.
 */
const scannedCrate = 'forbidden-strings';

/**
 The version a push started from in these fixtures.
 */
const beforeVersion = '0.2.6';

/**
 The commit a push started from in these fixtures.

 It stands for no commit any program printed: it is an input the decision passes to `git`, and the effects here answer
 for it.
 */
const beforeSha = '1111111111111111111111111111111111111111';

/**
 A manifest as a crate's registry entry leads to it.

 @param name - crate name

 @returns the repository-relative manifest path

 @throws Error when the registry lists no such crate
 */
function manifestOfCrate(name: string): string {
  /**
   The crate's registry entry.
   */
  const entry = registry.get(name);
  if (entry === undefined)
    throw new Error(`the registry lists no crate ${name}`);
  return manifestOf(entry);
}

/**
 A manifest that holds one version, written the way a crate manifest writes it.
 */
function manifestText(version: string): string {
  return `[package]\nname = "a crate"\nversion = "${version}"\n`;
}

/**
 What one fake run of the effects recorded.
 */
type RecordedEffects = {
  /**
   Commits the decision asked to be made readable.
   */
  readonly commits: string[];
  /**
   The index questions asked, each as the crate and the version.
   */
  readonly questions: readonly (readonly [
    string,
    string,
  ])[];
};

/**
 Effects that answer from a map of manifest texts and index answers, so a test decides without a repository, a
 network or a program.
 */
function fakeEffects({
  workingTree = new Map<string, string>(),
  atCommits = new Map<string, Map<string, string>>(),
  listedVersions = new Set<string>(),
  unreadableCommit,
}: {
  readonly workingTree?: ReadonlyMap<string, string>;
  readonly atCommits?: ReadonlyMap<string, ReadonlyMap<string, string>>;
  readonly listedVersions?: ReadonlySet<string>;
  readonly unreadableCommit?: string;
} = {}): DetectionEffects & RecordedEffects {
  /**
   Commits the decision asked to be made readable.
   */
  const commits: string[] = [];
  /**
   Index questions asked.
   */
  const questions: [string, string][] = [];
  return {
    commits,
    questions,
    readWorkingManifest: async function readWorkingManifest({ manifest }) {
      /**
       The manifest text the working tree holds.
       */
      const text = workingTree.get(manifest);
      if (text === undefined)
        throw new Error(`ENOENT: no such file or directory, open '${manifest}'`);
      return text;
    },
    ensureCommit: async function ensureCommit(commit) {
      commits.push(commit);
      if (commit === unreadableCommit)
        throw new Error('fatal: could not fetch the commit');
    },
    readManifestAtCommit: async function readManifestAtCommit({ commit, manifest }) {
      /**
       The tree that commit held, when the fixture has one.
       */
      const tree = atCommits.get(commit);
      /**
       The manifest text at that commit.
       */
      const text = tree?.get(manifest);
      return text === undefined
        ? missingValue(`commit ${commit} holds no ${manifest}`)
        : foundValue(text);
    },
    indexListsVersion: async function indexListsVersion({ crate: name, version }) {
      questions.push([
        name,
        version,
      ]);
      return listedVersions.has(`${name}@${version}`);
    },
  };
}

/**
 The inputs of a push whose pre-push head is a known commit.
 */
function pushInputs(): DetectionInputs {
  return {
    eventName: pushEventName,
    beforeSha,
    selectedCrate: '',
  };
}

//endregion Fixtures

//region The names the workflow and the program share

await describe({
  name: '',
  children: [
    describe({
      name: 'the output names',
      children: [
        it({
          name: 'writes a crate\'s hyphens as underscores, because an expression reads a hyphen as a subtraction',
          fn: async () => {
            expect(outputName({
              crate: 'forbidden-strings',
              field: publishStateFields.version
            })).toBe('forbidden_strings_version');
          },
        }),
        it({
          name: 'declares three outputs per crate of the registry and the two that report a failure, in registry order',
          fn: async () => {
            /**
             The declared names.
             */
            const declared = declaredOutputNames(registry);
            expect(declared).toHaveLength((registry.size * 4) + 2);
            expect(declared.slice(
              0,
              4
            )).toEqual([
              'forbidden_strings_should_publish',
              'forbidden_strings_version',
              'forbidden_strings_goes_to_crates_io',
              'forbidden_strings_detected',
            ]);
            expect(declared.slice(-2)).toEqual([
              detectionOutputFields.failed,
              detectionOutputFields.errors,
            ]);
          },
        }),
        it({
          name: 'refuses a registry in which two crate names would write one output name',
          fn: async () => {
            /**
             A registry whose two crate names differ only in hyphen against underscore.
             */
            const colliding: CrateRegistry = new Map([
              [
                'a-b',
                registry.get(crate) as CrateEntry,
              ],
              [
                'a_b',
                registry.get(crate) as CrateEntry,
              ],
            ]);
            /**
             What the detection threw.
             */
            let caught: unknown;
            try {
              await detectPublishState({
                registry: colliding,
                inputs: {
                  eventName: dispatchEventName,
                  beforeSha: '',
                  selectedCrate: 'a-b',
                },
                effects: fakeEffects(),
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('"a-b"');
            expect((caught as Error).message).toContain('"a_b"');
          },
        }),
      ],
    }),
    describe({
      name: 'the crates.io index path of a crate',
      children: ([
        [
          'a',
          '1/a',
        ],
        [
          'ab',
          '2/ab',
        ],
        [
          'abc',
          '3/a/abc',
        ],
        [
          'abcd',
          'ab/cd/abcd',
        ],
        [
          'forbidden-strings',
          'fo/rb/forbidden-strings',
        ],
        [
          'Monochromatic-Lint',
          'mo/no/monochromatic-lint',
        ],
      ] as const).map(function indexPathCase([name, expected]) {
        return it({
          name: `files ${JSON.stringify(name)} at ${expected}`,
          fn: async () => {
            expect(indexPathOf(name)).toBe(expected);
          },
        });
      }),
    }),
    describe({
      name: 'the pre-push head',
      children: [
        it({
          name: 'reads an empty revision and the all-zero revision as no pre-push head, so a first push publishes',
          fn: async () => {
            expect(hasPrePushHead('')).toBe(false);
            /**
             GitHub reports an all-zero object name for a first push.
             */
            const firstPush = '0'.repeat(maximumShaLength);
            expect(hasPrePushHead(firstPush)).toBe(false);
            expect(hasPrePushHead(beforeSha)).toBe(true);
          },
        }),
      ],
    }),
  ],
});

//endregion The names the workflow and the program share

//region The dispatch arm

await describe({
  name: 'a manual dispatch',
  children: [
    it({
      name: 'publishes the crate it names, whatever version its manifest holds, and reads no commit',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(plainVersion),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: {
            eventName: dispatchEventName,
            beforeSha: '',
            selectedCrate: crate,
          },
          effects,
        });
        expect(state.shouldPublish).toBe(true);
        expect(state.version).toBe(plainVersion);
        expect(state.goesToCratesIo).toBe(true);
        expect(state.beforeVersion).toBe('');
        expect(effects.commits).toEqual([]);
        expect(effects.questions).toEqual([]);
      },
    }),
    it({
      name: 'publishes no other crate of the registry',
      fn: async () => {
        /**
         Every crate's manifest, each holding the same version.
         */
        const workingTree = new Map(registryCrateNames(registry).map(function manifestFor(name) {
          return [
            manifestOfCrate(name),
            manifestText(plainVersion),
          ] as const;
        }));
        /**
         What the detection decided.
         */
        const detection = await detectPublishState({
          registry,
          inputs: {
            eventName: dispatchEventName,
            beforeSha: '',
            selectedCrate: crate,
          },
          effects: fakeEffects({ workingTree }),
        });
        expect([...detection.crates].filter(function publishes([, state]) {
          return state.shouldPublish;
        })
          .map(function nameOf([name]) {
            return name;
          })).toEqual([crate]);
        expect(detection.failedCrates).toEqual([]);
      },
    }),
    it({
      name: 'sends an alpha and a release candidate to the outputs the publish chain reads, and asks the index for neither',
      fn: async () => {
        /**
         Each case has its own effects and no index lookup.
         */
        const cases = [
          [alphaVersion, false],
          [releaseCandidateVersion, true],
          [plainVersion, true],
        ] as const;
        await Promise.all(cases.map(async function checkDispatch([version, goes]) {
          /**
           What the effects recorded.
           */
          const effects = fakeEffects({
            workingTree: new Map([
              [
                manifestOfCrate(crate),
                manifestText(version),
              ],
            ]),
          });
          /**
           The state of that crate.
           */
          const state = await detectCrateState({
            crate,
            manifest: manifestOfCrate(crate),
            inputs: {
              eventName: dispatchEventName,
              beforeSha: '',
              selectedCrate: crate,
            },
            effects,
          });
          expect(state.shouldPublish).toBe(true);
          expect(state.goesToCratesIo).toBe(goes);
          expect(effects.questions).toEqual([]);
        }));
      },
    }),
  ],
});

//endregion The dispatch arm

//region The push arm

await describe({
  name: 'a push',
  children: [
    it({
      name: 'publishes a crate whose manifest version changed, and names the version it started from',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(plainVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(crate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects,
        });
        expect(state.shouldPublish).toBe(true);
        expect(state.version).toBe(plainVersion);
        expect(state.beforeVersion).toBe(beforeVersion);
      },
    }),
    it({
      name: 'fetches the base once and finishes each Git read before starting another',
      fn: async () => {
        /**
         Every crate's manifest, each holding a version the push bumped.
         */
        const workingTree = new Map(registryCrateNames(registry).map(function manifestFor(name) {
          return [
            manifestOfCrate(name),
            manifestText(plainVersion),
          ] as const;
        }));
        /**
         Every crate's manifest as the pre-push head held it.
         */
        const atCommit = new Map([...workingTree].map(function earlier([manifest]) {
          return [
            manifest,
            manifestText(beforeVersion),
          ] as const;
        }));
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree,
          atCommits: new Map([[beforeSha, atCommit]]),
        });
        /**
         Each read starts a Git process. Record the order on both sides of its await.
         */
        const reads: string[] = [];
        /**
         What the detection decided.
         */
        const detection = await detectPublishState({
          registry,
          inputs: pushInputs(),
          effects: {
            ...effects,
            readManifestAtCommit: async function recordRead(input) {
              reads.push(`start ${input.manifest}`);
              /**
               Even this in-memory read yields before the result becomes available.
               */
              const result = await effects.readManifestAtCommit(input);
              reads.push(`finish ${input.manifest}`);
              return result;
            },
          },
        });
        expect(reads).toEqual([...workingTree.keys()].flatMap(function oneRead(manifest) {
          return [
            `start ${manifest}`,
            `finish ${manifest}`,
          ];
        }));
        expect(effects.commits).toEqual([beforeSha]);
        expect([...detection.crates.values()].every(function bumped(state) {
          return state.shouldPublish;
        })).toBe(true);
      },
    }),
    it({
      name: 'publishes nothing for a crate whose version the push left alone',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(beforeVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(crate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects,
        });
        expect(state.shouldPublish).toBe(false);
        expect(effects.questions).toEqual([]);
      },
    }),
    it({
      name: 'reads a crate the pre-push head did not hold as bumped, which is what a package move looks like',
      fn: async () => {
        /**
         The state of a crate whose manifest the pre-push commit does not hold.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects: fakeEffects({
            workingTree: new Map([
              [
                manifestOfCrate(crate),
                manifestText(plainVersion),
              ],
            ]),
            atCommits: new Map([
              [
                beforeSha,
                new Map(),
              ],
            ]),
          }),
        });
        expect(state.shouldPublish).toBe(true);
        expect(state.beforeVersion).toBe('');
      },
    }),
    it({
      name: 'publishes a first push, whose all-zero pre-push head names no commit, without reading one',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(plainVersion),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: {
            eventName: pushEventName,
            beforeSha: '0'.repeat(maximumShaLength),
            selectedCrate: '',
          },
          effects,
        });
        expect(state.shouldPublish).toBe(true);
        expect(effects.commits).toEqual([]);
      },
    }),
    it({
      name: 'asks the crates.io index for a pushed plain number and a pushed release candidate of the crate whose chain stays idle',
      fn: async () => {
        /**
         Both versions require an independent index lookup.
         */
        const versions = [
          plainVersion,
          releaseCandidateVersion,
        ];
        await Promise.all(versions.map(async function checkIndex(version) {
          /**
           What the effects recorded.
           */
          const effects = fakeEffects({
            workingTree: new Map([
              [
                manifestOfCrate(scannedCrate),
                manifestText(version),
              ],
            ]),
            atCommits: new Map([
              [
                beforeSha,
                new Map([
                  [
                    manifestOfCrate(scannedCrate),
                    manifestText(beforeVersion),
                  ],
                ]),
              ],
            ]),
          });
          await detectCrateState({
            crate: scannedCrate,
            manifest: manifestOfCrate(scannedCrate),
            inputs: pushInputs(),
            effects,
          });
          expect(effects.questions).toEqual([
            [
              scannedCrate,
              version,
            ],
          ]);
        }));
      },
    }),
    it({
      name: 'asks the index for no other crate, because their chains must still build and release a version it lists',
      fn: async () => {
        /**
         What the effects recorded for a crate the registry does not scan.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(plainVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(crate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
          listedVersions: new Set([`${crate}@${plainVersion}`]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects,
        });
        expect(state.shouldPublish).toBe(true);
        expect(effects.questions).toEqual([]);
      },
    }),
    it({
      name: 'asks the crates.io index for no pushed alpha, because an alpha never goes there',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(alphaVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(crate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects,
        });
        expect(state.shouldPublish).toBe(true);
        expect(state.goesToCratesIo).toBe(false);
        expect(effects.questions).toEqual([]);
      },
    }),
    it({
      name: 'publishes nothing for a version the crates.io index already lists, for the crate whose chain stays idle, and says so in a notice',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(scannedCrate),
              manifestText(plainVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(scannedCrate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
          listedVersions: new Set([`${scannedCrate}@${plainVersion}`]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate: scannedCrate,
          manifest: manifestOfCrate(scannedCrate),
          inputs: pushInputs(),
          effects,
        });
        expect(state.shouldPublish).toBe(false);
        expect(state.note).toBe(`${scannedCrate} ${plainVersion} ${alreadyOnCratesIoNotice}`);
        expect(describeCrateState({
          crate: scannedCrate,
          state
        })).toContain(state.note ?? '');
      },
    }),
    it({
      name: 'publishes a version the index could not be asked about, because an unlisted version is the one crates.io accepts',
      fn: async () => {
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({
          workingTree: new Map([
            [
              manifestOfCrate(crate),
              manifestText(plainVersion),
            ],
          ]),
          atCommits: new Map([
            [
              beforeSha,
              new Map([
                [
                  manifestOfCrate(crate),
                  manifestText(beforeVersion),
                ],
              ]),
            ],
          ]),
        });
        /**
         The state of that crate.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: pushInputs(),
          effects: {
            ...effects,
            indexListsVersion: async function unreachable() {
              return false;
            },
          },
        });
        expect(state.shouldPublish).toBe(true);
        expect(state.note).toBeUndefined();
      },
    }),
  ],
});

//endregion The push arm

//region One crate's failure

await describe({
  name: 'a crate whose state cannot be computed',
  children: [
    it({
      name: 'publishes nothing itself while every other crate is still computed and published',
      fn: async () => {
        /**
         The crate the tree holds, and the crate whose manifest it lacks.
         */
        const present = crate;
        const missing = 'monochromatic-xml-edit';
        /**
         Every crate's manifest but one.
         */
        const workingTree = new Map(registryCrateNames(registry)
          .filter(function holds(name) {
            return name !== missing;
          })
          .map(function manifestFor(name) {
            return [
              manifestOfCrate(name),
              manifestText(plainVersion),
            ] as const;
          }));
        /**
         What the effects recorded.
         */
        const effects = fakeEffects({ workingTree });
        /**
         What the detection decided.
         */
        const detection = await detectPublishState({
          registry,
          inputs: {
            eventName: dispatchEventName,
            beforeSha: '',
            selectedCrate: present,
          },
          effects,
        });
        /**
         The state of the crate whose manifest is absent.
         */
        const absent = detection.crates.get(missing);
        expect(absent?.error).toContain(manifestOfCrate(missing));
        expect(absent?.shouldPublish).toBe(false);
        expect(absent?.version).toBe('');
        expect(detection.failedCrates).toEqual([missing]);
        expect(detection.crates.get(present)
          ?.shouldPublish).toBe(true);
        expect(detection.crates.size).toBe(registry.size);
      },
    }),
    it({
      name: 'fails with the manifest path when its manifest holds no version in its package table',
      fn: async () => {
        /**
         The state of a crate whose manifest holds a dependency version but no package version.
         */
        const state = await detectCrateState({
          crate,
          manifest: manifestOfCrate(crate),
          inputs: {
            eventName: dispatchEventName,
            beforeSha: '',
            selectedCrate: crate,
          },
          effects: fakeEffects({
            workingTree: new Map([
              [
                manifestOfCrate(crate),
                '[dependencies]\na = { version = "1.0.0" }\n',
              ],
            ]),
          }),
        });
        expect(state.error).toContain('[package]');
        expect(state.shouldPublish).toBe(false);
      },
    }),
    it({
      name: 'names the crate whose state failed in the outputs, and puts the others in them as they were computed',
      fn: async () => {
        /**
         What the detection decided, with one crate's manifest absent.
         */
        const detection: PublishStateDetection = await detectPublishState({
          registry,
          inputs: {
            eventName: dispatchEventName,
            beforeSha: '',
            selectedCrate: crate,
          },
          effects: fakeEffects({
            workingTree: new Map([
              [
                manifestOfCrate(crate),
                manifestText(plainVersion),
              ],
            ]),
          }),
        });
        /**
         The outputs as the job writes them.
         */
        const outputs = Object.fromEntries(publishStateOutputs(detection));
        expect(outputs[detectionOutputFields.failed]).toBe('true');
        expect(outputs[detectionOutputFields.errors])
          .toBe(detection.failedCrates.join(detectionErrorSeparator));
        expect(outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('true');
        expect(outputs[outputName({
          crate,
          field: publishStateFields.version
        })]).toBe(plainVersion);
        expect(outputs[outputName({
          crate,
          field: publishStateFields.detected
        })]).toBe('true');
        expect(outputs[outputName({
          crate: 'monochromatic-xml-edit',
          field: publishStateFields.detected
        })]).toBe('false');
        expect(outputs[outputName({
          crate: 'monochromatic-xml-edit',
          field: publishStateFields.shouldPublish
        })]).toBe('false');
        expect(Object.keys(outputs).toSorted()).toEqual(declaredOutputNames(registry).toSorted());
      },
    }),
    it({
      name: 'fails the whole detection when the commit a push started from cannot be read, because every crate\'s answer rests on it',
      fn: async () => {
        /**
         What the detection threw.
         */
        let caught: unknown;
        try {
          await detectPublishState({
            registry,
            inputs: pushInputs(),
            effects: fakeEffects({ unreadableCommit: beforeSha }),
          });
        }
        catch (error) {
          caught = error;
        }
        expect(caught).toBeInstanceOf(CrateReleaseError);
        expect((caught as Error).message).toContain(beforeSha);
      },
    }),
    it({
      name: 'writes the failure and nothing else when an output value would carry a line break',
      fn: async () => {
        /**
         The state whose version text a manifest could hold.
         */
        const broken: CratePublishState = {
          shouldPublish: true,
          version: '1.0.0\n::error::forged',
          goesToCratesIo: true,
          beforeVersion: '',
        };
        /**
         What writing the outputs threw.
         */
        let caught: unknown;
        try {
          outputFileText(publishStateOutputs({
            crates: new Map([
              [
                crate,
                broken,
              ],
            ]),
            failedCrates: [],
          }));
        }
        catch (error) {
          caught = error;
        }
        expect(caught).toBeInstanceOf(CrateReleaseError);
      },
    }),
  ],
});

//endregion One crate's failure

//region The executable the detect job runs

/**
 How long one run of the program may take.

 The program starts `git` and `curl` through the fixture's stubs a few dozen times at most and this file's green runs
 take a second each, so a bound this wide still ends the suite by itself when a run wedges.
 */
const programTimeoutMilliseconds = 60_000;

/**
 The exits and streams of one finished program.
 */
type Finished = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Run a program to completion with a bound, and report how it ended.

 @param options - the program, its arguments, the working directory and the environment

 @returns the exit status and the two streams

 @throws Error when the run outlives its bound
 */
async function runProgram({
  program,
  args,
  cwd,
  env,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<Record<string, string>>;
}): Promise<Finished> {
  return await new Promise<Finished>(function start(resolve, reject) {
    /**
     The running program.
     */
    const running = spawn(
      program,
      [...args],
      {
        cwd,
        env: {
          ...process.env,
          ...env,
        },
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Both streams as they arrive.
     */
    const stdout: Buffer[] = [];
    const stderr: Buffer[] = [];
    running.stdout.on(
      'data',
      function collect(chunk: Buffer) {
        stdout.push(chunk);
      },
    );
    running.stderr.on(
      'data',
      function collect(chunk: Buffer) {
        stderr.push(chunk);
      },
    );
    /**
     The bound that ends a run which never finishes.
     */
    const bound = setTimeout(
      function stop() {
        running.kill('SIGKILL');
        reject(new Error(`${program} did not finish within ${String(programTimeoutMilliseconds)} ms`));
      },
      programTimeoutMilliseconds,
    );
    running.on(
      'close',
      function finished(status) {
        clearTimeout(bound);
        resolve({
          status: status ?? 1,
          stdout: Buffer.concat(stdout)
            .toString('utf8'),
          stderr: Buffer.concat(stderr)
            .toString('utf8'),
        });
      },
    );
  });
}

/**
 Read an output file as the pairs GitHub reads out of it.

 @param text - the file's text

 @returns one entry per `name=value` line
 */
function parseOutputFile(text: string): Readonly<Record<string, string>> {
  return Object.fromEntries(text.split('\n')
    .filter(function nonBlank(line) {
      return line !== '';
    })
    .map(function pair(line): [string, string] {
      /**
       Position of the equals sign that splits the name from the value.
       */
      const equals = line.indexOf('=');
      return [line.slice(
        0,
        equals
      ), line.slice(equals + 1)];
    }));
}

/**
 Every crate's manifest at one version, which is a tree in which the whole registry reads as present.

 @param version - the version every crate holds

 @returns one entry per crate of the registry

 @example
 ```ts
 allCratesAt(plainVersion);
 ```
 */
function allCratesAt(version: string): ReadonlyMap<string, string> {
  return new Map(registryCrateNames(registry).map(function at(name) {
    return [
      name,
      version,
    ] as const;
  }));
}

/**
 The tree of one version, without the crates a test leaves out.

 @param version - the version every other crate holds

 @param missing - the crates the tree does not hold

 @returns one entry per crate the tree holds

 @example
 ```ts
 allCratesAt(plainVersion) without('monochromatic-xml-edit');
 ```
 */
function allCrateManifestsExcept({
  version,
  missing,
}: {
  readonly version: string;
  readonly missing: readonly string[];
}): ReadonlyMap<string, string> {
  return new Map([...allCratesAt(version)].filter(function present([name]) {
    return !missing.includes(name);
  }));
}

/**
 Write the crate manifests, the pre-push commit and the index answer a fixture's stubs report.

 @param fixture - the fixture whose stubs answer

 @param options - the event, the versions the fixture holds, and the index answer
 */
async function prepareFixture(fixture: Awaited<ReturnType<typeof createStubFixture>>, options: {
  readonly eventName: string;
  readonly versions: ReadonlyMap<string, string>;
  readonly atCommitVersions?: ReadonlyMap<string, string>;
  readonly listed?: boolean;
  readonly beforePushSha?: string;
  readonly selectedCrate?: string;
}): Promise<void> {
  await Promise.all([...options.versions].map(async function writeManifest([name, version]) {
    await fixture.write({
      path: manifestOfCrate(name),
      text: manifestText(version),
    });
  }));
  // The stub git answers every show with the whole pre-push tree this fixture knows.
  await fixture.script({
    key: 'git.show',
    stdout: [...(options.atCommitVersions ?? new Map<string, string>()).values()].map(function manifestOfCommit(version) {
      return manifestText(version);
    })
      .join(''),
    status: 0,
  });
  if ((options.beforePushSha ?? '') !== '') {
    await fixture.script({
      key: 'git.cat-file',
      stdout: '',
      status: 0,
    });
  }
  /**
   The first version any crate of the fixture holds, which the index answer names.
   */
  const [firstVersion] = options.versions.values();
  await fixture.script({
    key: 'curl',
    stdout: (options.listed === true) && (firstVersion !== undefined) ? `${JSON.stringify({ vers: firstVersion })}\n` : '',
    status: (options.listed === true) ? 0 : 22,
  });
}

/**
 Run the real detect program over a fixture whose manifests and stubs are already written.

 @param fixture - the fixture the program runs in

 @param options - the event the step reports

 @returns what the program printed, what it wrote and every stub call it made
 */
async function runProgramIn(fixture: Awaited<ReturnType<typeof createStubFixture>>, options: {
  readonly eventName: string;
  readonly beforePushSha?: string;
  readonly selectedCrate?: string;
}): Promise<Finished & {
  readonly outputs: Readonly<Record<string, string>>;
  readonly calls: readonly {
    readonly program: string;
    readonly args: readonly string[];
  }[];
}> {
  /**
   The file the program appends its outputs to.
   */
  const outputPath = join(
    fixture.directory,
    'detect-output'
  );
  await writeFile(
    outputPath,
    ''
  );
  /**
   What the program printed and exited with.
   */
  const finished = await runProgram({
    program: process.execPath,
    args: [resolvePath(
      root,
      detectProgramPath
    )],
    cwd: fixture.directory,
    env: {
      ...fixture.environment(),
      EVENT_NAME: options.eventName,
      BEFORE_SHA: options.beforePushSha ?? '',
      INPUT_CRATE: options.selectedCrate ?? '',
      GITHUB_OUTPUT: outputPath,
    },
  });
  return {
    ...finished,
    outputs: parseOutputFile(await readFile(
      outputPath,
      'utf8'
    )),
    calls: await fixture.calls(),
  };
}

/**
 Run the real detect program over a fresh fixture of crate manifests.

 @param options - the event, the versions the fixture holds, and the index answer

 @returns what the program printed, what it wrote and the programs it started
 */
async function runDetectProgram(options: {
  readonly eventName: string;
  readonly versions: ReadonlyMap<string, string>;
  readonly atCommitVersions?: ReadonlyMap<string, string>;
  readonly listed?: boolean;
  readonly beforePushSha?: string;
  readonly selectedCrate?: string;
}): Promise<Finished & { readonly outputs: Readonly<Record<string, string>>; readonly programs: readonly string[] }> {
  await using fixture = await createStubFixture();
  await prepareFixture(fixture, options);
  /**
   What the program printed, wrote and started.
   */
  const run = await runProgramIn(fixture, options);
  return {
    status: run.status,
    stdout: run.stdout,
    stderr: run.stderr,
    outputs: run.outputs,
    programs: run.calls.map(function programOf(call) {
      return call.program;
    }),
  };
}

await describe({
  name: 'the executable the detect job runs',
  children: [
    it({
      name: 'writes every declared output, exits zero, and notices a dispatch\'s crate as publishing',
      fn: async () => {
        /**
         What the program did.
         */
        const run = await runDetectProgram({
          eventName: dispatchEventName,
          versions: allCratesAt(plainVersion),
          selectedCrate: crate,
        });
        expect(run.status).toBe(0);
        expect(Object.keys(run.outputs)
          .toSorted()).toEqual(declaredOutputNames(registry).toSorted());
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('true');
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.version
        })]).toBe(plainVersion);
        expect(run.outputs[detectionOutputFields.failed]).toBe('false');
        expect(run.outputs[detectionOutputFields.errors]).toBe('');
        expect(run.stdout).toContain(`${crate}: before= after=${plainVersion}`);
      },
    }),
    it({
      name: 'exits zero and names the crate in the failure outputs when one crate\'s manifest is absent, so the run can still fail in its own job',
      fn: async () => {
        /**
         What the program did, with one crate of the registry absent from the tree.
         */
        const run = await runDetectProgram({
          eventName: dispatchEventName,
          versions: allCrateManifestsExcept({
            version: plainVersion,
            missing: [
              'monochromatic-chromapm',
              'monochromatic-xml-edit',
            ],
          }),
          selectedCrate: 'monochromatic-chromapm',
        });
        expect(run.status).toBe(0);
        expect(run.outputs[detectionOutputFields.failed]).toBe('true');
        expect(run.outputs[detectionOutputFields.errors])
          .toContain('monochromatic-chromapm');
        expect(run.outputs[detectionOutputFields.errors])
          .toContain('monochromatic-xml-edit');
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('false');
        expect(run.stderr).toContain('::error::');
      },
    }),
    it({
      name: 'asks the crates.io index when a push bumps a plain number, and the stub curl is the program it starts',
      fn: async () => {
        /**
         What the program did for a pushed bump the index does not list.
         */
        const run = await runDetectProgram({
          eventName: pushEventName,
          versions: allCratesAt(plainVersion),
          atCommitVersions: allCratesAt(beforeVersion),
          beforePushSha: beforeSha,
        });
        expect(run.status).toBe(0);
        expect(run.programs).toContain('curl');
        expect(run.programs).toContain('git');
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('true');
        expect(run.stdout).toContain(`before=${beforeVersion}`);
      },
    }),
    it({
      name: 'publishes nothing, and logs the notice, when the index lists the pushed version',
      fn: async () => {
        /**
         What the program did for a pushed bump the index already lists.
         */
        const run = await runDetectProgram({
          eventName: pushEventName,
          versions: allCratesAt(plainVersion),
          atCommitVersions: allCratesAt(beforeVersion),
          beforePushSha: beforeSha,
          listed: true,
        });
        expect(run.status).toBe(0);
        expect(run.outputs[outputName({
          crate: scannedCrate,
          field: publishStateFields.shouldPublish
        })]).toBe('false');
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('true');
        expect(run.stdout).toContain(`::notice::${scannedCrate} ${plainVersion} ${alreadyOnCratesIoNotice}`);
      },
    }),
    it({
      name: 'exits non-zero when the step has no output file to write to, because then no job could read the decision',
      fn: async () => {
        await using fixture = await createStubFixture();
        await fixture.write({
          path: manifestOfCrate(crate),
          text: manifestText(plainVersion),
        });
        /**
         What the program did without an output file.
         */
        const run = await runProgram({
          program: process.execPath,
          args: [resolvePath(
            root,
            detectProgramPath
          )],
          cwd: fixture.directory,
          env: {
            ...fixture.environment(),
            EVENT_NAME: dispatchEventName,
            BEFORE_SHA: '',
            INPUT_CRATE: crate,
            GITHUB_OUTPUT: '',
          },
        });
        expect(run.status).not.toBe(0);
        expect(run.stderr).toContain('GITHUB_OUTPUT');
      },
    }),
    it({
      name: 'checks a local commit with cat-file -e and leaves the remote alone',
      fn: async () => {
        await using fixture = await createStubFixture();
        /**
         A complete repository already has the history it needs for the comparison.
         */
        const scenario = {
          eventName: pushEventName,
          versions: allCratesAt(plainVersion),
          atCommitVersions: allCratesAt(beforeVersion),
          beforePushSha: beforeSha,
        };
        await prepareFixture(fixture, scenario);
        /**
         The actual executable arguments, including the option Git parses before looking for an object.
         */
        const run = await runProgramIn(fixture, scenario);
        expect(run.calls.find(function probe(call) {
          return (call.program === 'git') && (call.args[0] === 'cat-file');
        })?.args).toEqual(['cat-file', '-e', `${beforeSha}^{commit}`]);
        expect(run.calls.some(function fetch(call) {
          return (call.program === 'git') && (call.args[0] === 'fetch');
        })).toBe(false);
      },
    }),
    it({
      name: 'fetches the commit a push started from when the checkout lacks it, then decides every crate against it',
      fn: async () => {
        await using fixture = await createStubFixture();
        /**
         The scenario the fixture answers for, less the commit: a push whose pre-push head the checkout must fetch.
         */
        const scenario = {
          eventName: pushEventName,
          versions: allCratesAt(plainVersion),
          atCommitVersions: allCratesAt(beforeVersion),
          beforePushSha: beforeSha,
        };
        await prepareFixture(fixture, scenario);
        await fixture.script({
          key: 'git.cat-file',
          stdout: '',
          status: 1,
        });
        await fixture.script({
          key: 'git.rev-parse',
          stdout: 'true\n',
          status: 0,
        });
        /**
         What the program did, with no commit in the checkout to read.
         */
        const run = await runProgramIn(fixture, scenario);
        expect(run.status).toBe(0);
        expect(run.outputs[detectionOutputFields.failed]).toBe('false');
        expect(run.calls.some(function fetched(call) {
          return (call.program === 'git') && (call.args[0] === 'fetch') && call.args.includes(beforeSha)
            && call.args.includes('--depth=1');
        })).toBe(true);
      },
    }),
    it({
      name: 'writes every crate as failed, and exits zero, when the commit a push started from cannot be fetched',
      fn: async () => {
        await using fixture = await createStubFixture();
        /**
         The scenario the fixture answers for, less the commit: a push whose pre-push head cannot be read or fetched.
         */
        const scenario = {
          eventName: pushEventName,
          versions: allCratesAt(plainVersion),
          atCommitVersions: allCratesAt(beforeVersion),
          beforePushSha: beforeSha,
        };
        await prepareFixture(fixture, scenario);
        await fixture.script({
          key: 'git.cat-file',
          stdout: '',
          status: 1,
        });
        await fixture.script({
          key: 'git.fetch',
          stdout: '',
          status: 128,
        });
        /**
         What the program did when the fetch failed.
         */
        const run = await runProgramIn(fixture, scenario);
        expect(run.calls.some(function changesAncestry(call) {
          return (call.program === 'git') && (call.args[0] === 'fetch') && call.args.includes('--depth=1');
        })).toBe(false);
        expect(run.status).toBe(0);
        expect(run.outputs[detectionOutputFields.failed]).toBe('true');
        expect(run.outputs[detectionOutputFields.errors])
          .toBe(registryCrateNames(registry).join(detectionErrorSeparator));
        expect(run.stderr).toContain(beforeSha);
        expect(run.outputs[outputName({
          crate,
          field: publishStateFields.shouldPublish
        })]).toBe('false');
      },
    }),
    it({
      name: 'reads the crate manifests of the tree it is run in, not of this repository',
      fn: async () => {
        await using fixture = await createStubFixture();
        await fixture.write({
          path: manifestOfCrate(crate),
          text: manifestText(beforeVersion),
        });
        /**
         What the program did in a tree that holds one manifest.
         */
        const run = await runProgram({
          program: process.execPath,
          args: [resolvePath(
            root,
            detectProgramPath
          )],
          cwd: fixture.directory,
          env: {
            ...fixture.environment(),
            EVENT_NAME: dispatchEventName,
            BEFORE_SHA: '',
            INPUT_CRATE: crate,
            GITHUB_OUTPUT: join(
              fixture.directory,
              'detect-output',
            ),
          },
        });
        expect(run.status).toBe(0);
        expect(run.stdout).toContain(`${crate}: before= after=${beforeVersion}`);
      },
    }),
  ],
});

//endregion The executable the detect job runs
