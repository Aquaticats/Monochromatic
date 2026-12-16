import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  compareFileLimit,
  comparisonStatuses,
  detectProgramPath,
  dispatchEventName,
  failureExitCode,
  manifestFileName,
} from './constants.ts';
import {
  loadCrateRegistry,
  type CrateRegistry,
} from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import {
  verifyReleaseCommit,
  watchSetForCrate,
} from './publish-commit-guard.ts';
import { treeIdsRequestFileName } from './push-decision.ts';
import { findRepositoryRoot } from './repository-root.ts';
import { createStubFixture } from './stub-tools-fixture.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import type { WatchSet } from './watch-paths.ts';

/**
 Options of the fixture comparison.
 */
const options = {
  root: '/work',
  repo: 'Aquaticats/Monochromatic',
  scratchDirectory: '/runner/temp',
};

/**
 The release commit and the commit the publish run checks out.
 */
const releaseCommit = 'a'.repeat(40);
const headCommit = 'b'.repeat(40);

/**
 The paths the fixture release depends on.
 */
const watch: WatchSet = {
  files: [
    'package/a/Cargo.toml',
    'package/a/Cargo.lock',
  ],
  directories: [
    'package/a',
    'package/dep',
  ],
};

/**
 Build a finished call that succeeded.

 @param stdout - what the program printed
 @returns the result
 */
function succeeded(stdout: string): ProgramResult {
  return {
    status: 0,
    stdout,
    stderr: ''
  };
}

/**
 Build the answer of the compare endpoint.

 @param input - how the head compares and the listed files
 @returns the result
 */
function compareAnswer({
  status,
  files,
}: {
  readonly status: string;
  readonly files: readonly string[];
}): ProgramResult {
  return succeeded(JSON.stringify({
    status,
    files: files.map(function entryOf(filename) {
      return { filename };
    }),
  }));
}

/**
 What a fake comparison recorded.
 */
type Recording = {
  readonly result: Awaited<ReturnType<typeof verifyReleaseCommit>>;
  readonly calls: readonly ProgramCall[];
  readonly written: readonly { readonly path: string; readonly text: string }[];
  readonly printed: readonly string[];
};

/**
 Run the guard against a fake GitHub API.

 @param input - the compare answer, the head and the object names of the tree request
 @returns the calls, writes, printed lines and the verdict
 */
async function record({
  compare = compareAnswer({
    status: comparisonStatuses.ahead,
    files: ['doc/unrelated.md']
  }),
  head = headCommit,
  changedTreePaths = [],
}: {
  readonly compare?: ProgramResult;
  readonly head?: string;
  readonly changedTreePaths?: readonly string[];
} = {}): Promise<Recording> {
  const calls: ProgramCall[] = [];
  const written: { path: string; text: string }[] = [];
  const printed: string[] = [];
  const result = await verifyReleaseCommit({
    options,
    releaseCommit,
    headCommit: head,
    watch,
    run: async function run(call) {
      calls.push(call);
      if (call.program !== 'gh')
        return succeeded('');
      if (call.args[1] === 'graphql') {
        const requestFile = (call.args[2] ?? '').slice('--input='.length);
        const request = written.findLast(function isFile(file) {
          return file.path === requestFile;
        })?.text ?? '';
        const { variables } = JSON.parse(request) as { variables: Record<string, string> };
        const objects = Object.fromEntries(Object.entries(variables)
          .filter(function isRevision([name]) {
            return name.startsWith('b') || name.startsWith('h');
          })
          .map(function objectOf([name, expression]) {
            const path = expression.slice(expression.indexOf(':') + 1);
            const differs = name.startsWith('h') && changedTreePaths.includes(path);
            return [name, { oid: `${path}${differs ? '-changed' : ''}` }];
          }));
        return succeeded(JSON.stringify({ data: { repository: objects } }));
      }
      return compare;
    },
    writeText: async function writeText(file) {
      written.push(file);
    },
    print: function print(line) {
      printed.push(line);
    },
  });
  return {
    result,
    calls,
    written,
    printed,
  };
}

/**
 Repository root, found from this package like the detect executable does.
 */
const root = findRepositoryRoot({
  startDirectory: import.meta.dirname,
  exists: existsSync,
});

/**
 The registry this package ships, whose crate manifests the detect executable reads.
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
 The crate whose manifest and paths the detect executable tests use.
 */
const crate = 'monochromatic-cargo-shadow';

/**
 The manifest path of that crate in the registry.
 */
