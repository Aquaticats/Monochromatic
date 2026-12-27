/**
 Exercises the deployed `repo-tools-setup.ts` step through a subprocess, as `.github/actions/repo-tools-setup` starts it.

 The source file is run, not a built copy of it: the action runs it right after checkout with the runner's Node and no
 installed dependencies, so the checked-in TypeScript is the artifact that ships. `curl` is a stand-in that answers from a
 scenario; `sha256sum` and `tar` are the real programs, so each check and unpack path really runs.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  readlink,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  NPM_PROGRAM_CALLS_FILE_SUFFIX,
} from './github-actions-step-fixture-fake-tools.ts';
import {
  binstallSource,
  createStepFixture,
  npmSource,
  releaseProgramSource,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: a lock, release archives and the answers that serve them

/**
 The program under test, which the action runs as `node package/monorepo-task/core-exec/src/repo-tools-setup.ts`.
 */
const PROGRAM = join(import.meta.dirname, 'repo-tools-setup.ts',);

/**
 Repository the fake releases belong to.
 */
const REPOSITORY = 'Example/Repository';

/**
 Fake secret the runner holds; no output of the step may show it.
 */
const FAKE_SECRET = 'FAKE_TOKEN_123';

/**
 Crate behind the `file-enforcer` program.
 */
const FILE_ENFORCER_CRATE = 'monochromatic-file-enforcer-cli';

/**
 Crate behind the `cargo-shadow` program.
 */
const CARGO_SHADOW_CRATE = 'monochromatic-cargo-shadow';

/**
 Version the lock records for every crate.
 */
const CRATE_VERSION = '0.4.2';

/**
 Rust target triple of the x64 runner.
 */
const X64_TARGET = 'x86_64-unknown-linux-gnu';

/**
 Rust target triple of the arm64 runner.
 */
const ARM64_TARGET = 'aarch64-unknown-linux-gnu';

/**
 Crate the cargo-install route installs in these tests.
 */
const NEXTEST_CRATE = 'cargo-nextest';

/**
 Version the lock records for {@link NEXTEST_CRATE}.
 */
const NEXTEST_VERSION = '0.9.152';

/**
 Version the lock records for the installer both routes read.
 */
const BINSTALL_VERSION = '1.29.0';

/**
 Address the installer's archive is served from in these tests.
 */
const BINSTALL_ARCHIVE_URL = 'https://example.invalid/cargo-binstall.tgz';

/**
 Address the release assets of a crate are served from.

 @param crate - Crate name

 @returns Address of the release folder

 @example
 ```ts
 const base = releaseBase(FILE_ENFORCER_CRATE,);
 ```
 */
function releaseBase(crate: string,): string {
  return `https://github.com/${REPOSITORY}/releases/download/${crate}-v${CRATE_VERSION}`;
}

/**
 Serves a release of a crate: an archive holding the program, and the release's checksums file.

 @param fixture - Runner to serve from

 @param crate - Crate name

 @param target - Rust target triple

 @param program - Program name inside the archive

 @returns Rules for the stand-in `curl`

 @example
 ```ts
 const rules = await serveRelease({ fixture, crate: FILE_ENFORCER_CRATE, target: X64_TARGET, program: 'file-enforcer', },);
 ```
 */
async function serveRelease(
  {
    fixture,
    crate,
    target,
    program,
  }: {
    readonly fixture: StepFixture;
    readonly crate: string;
    readonly target: string;
    readonly program: string;
  },
): Promise<readonly { urlIncludes: string; status: number; bodyFile?: string; body?: string; }[]> {
  /**
   File name of the archive.
   */
  const name = `${crate}-${CRATE_VERSION}-${target}.tar.gz`;
  /**
   The packed archive.
   */
  const archive = await fixture.makeArchive({
    name,
    top: `${crate}-${CRATE_VERSION}-${target}`,
    members: { [program]: releaseProgramSource(), },
  },);
  return [
    {
      urlIncludes: `${releaseBase(crate,)}/${name}`,
      status: 200,
      bodyFile: archive.path,
    },
    {
      urlIncludes: `${releaseBase(crate,)}/${crate}-${CRATE_VERSION}-sha256sums.txt`,
      status: 200,
      body: `${'0'.repeat(64,)}  some-other-file.tar.gz\n${archive.sha256}  ${name}\n`,
    },
  ];
}

/**
 The lock rows of the three tools for both runner platforms; `chromapm` points at the given archive.

 @param chromapmSha256 - SHA-256 recorded for the `chromapm` archive

 @returns A lock as `chromapm.lock.json` holds it

 @example
 ```ts
 await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
 ```
 */
function lockWith(chromapmSha256: string,): unknown {
  return {
    tools: {
      'chromapm': {
        artifacts: {
          'linux-x64': { url: 'https://example.invalid/chromapm-x64.tar.gz', sha256: chromapmSha256, },
          'linux-arm64': { url: 'https://example.invalid/chromapm-arm64.tar.gz', sha256: chromapmSha256, },
        },
      },
      [`cargo:${FILE_ENFORCER_CRATE}`]: { version: CRATE_VERSION, },
      [`cargo:${CARGO_SHADOW_CRATE}`]: { version: CRATE_VERSION, },
    },
  };
}

/**
 Writes the lock into a fixture's checkout, under the name the step reads.

 The shared step fixture writes its own file name into the checkout, so each test that needs a lock writes the one this
 step reads.

 @param fixture - Runner to write in

 @param lock - Parsed lock to write

 @example
 ```ts
 await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
 ```
 */
async function writeLock(
  {
    fixture,
    lock,
  }: {
    readonly fixture: StepFixture;
    readonly lock: unknown;
  },
): Promise<void> {
  await writeFile(
    join(
      fixture.checkout,
      'chromapm.lock.json',
    ),
    JSON.stringify(lock,),
  );
}

/**
 Runs the step with the environment the action gives it.

 @param fixture - Runner to run in

 @param tools - Value of the `tools` input

 @param platform - Value of `RUNNER_PLATFORM`

 @param extra - More environment variables

 @returns What the step left behind

 @example
 ```ts
 const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
 ```
 */
async function runSetup(
  {
    fixture,
    tools,
    platform,
    extra = {},
  }: {
    readonly fixture: StepFixture;
    readonly tools: string;
    readonly platform: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      TOOLS: tools,
      RUNNER_PLATFORM: platform,
      GITHUB_REPOSITORY: REPOSITORY,
      GITHUB_TOKEN: FAKE_SECRET,
      ...extra,
    },
  },);
}

