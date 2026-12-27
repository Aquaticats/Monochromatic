/**
 Exercises `agent-wall-release-step.ts` through subprocesses, as `.github/workflows/agent-wall-release.yml` starts it:
 the container test step with the job's bounds, the export step with stand-in `docker` files and hostile version texts,
 and the publish step with a stand-in `gh` that records its arguments.

 `docker` and `gh` are stand-ins that record what they were asked; `sed` and `sha256sum` are the real ones. No container
 starts and nothing is released.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import { join, } from 'node:path';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

//region Fixture values

/**
 The version of the fixture's release.
 */
const VERSION = '0.1.0-alpha.1';

/**
 The bytes the stand-in `docker cp` writes for the archive.
 */
const ARCHIVE_TEXT = 'agent-wall release archive bytes\n';

/**
 The job's process limit, which reaches the test container as a further option.
 */
const EXTRA_OPTIONS = '--pids-limit=1024';

/**
 The bounds the workflow's archive job gives the test container.
 */
const BOUNDS: Readonly<Record<string, string>> = {
  BUILD_MEMORY: '12g',
  BUILD_CPUS: '4',
  CONTAINER_EXTRA_OPTIONS: EXTRA_OPTIONS,
};

/**
 The commands the test container runs, as the workflow passes them to `bash -ec`.
 */
const EXPECTED_TEST_SCRIPT = [
  'node tests/isolated.ts --release',
  '/build/release/aw --version > /build/version',
  'echo "memory.peak=$(cat /sys/fs/cgroup/memory.peak 2>/dev/null || echo unavailable)"',
].join('\n',);

/**
 The commit the publish step releases.
 */
const SHA = '0'.repeat(
  40,
);

/**
 The repository the publish step releases to.
 */
const REPOSITORY = 'Aquaticats/Monochromatic';

/**
 The server the publish step builds the guide link from.
 */
const SERVER_URL = 'https://github.com';

/**
 The variables the publish step reads beside `GH_TOKEN`.
 */
const PUBLISH_ENV: Readonly<Record<string, string>> = {
  GITHUB_SERVER_URL: SERVER_URL,
  GITHUB_REPOSITORY: REPOSITORY,
  GITHUB_SHA: SHA,
  GH_TOKEN: 'fake-token',
};

/**
 Version texts the export step must refuse: the checked form allows only `X.Y.Z-alpha.N`.
 */
const REJECTED_VERSION_TEXTS: readonly (readonly [
  string,
  string,
])[] = [
  [
    'a version with a space after it',
    `aw ${VERSION} extra\n`,
  ],
  [
    'a version inside double quotes',
    `aw "${VERSION}"\n`,
  ],
  [
    'a version inside single quotes',
    `aw '${VERSION}'\n`,
  ],
  [
    'a version split over two lines',
    `aw ${VERSION}\naw ${VERSION}\n`,
  ],
  [
    'a version ending in a carriage return',
    `aw ${VERSION}\r\n`,
  ],
  [
    'a version with a trailing space',
    `aw ${VERSION} \n`,
  ],
  [
    'a version without the aw prefix',
    `${VERSION}\n`,
  ],
  [
    'a beta version',
    'aw 0.1.0-beta.1\n',
  ],
  [
    'a version without the alpha number',
    'aw 0.1.0-alpha\n',
  ],
  [
    'a version with build metadata',
    'aw 0.1.0-alpha.1+build\n',
  ],
  [
    'a version with four numbers',
    'aw 0.1.0-alpha.1.2\n',
  ],
  [
    'an empty version file',
    '',
  ],
];

//endregion Fixture values

//region Running the steps

/**
 Runs the test subcommand with a stand-in `docker`.

 @param options - What the stand-in prints and the status it ends with

 @returns What the step left and the calls `docker` saw

 @example
 ```ts
 const { run, calls, } = await runTestStep({},);
 ```
 */
async function runTestStep(
  {
    printed = 'memory.peak=824541184\n',
    status = 0,
    extra = EXTRA_OPTIONS,
  }: {
    readonly printed?: string;
    readonly status?: number;
    readonly extra?: string;
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'docker',
    body: `process.stdout.write(${JSON.stringify(printed,)}); process.exitCode = ${String(status,)};`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'agent-wall-release-step.ts',
    args: ['test',],
    env: {
      ...BOUNDS,
      CONTAINER_EXTRA_OPTIONS: extra,
    },
  },);
  return {
    run,
    calls: await callsOf({
      fixture,
      name: 'docker',
    },),
  };
}