const crateManifest = 'package/cargo-shadow/cli/Cargo.toml';

/**
 Run the real detect executable over a fixture whose stubs are already scripted.

 @param input - the fixture, the release commit and the environment overrides
 @returns what the program printed and exited with, and the stub calls
 */
function runDetectExecutable({
  fixture,
  releaseCommit: commit,
  environment = {},
}: {
  readonly fixture: Awaited<ReturnType<typeof createStubFixture>>;
  readonly releaseCommit: string;
  readonly environment?: Readonly<Record<string, string>>;
}) {
  const outputPath = `${fixture.directory}/detect-output`;
  const finished = spawnSync(process.execPath, [
    resolve(root, detectProgramPath),
  ], {
    cwd: fixture.directory,
    env: {
      ...fixture.environment(),
      EVENT_NAME: dispatchEventName,
      BEFORE_SHA: '',
      INPUT_CRATE: crate,
      GITHUB_OUTPUT: outputPath,
      RELEASE_COMMIT: commit,
      GITHUB_SHA: headCommit,
      GITHUB_REPOSITORY: 'o/r',
      RUNNER_TEMP: fixture.directory,
      ...environment,
    },
    encoding: 'utf8',
    timeout: 60_000,
  });
  return {
    status: finished.status,
    stdout: finished.stdout,
    stderr: finished.stderr,
  };
}

/**
 Write every crate's manifest, so the detection after a guard that accepts reads a complete registry tree.

 @param fixture - the fixture to fill
 */
async function writeCrateManifests(fixture: Awaited<ReturnType<typeof createStubFixture>>): Promise<void> {
  await Promise.all([...registry.values()].map(async function writeManifest(entry) {
    await fixture.write({
      path: `${entry.crateDirectory}/${manifestFileName}`,
      text: '[package]\nname = "x"\nversion = "0.1.0"\n',
    });
  }));
}

/**
 Script the cargo metadata answer and a comparison answer for the detect executable's fixture.

 @param fixture - the fixture to script
 @param compareFiles - the files the comparison lists as changed
 */