/**
 Whether a file of the runner's record folder exists.

 @param records - The record folder

 @param name - File name to look for

 @returns True when the stand-ins wrote that record

 @example
 ```ts
 const called = await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },);
 ```
 */
async function hasRecord(
  {
    records,
    name,
  }: {
    readonly records: string;
    readonly name: string;
  },
): Promise<boolean> {
  return (await readdir(records,)).includes(name,);
}

/**
 Links a program this machine has into a folder, so a step given a PATH of that folder and its stand-ins can still start
 it.

 @param name - Program name to find in this process's PATH

 @param folder - Folder to link it into

 @throws When no folder of this process's PATH holds an executable of that name

 @example
 ```ts
 await linkProgramFromPath({ name: 'tar', folder: privateBin, },);
 ```
 */
async function linkProgramFromPath({
  name,
  folder,
}: {
  readonly name: string;
  readonly folder: string;
},): Promise<void> {
  /**
   The folders this process's PATH lists, in order.
   */
  const pathFolders = (process.env.PATH ?? '')
    .split(':',)
    .filter(function nonEmpty(pathFolder: string,): boolean {
      return pathFolder !== '';
    },);
  /**
   The executable of that name in each folder, or the empty string where that folder has none.
   */
  const candidates = await Promise.all(pathFolders.map(async function executableIn(pathFolder: string,): Promise<string> {
    /**
     The candidate path in one folder.
     */
    const candidate = join(
      pathFolder,
      name,
    );
    /**
     What the path is, or nothing when it is absent.
     */
    const metadata = await stat(
      candidate,
      { throwIfNoEntry: false, },
    );
    if ((metadata?.isFile() !== true) || ((metadata.mode & 0o111) === 0)) return '';
    return candidate;
  },),);
  /**
   The first executable this PATH holds.
   */
  const program = candidates.find(function present(candidate: string,): boolean {
    return candidate !== '';
  },);
  if (program === undefined) {
    throw new Error(`cannot find ${name} on PATH to link for this test`,);
  }
  await symlink(
    program,
    join(
      folder,
      name,
    ),
  );
}

/**
 Version the lock records for the npm package the build runs.
 */
const PAGEFIND_VERSION = '1.6.0';

/**
 npm package behind the `pagefind` program.
 */
const PAGEFIND_PACKAGE = 'pagefind';

/**
 Version the lock records for the browser driver the sweep runs.
 */
const AGENT_BROWSER_VERSION = '0.45.0';

/**
 npm package behind the `agent-browser` program.
 */
const AGENT_BROWSER_PACKAGE = 'agent-browser';

/**
 Version the lock records for Zig in these tests.
 */
const ZIG_VERSION = '0.17.1';

/**
 Stand-in for the Zig program: real Zig 0.17.1 prints its version for the `version` subcommand and rejects `--version`,
 as the installed binary showed on 2026-12-23.
 */
const ZIG_STAND_IN_SOURCE = `
if (process.argv.slice(2).join(' ') === 'version') {
  console.log('${ZIG_VERSION}');
  process.exit(0);
}
console.error('error: unknown command: ' + process.argv.slice(2).join(' '));
process.exit(1);
`;

/**
 Archive file name the Zig lock row names in the mirror tests.
 */
const ZIG_ARCHIVE_NAME = `zig-x86_64-linux-${ZIG_VERSION}.tar.xz`;

/**
 The makers' own download address for that archive.
 */
const ZIG_DOWNLOAD_URL = `https://ziglang.org/download/${ZIG_VERSION}/${ZIG_ARCHIVE_NAME}`;

/**
 The makers' community mirror list address.
 */
const ZIG_MIRROR_LIST_URL = 'https://ziglang.org/download/community-mirrors.txt';

/**
 One community mirror address.
 */
const ZIG_MIRROR = 'https://mirror.invalid/zig';

/**
 The lines the stand-in installer recorded, one parsed record each.

 @param fixture - Runner that holds them

 @returns One record per install the step started

 @example
 ```ts
 const calls = await binstallCalls(fixture,);
 ```
 */