/**
 Runs the export subcommand with a stand-in `docker` that writes the given version text and the archive.

 @param options - The version file's text and the stand-in's status

 @returns What the step left, the checksums text and the calls `docker` saw

 @example
 ```ts
 const { run, sums, } = await runExport({ versionText: 'aw 0.1.0-alpha.1\n', },);
 ```
 */
async function runExport(
  {
    versionText,
    status = 0,
  }: {
    readonly versionText: string;
    readonly status?: number;
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'docker',
    body: `
if (args[0] === 'cp') {
  const destination = args[2];
  const content = args[1].endsWith('/version') ? ${JSON.stringify(versionText,)} : ${JSON.stringify(ARCHIVE_TEXT,)};
  if (destination.endsWith('/')) {
    fs.writeFileSync(path.join(destination, path.basename(args[1])), content);
  } else {
    fs.writeFileSync(destination, content);
  }
}
process.exitCode = ${String(status,)};
`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'agent-wall-release-step.ts',
    args: ['export',],
  },);
  const publish = join(
    fixture.runnerTemp,
    'publish',
  );
  return {
    run,
    sums: await readIfPresent(join(
      publish,
      'SHA256SUMS',
    ),),
    calls: await callsOf({
      fixture,
      name: 'docker',
    },),
    versionFile: join(
      fixture.runnerTemp,
      'version',
    ),
    publishFolder: publish,
  };
}

/**
 Runs the publish subcommand with a stand-in `gh`.

 @param options - The version and the status `gh` ends with

 @returns What the step left and the calls `gh` saw

 @example
 ```ts
 const { run, calls, } = await runPublish({ version: VERSION, status: 0, },);
 ```
 */
async function runPublish(
  {
    version,
    status,
  }: {
    readonly version?: string;
    readonly status: number;
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'gh',
    body: `process.exitCode = ${String(status,)};`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'agent-wall-release-step.ts',
    args: ['publish',],
    env: {
      ...PUBLISH_ENV,
      ...(version === undefined ? {} : { VERSION: version, }),
    },
  },);
  return {
    run,
    calls: await callsOf({
      fixture,
      name: 'gh',
    },),
  };
}

//endregion Running the steps

