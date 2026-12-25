/**
 Exercises the steps of `.github/actions/pants-setup` through a subprocess, as the action starts them.

 The source file is run, not a built copy of it: the action runs it right after checkout with no dependency installed, so
 the checked-in TypeScript is the artifact that ships. `curl`, `npm`, `pnpm` and the `tar.exe` of Windows are stand-ins;
 `tar` is the real program, so the unpacking of each checked archive really runs. A runner platform is what
 `RUNNER_PLATFORM` says it is, so the macOS, arm64 and Windows paths run on this host.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { spawnSync, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  readlink,
  stat,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';

import { writeScript, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type CurlRule,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region What the tests install and on which runners

const PROGRAM = join(import.meta.dirname, 'pants-setup.ts',);
const NODE_VERSION = '99.1.2';
const PNPM_VERSION = '98.3.4';
const PANTS_VERSION = '97.5.6';
const WRONG_SHA256 = '0'.repeat(64,);

/** Platforms whose archives the lock records. */
const LOCKED_PLATFORMS = [
  { runner: 'Linux-X64', nodeName: 'linux-x64', lockName: 'linux-x64', flags: ['--os=linux', '--cpu=x64', '--libc=glibc',], },
  { runner: 'Linux-ARM64', nodeName: 'linux-arm64', lockName: 'linux-arm64', flags: ['--os=linux', '--cpu=arm64', '--libc=glibc',], },
  { runner: 'macOS-ARM64', nodeName: 'darwin-arm64', lockName: 'macos-arm64', flags: ['--os=darwin', '--cpu=arm64',], },
] as const;

/** Platforms the lock records no archive for. */
const WINDOWS_PLATFORMS = [
  { runner: 'Windows-X64', nodeName: 'win-x64', flags: ['--os=win32', '--cpu=x64',], },
  { runner: 'Windows-ARM64', nodeName: 'win-arm64', flags: ['--os=win32', '--cpu=arm64',], },
] as const;

type LockRow = {
  readonly version?: string;
  readonly artifacts?: Readonly<Record<string, { readonly url?: string; readonly sha256?: string; }>>;
};

//endregion What the tests install and on which runners

//region Running a step and reading what it did

async function runWord(
  { fixture, word, env = {}, }: {
    readonly fixture: StepFixture;
    readonly word: string;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM, word,],
    env: { GITHUB_WORKSPACE: join(fixture.root, 'workspace',), ...env, },
  },);
}

async function lockWith(
  { fixture, tools, }: { readonly fixture: StepFixture; readonly tools: Readonly<Record<string, LockRow>>; },
): Promise<void> {
  await fixture.writeLock({ tools, },);
}