async function binstallCalls(fixture: StepFixture,): Promise<readonly unknown[]> {
  return (await readFile(join(fixture.records, 'binstall-calls.jsonl',), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 The lines the stand-in npm recorded, one parsed argument list each.

 @param fixture - Runner that holds them

 @returns One argument list per `npm` run the step started

 @example
 ```ts
 const calls = await npmCalls(fixture,);
 ```
 */
async function npmCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  if (!(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },))) return [];
  return (await readFile(join(fixture.records, 'npm-calls.jsonl',), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The argument lists the program a stand-in npm wrote recorded, one per run.

 @param fixture - Runner that holds them

 @param program - Package name, which is the program's name too

 @returns One argument list per run of the installed program

 @example
 ```ts
 const calls = await programCalls({ fixture, program: 'agent-browser', },);
 ```
 */
async function programCalls(
  {
    fixture,
    program,
  }: {
    readonly fixture: StepFixture;
    readonly program: string;
  },
): Promise<readonly (readonly string[])[]> {
  /**
   The record file the installed program writes into.
   */
  const name = `${program}${NPM_PROGRAM_CALLS_FILE_SUFFIX}`;
  if (!(await hasRecord({ records: fixture.records, name, },))) return [];
  return (await readFile(join(
    fixture.records,
    name,
  ), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The lock row the npm route reads: a package with a version and its programs, and no archive, as `chromapm.lock.json`
 holds `npm:pagefind`.

 @param npmPackage - Package name

 @param version - Version the lock records

 @param bins - Programs the row names

 @returns A lock as `chromapm.lock.json` holds it

 @example
 ```ts
 await writeLock({ fixture, lock: npmLock({ npmPackage: 'pagefind', version: '1.6.0', bins: ['pagefind',], },), },);
 ```
 */
function npmLock(
  {
    npmPackage,
    version,
    bins,
  }: {
    readonly npmPackage: string;
    readonly version?: string;
    readonly bins?: readonly string[];
  },
): unknown {
  return {
    tools: {
      [`npm:${npmPackage}`]: {
        // A row that records no version writes none at all, as one that records no program writes an empty list.
        ...(version === undefined ? {} : { version, }),
        bins: bins ?? [npmPackage,],
      },
    },
  };
}

/**
 The lock rows the cargo-install route reads: the installer's archive and the crate's version and program, with no
 archive of the crate itself, as `chromapm.lock.json` holds `cargo nextest`.

 @param archive - Packed stand-in installer archive the row names

 @returns A lock as `chromapm.lock.json` holds it

 @example
 ```ts
 await writeLock({ fixture, lock: cargoInstallLock({ archive, },), },);
 ```
 */
function cargoInstallLock(
  {
    archive,
    version = NEXTEST_VERSION,
    program = NEXTEST_CRATE,
    noDefaultFeatures = false,
  }: {
    readonly archive: { readonly path: string; readonly sha256: string; };
    readonly version?: string;
    readonly program?: string;
    readonly noDefaultFeatures?: boolean;
  },
): unknown {
  return {
    tools: {
      'cargo-binstall': {
        version: BINSTALL_VERSION,
        artifacts: {
          'linux-x64': { url: BINSTALL_ARCHIVE_URL, sha256: archive.sha256, },
        },
      },
      [`cargo:${NEXTEST_CRATE}`]: {
        version,
        bins: [program,],
        // A row that does not ask for the switch writes no `options` at all, as `chromapm` renders a row whose
        // default features stay on.
        ...(noDefaultFeatures
          ? { options: { cargoNoDefaultFeatures: true, }, }
          : {}),
      },
    },
  };
}

/**
 Checks that the fake secret is in no stream or runner file of a run.

 @param run - What the step left behind

 @example
 ```ts
 expectNoSecret(run,);
 ```
 */
function expectNoSecret(run: StepRun,): void {
  expect(JSON.stringify(run,),).not.toContain(FAKE_SECRET,);
}

//endregion Fixtures: a lock, release archives and the answers that serve them

/**
 Version the fake `electron` package's program prints once its download script ran.
 */
const ELECTRON_VERSION = '45.8.2';

/**
 Where the workspace member that depends on `electron` sees the package, inside the checkout.
 */
const ELECTRON_PACKAGE_FOLDER = 'package/nested-wayland-session/cli/node_modules/electron';

/**
 Writes a stand-in for the `electron` package the workspace's install holds: `install.js` leaves a marker beside itself,
 as the real one leaves `dist`, and `cli.js` prints its version only when that marker is there.

 @param fixture - Runner whose checkout gets the package

 @param downloadStatus - Status the download script ends with

 @returns The package's command-line file

 @example
 ```ts
 const program = await writeElectronPackage({ fixture, downloadStatus: 0, },);
 ```
 */
async function writeElectronPackage(
  {
    fixture,
    downloadStatus,
  }: {
    readonly fixture: StepFixture;
    readonly downloadStatus: number;
  },
): Promise<string> {
  /**
   The package's folder in the checkout.
   */
  const folder = join(
    fixture.checkout,
    ELECTRON_PACKAGE_FOLDER,
  );
  /**
   The file a command line runs.
   */
  const program = join(
    folder,
    'cli.js',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        folder,
        'package.json',
      ),
      JSON.stringify({ type: 'commonjs', },),
    ),
    writeFile(
      join(
        folder,
        'install.js',
      ),
      `require('node:fs').writeFileSync(require('node:path').join(__dirname, 'downloaded'), '');\nprocess.exit(${String(downloadStatus,)});\n`,
    ),
    writeFile(
      program,
      `#!${process.execPath}\nconst there = require('node:fs').existsSync(require('node:path').join(__dirname, 'downloaded'));\nconsole.log(there ? 'v${ELECTRON_VERSION}' : 'no program');\nprocess.exit(there ? 0 : 1);\n`,
      { mode: 0o755, },
    ),
  ],);
  return program;
}

await describe({
  name: 'repo-tools-setup step',
  children: [
    it({
      name: 'installs file-enforcer from its release, checks it and puts its folder on PATH',
      fn: async function installsOne() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        // The release check runs in the work folder, so `sha256sum --check` names the archive by its file name.
        expect(run.stdout,).toBe(
          `${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-${X64_TARGET}.tar.gz: OK\nfile-enforcer 1.2.3-fake\n`,
        );
        expect(run.stderr,).toBe('',);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['file-enforcer',],);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'installs all three tools on an arm64 runner, in the order asked',
      fn: async function installsAll() {
        await using fixture = await createStepFixture();
        /**
         The archive of `chromapm`, whose SHA-256 the lock records.
         */
        const chromapm = await fixture.makeArchive({
          name: 'chromapm-arm64.tar.gz',
          top: 'chromapm-0.0.1',
          members: { 'chromapm': releaseProgramSource(), },
        },);
        await writeLock({ fixture, lock: lockWith(chromapm.sha256,), },);
        await fixture.answerCurl([
          {
            urlIncludes: 'https://example.invalid/chromapm-arm64.tar.gz',
            status: 200,
            bodyFile: chromapm.path,
          },
          ...await serveRelease({
            fixture,
            crate: FILE_ENFORCER_CRATE,
            target: ARM64_TARGET,
            program: 'file-enforcer',
          },),
          ...await serveRelease({
            fixture,
            crate: CARGO_SHADOW_CRATE,
            target: ARM64_TARGET,
            program: 'cargo-shadow',
          },),
        ],);
        const run = await runSetup({
          fixture,
          tools: 'chromapm file-enforcer cargo-shadow',
          platform: 'Linux-ARM64',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout.split('\n',)
          .filter(function isVersion(line: string,) {
            return line.endsWith('1.2.3-fake',);
          },),).toEqual([
            'chromapm 1.2.3-fake',
            'file-enforcer 1.2.3-fake',
            'cargo-shadow 1.2.3-fake',
          ],);
        expect(run.stdout,).toContain(`/chromapm.tar.gz: OK\n`,);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'reads the tools input split on blanks, tabs and line breaks',
      fn: async function splitsInput() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl([
          ...await serveRelease({
            fixture,
            crate: FILE_ENFORCER_CRATE,
            target: X64_TARGET,
            program: 'file-enforcer',
          },),
          ...await serveRelease({
            fixture,
            crate: CARGO_SHADOW_CRATE,
            target: X64_TARGET,
            program: 'cargo-shadow',
          },),
        ],);
        const run = await runSetup({
          fixture,
          tools: '  file-enforcer\t\tcargo-shadow\n',
          platform: 'Linux-X64',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('file-enforcer 1.2.3-fake\n',);
        expect(run.stdout,).toContain('cargo-shadow 1.2.3-fake\n',);
      },
    },),
    it({
      name: 'installs nothing for an empty tools input but still puts the folder on PATH, without reading the lock',
      fn: async function installsNothing() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: '', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('',);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses a runner platform that has no prebuilt archive',
      fn: async function refusesPlatform() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Windows-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: no prebuilt archive for runner Windows-X64. The tools are published for Linux-X64 and Linux-ARM64 only; run the job on one of those runners.\n',
        );
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops at an unknown tool after installing the tools before it, and writes no PATH entry',
      fn: async function stopsAtUnknown() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer bogus', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: unknown tool 'bogus'. The tools input takes names separated by blanks, from: chromapm, file-enforcer, cargo-shadow, git-policy-cli, monochromatic-lint, cargo-dylint, dylint-link, slint-viewer, nextest, cargo-fuzz, cargo-about, caddy, pagefind, agent-browser, electron, uv, zig, zizmor, age, sops, bun, dprint, nested-wayland-session, ripgrep, pwsh, tofu.\n`,
        );
        expect(run.stdout,).toContain('file-enforcer 1.2.3-fake\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'reports a lock without the chromapm archive row of this platform',
      fn: async function missingArchiveRow() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { 'chromapm': { artifacts: {}, }, }, }, },);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no chromapm archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),
    it({
      name: 'reports a lock without the crate row of a release tool',
      fn: async function missingCrateRow() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: {}, }, },);
        const run = await runSetup({ fixture, tools: 'cargo-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo:${CARGO_SHADOW_CRATE} row; run 'chromapm update'\n`,
        );
      },
    },),
    it({
      name: 'fails the SHA-256 check of a chromapm archive that differs from the lock',
      fn: async function chromapmMismatch() {
        await using fixture = await createStepFixture();
        /**
         An archive other than the one the lock describes.
         */
        const chromapm = await fixture.makeArchive({
          name: 'chromapm-x64.tar.gz',
          top: 'chromapm-0.0.1',
          members: { 'chromapm': releaseProgramSource(), },
        },);
        await writeLock({ fixture, lock: lockWith('1'.repeat(64,),), },);
        await fixture.answerCurl([{ urlIncludes: 'chromapm-x64.tar.gz', status: 200, bodyFile: chromapm.path, },],);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('chromapm.tar.gz: FAILED\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'fails when the release checksums file does not list the archive, or lists another SHA-256',
      fn: async function releaseMismatch() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        /**
         A release whose checksums file has no line for the archive.
         */
        const [archiveRule,] = await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },);
        const sumsUrl = `${releaseBase(FILE_ENFORCER_CRATE,)}/${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-sha256sums.txt`;
        await fixture.answerCurl([
          archiveRule as { urlIncludes: string; status: number; },
          { urlIncludes: sumsUrl, status: 200, body: `${'0'.repeat(64,)}  another.tar.gz\n`, },
        ],);
        const unlisted = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(unlisted.status,).toBe(1,);
        expect(unlisted.stderr,).toContain('no properly formatted checksum lines found',);
        await fixture.answerCurl([
          archiveRule as { urlIncludes: string; status: number; },
          {
            urlIncludes: sumsUrl,
            status: 200,
            body: `${'f'.repeat(64,)}  ${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-${X64_TARGET}.tar.gz\n`,
          },
        ],);
        const wrong = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(wrong.status,).toBe(1,);
        expect(wrong.stdout,).toContain('.tar.gz: FAILED\n',);
      },
    },),
    it({
      name: 'ends with the status of a failing download, curl status 22 for an HTTP error',
      fn: async function downloadFails() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl([{ urlIncludes: releaseBase(FILE_ENFORCER_CRATE,), status: 404, },],);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(22,);
        expect(run.stderr,).toContain('curl: (22) The requested URL returned error: 404\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with status 1 and a message naming the archive and the missing file when the archive has no member named for the tool',
      fn: async function noMember() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'something-else',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: the archive of file-enforcer holds no file named file-enforcer, so nothing was installed. Either the archive could not be read (tar says why above) or the release lays its files out differently from what this action expects; open the release named in chromapm.lock.json and check the file names in it.\n',
        );
      },
    },),
    it({
      name: 'ends with the status of the installed program when its --version fails',
      fn: async function versionFails() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({
          fixture,
          tools: 'file-enforcer',
          platform: 'Linux-X64',
          extra: { FAKE_TOOL_VERSION_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with status 5 when the lock is not JSON, as jq did',
      fn: async function lockNotJson() {
        await using fixture = await createStepFixture();
        await writeFile(join(fixture.checkout, 'chromapm.lock.json',), '{ not json',);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(5,);
        expect(run.githubPath,).toBe('',);
        expect(run.stderr,).toContain('::error::chromapm.lock.json is not valid JSON (',);
      },
    },),
    it({
      name: 'ends with status 2 when the lock is missing, as jq did',
      fn: async function lockMissing() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(2,);
        expect(run.stderr,).toContain(`::error::chromapm.lock.json could not be opened from ${fixture.checkout} (`,);
        expect(run.stderr,).toContain('Run the step from the repository root after the checkout step',);
      },
    },),
    it({
      name: 'ends with status 127 and names the program when curl is not on PATH',
      fn: async function curlMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', extra: { PATH: '/nonexistent', }, },);
        expect(run.status,).toBe(127,);
        expect(run.stderr,).toContain('::error::The program curl could not be started (',);
        expect(run.stderr,).toContain('Install it on the runner or put it on PATH before this step',);
      },
    },),
    it({
      name: 'ends with status 1 and names the variable when the tools input is not set',
      fn: async function toolsUnset() {
        await using fixture = await createStepFixture();
        const run = await fixture.run({
          command: [
            process.execPath,
            PROGRAM,
          ],
          env: { RUNNER_PLATFORM: 'Linux-X64', },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::The environment variable TOOLS is not set, and this step cannot run without it. Set it in the env block of the workflow step (or job) that runs this step; GitHub itself provides only the GITHUB_* and RUNNER_* variables.\n',
        );
      },
    },),
    it({
      name: 'installs the git policy CLI from the archive row of the lock, which is a GitHub release and never crates.io',
      fn: async function installsPolicyCli() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as a release has it.
         */
        const archive = await fixture.makeArchive({
          name: 'policy-cli-x64.tar.gz',
          top: 'monochromatic-git-policy-cli-0.6.1-x86_64-unknown-linux-gnu',
          members: { 'monochromatic-git-policy-cli': releaseProgramSource(), },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              'cargo:monochromatic-git-policy-cli': {
                version: '0.6.1',
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/policy-cli-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/policy-cli-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'git-policy-cli', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('monochromatic-git-policy-cli 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['monochromatic-git-policy-cli',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for the git policy CLI',
      fn: async function policyCliRowMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { 'cargo:monochromatic-git-policy-cli': { version: '0.6.1', artifacts: {}, }, }, }, },);
        const run = await runSetup({ fixture, tools: 'git-policy-cli', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo:monochromatic-git-policy-cli archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),
    it({
      name: 'installs the nested compositor from the archive row of the lock',
      fn: async function installsNestedCompositor() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as a release has it.
         */
        const archive = await fixture.makeArchive({
          name: 'compositor-x64.tar.gz',
          top: 'monochromatic-nested-wayland-session-0.7.1-x86_64-unknown-linux-gnu',
          members: { 'monochromatic-nested-wayland-session': releaseProgramSource(), },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              'cargo:monochromatic-nested-wayland-session': {
                version: '0.7.1',
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/compositor-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/compositor-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'nested-wayland-session', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('monochromatic-nested-wayland-session 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['monochromatic-nested-wayland-session',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'installs the repository linter from the archive row of the lock',
      fn: async function installsLinter() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as a release has it.
         */
        const archive = await fixture.makeArchive({
          name: 'linter-x64.tar.gz',
          top: 'monochromatic-lint-0.5.2-alpha.31-x86_64-unknown-linux-gnu',
          members: { 'monochromatic-lint': releaseProgramSource(), },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              'cargo:monochromatic-lint': {
                version: '0.5.2-alpha.31',
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/linter-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/linter-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'monochromatic-lint', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('monochromatic-lint 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['monochromatic-lint',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for the repository linter',
      fn: async function linterRowMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { 'cargo:monochromatic-lint': { version: '0.5.2-alpha.31', artifacts: {}, }, }, }, },);
        const run = await runSetup({ fixture, tools: 'monochromatic-lint', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo:monochromatic-lint archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),
    //region Caddy, whose archive holds its program at the root

    it({
      name: 'installs caddy from the archive row of the lock, whose program sits at the archive root',
      fn: async function installsCaddy() {
        await using fixture = await createStepFixture();
        /**
         The archive as Caddy publishes it: `caddy` at the root, beside `LICENSE` and `README.md`.
         */
        const archive = await fixture.makeArchive({
          name: 'caddy_2.11.9_linux_amd64.tar.gz',
          top: '',
          members: {
            caddy: releaseProgramSource(),
            LICENSE: '// the license file Caddy publishes beside the program',
          },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              caddy: {
                version: '2.11.9',
                bins: ['caddy',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/caddy-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/caddy-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'caddy', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        // The program lands in the archives' folder, so `tar --strip-components=0` is what this case holds: a member at the
        // root extracts with nothing stripped, and one folder above it would need `=1`. The lock's own check names the
        // archive by the full path it was saved at, as the `chromapm` route's does.
        expect(run.stdout,).toContain('/caddy.tar.gz: OK\n',);
        expect(run.stdout,).toContain('caddy 1.2.3-fake\n',);
        expect(run.stderr,).toBe('',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['caddy',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for caddy',
      fn: async function caddyRowMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { caddy: { version: '2.11.9', bins: ['caddy',], artifacts: {}, }, }, }, },);
        const run = await runSetup({ fixture, tools: 'caddy', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no caddy archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),

    //endregion Caddy, whose archive holds its program at the root

    //region uv, whose archive holds its program inside a folder

    it({
      name: 'installs uv from the archive row of the lock, whose program sits one folder down',
      fn: async function installsUv() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as uv publishes it.
         */
        const archive = await fixture.makeArchive({
          name: 'uv-x64.tar.gz',
          top: 'uv-x86_64-unknown-linux-gnu',
          members: { uv: releaseProgramSource(), },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              uv: {
                version: '0.13.16',
                bins: ['uv', 'uvx',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/uv-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/uv-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'uv', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('/uv.tar.gz: OK\n',);
        expect(run.stdout,).toContain('uv 1.2.3-fake\n',);
        expect(run.stderr,).toBe('',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['uv',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'installs ripgrep from the archive row of the lock, whose program is rg one folder down',
      fn: async function installsRipgrep() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, laid out as ripgrep publishes it: `rg` inside one top folder.
         */
        const archive = await fixture.makeArchive({
          name: 'ripgrep-x64.tar.gz',
          top: 'ripgrep-16.0.0-x86_64-unknown-linux-gnu',
          members: { rg: releaseProgramSource(), },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              ripgrep: {
                version: '16.0.0',
                bins: ['rg',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/ripgrep-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/ripgrep-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'ripgrep', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('rg 1.2.3-fake\n',);
        /**
         Where the archive tools land.
         */
        const bin = join(
          fixture.runnerTemp,
          'repo-tools-bin',
        );
        expect(await readdir(bin,),).toEqual(['rg',],);
        expect(run.githubPath,).toBe(`${bin}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for uv',
      fn: async function uvRowMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { uv: { version: '0.13.16', bins: ['uv', 'uvx',], artifacts: {}, }, }, }, },);
        const run = await runSetup({ fixture, tools: 'uv', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no uv archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),

    //endregion uv, whose archive holds its program inside a folder

    //region pwsh, which GitHub runners already have

    it({
      name: 'installs pwsh from its archive row with the DLLs beside it, because async-prompt tests start it',
      fn: async function installsPwsh() {
        await using fixture = await createStepFixture();
        /**
         The archive as PowerShell publishes it: its program and DLLs flat at the archive root.
         */
        const archive = await fixture.makeArchive({
          name: 'pwsh-linux-x64.tar.gz',
          top: '',
          members: {
            pwsh: releaseProgramSource(),
            'System.Management.Automation.dll': '// the DLL PowerShell loads beside its program',
          },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              pwsh: {
                version: '7.7.1',
                bins: ['pwsh',],
                artifacts: {
                  'linux-x64': {
                    url: 'https://example.invalid/pwsh-x64.tar.gz',
                    sha256: archive.sha256,
                  },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/pwsh-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        /**
         A folder with only the system programs the step starts, so a host's own pwsh is not on this run's PATH.
         */
        const systemPrograms = join(
          fixture.root,
          'system-programs-for-pwsh',
        );
        await mkdir(
          systemPrograms,
          { recursive: true, },
        );
        await Promise.all([
          'tar',
          'gzip',
          'sha256sum',
        ].map(async function link(name: string,) {
          await linkProgramFromPath({
            name,
            folder: systemPrograms,
          },);
        },),);
        const run = await runSetup({
          fixture,
          tools: 'pwsh',
          platform: 'Linux-X64',
          extra: {
            PATH: `${join(
              dirname(fixture.records,),
              'programs',
            )}:${systemPrograms}`,
          },
        },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('pwsh 1.2.3-fake\n',);
        expect(
          (await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),)).toSorted(),
        ).toEqual([
          'System.Management.Automation.dll',
          'pwsh',
        ],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    }),
    it({
      name: 'skips downloading pwsh when the runner already has it on PATH, so a GitHub machine downloads nothing',
      fn: async function skipsPwshAlreadyPresent() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'pwsh',
          source: 'console.log(\'pwsh 7.4.0-host\');',
        },);
        const run = await runSetup({ fixture, tools: 'pwsh', platform: 'Linux-X64', },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('repo-tools-setup: pwsh is already on PATH, so it is not downloaded\n',);
        expect(run.stdout,).not.toContain('pwsh 7.4.0-host',);
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    }),

    //endregion pwsh, which GitHub runners already have

    //region age and sops, which the encrypted-file tests start

    it({
      name: 'installs age with age-keygen beside it, because a job that encrypts needs both',
      fn: async function installsAge() {
        await using fixture = await createStepFixture();
        /**
         The archive as age publishes it: its programs inside one folder.
         */
        const archive = await fixture.makeArchive({
          name: 'age-v1.4.0-linux-amd64.tar.gz',
          top: 'age',
          members: {
            'age': releaseProgramSource(),
            'age-keygen': releaseProgramSource(),
          },
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              age: {
                version: '1.4.0',
                bins: ['age', 'age-keygen',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/age-x64.tar.gz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/age-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'age', platform: 'Linux-X64', },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('age 1.2.3-fake\n',);
        expect(
          (await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),)).toSorted(),
        ).toEqual(['age', 'age-keygen',],);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'installs sops, whose lock row names the program itself, and refuses one whose bytes differ from the row',
      fn: async function installsSops() {
        await using fixture = await createStepFixture();
        /**
         The program as sops publishes it: a file that is no archive.
         */
        const published = join(fixture.runnerTemp, 'sops-as-published',);
        /**
         Its bytes, with the line that lets the system start it.
         */
        const programText = `#!${process.execPath}\n${releaseProgramSource()}`;
        await writeFile(published, programText,);
        /**
         The SHA-256 the lock holds for it.
         */
        const sha256 = createHash('sha256',)
          .update(programText,)
          .digest('hex',);
        /**
         Writes a lock whose sops row holds one SHA-256.

         @param sum - the SHA-256 the row holds
         */
        async function lockSops(sum: string,): Promise<void> {
          await writeLock({
            fixture,
            lock: {
              tools: {
                sops: {
                  version: '3.13.3',
                  bins: ['sops',],
                  artifacts: { 'linux-x64': { url: 'https://example.invalid/sops.linux.amd64', sha256: sum, }, },
                },
              },
            },
          },);
        }
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/sops.linux.amd64', status: 200, bodyFile: published, },
        ],);

        await lockSops('0'.repeat(sha256.length,),);
        const refused = await runSetup({ fixture, tools: 'sops', platform: 'Linux-X64', },);
        expect(refused.status === 0,).toBe(false,);
        /**
         Folder the step installs programs into.
         */
        const programs = join(fixture.runnerTemp, 'repo-tools-bin',);
        expect(await readdir(programs,),).toEqual([],);

        await lockSops(sha256,);
        const run = await runSetup({ fixture, tools: 'sops', platform: 'Linux-X64', },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('sops 1.2.3-fake\n',);
        expect(await readdir(programs,),).toEqual(['sops',],);
        expectNoSecret(run,);
      },
    },),

    //endregion age and sops, which the encrypted-file tests start
    it({
      name: 'installs bun from its zip file, taking the program out of the folder it is published in',
      fn: async () => {
        await using fixture = await createStepFixture();
        /**
         The archive as bun publishes it: a zip file holding one folder.
         */
        const archive = await fixture.makeArchive({
          name: 'bun-linux-x64.zip',
          top: 'bun-linux-x64',
          members: { 'bun': releaseProgramSource(), },
          compression: 'zip',
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              bun: {
                version: '1.5.0',
                bins: ['bun', 'bunx',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/bun-linux-x64.zip', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/bun-linux-x64.zip', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'bun', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('bun 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['bun',],);
        expectNoSecret(run,);
      },
    },),

    //region Zig, whose archive holds its program beside lib

    it({
      name: 'installs zig from its xz archive row, keeping its lib beside the program',
      fn: async function installsZig() {
        await using fixture = await createStepFixture();
        /**
         The Zig archive as Zig publishes it: the program and its library folder inside one top folder.
         */
        const archive = await fixture.makeArchive({
          name: 'zig-x64.tar.xz',
          top: `zig-x86_64-linux-${ZIG_VERSION}`,
          members: {
            'zig': ZIG_STAND_IN_SOURCE,
            'lib/std/std.zig': '// stand-in for the Zig standard library beside the program\n',
          },
          compression: 'xz',
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              zig: {
                version: ZIG_VERSION,
                bins: ['zig',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/zig-x64.tar.xz', sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/zig-x64.tar.xz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'zig', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('/zig.tar.xz: OK\n',);
        expect(run.stdout,).toContain(`${ZIG_VERSION}\n`,);
        expect(run.stderr,).toBe('',);
        /**
         Folder the archive tools land in, which is also the folder put on PATH.
         */
        const binDirectory = join(fixture.runnerTemp, 'repo-tools-bin',);
        expect(await readdir(binDirectory,),).toContain('zig',);
        expect(await readdir(binDirectory,),).toContain('lib',);
        expect(
          await readFile(join(binDirectory, 'lib/std/std.zig',), 'utf8',),
        ).toContain('stand-in for the Zig standard library',);
        expect(run.githubPath,).toBe(`${binDirectory}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'fails the SHA-256 check of a zig archive that differs from the lock',
      fn: async function zigMismatch() {
        await using fixture = await createStepFixture();
        /**
         A stand-in Zig archive other than the one the lock describes.
         */
        const archive = await fixture.makeArchive({
          name: 'zig-x64.tar.xz',
          top: `zig-x86_64-linux-${ZIG_VERSION}`,
          members: { 'zig': ZIG_STAND_IN_SOURCE, },
          compression: 'xz',
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              zig: {
                version: ZIG_VERSION,
                bins: ['zig',],
                artifacts: {
                  'linux-x64': { url: 'https://example.invalid/zig-x64.tar.xz', sha256: '1'.repeat(64,), },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/zig-x64.tar.xz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'zig', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('zig.tar.xz: FAILED\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'downloads a zig archive from a community mirror when the lock sha256 matches, before asking ziglang.org',
      fn: async function zigFromMirror() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: ZIG_ARCHIVE_NAME,
          top: `zig-x86_64-linux-${ZIG_VERSION}`,
          members: { 'zig': ZIG_STAND_IN_SOURCE, },
          compression: 'xz',
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              zig: {
                version: ZIG_VERSION,
                bins: ['zig',],
                artifacts: {
                  'linux-x64': { url: ZIG_DOWNLOAD_URL, sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: ZIG_DOWNLOAD_URL, status: 404, },
          { urlIncludes: ZIG_MIRROR_LIST_URL, status: 200, body: `${ZIG_MIRROR}\n`, },
          { urlIncludes: `${ZIG_MIRROR}/${ZIG_ARCHIVE_NAME}`, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'zig', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`${ZIG_VERSION}\n`,);
        /**
         Every argument list curl was called with.
         */
        const calls = await programCalls({ fixture, program: 'curl', },);
        const addresses = calls.map(function address(args,) {
          return args.at(-1,) ?? '';
        },);
        expect(addresses,).toContain(ZIG_MIRROR_LIST_URL,);
        expect(addresses.some(function fromMirror(address,) {
          return address.startsWith(`${ZIG_MIRROR}/`,);
        },),).toBe(true,);
        expect(addresses,).not.toContain(ZIG_DOWNLOAD_URL,);
        for (const call of calls) {
          // A silent server is left: the list's and every mirror's.
          expect(call,).toContain('--connect-timeout',);
          expect(call,).toContain('--speed-time',);
        }
      },
    },),
    it({
      name: 'falls back to ziglang.org as the last resort when no mirror serves the lock sha256',
      fn: async function zigFromZiglang() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: ZIG_ARCHIVE_NAME,
          top: `zig-x86_64-linux-${ZIG_VERSION}`,
          members: { 'zig': ZIG_STAND_IN_SOURCE, },
          compression: 'xz',
        },);
        await writeLock({
          fixture,
          lock: {
            tools: {
              zig: {
                version: ZIG_VERSION,
                bins: ['zig',],
                artifacts: {
                  'linux-x64': { url: ZIG_DOWNLOAD_URL, sha256: archive.sha256, },
                },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: ZIG_MIRROR_LIST_URL, status: 200, body: `${ZIG_MIRROR}\n`, },
          { urlIncludes: `${ZIG_MIRROR}/${ZIG_ARCHIVE_NAME}`, status: 404, },
          { urlIncludes: ZIG_DOWNLOAD_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'zig', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        /**
         Every argument list curl was called with.
         */
        const calls = await programCalls({ fixture, program: 'curl', },);
        const addresses = calls.map(function address(args,) {
          return args.at(-1,) ?? '';
        },);
        expect(addresses.at(-1,),).toBe(ZIG_DOWNLOAD_URL,);
        expect(addresses.some(function fromMirror(address,) {
          return address.startsWith(`${ZIG_MIRROR}/`,);
        },),).toBe(true,);
      },
    },),

    //endregion Zig, whose archive holds its program beside lib

    //region The npm route

    it({
      name: 'installs pagefind with npm at the version the lock records, and puts the folder its program landed in on PATH',
      fn: async function installsPagefind() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },), },);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        /**
         The one install the step ran, whose `--prefix` folder is the step's own temporary one and so is read from the
         record rather than written here.
         */
        const [install,] = await npmCalls(fixture,);
        expect(install?.slice(
          0,
          3,
        ),).toEqual([
          'install',
          '--global',
          '--prefix',
        ],);
        expect(install?.[3],).toContain('npm-prefix',);
        // The package and the version come from the lock, so a lock that moves moves this word with it.
        expect(install?.[4],).toBe(`${PAGEFIND_PACKAGE}@${PAGEFIND_VERSION}`,);
        expect(run.stdout,).toBe(`pagefind ${PAGEFIND_VERSION}\n`,);
        expect(run.githubPath,).toContain('npm-prefix/bin\n',);
        expect(await programCalls({ fixture, program: PAGEFIND_PACKAGE, },),).toEqual([['--version',],],);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'runs the words agent-browser needs after its package lands, so the tool has the browser it drives',
      fn: async function installsAgentBrowser() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: AGENT_BROWSER_PACKAGE, version: AGENT_BROWSER_VERSION, },), },);
        const run = await runSetup({ fixture, tools: AGENT_BROWSER_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect((await npmCalls(fixture,)).length,).toBe(1,);
        // The version check comes first, so a package whose program does not start fails the step before the browser
        // download begins.
        expect(await programCalls({ fixture, program: AGENT_BROWSER_PACKAGE, },),).toEqual([
          ['--version',],
          ['install', '--with-deps',],
        ],);
        expect(run.stdout,).toBe(`agent-browser ${AGENT_BROWSER_VERSION}\n`,);
        expect(run.githubPath,).toContain('npm-prefix/bin\n',);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'stops before installing anything when the lock records no version for the npm package',
      fn: async function npmVersionMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: PAGEFIND_PACKAGE, },), },);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no npm:${PAGEFIND_PACKAGE} version; run 'chromapm update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },),).toBe(false,);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops before installing anything when the lock records no program for the npm package',
      fn: async function npmProgramMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, bins: [], },), },);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no npm:${PAGEFIND_PACKAGE} bins; run 'chromapm update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'names the step that installs Node when there is no npm on PATH',
      fn: async function npmMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },), },);
        const run = await runSetup({
          fixture,
          tools: PAGEFIND_PACKAGE,
          platform: 'Linux-X64',
          extra: { PATH: '/nonexistent', },
        },);
        expect(run.status,).toBe(127,);
        expect(run.stderr,).toContain('::error::The program npm could not be started (',);
        expect(run.stderr,).toContain('npm is not on PATH, so no npm-route tool could be installed.');
        expect(run.stderr,).toContain('Run ./.github/actions/pants-setup before this step in the same job');
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with the installer status and writes no PATH entry when npm fails',
      fn: async function npmFails() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },), },);
        const run = await runSetup({
          fixture,
          tools: PAGEFIND_PACKAGE,
          platform: 'Linux-X64',
          extra: { FAKE_NPM_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.stderr,).toContain('npm error fake failure\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with the status of the installed npm program when its --version fails',
      fn: async function npmProgramVersionFails() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await writeLock({ fixture, lock: npmLock({ npmPackage: AGENT_BROWSER_PACKAGE, version: AGENT_BROWSER_VERSION, },), },);
        const run = await runSetup({
          fixture,
          tools: AGENT_BROWSER_PACKAGE,
          platform: 'Linux-X64',
          extra: { FAKE_TOOL_VERSION_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        // The browser is never fetched, because the version check that runs first already failed.
        expect(await programCalls({ fixture, program: AGENT_BROWSER_PACKAGE, },),).toEqual([['--version',],],);
        expect(run.githubPath,).toBe('',);
      },
    },),

    //endregion The npm route

    //region A program the workspace's install holds

    it({
      name: 'downloads the program of the workspace electron package, links its command-line file and puts it on PATH',
      fn: async function installsElectron() {
        await using fixture = await createStepFixture();
        const program = await writeElectronPackage({ fixture, downloadStatus: 0, },);
        const run = await runSetup({ fixture, tools: 'electron', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        // The line comes from the linked program, which prints it only after the download script ran.
        expect(run.stdout,).toBe(`v${ELECTRON_VERSION}\n`,);
        /**
         The entry on `PATH`.
         */
        const linked = join(
          fixture.runnerTemp,
          'repo-tools-bin',
          'electron',
        );
        expect(await readlink(linked,),).toBe(program,);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'names the step that installs the workspace when its electron package is not there',
      fn: async function electronNotInstalled() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: 'electron', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(ELECTRON_PACKAGE_FOLDER,);
        expect(run.stderr,).toContain('./.github/actions/pants-setup',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with the status of a failing electron download and writes no PATH entry',
      fn: async function electronDownloadFails() {
        await using fixture = await createStepFixture();
        await writeElectronPackage({ fixture, downloadStatus: 3, },);
        const run = await runSetup({ fixture, tools: 'electron', platform: 'Linux-X64', },);
        expect(run.status,).toBe(3,);
        expect(run.githubPath,).toBe('',);
      },
    },),

    //endregion A program the workspace's install holds


    it({
      name: 'installs nextest with the locked cargo-binstall, at the version the lock records, and puts its cabinet on PATH',
      fn: async function installsNextest() {
        await using fixture = await createStepFixture();
        /**
         The installer's archive, flat as `cargo-binstall` publishes it: its program at the root, in no folder.
         */
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await writeLock({ fixture, lock: cargoInstallLock({ archive, },), },);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, },
        },);
        expect(run.status,).toBe(0,);
        expect(await binstallCalls(fixture,),).toEqual([
          {
            args: [
              '--no-confirm',
              '--disable-strategies',
              'compile,quick-install',
              '--version',
              NEXTEST_VERSION,
              '--root',
              join(fixture.runnerTemp, 'repo-tools-cargo',),
              NEXTEST_CRATE,
            ],
            // The fixture's environment carries GITHUB_TOKEN, as a step that has one does, and the installer may read it
            // to stay under GitHub's anonymous rate limit; nothing of its value reaches a stream or a runner file.
            tokenPresent: true,
          },
        ],);
        expect(run.stdout,).toContain(`${NEXTEST_CRATE} 9.9.9-fake\n`,);
        expect(run.githubPath,).toBe(
          `${join(fixture.runnerTemp, 'repo-tools-bin',)}\n${join(fixture.runnerTemp, 'repo-tools-cargo', 'bin',)}\n`,
        );
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'passes the recorded default-features switch to the installer',
      fn: async function installsWithoutDefaultFeatures() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await writeLock({ fixture, lock: cargoInstallLock({ archive, noDefaultFeatures: true, },), },);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, },
        },);
        expect(run.status,).toBe(0,);
        expect(await binstallCalls(fixture,),).toEqual([
          {
            args: [
              '--no-confirm',
              '--disable-strategies',
              'compile,quick-install',
              '--version',
              NEXTEST_VERSION,
              '--root',
              join(fixture.runnerTemp, 'repo-tools-cargo',),
              '--no-default-features',
              NEXTEST_CRATE,
            ],
            tokenPresent: true,
          },
        ],);
        expect(run.stdout,).toContain(`${NEXTEST_CRATE} 9.9.9-fake\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'ends with the installer status and writes no PATH entry when the installer fails',
      fn: async function installerFails() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await writeLock({ fixture, lock: cargoInstallLock({ archive, },), },);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, FAKE_BINSTALL_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.stderr,).toContain('cargo-binstall: ERROR Fatal error: fake failure\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops before downloading the installer when the lock records no version for the crate',
      fn: async function crateVersionMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { [`cargo:${NEXTEST_CRATE}`]: { bins: [NEXTEST_CRATE,], }, }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo:${NEXTEST_CRATE} version; run 'chromapm update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'stops before downloading the installer when the lock records no program for the crate',
      fn: async function crateProgramMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { [`cargo:${NEXTEST_CRATE}`]: { version: NEXTEST_VERSION, bins: [], }, }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo:${NEXTEST_CRATE} bins; run 'chromapm update'\n`,
        );
      },
    },),
    it({
      name: 'names the installer row when the lock has no archive row of this platform for it',
      fn: async function installerRowMissing() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: { tools: { [`cargo:${NEXTEST_CRATE}`]: { version: NEXTEST_VERSION, bins: [NEXTEST_CRATE,], }, }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: chromapm.lock.json has no cargo-binstall archive row for linux-x64; run 'chromapm update'\n`,
        );
      },
    },),
    it({
      name: 'reports an installer archive that keeps its program inside a folder, which this route does not strip',
      fn: async function installerArchiveNotFlat() {
        await using fixture = await createStepFixture();
        /**
         An archive with the installer inside a folder of its own, which is not how `cargo-binstall` publishes it.
         */
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: `cargo-binstall-${BINSTALL_VERSION}`,
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await writeLock({ fixture, lock: cargoInstallLock({ archive, },), },);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: the archive of cargo-binstall holds no file named cargo-binstall at its root, so nothing was installed. The lock names the archive; open it and check where the release lays its files out, which this route expects at the root.\n',
        );
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'keeps the secret out of every output and file, and off every command line',
      fn: async function keepsSecret() {
        await using fixture = await createStepFixture();
        await writeLock({ fixture, lock: lockWith('0'.repeat(64,),), },);
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expectNoSecret(run,);
        expect(await readFile(join(fixture.records, 'curl-calls.jsonl',), 'utf8',),).not.toContain(FAKE_SECRET,);
      },
    },),
  ],
},);
