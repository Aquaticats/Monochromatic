/**
 Controls for the command that writes the bundle files a red `plugin-bundles` run built into the checkout.

 The logic cases inject a program runner and use a disposable checkout; one case starts the package's command itself
 with a stand-in `gh` and the standing Git, so it proves the bin starts and writes what an artifact holds.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { fixtureGitEnvironment, standingGitProgram, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  artifactFilesOf,
  artifactRootOf,
  isRunIdentifier,
  newestFailedRunOf,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
  runMetadataOf,
  takePluginBundles,
  type TakePluginBundlesProgramAnswer,
  type TakePluginBundlesProgramRequest,
  type TakePluginBundlesProgramRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { gitIn, } from './ci-push-checks-chooser-fixture.ts';

//region Fixtures

/**
 The package folder the fixture bundles.
 */
const PLUGIN = 'package/fixture/plugin';

/**
 The built folder under the fixture plugin.
 */
const BUNDLE_FOLDER = `${PLUGIN}/bundle/node`;

/**
 One committed bundle file of the fixture plugin.
 */
const BUNDLE_FILE = `${BUNDLE_FOLDER}/index.mjs`;

/**
 A path outside every committed bundle folder.
 */
const OUTSIDE_FILE = 'doc/outside.md';

/**
 A second path inside the plugin package but outside its bundle folder.
 */
const SOURCE_FILE = `${PLUGIN}/src/index.ts`;

/**
 The command file the package manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('take-plugin-bundles.ts', import.meta.url,),);

/**
 Another commit a run may have tested.
 */
const OTHER_HEAD = 'b'.repeat(40,);

/**
 The run number the stand-in GitHub answers for.
 */
const RUN_NUMBER = '123456';

/**
 The status a program ends with when its work carried through.
 */
const OK_STATUS = 0;

/**
 The status a program ends with when it refused.
 */
const FAILED_STATUS = 1;

/**
 The artifact content a red run keeps.
 */
const BUILT_CONTENT = 'export const built = true;\n';

/**
 The old committed content the checkout holds.
 */
const COMMITTED_CONTENT = 'export const built = false;\n';

/**
 The number of a pull request's run, which stands under the name of its branch beside this repository's runs.
 */
const PULL_REQUEST_RUN_NUMBER = '999';

/**
 One runner request the stand-in recorded.
 */
type RecordedRequest = TakePluginBundlesProgramRequest;

/**
 What a stand-in GitHub run answers.
 */
type RunAnswer = {
  readonly runIdentifier?: string;
  readonly headSha?: string;
  readonly event?: string;
  readonly missingArtifact?: boolean;
  readonly listFailure?: boolean;
  readonly viewFailure?: boolean;
  readonly noListedRun?: boolean;
  readonly pullRequestRunListedFirst?: boolean;
  readonly branch?: string;
  readonly listedRun?: {
    readonly runIdentifier: string;
    readonly headSha: string;
  };
};

/**
 Writes a disposable checkout holding one committed bundle file.

 @returns the checkout, its folder, its bundle file, its commit, and its cleanup
 */