await describe({
  name: 'agent-wall release step program',
  children: [
    describe({
      name: 'test',
      children: [
        it({
          name: 'runs docker with the job bounds and the test script, keeping the container and passing its output through',
          fn: async function runs() {
            const { run, calls, } = await runTestStep({},);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('memory.peak=824541184\n',);
            expect(calls,).toEqual([
              [
                'run',
                '--init',
                '--name',
                'wall',
                '--network=none',
                '--cap-drop=ALL',
                '--memory=12g',
                '--cpus=4',
                '--pids-limit=1024',
                '--blkio-weight=10',
                '--security-opt=no-new-privileges',
                'agent-wall-release',
                'bash',
                '-ec',
                EXPECTED_TEST_SCRIPT,
              ],
            ],);
          },
        },),
        it({
          name: 'splits further container options on whitespace like an unquoted shell variable',
          fn: async function splitsExtra() {
            const { run, calls, } = await runTestStep({
              extra: '--pids-limit=1024   --ulimit nofile=4096:4096',
            },);
            expect(run.status,).toBe(0,);
            expect(calls,).toEqual([
              [
                'run',
                '--init',
                '--name',
                'wall',
                '--network=none',
                '--cap-drop=ALL',
                '--memory=12g',
                '--cpus=4',
                '--pids-limit=1024',
                '--ulimit',
                'nofile=4096:4096',
                '--blkio-weight=10',
                '--security-opt=no-new-privileges',
                'agent-wall-release',
                'bash',
                '-ec',
                EXPECTED_TEST_SCRIPT,
              ],
            ],);
          },
        },),
        it({
          name: 'ends with the status of a container that fails',
          fn: async function fails() {
            const { run, calls, } = await runTestStep({ status: 3, },);
            expect(run.status,).toBe(3,);
            expect(calls.length,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'export',
      children: [
        it({
          name: 'copies the version and archive out, removes the container, writes the version output and SHA256SUMS',
          fn: async function exports() {
            const {
              run,
              sums,
              calls,
              versionFile,
              publishFolder,
            } = await runExport({ versionText: `aw ${VERSION}\n`, },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe(`version=${VERSION}\n`,);
            expect(sums,).toBe(`${createHash('sha256',)
              .update(ARCHIVE_TEXT,)
              .digest('hex',)}  agent-wall-linux-x86_64.tar.gz\n`,);
            expect(calls,).toEqual([
              [
                'cp',
                'wall:/build/version',
                versionFile,
              ],
              [
                'cp',
                'wall:/build/agent-wall-linux-x86_64.tar.gz',
                `${publishFolder}/`,
              ],
              [
                'rm',
                'wall',
              ],
            ],);
          },
        },),
        ...[
          [
            'several digits in each part',
            'aw 12.34.56-alpha.78\n',
          ] as const,
        ].map(function validCase([title, versionText,],) {
          return it({
            name: `accepts a version with ${title}`,
            fn: async function accepts() {
              const { run, } = await runExport({ versionText, },);
              expect({
                status: run.status,
                output: run.githubOutput,
              },).toEqual({
                status: 0,
                output: 'version=12.34.56-alpha.78\n',
              },);
            },
          },);
        },),
        ...REJECTED_VERSION_TEXTS.map(function hostileCase([title, versionText,],) {
          return it({
            name: `refuses ${title}, writes no version output and no checksums`,
            fn: async function refuses() {
              const {
                run,
                sums,
                calls,
              } = await runExport({ versionText, },);
              expect(run.status,).toBe(1,);
              expect(run.githubOutput,).toBe('',);
              expect(sums,).toBe('',);
              expect(run.stderr,).toContain('::error::',);
              expect(calls.length,).toBe(3,);
            },
          },);
        },),
        it({
          name: 'ends with the status of a container copy that fails, before removing the container',
          fn: async function failedCopy() {
            const { run, calls, } = await runExport({
              versionText: `aw ${VERSION}\n`,
              status: 4,
            },);
            expect(run.status,).toBe(4,);
            expect(calls.length,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'publish',
      children: [
        it({
          name: 'creates the prerelease with every asset, the notes and the guide link of this commit',
          fn: async function publishes() {
            const { run, calls, } = await runPublish({
              version: VERSION,
              status: 0,
            },);
            expect(run.status,).toBe(0,);
            expect(calls,).toEqual([
              [
                'release',
                'create',
                `agent-wall-v${VERSION}`,
                '--repo',
                REPOSITORY,
                '--target',
                SHA,
                '--title',
                `Agent wall ${VERSION}`,
                '--prerelease',
                '--latest=false',
                '--notes',
                `A newest-first Linux inbox for Claude Code, Codex, Pi and Antigravity CLI.\n\nExtract the archive and put its \`bin\` directory on PATH. See the [recordings and commands](${SERVER_URL}/${REPOSITORY}/tree/${SHA}/package/agent-wall/cli) and [adapter setup](${SERVER_URL}/${REPOSITORY}/tree/${SHA}/package/agent-wall/cli/hosts).\n\nOnly a direct mention requests a wake. Codex needs the owning app server socket. Antigravity checks at its next model call. Journal collection is opt-in.`,
                'agent-wall-linux-x86_64.tar.gz',
                'SHA256SUMS',
              ],
            ],);
          },
        },),
        it({
          name: 'ends with the status of a release creation that fails',
          fn: async function fails() {
            const { run, calls, } = await runPublish({
              version: VERSION,
              status: 4,
            },);
            expect(run.status,).toBe(4,);
            expect(calls.length,).toBe(1,);
          },
        },),
        it({
          name: 'refuses to publish without a version, before it asks gh anything',
          fn: async function noVersion() {
            const {
              run,
              calls,
            } = await runPublish({ status: 0, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The environment variable VERSION is not set',);
            expect(calls,).toEqual([],);
          },
        },),
      ],
    },),
    it({
      name: 'refuses a subcommand it does not know and names the three it takes',
      fn: async function unknownSubcommand() {
        await using fixture = await createStepFixture();
        const run = await runStepProgram({
          fixture,
          program: 'agent-wall-release-step.ts',
          args: ['nothing',],
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain("takes one of the subcommands test, export, publish, not 'nothing'",);
      },
    },),
  ],
},);