async function scriptGuardAnswers({
  fixture,
  compareFiles,
}: {
  readonly fixture: Awaited<ReturnType<typeof createStubFixture>>;
  readonly compareFiles: readonly string[];
}): Promise<void> {
  await fixture.script({
    key: 'cargo',
    stdout: JSON.stringify({
      packages: [{
        name: crate,
        source: null,
        manifest_path: `${fixture.directory}/${crateManifest}`,
      }],
      workspace_root: `${fixture.directory}/package/cargo-shadow/cli`,
    }),
  });
  await fixture.script({
    key: `gh.api-repos_o_r_compare_${releaseCommit}...${headCommit}`,
    stdout: JSON.stringify({
      status: comparisonStatuses.ahead,
      files: compareFiles.map(function entryOf(filename) {
        return { filename };
      }),
    }),
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: verifyReleaseCommit.name,
      children: [
        it({
          name: 'accepts a publish commit when only paths the release does not depend on changed, and prints the comparison',
          fn: async () => {
            const compared = await record();
            expect(compared.result).toEqual({ found: true, value: true });
            expect(compared.calls).toEqual([{
              program: 'gh',
              args: ['api', `repos/${options.repo}/compare/${releaseCommit}...${headCommit}`],
              cwd: options.root,
            }]);
            const joined = compared.printed.join('\n');
            expect(joined).toContain(`compare ${releaseCommit}...${headCommit}: ${comparisonStatuses.ahead}, 1 changed files`);
            expect(joined).toContain('changed files: doc/unrelated.md');
            expect(joined).toContain(`decision: none of the watched paths changed between the release commit ${releaseCommit} and ${headCommit}`);
          },
        }),
        it({
          name: 'accepts the release commit itself, when the publish run is built from the commit the release checked',
          fn: async () => {
            const compared = await record({
              head: releaseCommit,
              compare: compareAnswer({
                status: comparisonStatuses.identical,
                files: []
              }),
            });
            expect(compared.result).toEqual({ found: true, value: true });
            expect(compared.printed.join('\n')).toContain(`compare ${releaseCommit}...${releaseCommit}: ${comparisonStatuses.identical}, 0 changed files`);
          },
        }),
        it({
          name: 'refuses and names every watched path that changed between the release commit and the publish commit',
          fn: async () => {
            const crateChange = 'package/a/src/lib.rs';
            const dependencyChange = 'package/dep/src/lib.rs';
            const compared = await record({
              compare: compareAnswer({
                status: comparisonStatuses.ahead,
                files: [crateChange, dependencyChange, 'doc/unrelated.md'],
              }),
            });
            expect(compared.result.found).toBe(false);
            if (!compared.result.found) {
              expect(compared.result.reason).toContain(
                `Paths the release depends on changed between the release commit ${releaseCommit} and ${headCommit}: ${crateChange}, ${dependencyChange}`,
              );
              expect(compared.result.reason).not.toContain('doc/unrelated.md');
            }
          },
        }),
        it({
          name: 'names a changed pin file of the release commit',
          fn: async () => {
            const compared = await record({
              compare: compareAnswer({
                status: comparisonStatuses.ahead,
                files: ['package/a/Cargo.toml'],
              }),
            });
            expect(compared.result.found).toBe(false);
            if (!compared.result.found)
              expect(compared.result.reason).toContain('package/a/Cargo.toml');
          },
        }),
        it({
          name: 'refuses when the comparison cannot be read, naming why',
          fn: async () => {
            const compared = await record({
              compare: { status: 1, stdout: '', stderr: 'HTTP 404: Not Found' },
            });
            expect(compared.result.found).toBe(false);
            if (!compared.result.found)
              expect(compared.result.reason).toContain(`cannot be compared: HTTP 404: Not Found`);
          },
        }),
        ...['behind', 'diverged'].map(function notAheadCase(status) {
          return it({
            name: `refuses when the publish commit is ${status} relative to the release commit`,
            fn: async () => {
              const compared = await record({
                compare: compareAnswer({
                  status,
                  files: []
                }),
              });
              expect(compared.result.found).toBe(false);
              if (!compared.result.found) {
                expect(compared.result.reason).toContain(
                  `the commit ${headCommit} is ${status} relative to the release commit ${releaseCommit}`,
                );
                expect(compared.result.reason).toContain('not ahead of it');
              }
            },
          });
        }),
        it({
          name: 'decides by the object names of the watched paths when the file list reached its limit and refuses a changed directory',
          fn: async () => {
            const changedDirectory = 'package/dep';
            const compared = await record({
              compare: compareAnswer({
                status: comparisonStatuses.ahead,
                files: Array.from({ length: compareFileLimit }, function fileAt(_value, index) {
                  return `doc/file-${String(index)}.md`;
                }),
              }),
              changedTreePaths: [changedDirectory],
            });
            expect(compared.result.found).toBe(false);
            if (!compared.result.found)
              expect(compared.result.reason).toContain(changedDirectory);
            const treeRequest = compared.written.find(function isTreeRequest(file) {
              return file.path === `/runner/temp/${treeIdsRequestFileName}`;
            });
            expect(treeRequest?.text).toContain('object(expression:');
            expect(compared.printed.join('\n')).toContain('may be cut');
          },
        }),
        it({
          name: 'accepts a publish commit whose object names for every watched path equal the release commit',
          fn: async () => {
            const compared = await record({
              compare: compareAnswer({
                status: comparisonStatuses.ahead,
                files: Array.from({ length: compareFileLimit }, function fileAt(_value, index) {
                  return `doc/file-${String(index)}.md`;
                }),
              }),
              changedTreePaths: [],
            });
            expect(compared.result).toEqual({ found: true, value: true });
            expect(compared.printed.join('\n')).toContain('the object names of');
          },
        }),
      ],
    }),
    describe({
      name: watchSetForCrate.name,
      children: [
        it({
          name: 'records the release commit files, crate and lock directories, and their cargo metadata closures',
          fn: async () => {
            const calls: ProgramCall[] = [];
            const watchSet = await watchSetForCrate({
              root: '/work',
              entry: {
                crateDirectory: 'package/a',
                scope: 'a',
                pinFiles: ['package/a.fuzz/Cargo.toml'],
                checkBins: [],
                lockDirectories: ['package/a.fuzz'],
              },
              run: async function run(call) {
                calls.push(call);
                const manifest = (call.args.find(function isManifest(argument) {
                  return argument.startsWith('--manifest-path=');
                }) ?? '').slice('--manifest-path='.length);
                const directories = manifest === `package/a/${manifestFileName}`
                  ? ['package/a', 'package/dep']
                  : ['package/a.fuzz', 'package/a', 'package/dep2'];
                return succeeded(JSON.stringify({
                  packages: [
                    ...directories.map(function packageOf(directory) {
                      return {
                        name: directory,
                        source: null,
                        manifest_path: `/work/${directory}/${manifestFileName}`,
                      };
                    }),
                    {
                      name: 'serde',
                      source: 'registry+https://github.com/rust-lang/crates.io-index',
                      manifest_path: '/cargo/serde/Cargo.toml',
                    },
                  ],
                  workspace_root: '/work/package/ws',
                }));
              },
            });
            expect(calls.map(function callOf(call) {
              return call.args;
            })).toEqual([
              [`metadata`, '--format-version=1', '--locked', `--manifest-path=package/a/${manifestFileName}`],
              [`metadata`, '--format-version=1', '--locked', `--manifest-path=package/a.fuzz/${manifestFileName}`],
            ]);
            expect(watchSet.files).toEqual([
              'package/a/Cargo.toml',
              'package/a/Cargo.lock',
              'package/a.fuzz/Cargo.toml',
              'package/a.fuzz/Cargo.lock',
              'package/ws/Cargo.toml',
              'package/ws/Cargo.lock',
            ]);
            expect(watchSet.directories).toEqual([
              'package/a',
              'package/a.fuzz',
              'package/dep',
              'package/dep2',
            ]);
          },
        }),
        it({
          name: 'refuses when cargo metadata fails or its answer cannot be used',
          fn: async () => {
            const caught = await Promise.all([
              { status: 101, stdout: '', stderr: 'error: the lock file needs to be updated' },
              { status: 0, stdout: 'not json', stderr: '' },
            ].map(async function attempt(cargo) {
              try {
                await watchSetForCrate({
                  root: '/work',
                  entry: {
                    crateDirectory: 'package/a',
                    scope: 'a',
                    pinFiles: [],
                    checkBins: [],
                    lockDirectories: [],
                  },
                  run: async function run() {
                    return cargo;
                  },
                });
              }
              catch (error) {
                return error;
              }
              return undefined;
            }));
            for (const error of caught)
              expect(error).toBeInstanceOf(CrateReleaseError);
          },
        }),
      ],
    }),
    describe({
      name: 'the detect executable guard',
      children: [
        it({
          name: 'publishes when the publish commit moved only outside the paths the release depends on',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeCrateManifests(fixture);
            await fixture.write({ path: 'detect-output', text: '' });
            await scriptGuardAnswers({
              fixture,
              compareFiles: ['doc/unrelated.md'],
            });
            const run = runDetectExecutable({ fixture, releaseCommit });
            expect(run.status).toBe(0);
            expect(run.stderr).toBe('');
            expect(run.stdout).toContain(`release commit ${releaseCommit} matches ${headCommit}`);
            expect(run.stdout).toContain(`${crate}: before= after=0.1.0`);
          },
        }),
        it({
          name: 'refuses and names the changed path when a path the release depends on changed, before writing any detection output',
          fn: async () => {
            await using fixture = await createStubFixture();
            const changed = 'package/cargo-shadow/cli/src/lib.rs';
            await scriptGuardAnswers({
              fixture,
              compareFiles: [changed],
            });
            const run = runDetectExecutable({ fixture, releaseCommit });
            expect(run.status).toBe(failureExitCode);
            expect(run.stderr).toContain('RELEASE COMMIT REFUSED');
            expect(run.stderr).toContain(changed);
            expect(run.stderr).toContain('nothing was built or published');
          },
        }),
        it({
          name: 'refuses when the dispatch names a crate the registry does not list',
          fn: async () => {
            await using fixture = await createStubFixture();
            const run = runDetectExecutable({
              fixture,
              releaseCommit,
              environment: { INPUT_CRATE: 'not-a-crate' },
            });
            expect(run.status).toBe(failureExitCode);
            expect(run.stderr).toContain('lists no such crate');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        ...([
          ['GITHUB_SHA', 'GITHUB_SHA'],
          ['GITHUB_REPOSITORY', 'GITHUB_REPOSITORY'],
          ['RUNNER_TEMP', 'RUNNER_TEMP'],
        ] as const).map(function missingEnvironmentCase([variable, mention]) {
          return it({
            name: `refuses when ${variable} is missing, naming the variable`,
            fn: async () => {
              await using fixture = await createStubFixture();
              const run = runDetectExecutable({
                fixture,
                releaseCommit,
                environment: { [variable]: '' },
              });
              expect(run.status).toBe(failureExitCode);
              expect(run.stderr).toContain(mention);
              expect(await fixture.calls()).toEqual([]);
            },
          });
        }),
      ],
    }),
  ],
});