async function makeCheckout(): Promise<AsyncDisposable & {
  readonly folder: string;
  readonly checkout: string;
  readonly bundleFile: string;
  readonly commit: string;
}> {
  /**
   The fixture folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'take-plugin-bundles-',),);
  await chmod(folder, 0o700,);
  /**
   The checkout folder.
   */
  const checkout = join(folder, 'checkout',);
  await mkdir(join(checkout, BUNDLE_FOLDER,), { recursive: true, },);
  await mkdir(join(folder, 'home',),);
  await mkdir(join(folder, 'runtime',),);
  /**
   The committed bundle file.
   */
  const bundleFile = join(checkout, BUNDLE_FILE,);
  await writeFile(bundleFile, COMMITTED_CONTENT,);
  // The file whose folder is the root for Pants.
  await writeFile(join(checkout, 'pants.toml',), '',);
  await gitIn({
    folder,
    checkout,
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
      '.',
    ],
  },);
  await gitIn({
    folder,
    checkout,
    args: [
      'add',
      '--',
      BUNDLE_FILE,
    ],
  },);
  /**
   The tree this fixture's first commit writes.
   */
  const tree = (await gitIn({
    folder,
    checkout,
    args: ['write-tree',],
  },)).stdout.trim();
  /**
   The commit itself, made without the account's commit service.
   */
  const commit = (await gitIn({
    folder,
    checkout,
    args: [
      'commit-tree',
      tree,
      '-m',
      'fixture',
    ],
  },)).stdout.trim();
  await gitIn({
    folder,
    checkout,
    args: [
      'update-ref',
      'refs/heads/main',
      commit,
    ],
  },);
  return {
    folder,
    checkout,
    bundleFile,
    commit,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 A program runner that answers Git from a fixture checkout and writes artifact files on download.

 @param options - the checkout, the run's head commit, and what GitHub should answer

 @returns the runner and the requests it recorded
 */
function fixtureRunner({
  folder,
  checkout,
  answer = {},
  artifactFiles = { [BUNDLE_FILE]: BUILT_CONTENT, },
  artifactSymlinks = [],
}: {
  readonly folder: string;
  readonly checkout: string;
  readonly answer?: RunAnswer;
  readonly artifactFiles?: Readonly<Record<string, string>>;
  readonly artifactSymlinks?: readonly string[];
},): {
  readonly run: TakePluginBundlesProgramRunner;
  readonly requests: RecordedRequest[];
} {
  /**
   The requests in order.
   */
  const requests: RecordedRequest[] = [];
  /**
   The fixture checkout's own environment for the standing Git.
   */
  const gitEnvironment = {
    ...fixtureGitEnvironment({ runtimeDirectory: join(folder, 'runtime',), },),
    HOME: join(folder, 'home',),
    GIT_CONFIG_GLOBAL: join(folder, 'missing-global-config',),
  };
  /**
   The commit the fixture checkout currently stands at.
   */
  const head = spawnSync(standingGitProgram, ['rev-parse', 'HEAD',], {
    cwd: checkout,
    encoding: 'utf8',
    env: gitEnvironment,
  },).stdout.trim();
  return {
    requests,
    run: async function answerRequest(request: RecordedRequest,): Promise<TakePluginBundlesProgramAnswer> {
      requests.push(request,);
      if (request.file === 'git') {
        // This repository's Git answers from the root of a checkout alone.
        if (request.cwd !== checkout)
          return { status: FAILED_STATUS, stdout: '', stderr: 'not at the root of the git repository', };
        const done = spawnSync(standingGitProgram, [...request.args,], {
          cwd: request.cwd,
          encoding: 'utf8',
          env: gitEnvironment,
        },);
        if ((request.args[0] === 'branch') && (answer.branch !== undefined)) {
          return {
            status: OK_STATUS,
            stdout: `${answer.branch}\n`,
            stderr: done.stderr,
          };
        }
        return {
          status: done.status ?? FAILED_STATUS,
          stdout: done.stdout,
          stderr: done.stderr,
        };
      }
      if (request.file === 'gh') {
        if ((request.args[0] === 'run') && (request.args[1] === 'view')) {
          if (answer.viewFailure === true) {
            return { status: FAILED_STATUS, stdout: '', stderr: 'run not found', };
          }
          return {
            status: OK_STATUS,
            stdout: JSON.stringify({
              databaseId: Number(answer.runIdentifier ?? RUN_NUMBER,),
              event: answer.event ?? 'push',
              headSha: answer.headSha ?? head,
            },),
            stderr: '',
          };
        }
        if ((request.args[0] === 'run') && (request.args[1] === 'list')) {
          if (answer.listFailure === true) {
            return { status: FAILED_STATUS, stdout: '', stderr: 'rate limited', };
          }
          if (answer.noListedRun === true) {
            return { status: OK_STATUS, stdout: '[]', stderr: '', };
          }
          const listed = answer.listedRun ?? {
            runIdentifier: RUN_NUMBER,
            headSha: answer.headSha ?? head,
          };
          return {
            status: OK_STATUS,
            stdout: JSON.stringify([
              ...(answer.pullRequestRunListedFirst === true
                ? [
                  {
                    databaseId: Number(PULL_REQUEST_RUN_NUMBER,),
                    event: 'pull_request',
                    headSha: listed.headSha,
                  },
                ]
                : []),
              {
                databaseId: Number(listed.runIdentifier,),
                event: answer.event ?? 'push',
                headSha: listed.headSha,
              },
            ],),
            stderr: '',
          };
        }
        if ((request.args[0] === 'run') && (request.args[1] === 'download')) {
          if (answer.missingArtifact === true) {
            return {
              status: FAILED_STATUS,
              stdout: '',
              stderr: `no artifact named ${PLUGIN_BUNDLES_ARTIFACT_NAME}`,
            };
          }
          /**
           Folder `gh run download` extracts into.
           */
          const dirIndex = request.args.indexOf('--dir',);
          /**
           The download folder.
           */
          const dir = request.args[dirIndex + 1] ?? '';
          const artifactEntries = Object.entries(artifactFiles,);
          const artifactWrites = artifactEntries.map(async function writeArtifact(
            [path, content,]: readonly [string, string],
          ): Promise<void> {
            const absolute = join(dir, path,);
            await mkdir(join(absolute, '..',), { recursive: true, },);
            await writeFile(absolute, content,);
          },);
          await Promise.all(artifactWrites,);
          const symlinkWrites = artifactSymlinks.map(async function writeSymlink(path: string,): Promise<void> {
            const absolute = join(dir, path,);
            await mkdir(join(absolute, '..',), { recursive: true, },);
            await symlink('/etc/hosts', absolute,);
          },);
          await Promise.all(symlinkWrites,);
          return { status: OK_STATUS, stdout: '', stderr: '', };
        }
      }
      return {
        status: FAILED_STATUS,
        stdout: '',
        stderr: `unexpected program ${request.file}`,
      };
    },
  };
}

/**
 Runs the command with the fixture runner and collects its output.

 @param options - checkout, arguments, answer and artifact files

 @returns the status, printed lines, error lines and recorded requests
 */
async function runTake({
  folder,
  checkout,
  cursor = checkout,
  argv,
  answer,
  artifactFiles,
  artifactSymlinks,
}: {
  readonly folder: string;
  readonly checkout: string;
  readonly cursor?: string;
  readonly argv: readonly string[];
  readonly answer?: RunAnswer;
  readonly artifactFiles?: Readonly<Record<string, string>>;
  readonly artifactSymlinks?: readonly string[];
},): Promise<{
  readonly status: number;
  readonly printed: readonly string[];
  readonly errors: readonly string[];
  readonly requests: readonly RecordedRequest[];
}> {
  /**
   The fixture runner and its recorded requests.
   */
  const runner = fixtureRunner({
    folder,
    checkout,
    ...(answer === undefined ? {} : { answer, }),
    ...(artifactFiles === undefined ? {} : { artifactFiles, }),
    ...(artifactSymlinks === undefined ? {} : { artifactSymlinks, }),
  },);
  const printed: string[] = [];
  const errors: string[] = [];
  const status = await takePluginBundles({
    cwd: cursor,
    argv,
    temporaryRoot: join(folder, 'temp-agent',),
    run: runner.run,
    print(line,) {
      printed.push(line,);
    },
    printError(line,) {
      errors.push(line,);
    },
  },);
  return {
    status,
    printed,
    errors,
    requests: runner.requests,
  };
}

/**
 The stand-in `gh` text the started-command case puts first on `PATH`.

 It answers `run view`, `run list` and `run download` from environment variables, records each call's arguments, and
 writes the artifact file from disk into the `--dir` folder it is given.
 */
const STAND_IN_GH = `#!/usr/bin/env node
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const args = process.argv.slice(2);
appendFileSync(process.env.STAND_IN_GH_CALLS, JSON.stringify(args) + '\\n');
const head = process.env.STAND_IN_GH_HEAD;
if (args[0] === 'run' && args[1] === 'view') {
  process.stdout.write(JSON.stringify({ databaseId: Number(args[2]), event: 'push', headSha: head }));
} else if (args[0] === 'run' && args[1] === 'list') {
  process.stdout.write(JSON.stringify([{ databaseId: Number(args[2] ?? '123456'), event: 'push', headSha: head }]));
} else if (args[0] === 'run' && args[1] === 'download') {
  const dir = args[args.indexOf('--dir') + 1];
  const path = process.env.STAND_IN_GH_ARTIFACT_PATH;
  const destination = join(dir, path);
  mkdirSync(dirname(destination), { recursive: true });
  writeFileSync(destination, readFileSync(process.env.STAND_IN_GH_ARTIFACT_SOURCE));
} else {
  process.stderr.write('stand-in gh: unsupported call\\n');
  process.exitCode = 2;
}
`;

//endregion Fixtures

await describe({
  name: takePluginBundles.name,
  children: [
    it({
      name: 'writes only the artifact files under committed bundle folders, names each written path, and passes the run number as one argument',
      fn: async () => {
        await using fixture = await makeCheckout();
        const result = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          cursor: join(fixture.checkout, PLUGIN,),
          argv: [RUN_NUMBER,],
        },);
        expect(result.status,).toBe(OK_STATUS,);
        expect(result.errors,).toStrictEqual([],);
        expect(result.printed,).toStrictEqual([`Wrote ${BUNDLE_FILE}`,],);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(BUILT_CONTENT,);
        /**
         What `gh run download` was asked.
         */
        const download = result.requests.find(function isDownload(request,) {
          return (request.file === 'gh') && (request.args[1] === 'download');
        },);
        expect(download?.args.slice(0, 3),).toStrictEqual([
          'run',
          'download',
          RUN_NUMBER,
        ],);
        /**
         Whether the command called Git's commit or add.
         */
        const committed = result.requests.some(function isCommit(request,) {
          return (request.file === 'git')
            && ((request.args[0] === 'commit') || (request.args[0] === 'add'));
        },);
        expect(committed,).toBe(false,);
        /**
         What remains in the temporary download root.
         */
        const temporary = await readdir(join(fixture.folder, 'temp-agent',),);
        expect(temporary,).toStrictEqual([],);
      },
    },),
    it({
      name: 'refuses an artifact path outside the committed bundle folders before writing any file',
      fn: async () => {
        await using fixture = await makeCheckout();
        const result = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          artifactFiles: {
            [BUNDLE_FILE]: BUILT_CONTENT,
            [OUTSIDE_FILE]: 'outside\n',
          },
        },);
        expect(result.status,).toBe(FAILED_STATUS,);
        expect(result.printed,).toStrictEqual([],);
        expect(result.errors.join('\n',),).toContain(OUTSIDE_FILE,);
        expect(result.errors.join('\n',),).toContain('outside the committed plugin bundle folders',);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
        /**
         A second path inside the plugin package but outside its committed bundle folder is refused too.
         */
        const sourceResult = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          artifactFiles: {
            [BUNDLE_FILE]: BUILT_CONTENT,
            [SOURCE_FILE]: 'source\n',
          },
        },);
        expect(sourceResult.status,).toBe(FAILED_STATUS,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
      },
    },),
    it({
      name: 'refuses a run of another commit unless --allow-another-commit asks for it',
      fn: async () => {
        await using fixture = await makeCheckout();
        const refused = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          answer: { headSha: OTHER_HEAD, },
        },);
        expect(refused.status,).toBe(FAILED_STATUS,);
        expect(refused.errors.join('\n',),).toContain(OTHER_HEAD,);
        expect(refused.errors.join('\n',),).toContain('--allow-another-commit',);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
        /**
         Whether a refused another-commit run downloaded the artifact.
         */
        const downloaded = refused.requests.some(function isDownload(request,) {
          return (request.file === 'gh') && (request.args[1] === 'download');
        },);
        expect(downloaded,).toBe(false,);
        const allowed = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER, '--allow-another-commit',],
          answer: { headSha: OTHER_HEAD, },
        },);
        expect(allowed.status,).toBe(OK_STATUS,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(BUILT_CONTENT,);
      },
    },),
    it({
      name: 'refuses a run without the artifact and leaves the checkout as it was',
      fn: async () => {
        await using fixture = await makeCheckout();
        const result = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          answer: { missingArtifact: true, },
        },);
        expect(result.status,).toBe(FAILED_STATUS,);
        expect(result.printed,).toStrictEqual([],);
        expect(result.errors.join('\n',),).toContain(RUN_NUMBER,);
        expect(result.errors.join('\n',),).toContain(PLUGIN_BUNDLES_ARTIFACT_NAME,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
      },
    },),
    it({
      name: 'takes the newest failed run of the checked out branch when no run number is given',
      fn: async () => {
        await using fixture = await makeCheckout();
        const result = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [],
          answer: {
            listedRun: {
              runIdentifier: RUN_NUMBER,
              headSha: fixture.commit,
            },
          },
        },);
        expect(result.status,).toBe(OK_STATUS,);
        /**
         Whether GitHub's run list was asked.
         */
        const listed = result.requests.some(function isList(request,) {
          return (request.file === 'gh') && (request.args[1] === 'list');
        },);
        expect(listed,).toBe(true,);
        /**
         What `gh run download` was asked.
         */
        const download = result.requests.find(function isDownload(request,) {
          return (request.file === 'gh') && (request.args[1] === 'download');
        },);
        expect(download?.args[2],).toBe(RUN_NUMBER,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(BUILT_CONTENT,);
      },
    },),
    it({
      name: 'passes over a pull request\'s run of a branch of the same name, and refuses one named by its number',
      fn: async () => {
        await using fixture = await makeCheckout();
        const named = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [
            PULL_REQUEST_RUN_NUMBER,
            '--allow-another-commit',
          ],
          answer: { event: 'pull_request', },
        },);
        expect(named.status,).toBe(FAILED_STATUS,);
        expect(named.errors.join('\n',),).toContain('was started by "pull_request"',);
        const alone = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: ['--allow-another-commit',],
          answer: { event: 'pull_request', },
        },);
        expect(alone.status,).toBe(FAILED_STATUS,);
        expect(alone.errors.join('\n',),).toContain('no failed',);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
        const beside = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [],
          answer: { pullRequestRunListedFirst: true, },
        },);
        expect(beside.status,).toBe(OK_STATUS,);
        /**
         What `gh run download` was asked.
         */
        const download = beside.requests.find(function isDownload(request,) {
          return (request.file === 'gh') && (request.args[1] === 'download');
        },);
        expect(download?.args[2],).toBe(RUN_NUMBER,);
      },
    },),
    it({
      name: 'accepts --run, refuses a non-numeric run number and unknown options, and reports a run read failure',
      fn: async () => {
        await using fixture = await makeCheckout();
        const byOption = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [
            '--run',
            RUN_NUMBER,
          ],
        },);
        expect(byOption.status,).toBe(OK_STATUS,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(BUILT_CONTENT,);
        const badNumber = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: ['not-a-number',],
        },);
        expect(badNumber.status,).toBe(FAILED_STATUS,);
        expect(badNumber.errors.join('\n',),).toContain('decimal digits',);
        const badFlag = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: ['--no-such-option',],
        },);
        expect(badFlag.status,).toBe(FAILED_STATUS,);
        const viewFailure = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          answer: { viewFailure: true, },
        },);
        expect(viewFailure.status,).toBe(FAILED_STATUS,);
        expect(viewFailure.errors.join('\n',),).toContain(`could not read run ${RUN_NUMBER}`,);
      },
    },),
    it({
      name: 'refuses when no failed run is listed, when the branch is detached, and when GitHub refuses the run list',
      fn: async () => {
        await using fixture = await makeCheckout();
        const none = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [],
          answer: { noListedRun: true, },
        },);
        expect(none.status,).toBe(FAILED_STATUS,);
        expect(none.errors.join('\n',),).toContain('no failed',);
        const detached = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [],
          answer: { branch: '', },
        },);
        expect(detached.status,).toBe(FAILED_STATUS,);
        expect(detached.errors.join('\n',),).toContain('no branch is checked out',);
        const listFailure = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [],
          answer: { listFailure: true, },
        },);
        expect(listFailure.status,).toBe(FAILED_STATUS,);
        expect(listFailure.errors.join('\n',),).toContain('gh run list ended with status',);
      },
    },),
    it({
      name: 'reads GitHub answers, follows a named artifact folder, and refuses a symbolic link in the artifact',
      fn: async () => {
        expect(isRunIdentifier('123'),).toBe(true,);
        expect(isRunIdentifier('12a'),).toBe(false,);
        expect(isRunIdentifier(''),).toBe(false,);
        await using fixture = await makeCheckout();
        async function answerRun(request: TakePluginBundlesProgramRequest,): Promise<TakePluginBundlesProgramAnswer> {
          if (request.file === 'gh') {
            if (request.args[1] === 'view') {
              if (request.args[2] === 'bad') {
                return { status: OK_STATUS, stdout: 'not-json', stderr: '', };
              }
              return {
                status: OK_STATUS,
                stdout: JSON.stringify({
                  databaseId: 7,
                  event: 'push',
                  headSha: fixture.commit,
                },),
                stderr: '',
              };
            }
            if (request.args[1] === 'list') {
              if (request.args.includes('empty',)) {
                return { status: OK_STATUS, stdout: '[]', stderr: '', };
              }
              return { status: OK_STATUS, stdout: 'not-json', stderr: '', };
            }
          }
          return { status: FAILED_STATUS, stdout: '', stderr: '', };
        }
        expect(await runMetadataOf({
          run: answerRun,
          cwd: fixture.checkout,
          runIdentifier: '7',
        },),).toStrictEqual({
          present: true,
          value: {
            runIdentifier: '7',
            headSha: fixture.commit,
            event: 'push',
          },
        },);
        expect(await runMetadataOf({
          run: answerRun,
          cwd: fixture.checkout,
          runIdentifier: 'bad',
        },),).toStrictEqual({ present: false, },);
        const failedLookup = await newestFailedRunOf({
          run: answerRun,
          cwd: fixture.checkout,
          branch: 'main',
        },);
        expect(failedLookup.found,).toBe(false,);
        expect(failedLookup.reason,).toContain('did not answer JSON',);
        const emptyLookup = await newestFailedRunOf({
          run: answerRun,
          cwd: fixture.checkout,
          branch: 'empty',
        },);
        expect(emptyLookup,).toStrictEqual({
          found: false,
          runIdentifier: '',
          headSha: '',
          reason: '',
        },);
        /**
         Folder holding an artifact with a named artifact folder and a symbolic link.
         */
        const downloadFolder = join(fixture.folder, 'download',);
        const namedRoot = join(downloadFolder, PLUGIN_BUNDLES_ARTIFACT_NAME,);
        await mkdir(join(namedRoot, BUNDLE_FOLDER,), { recursive: true, },);
        await writeFile(join(namedRoot, BUNDLE_FILE,), BUILT_CONTENT,);
        expect(await artifactRootOf({ downloadFolder, },),).toBe(namedRoot,);
        await symlink('/etc/hosts', join(namedRoot, BUNDLE_FOLDER, 'link.mjs',),);
        /**
         The artifact's files and refused paths.
         */
        const artifact = await artifactFilesOf({ root: namedRoot, },);
        expect(artifact.files,).toStrictEqual([BUNDLE_FILE,],);
        expect(artifact.refused,).toStrictEqual([`${BUNDLE_FOLDER}/link.mjs`,],);
        /**
         A plain folder with no artifact-name wrapper is its own root.
         */
        const plain = join(fixture.folder, 'plain-download',);
        await mkdir(plain, { recursive: true, },);
        expect(await artifactRootOf({ downloadFolder: plain, },),).toBe(plain,);
        /**
         A symbol inside an otherwise valid artifact makes the command refuse before writing anything.
         */
        const withLink = await runTake({
          folder: fixture.folder,
          checkout: fixture.checkout,
          argv: [RUN_NUMBER,],
          artifactSymlinks: ['doc/link.md',],
        },);
        expect(withLink.status,).toBe(FAILED_STATUS,);
        expect(withLink.errors.join('\n',),).toContain('is not a regular file',);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(COMMITTED_CONTENT,);
      },
    },),
  ],
},);