async function listed(folder: string,): Promise<readonly string[]> {
  try {
    return (await readdir(folder,)).toSorted();
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/** The argument lists a stand-in recorded, one per run. */
async function recorded(
  { fixture, name, }: { readonly fixture: StepFixture; readonly name: string; },
): Promise<readonly (readonly string[])[]> {
  if (!(await listed(fixture.records,)).includes(name,))
    return [];
  return (await readFile(join(fixture.records, name,), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/** The addresses the step asked `curl` for, in order. */
async function downloadedAddresses(fixture: StepFixture,): Promise<readonly string[]> {
  return (await recorded({ fixture, name: 'curl-calls.jsonl', },)).map(function address(words,) {
    return words.at(-1,) ?? '';
  },);
}

function served({ url, path, }: { readonly url: string; readonly path: string; },): CurlRule {
  return { urlIncludes: url, status: 200, bodyFile: path, };
}

/** Writes a file the stand-in `curl` can serve and tells its digest. */
async function servedProgram(
  { fixture, name, source, }: { readonly fixture: StepFixture; readonly name: string; readonly source: string; },
): Promise<{ readonly path: string; readonly sha256: string; }> {
  const path = join(fixture.served, name,);
  await writeScript({ path, source, },);
  return { path, sha256: createHash('sha256',).update(await readFile(path,),).digest('hex',), };
}

//endregion Running a step and reading what it did

//region Node releases

const NODE_SOURCE = `console.log('v${NODE_VERSION}'); process.exit(Number(process.env.FAKE_NODE_EXIT ?? 0));`;

/** The stand-in npm of a Node release, which says which folder `PATH` searches first. */
const RELEASE_NPM_SOURCE = `console.log('npm 1.0.0, first on PATH: ' + process.env.PATH.split(':')[0]);`;

/** A release of Node for a Linux or macOS runner, with the lock naming it. */
async function serveLockedNode(
  { fixture, platform, sha256, }: {
    readonly fixture: StepFixture;
    readonly platform: (typeof LOCKED_PLATFORMS)[number];
    readonly sha256?: string;
  },
): Promise<{ readonly url: string; readonly top: string; }> {
  const top = `node-v${NODE_VERSION}-${platform.nodeName}`;
  const archive = await fixture.makeArchive({
    name: `${top}.tar.gz`,
    top,
    members: { 'bin/node': NODE_SOURCE, 'bin/npm': RELEASE_NPM_SOURCE, },
  },);
  const url = `https://example.invalid/${top}.tar.gz`;
  await lockWith({
    fixture,
    tools: { node: { version: NODE_VERSION, artifacts: { [platform.lockName]: { url, sha256: sha256 ?? archive.sha256, }, }, }, },
  },);
  await fixture.answerCurl([served({ url, path: archive.path, },),],);
  return { url, top, };
}

/**
 A release of Node as nodejs.org lays it out, with its digest list: a zip for Windows (packed here as a tarball, which the
 stand-in `tar.exe` unpacks with the real `tar`), a tarball elsewhere.
 */
async function serveReleaseNode(
  { fixture, nodeName, windows, sha256, listedName, }: {
    readonly fixture: StepFixture;
    readonly nodeName: string;
    readonly windows: boolean;
    readonly sha256?: string;
    readonly listedName?: string;
  },
): Promise<{ readonly top: string; readonly fileName: string; }> {
  const top = `node-v${NODE_VERSION}-${nodeName}`;
  const fileName = `${top}${windows ? '.zip' : '.tar.gz'}`;
  const archive = await fixture.makeArchive({
    name: fileName,
    top,
    members: windows
      ? { 'node.exe': NODE_SOURCE, 'npm.cmd': RELEASE_NPM_SOURCE, }
      : { 'bin/node': NODE_SOURCE, 'bin/npm': RELEASE_NPM_SOURCE, },
  },);
  await fixture.answerCurl([
    {
      urlIncludes: `/v${NODE_VERSION}/SHASUMS256.txt`,
      status: 200,
      body: `${'1'.repeat(64,)}  other-file\n${sha256 ?? archive.sha256}  ${listedName ?? fileName}\n`,
    },
    served({ url: `/v${NODE_VERSION}/${fileName}`, path: archive.path, },),
  ],);
  return { top, fileName, };
}

/** A Windows folder whose `tar.exe` records its words and unpacks with the real `tar`. */
async function windowsFolder(fixture: StepFixture,): Promise<string> {
  const root = join(fixture.root, 'windows',);
  await mkdir(join(root, 'System32',), { recursive: true, },);
  await writeScript({
    path: join(root, 'System32', 'tar.exe',),
    source: `
const words = process.argv.slice(2);
require('node:fs').appendFileSync(require('node:path').join(process.env.FAKE_RECORD_DIRECTORY, 'tar-exe-calls.jsonl'), JSON.stringify(words) + '\\n');
require('node:child_process').execFileSync('/usr/bin/tar', words, { stdio: 'inherit' });
`,
  },);
  return root;
}

async function runNode(
  { fixture, runner, extra = {}, }: {
    readonly fixture: StepFixture;
    readonly runner: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await runWord({
    fixture,
    word: 'node',
    env: { NODE_VERSION, RUNNER_PLATFORM: runner, SystemRoot: await windowsFolder(fixture,), ...extra, },
  },);
}

//endregion Node releases

//region pnpm

const PNPM_SOURCE = `console.log(require('node:path').basename(process.argv[1]) + ' ${PNPM_VERSION}');`;

/** The stand-in npm of the pnpm step: it names its global folder, and installs a pnpm there when asked. */
const GLOBAL_NPM_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const words = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, 'npm-calls.jsonl'), JSON.stringify(words) + '\\n');
if (words[0] === 'prefix') {
  if (process.env.FAKE_PREFIX_EXIT !== undefined) process.exit(Number(process.env.FAKE_PREFIX_EXIT));
  process.stdout.write((process.env.FAKE_PREFIX_ANSWER ?? process.env.FAKE_NPM_GLOBAL) + '\\n');
} else {
  if (process.env.FAKE_NPM_EXIT !== undefined) process.exit(Number(process.env.FAKE_NPM_EXIT));
  const commands = path.join(process.env.FAKE_NPM_GLOBAL, 'bin');
  fs.mkdirSync(commands, { recursive: true });
  fs.writeFileSync(path.join(commands, 'pnpm'), '#!' + process.execPath + '\\nconsole.log("pnpm from npm");\\n', { mode: 0o755 });
}
`;

/** Where the stand-in npm installs, and the step's `PATH` with that folder's commands on it, as on a runner. */
function npmGlobal(fixture: StepFixture,): { readonly folder: string; readonly env: Readonly<Record<string, string>>; } {
  const folder = join(fixture.root, 'npm-global',);
  return {
    folder,
    env: {
      FAKE_NPM_GLOBAL: folder,
      PATH: `${join(folder, 'bin',)}:${join(fixture.root, 'programs',)}:/usr/bin:/bin`,
    },
  };
}

/** The locked pnpm archive: the binary and the `dist` folder at its root. */
async function serveLockedPnpm(
  { fixture, lockName, sha256, }: { readonly fixture: StepFixture; readonly lockName: string; readonly sha256?: string; },
): Promise<void> {
  const archive = await fixture.makeArchive({
    name: 'pnpm.tar.gz',
    top: '',
    members: { 'pnpm': PNPM_SOURCE, 'dist/marker': '', },
  },);
  const url = 'https://example.invalid/pnpm.tar.gz';
  await lockWith({
    fixture,
    tools: { pnpm: { version: PNPM_VERSION, artifacts: { [lockName]: { url, sha256: sha256 ?? archive.sha256, }, }, }, },
  },);
  await fixture.answerCurl([served({ url, path: archive.path, },),],);
}

async function runPnpm(
  { fixture, runner, version = PNPM_VERSION, extra = {}, }: {
    readonly fixture: StepFixture;
    readonly runner: string;
    readonly version?: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  await fixture.writeProgram({ name: 'npm', source: GLOBAL_NPM_SOURCE, },);
  return await runWord({
    fixture,
    word: 'pnpm',
    env: { PNPM_VERSION: version, RUNNER_PLATFORM: runner, ...npmGlobal(fixture,).env, ...extra, },
  },);
}

//endregion pnpm

//region Pants

const GUARD_FOLDER = join(import.meta.dirname, 'on-search-path-before-the-locked-pants',);

const PANTS_SOURCE = `console.log('${PANTS_VERSION}, first on PATH: ' + process.env.PATH.split(':')[0]);`;

async function serveLockedPants(
  { fixture, lockName, sha256, }: { readonly fixture: StepFixture; readonly lockName: string; readonly sha256?: string; },
): Promise<void> {
  const binary = await servedProgram({ fixture, name: 'pants-binary', source: PANTS_SOURCE, },);
  const url = 'https://example.invalid/pants-binary';
  await lockWith({
    fixture,
    tools: { pants: { version: PANTS_VERSION, artifacts: { [lockName]: { url, sha256: sha256 ?? binary.sha256, }, }, }, },
  },);
  await fixture.answerCurl([served({ url, path: binary.path, },),],);
}

//endregion Pants

//region The install steps

const INSTALL_PNPM_SOURCE = `
require('node:fs').appendFileSync(require('node:path').join(process.env.FAKE_RECORD_DIRECTORY, 'pnpm-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
process.exit(Number(process.env.FAKE_PNPM_EXIT ?? 0));
`;

async function runInstall(
  { fixture, word, env, }: {
    readonly fixture: StepFixture;
    readonly word: 'install' | 'install-filtered';
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  await fixture.writeProgram({ name: 'pnpm', source: INSTALL_PNPM_SOURCE, },);
  return await runWord({
    fixture,
    word,
    env: { NATIVE_BINARIES: 'all', RUNNER_PLATFORM: 'Linux-X64', ...env, },
  },);
}

//endregion The install steps

await describe({
  name: '',
  concurrency: 4,
  children: [
    describe({
      name: 'the versions step',
      children: [
        it({
          name: 'takes both versions from chromapm.lock.json when the inputs are empty, and writes them as outputs',
          fn: async () => {
            await using fixture = await createStepFixture();
            await lockWith({ fixture, tools: { node: { version: NODE_VERSION, }, pnpm: { version: PNPM_VERSION, }, }, },);
            const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: '', PNPM_VERSION_INPUT: '', }, },);
            expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
            expect(run.githubOutput,).toBe(`node-version=${NODE_VERSION}\npnpm-version=${PNPM_VERSION}\n`,);
            expect(run.stdout,).toBe(`pants-setup: node ${NODE_VERSION}, pnpm ${PNPM_VERSION}\n`,);
          },
        },),
        it({
          name: 'takes the inputs over the lock, and needs no lock for them',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: '27.0.0-rc.1', PNPM_VERSION_INPUT: '^12', }, },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('node-version=27.0.0-rc.1\npnpm-version=^12\n',);
          },
        },),
        ...['latest', '~12.30.1', 'next-12', '12.x',].map(function accepted(version,) {
          return it({
            name: `accepts the pnpm version ${version}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: NODE_VERSION, PNPM_VERSION_INPUT: version, }, },);
              expect(run.status,).toBe(0,);
              expect(run.githubOutput,).toContain(`pnpm-version=${version}\n`,);
            },
          },);
        },),
        ...['26', '26.15', 'v26.15.1', '26.15.x', '26.15.1.2', '26.15.1/..', '26.15.1-', '26.15.1\nnode-version=1.2.3', '26.15.1 ',]
          .map(function refusedNode(version,) {
            return it({
              name: `refuses the Node version ${JSON.stringify(version,)} and writes no output`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: version, PNPM_VERSION_INPUT: PNPM_VERSION, }, },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain('::error::pants-setup: the Node version is',);
                expect(run.stderr.trimEnd().split('\n',),).toHaveLength(1,);
                expect(run.githubOutput,).toBe('',);
              },
            },);
          },),
        ...['-g', 'file:../x', '12.30.1 lodash', '12.30.1\nx=1', 'npm:other@1', '^', 'https://example.invalid/a.tgz',]
          .map(function refusedPnpm(version,) {
            return it({
              name: `refuses the pnpm version ${JSON.stringify(version,)} and writes no output`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: NODE_VERSION, PNPM_VERSION_INPUT: version, }, },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain('::error::pants-setup: the pnpm version is',);
                expect(run.githubOutput,).toBe('',);
              },
            },);
          },),
        ...['node', 'pnpm',].map(function missingRow(tool,) {
          return it({
            name: `names the missing row when the lock records no ${tool} version`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const tools = { node: { version: NODE_VERSION, }, pnpm: { version: PNPM_VERSION, }, [tool]: {}, };
              await lockWith({ fixture, tools, },);
              const run = await runWord({ fixture, word: 'versions', env: { NODE_VERSION_INPUT: '', PNPM_VERSION_INPUT: '', }, },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(`records no .tools.${tool}.version`,);
              expect(run.githubOutput,).toBe('',);
            },
          },);
        },),
        it({
          name: 'ends with status 2 without a lock and with status 5 for a lock that is not JSON, as jq did',
          fn: async () => {
            await using fixture = await createStepFixture();
            const env = { NODE_VERSION_INPUT: '', PNPM_VERSION_INPUT: '', };
            expect((await runWord({ fixture, word: 'versions', env, },)).status,).toBe(2,);
            await writeFile(join(fixture.checkout, 'chromapm.lock.json',), '{',);
            expect((await runWord({ fixture, word: 'versions', env, },)).status,).toBe(5,);
          },
        },),
        it({
          name: 'refuses a word that is no step, naming the steps',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runWord({ fixture, word: 'nodes', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('versions, node, pnpm, pants, install, install-filtered',);
          },
        },),
      ],
    },),

    describe({
      name: 'the Node step',
      children: [
        ...LOCKED_PLATFORMS.flatMap(function onLockedPlatform(platform,) {
          return [
            it({
              name: `on ${platform.runner} installs the lock's archive after checking it, and puts its bin on PATH`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const { url, } = await serveLockedNode({ fixture, platform, },);
                const run = await runNode({ fixture, runner: platform.runner, },);
                expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
                const bin = join(fixture.runnerTemp, `node-${NODE_VERSION}`, 'bin',);
                expect(run.githubPath,).toBe(`${bin}\n`,);
                expect(run.stdout,).toContain('has the SHA-256 that chromapm.lock.json records\n',);
                expect(run.stdout,).toContain(`v${NODE_VERSION}\n`,);
                // npm is a script that looks for node on PATH, so it has to get the new one first.
                expect(run.stdout,).toContain(`npm 1.0.0, first on PATH: ${bin}\n`,);
                expect(await downloadedAddresses(fixture,),).toStrictEqual([url,],);
              },
            },),
            it({
              name: `on ${platform.runner} unpacks nothing when the archive has another SHA-256`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const { top, } = await serveLockedNode({ fixture, platform, sha256: WRONG_SHA256, },);
                const run = await runNode({ fixture, runner: platform.runner, },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain(`but chromapm.lock.json records ${WRONG_SHA256}`,);
                expect(await listed(fixture.runnerTemp,),).toStrictEqual([`${top}.tar.gz`,],);
                expect(run.githubPath,).toBe('',);
              },
            },),
          ];
        },),
        ...WINDOWS_PLATFORMS.flatMap(function onWindows(platform,) {
          return [
            it({
              name: `on ${platform.runner} checks the zip against the release's list, unpacks it with Windows' own tar and puts its folder on PATH`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const { top, fileName, } = await serveReleaseNode({ fixture, nodeName: platform.nodeName, windows: true, },);
                const run = await runNode({ fixture, runner: platform.runner, },);
                expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
                const stage = join(fixture.runnerTemp, `node-stage-${NODE_VERSION}`,);
                expect(run.githubPath,).toBe(`${join(stage, top,)}\n`,);
                expect(run.stdout,).toContain('catches a damaged download and not a replaced one\n',);
                expect(await recorded({ fixture, name: 'tar-exe-calls.jsonl', },),).toStrictEqual([
                  ['-xf', join(fixture.runnerTemp, fileName,), '-C', stage,],
                ],);
                expect(await downloadedAddresses(fixture,),).toStrictEqual([
                  `https://nodejs.org/dist/v${NODE_VERSION}/SHASUMS256.txt`,
                  `https://nodejs.org/dist/v${NODE_VERSION}/${fileName}`,
                ],);
              },
            },),
            it({
              name: `on ${platform.runner} unpacks nothing when the zip has another SHA-256`,
              fn: async () => {
                await using fixture = await createStepFixture();
                const { fileName, } = await serveReleaseNode({ fixture, nodeName: platform.nodeName, windows: true, sha256: WRONG_SHA256, },);
                const run = await runNode({ fixture, runner: platform.runner, },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain(`SHASUMS256.txt records ${WRONG_SHA256}`,);
                expect(await recorded({ fixture, name: 'tar-exe-calls.jsonl', },),).toStrictEqual([],);
                expect(await listed(fixture.runnerTemp,),).toStrictEqual([`node-v${NODE_VERSION}-SHASUMS256.txt`, fileName,].toSorted(),);
                expect(run.githubPath,).toBe('',);
              },
            },),
          ];
        },),
        it({
          name: 'checks a version the input names beside the pinned one against its release, not against the lock',
          fn: async () => {
            await using fixture = await createStepFixture();
            await lockWith({ fixture, tools: { node: { version: '1.0.0', }, }, },);
            const { fileName, } = await serveReleaseNode({ fixture, nodeName: 'linux-x64', windows: false, },);
            const run = await runNode({ fixture, runner: 'Linux-X64', },);
            expect(run.status,).toBe(0,);
            expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, `node-${NODE_VERSION}`, 'bin',)}\n`,);
            expect((await downloadedAddresses(fixture,)).at(-1,),).toBe(`https://nodejs.org/dist/v${NODE_VERSION}/${fileName}`,);
          },
        },),
        it({
          name: 'downloads nothing it cannot check: a release list without the file ends the step',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveReleaseNode({ fixture, nodeName: 'win-x64', windows: true, listedName: 'another.zip', },);
            const run = await runNode({ fixture, runner: 'Windows-X64', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('does not list',);
            expect(await downloadedAddresses(fixture,),).toHaveLength(1,);
          },
        },),
        ...[
          { what: 'url', row: { sha256: WRONG_SHA256, }, },
          { what: 'sha256', row: { url: 'https://example.invalid/node.tar.gz', }, },
        ].map(function missingField({ what, row, },) {
          return it({
            name: `downloads nothing when the lock row of the pinned version has no ${what}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              await lockWith({ fixture, tools: { node: { version: NODE_VERSION, artifacts: { 'linux-x64': row, }, }, }, },);
              const run = await runNode({ fixture, runner: 'Linux-X64', },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain('has no node url and sha256 for linux-x64',);
              expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
            },
          },);
        },),
        ...[
          { what: 'the server answers 404', rule: { status: 404, }, status: 22, },
          { what: 'the connection fails', rule: { status: 0, exit: 7, }, status: 7, },
        ].map(function failedDownload({ what, rule, status, },) {
          return it({
            name: `ends with curl's status and names the address when ${what}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const url = 'https://example.invalid/node.tar.gz';
              await lockWith({
                fixture,
                tools: { node: { version: NODE_VERSION, artifacts: { 'linux-x64': { url, sha256: WRONG_SHA256, }, }, }, },
              },);
              await fixture.answerCurl([{ urlIncludes: url, ...rule, },],);
              const run = await runNode({ fixture, runner: 'Linux-X64', },);
              expect(run.status,).toBe(status,);
              expect(run.stderr,).toContain(`::error::pants-setup: could not download ${url}`,);
              expect(run.githubPath,).toBe('',);
            },
          },);
        },),
        it({
          name: 'ends with curl\'s status when the release list cannot be downloaded',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.answerCurl([{ urlIncludes: 'SHASUMS256.txt', status: 404, },],);
            const run = await runNode({ fixture, runner: 'Windows-ARM64', },);
            expect(run.status,).toBe(22,);
            expect(run.stderr,).toContain('SHASUMS256.txt',);
            expect(run.githubPath,).toBe('',);
          },
        },),
        it({
          name: 'ends with tar\'s status for a checked file that is no archive',
          fn: async () => {
            await using fixture = await createStepFixture();
            const garbage = await servedProgram({ fixture, name: 'garbage', source: 'no archive', },);
            const url = 'https://example.invalid/node.tar.gz';
            await lockWith({
              fixture,
              tools: { node: { version: NODE_VERSION, artifacts: { 'linux-x64': { url, sha256: garbage.sha256, }, }, }, },
            },);
            await fixture.answerCurl([served({ url, path: garbage.path, },),],);
            const run = await runNode({ fixture, runner: 'Linux-X64', },);
            expect(run.status,).not.toBe(0,);
            expect(run.githubPath,).toBe('',);
          },
        },),
        it({
          name: 'puts nothing on PATH when the installed node does not run',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedNode({ fixture, platform: LOCKED_PLATFORMS[0], },);
            const run = await runNode({ fixture, runner: 'Linux-X64', extra: { FAKE_NODE_EXIT: '3', }, },);
            expect(run.status,).toBe(3,);
            expect(run.githubPath,).toBe('',);
          },
        },),
        it({
          name: 'runs a second time in the same job',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedNode({ fixture, platform: LOCKED_PLATFORMS[0], },);
            expect((await runNode({ fixture, runner: 'Linux-X64', },)).status,).toBe(0,);
            const again = await runNode({ fixture, runner: 'Linux-X64', },);
            expect({ status: again.status, stderr: again.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
          },
        },),
        it({
          name: 'refuses a runner it has no release name for, before downloading',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runNode({ fixture, runner: 'Linux-X86', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('unsupported runner Linux-X86',);
            expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a version that would leave its folder, before downloading',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runNode({ fixture, runner: 'Linux-X64', extra: { NODE_VERSION: '1.2.3/../../x', }, },);
            expect(run.status,).toBe(1,);
            expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: 'the pnpm step',
      children: [
        ...LOCKED_PLATFORMS.flatMap(function onLockedPlatform(platform,) {
          return [
            it({
              name: `on ${platform.runner} installs the lock's archive where npm would, with all four commands`,
              fn: async () => {
                await using fixture = await createStepFixture();
                await serveLockedPnpm({ fixture, lockName: platform.lockName, },);
                const run = await runPnpm({ fixture, runner: platform.runner, },);
                expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
                const global = npmGlobal(fixture,).folder;
                const installed = join(fixture.runnerTemp, `pnpm-${PNPM_VERSION}`,);
                expect(run.githubPath,).toBe(`${global}\n`,);
                const commands = join(global, 'bin',);
                expect(await listed(commands,),).toStrictEqual(['pn', 'pnpm', 'pnpx', 'pnx',],);
                const binary = await stat(join(installed, 'pnpm',),);
                // Each command is a file of its own name holding the binary, because the binary reads that name.
                await Promise.all(['pn', 'pnpm', 'pnpx', 'pnx',].map(async function holdsTheBinary(name,) {
                  const own = join(installed, name,);
                  const command = join(global, 'bin', name,);
                  expect(await readlink(command,),).toBe(own,);
                  const facts = await stat(own,);
                  expect(facts.ino,).toBe(binary.ino,);
                },),);
                const dist = join(installed, 'dist',);
                expect(await listed(dist,),).toStrictEqual(['marker',],);
                expect(run.stdout,).toContain(PNPM_VERSION,);
                expect(await recorded({ fixture, name: 'npm-calls.jsonl', },),).toStrictEqual([['prefix', '--global',],],);
              },
            },),
            it({
              name: `on ${platform.runner} unpacks nothing when the archive has another SHA-256`,
              fn: async () => {
                await using fixture = await createStepFixture();
                await serveLockedPnpm({ fixture, lockName: platform.lockName, sha256: WRONG_SHA256, },);
                const run = await runPnpm({ fixture, runner: platform.runner, },);
                expect(run.status,).toBe(1,);
                expect(run.stderr,).toContain(`but chromapm.lock.json records ${WRONG_SHA256}`,);
                expect(await listed(fixture.runnerTemp,),).toStrictEqual([`pnpm-${PNPM_VERSION}.tar.gz`,],);
                const global = npmGlobal(fixture,).folder;
                const commands = join(global, 'bin',);
                expect(await listed(commands,),).toStrictEqual([],);
                expect(run.githubPath,).toBe('',);
              },
            },),
          ];
        },),
        ...WINDOWS_PLATFORMS.map(function onWindows(platform,) {
          return it({
            name: `on ${platform.runner}, which the lock records no archive for, installs with npm`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runPnpm({ fixture, runner: platform.runner, },);
              expect(run.status,).toBe(0,);
              expect(await recorded({ fixture, name: 'npm-calls.jsonl', },),).toStrictEqual([
                ['prefix', '--global',],
                ['install', '--global', `pnpm@${PNPM_VERSION}`,],
              ],);
              expect(run.githubPath,).toBe(`${npmGlobal(fixture,).folder}\n`,);
              expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'installs a version the input names beside the pinned one with npm',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPnpm({ fixture, lockName: 'linux-x64', },);
            const run = await runPnpm({ fixture, runner: 'Linux-X64', version: '12', },);
            expect(run.status,).toBe(0,);
            expect((await recorded({ fixture, name: 'npm-calls.jsonl', },)).at(-1,),).toStrictEqual(['install', '--global', 'pnpm@12',],);
            expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs a second time in the same job, as npm install did',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPnpm({ fixture, lockName: 'linux-x64', },);
            expect((await runPnpm({ fixture, runner: 'Linux-X64', },)).status,).toBe(0,);
            const again = await runPnpm({ fixture, runner: 'Linux-X64', },);
            expect({ status: again.status, stderr: again.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
          },
        },),
        it({
          name: 'replaces a command an earlier global install left, as npm does',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPnpm({ fixture, lockName: 'linux-x64', },);
            const commands = join(npmGlobal(fixture,).folder, 'bin',);
            await mkdir(commands, { recursive: true, },);
            await writeFile(join(commands, 'pnpm',), 'old',);
            const run = await runPnpm({ fixture, runner: 'Linux-X64', },);
            expect(run.status,).toBe(0,);
            const binary = join(fixture.runnerTemp, `pnpm-${PNPM_VERSION}`, 'pnpm',);
            const command = join(commands, 'pnpm',);
            expect(await readlink(command,),).toBe(binary,);
          },
        },),
        it({
          name: 'installs neither way when the pinned version has no archive row for a platform the lock serves',
          fn: async () => {
            await using fixture = await createStepFixture();
            await lockWith({ fixture, tools: { pnpm: { version: PNPM_VERSION, artifacts: {}, }, }, },);
            const run = await runPnpm({ fixture, runner: 'macOS-ARM64', },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('has no pnpm url and sha256 for macos-arm64',);
            expect(await recorded({ fixture, name: 'npm-calls.jsonl', },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'ends with curl\'s status when the archive cannot be downloaded',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPnpm({ fixture, lockName: 'linux-x64', },);
            await fixture.answerCurl([],);
            const run = await runPnpm({ fixture, runner: 'Linux-X64', },);
            expect(run.status,).toBe(6,);
            expect(run.stderr,).toContain('could not download https://example.invalid/pnpm.tar.gz',);
            expect(run.githubPath,).toBe('',);
          },
        },),
        ...[
          { what: 'npm install fails', extra: { FAKE_NPM_EXIT: '3', }, status: 3, },
          { what: 'npm cannot name its global folder', extra: { FAKE_PREFIX_EXIT: '4', }, status: 4, },
          { what: 'npm names no folder', extra: { FAKE_PREFIX_ANSWER: '', }, status: 1, },
          { what: 'npm names two lines', extra: { FAKE_PREFIX_ANSWER: '/a\n/b', }, status: 1, },
          { what: 'npm names a relative folder', extra: { FAKE_PREFIX_ANSWER: 'a/b', }, status: 1, },
        ].map(function npmFails({ what, extra, status, },) {
          return it({
            name: `puts nothing on PATH when ${what}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runPnpm({ fixture, runner: 'Windows-X64', extra, },);
              expect(run.status,).toBe(status,);
              expect(run.githubPath,).toBe('',);
            },
          },);
        },),
        it({
          name: 'refuses a version that is a path, before npm or curl runs',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runPnpm({ fixture, runner: 'Linux-X64', version: '../../x', },);
            expect(run.status,).toBe(1,);
            expect(await recorded({ fixture, name: 'npm-calls.jsonl', },),).toStrictEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: 'the Pants step',
      children: [
        ...LOCKED_PLATFORMS.flatMap(function onLockedPlatform(platform,) {
          return [
            it({
              name: `on ${platform.runner} installs the lock's binary after checking it, and puts it, the workspace's commands and the guard on PATH`,
              fn: async () => {
                await using fixture = await createStepFixture();
                await serveLockedPants({ fixture, lockName: platform.lockName, },);
                const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: platform.runner, }, },);
                expect({ status: run.status, stderr: run.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
                const installed = join(fixture.runnerTemp, `pants-${PANTS_VERSION}`,);
                expect(run.githubPath,).toBe(`${installed}\n${join(fixture.root, 'workspace', 'node_modules', '.bin',)}\n${GUARD_FOLDER}\n`,);
                expect(run.stdout,).toContain(`${PANTS_VERSION}, first on PATH: ${installed}\n`,);
              },
            },),
            it({
              name: `on ${platform.runner} neither runs nor puts on PATH a binary with another SHA-256`,
              fn: async () => {
                await using fixture = await createStepFixture();
                await serveLockedPants({ fixture, lockName: platform.lockName, sha256: WRONG_SHA256, },);
                const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: platform.runner, }, },);
                expect(run.status,).toBe(1,);
                expect(run.stdout,).not.toContain('first on PATH',);
                const binary = join(fixture.runnerTemp, `pants-${PANTS_VERSION}`, 'pants',);
                expect((await stat(binary,)).mode & 0o111,).toBe(0,);
                expect(run.githubPath,).toBe('',);
              },
            },),
          ];
        },),
        ...[
          { what: 'no Pants version', pants: {}, says: 'has no Pants version', },
          { what: 'no archive row', pants: { version: PANTS_VERSION, }, says: 'has no pants url and sha256 for linux-x64', },
          { what: 'a version that is a path', pants: { version: '1.0.0/../..', }, says: 'does not name one release', },
        ].map(function badRow({ what, pants, says, },) {
          return it({
            name: `downloads nothing when the lock has ${what}`,
            fn: async () => {
              await using fixture = await createStepFixture();
              await lockWith({ fixture, tools: { pants, }, },);
              const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: 'Linux-X64', }, },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(says,);
              expect(await downloadedAddresses(fixture,),).toStrictEqual([],);
              expect(run.githubPath,).toBe('',);
            },
          },);
        },),
        it({
          name: 'ends with curl\'s status when the binary cannot be downloaded',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPants({ fixture, lockName: 'linux-x64', },);
            await fixture.answerCurl([],);
            const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: 'Linux-X64', }, },);
            expect(run.status,).toBe(6,);
            expect(run.githubPath,).toBe('',);
          },
        },),
        it({
          name: 'runs a second time in the same job',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPants({ fixture, lockName: 'linux-x64', },);
            const env = { RUNNER_PLATFORM: 'Linux-X64', };
            expect((await runWord({ fixture, word: 'pants', env, },)).status,).toBe(0,);
            const again = await runWord({ fixture, word: 'pants', env, },);
            expect({ status: again.status, stderr: again.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
          },
        },),
        it({
          name: 'writes a PATH on which the guard is found before the installed Pants, which it then starts',
          fn: async () => {
            await using fixture = await createStepFixture();
            await serveLockedPants({ fixture, lockName: 'linux-x64', },);
            const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: 'Linux-X64', }, },);
            // The runner searches the last line of `GITHUB_PATH` first.
            const searchPath = [...run.githubPath.split('\n',).filter(Boolean,).toReversed(), dirname(process.execPath,), '/usr/bin', '/bin',]
              .join(delimiter,);
            const found = spawnSync(
              '/bin/sh',
              ['-c', 'command -v pants && pants --version',],
              { encoding: 'utf8', env: { PATH: searchPath, }, },
            );
            const installed = join(fixture.runnerTemp, `pants-${PANTS_VERSION}`,);
            expect({ status: found.status, stderr: found.stderr, },).toStrictEqual({ status: 0, stderr: '', },);
            expect(found.stdout,).toBe(`${join(GUARD_FOLDER, 'pants',)}\n${PANTS_VERSION}, first on PATH: ${join(fixture.root, 'workspace', 'node_modules', '.bin',)}\n`,);
            expect(run.githubPath,).toContain(installed,);
          },
        },),
        it({
          name: 'refuses a runner the lock has no Pants for',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runWord({ fixture, word: 'pants', env: { RUNNER_PLATFORM: 'Windows-X64', }, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('unsupported runner Windows-X64',);
          },
        },),
      ],
    },),

    describe({
      name: 'the install steps',
      children: [
        it({
          name: 'installs the whole workspace from the lockfile',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runInstall({ fixture, word: 'install', env: {}, },);
            expect(run.status,).toBe(0,);
            expect(await recorded({ fixture, name: 'pnpm-calls.jsonl', },),).toStrictEqual([['install', '--frozen-lockfile',],],);
          },
        },),
        ...[...LOCKED_PLATFORMS, ...WINDOWS_PLATFORMS,].map(function runnerOnly(platform,) {
          return it({
            name: `on ${platform.runner} with native-binaries runner asks for that platform's binaries alone`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runInstall({
                fixture,
                word: 'install',
                env: { NATIVE_BINARIES: 'runner', RUNNER_PLATFORM: platform.runner, },
              },);
              expect(run.status,).toBe(0,);
              expect(await recorded({ fixture, name: 'pnpm-calls.jsonl', },),).toStrictEqual([
                ['install', '--frozen-lockfile', ...platform.flags,],
              ],);
            },
          },);
        },),
        ...[
          { what: 'a native-binaries that is neither all nor runner', env: { NATIVE_BINARIES: 'some', }, says: 'all or runner, not some', },
          {
            what: 'a runner without a mapping',
            env: { NATIVE_BINARIES: 'runner', RUNNER_PLATFORM: 'Linux-X86', },
            says: 'no native-binaries mapping for Linux-X86',
          },
        ].map(function refused({ what, env, says, },) {
          return it({
            name: `refuses ${what} before pnpm runs`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runInstall({ fixture, word: 'install', env, },);
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(says,);
              expect(await recorded({ fixture, name: 'pnpm-calls.jsonl', },),).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'keeps a native-binaries value with a line break inside its own error line',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runInstall({ fixture, word: 'install', env: { NATIVE_BINARIES: 'x\n::warning::from the input', }, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toBe('::error::pants-setup: native-binaries is all or runner, not x%0A::warning::from the input\n',);
          },
        },),
        ...(['install', 'install-filtered',] as const).map(function failing(word,) {
          return it({
            name: `ends with pnpm's status when ${word} fails`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runInstall({ fixture, word, env: { INSTALL_FILTER: 'a', FAKE_PNPM_EXIT: '5', }, },);
              expect(run.status,).toBe(5,);
            },
          },);
        },),
        it({
          name: 'installs the filtered part, one --filter for each selector',
          fn: async () => {
            await using fixture = await createStepFixture();
            const run = await runInstall({
              fixture,
              word: 'install-filtered',
              env: { INSTALL_FILTER: ' @scope/a...  @scope/b ', NATIVE_BINARIES: 'runner', },
            },);
            expect(run.status,).toBe(0,);
            expect(await recorded({ fixture, name: 'pnpm-calls.jsonl', },),).toStrictEqual([
              ['install', '--frozen-lockfile', '--filter', '@scope/a...', '--filter', '@scope/b', '--os=linux', '--cpu=x64', '--libc=glibc',],
            ],);
          },
        },),
        ...['a\nb', 'a\tb', 'a\r',].map(function brokenFilter(filter,) {
          return it({
            name: `refuses the filter ${JSON.stringify(filter,)} before pnpm runs`,
            fn: async () => {
              await using fixture = await createStepFixture();
              const run = await runInstall({ fixture, word: 'install-filtered', env: { INSTALL_FILTER: filter, }, },);
              expect(run.status,).toBe(1,);
              expect(await recorded({ fixture, name: 'pnpm-calls.jsonl', },),).toStrictEqual([],);
            },
          },);
        },),
      ],
    },),
  ],
},);