await describe({
  name: 'the started task-take-plugin-bundles command',
  children: [
    it({
      name: 'starts as the manifest names it, takes a run\'s artifact with a stand-in gh, writes the file, and commits nothing',
      fn: async () => {
        await using fixture = await makeCheckout();
        /**
         Folder holding the stand-in `gh`.
         */
        const standIn = join(fixture.folder, 'stand-in',);
        await mkdir(standIn, { mode: 0o700, },);
        await writeFile(join(standIn, 'gh',), STAND_IN_GH,);
        await chmod(join(standIn, 'gh',), 0o755,);
        /**
         File holding the artifact's built bytes for the stand-in to copy.
         */
        const artifactSource = join(fixture.folder, 'artifact-content.mjs',);
        await writeFile(artifactSource, BUILT_CONTENT,);
        /**
         File recording every stand-in gh call.
         */
        const callsFile = join(fixture.folder, 'gh-calls.jsonl',);
        /**
         The started command's completed process.
         */
        const done = spawnSync(process.execPath, [COMMAND_PATH, RUN_NUMBER,], {
          cwd: fixture.checkout,
          encoding: 'utf8',
          env: {
            ...fixtureGitEnvironment({
              runtimeDirectory: join(fixture.folder, 'runtime',),
              leadingSearchDirectories: [standIn,],
            },),
            HOME: join(fixture.folder, 'home',),
            GIT_CONFIG_GLOBAL: join(fixture.folder, 'missing-global-config',),
            STAND_IN_GH_ARTIFACT_PATH: BUNDLE_FILE,
            STAND_IN_GH_ARTIFACT_SOURCE: artifactSource,
            STAND_IN_GH_CALLS: callsFile,
            STAND_IN_GH_HEAD: fixture.commit,
          },
        },);
        expect(done.status,).toBe(OK_STATUS,);
        expect(done.stderr,).toBe('',);
        expect(done.stdout,).toContain(`Wrote ${BUNDLE_FILE}`,);
        expect(await readFile(fixture.bundleFile, 'utf8',),).toBe(BUILT_CONTENT,);
        /**
         The recorded stand-in calls.
         */
        const callsText = await readFile(callsFile, 'utf8',);
        const calls = callsText
          .split('\n',)
          .filter(function isLine(line,) {
            return line !== '';
          },)
          .map(function parse(line,) {
            return JSON.parse(line,) as readonly string[];
          },);
        /**
         Whether the stand-in saw the download with the run number as one argument.
         */
        const downloaded = calls.some(function isDownload(call,) {
          return (call[0] === 'run')
            && (call[1] === 'download')
            && (call[2] === RUN_NUMBER)
            && (call[3] === '--name')
            && (call[4] === PLUGIN_BUNDLES_ARTIFACT_NAME);
        },);
        expect(downloaded,).toBe(true,);
        /**
         The fixture's commit count after the command ran.
         */
        const commits = spawnSync(standingGitProgram, [
          'rev-list',
          '--count',
          'HEAD',
        ], {
          cwd: fixture.checkout,
          encoding: 'utf8',
          env: fixtureGitEnvironment({ runtimeDirectory: join(fixture.folder, 'runtime',), },),
        },);
        expect(commits.stdout.trim(),).toBe('1',);
      },
      timeout: 60_000,
    },),
  ],
},);
