/**
 Exercises the published-release check of `.github/workflows/music-player-release.yml` through the step program the
 workflow runs, with a stand-in `curl`, `gh`, `gpg`, `flatpak`, `weston`, `dbus-run-session` and
 `weston-screenshooter`. The release files it serves are made for the test, so it proves which checks the program makes
 and what it reports, not what the real release holds.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  createHash,
} from 'node:crypto';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CHECKSUMS_RELEASE_FILE,
  PLATFORMS,
  releaseFilesOf,
} from '../dist/final/node/testing-music-player-release.mjs';
import { callsOf, } from './recording-stand-in-programs-fixture.ts';
import {
  createStepFixture,
  type CurlRule,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Constants of the fixture release

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-release-public-check.ts',);

/**
 Product version the fixture release publishes.
 */
const VERSION = '0.1.21';

/**
 Public release tag.
 */
const TAG = `music-player-v${VERSION}`;

/**
 Repository in `owner/name` form.
 */
const REPO = 'owner/repository';

/**
 Flatpak repository origin the program checks.
 */
const FLATPAK_ORIGIN = 'https://music-player-flatpak.aquaticat.workers.dev';

/**
 Fingerprint the stand-in gpg reports.
 */
const PUBLISHED_FINGERPRINT = 'A'.repeat(40,);

/**
 Fingerprint another key has.
 */
const OTHER_FINGERPRINT = 'B'.repeat(40,);

/**
 The files the fixture release publishes, in name order.
 */
const EXPECTED_FILES = [
  ...releaseFilesOf({
    platforms: PLATFORMS,
    version: VERSION,
  },),
  CHECKSUMS_RELEASE_FILE,
].toSorted();

/**
 Linux x64 release file name.
 */
const LINUX_ARCHIVE = `music-player-${VERSION}-linux-x64.tar.gz`;

/**
 Windows x64 release file name, changed in one test.
 */
const WINDOWS_PROGRAM = `music-player-${VERSION}-windows-x64.exe`;

/**
 ARM64 Linux archive used in the attestation failure test.
 */
const ATTESTATION_FAILURE_FILE = `music-player-${VERSION}-linux-arm64.tar.gz`;

/**
 Help page path the program asks for at the tag.
 */
const HELP_PAGE_PATH = 'package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md';

/**
 Changelog path the program asks for at the tag.
 */
const CHANGELOG_PATH = `package/music-player/changelog/${VERSION}.md`;

/**
 Path of the help and changelog pages under the tag's blob addresses.
 */
const PAGE_PATHS = [
  HELP_PAGE_PATH,
  'package/music-player/README.md',
  'package/music-player/desktop-app/README.md',
  'package/music-player/android-app/README.md',
  CHANGELOG_PATH,
] as const;

/**
 Base64 public key both Flatpak description files carry.
 */
const GPG_KEY_BASE64 = Buffer.from('fake public key bytes',).toString('base64',);

/**
 Record line each stand-in starts with.
 */
const RECORD = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, path.basename(process.argv[1]) + '.jsonl'), JSON.stringify(args) + '\\n');
`;

/**
 Stand-in `gh` that answers attestation verification from `FAKE_GH_FAIL_FILE`.
 */
const GH = `${RECORD}
if (args[0] === 'attestation' && args[1] === 'verify') {
  const file = path.basename(args[2] || '');
  if (process.env.FAKE_GH_FAIL_FILE === file) {
    process.stderr.write('stand-in gh: no attestation for ' + file + '\\n');
    process.exit(1);
  }
  process.stdout.write('Verified ' + file + '\\n');
  process.exit(0);
}
process.stderr.write('stand-in gh: unsupported command\\n');
process.exit(1);
`;

/**
 Stand-in `gpg` that lists one key fingerprint, from `FAKE_GPG_TRUSTED_FPR` for a trusted keyring file.
 */
const GPG = `${RECORD}
const keyFile = args.at(-1) || '';
let fingerprint = '${PUBLISHED_FINGERPRINT}';
if (keyFile.includes('trustedkeys') && process.env.FAKE_GPG_TRUSTED_FPR) fingerprint = process.env.FAKE_GPG_TRUSTED_FPR;
if (process.env.FAKE_GPG_FAIL === 'true') {
  process.stderr.write('stand-in gpg: unreadable key\\n');
  process.exit(1);
}
process.stdout.write('pub:-:4096:1:ABCDEF:1:0:::-:\\nfpr:::::::::' + fingerprint + ':\\n');
`;

/**
 Stand-in `flatpak`: records calls, writes the remote's config and trusted key on install, reports version fields, and
 mimics the running player's first log lines on a normal run.
 */
const FLATPAK = `${RECORD}
const userDir = process.env.FLATPAK_USER_DIR || '';
if (args[0] === 'install') {
  if (process.env.FAKE_FLATPAK_INSTALL_EXIT) {
    process.stderr.write('stand-in flatpak: install refused\\n');
    process.exit(Number(process.env.FAKE_FLATPAK_INSTALL_EXIT));
  }
  const repo = path.join(userDir, 'repo');
  fs.mkdirSync(repo, { recursive: true });
  fs.writeFileSync(path.join(repo, 'music-player.trustedkeys.gpg'), 'key bytes');
  fs.writeFileSync(path.join(repo, 'config'), '[remote "music-player"]\\nurl=https://music-player-flatpak.aquaticat.workers.dev/repo/\\ngpg-verify=true\\n');
  process.stdout.write('Installing dev.monochromatic.musicplayer\\n');
  process.exit(0);
}
if (args[0] === 'info') {
  if (process.env.FAKE_FLATPAK_INFO_EXIT) process.exit(Number(process.env.FAKE_FLATPAK_INFO_EXIT));
  const versionLine = process.env.FAKE_FLATPAK_INFO_NO_VERSION === 'true' ? '' : 'Version: ' + (process.env.FAKE_FLATPAK_INFO_VERSION || '${VERSION}') + '\\n';
  process.stdout.write('ID: dev.monochromatic.musicplayer\\n' + versionLine + 'Commit: 0123456789abcdef\\n');
  process.exit(0);
}
if (args[0] === 'kill') process.exit(0);
if (args[0] === 'run') {
  // Flatpak's bus proxies listen in the runtime folder, and Linux takes at most 107 bytes for the path of a socket.
  const onTheRunner = path.join('/home/runner/work/_temp', path.relative(process.env.RUNNER_TEMP, process.env.XDG_RUNTIME_DIR), '.dbus-proxy', 'session-bus-proxy-ABCDEF');
  if (onTheRunner.length > 107) {
    process.stderr.write("bwrap: Can't find source path " + onTheRunner + ': No such file or directory\\n');
    process.exit(1);
  }
  const last = args.at(-1);
  if (last === '--version') {
    process.stdout.write('music-player ' + (process.env.FAKE_FLATPAK_RUN_VERSION || '${VERSION}') + '\\n');
    process.exit(0);
  }
  process.stderr.write('INFO queue applied; the library rows are projected next names=7\\nINFO queue projected\\n');
  setInterval(() => {}, 1000);
}
else {
  process.stderr.write('stand-in flatpak: unsupported command\\n');
  process.exit(1);
}
`;

/**
 Stand-in `weston` that makes the requested socket and stays up.
 */
const WESTON = `${RECORD}
const socket = args.find((arg) => arg.startsWith('--socket=')).slice('--socket='.length);
fs.writeFileSync(path.join(process.env.XDG_RUNTIME_DIR, socket), '');
setInterval(() => {}, 1000);
`;

/**
 Stand-in `dbus-run-session` that runs what follows `--`.
 */
const DBUS_RUN_SESSION = `${RECORD}
const { spawnSync } = require('node:child_process');
process.exit(spawnSync(args[1], args.slice(2), { stdio: 'inherit' }).status ?? 1);
`;

/**
 Stand-in `weston-screenshooter`.
 */
const SCREENSHOOTER = `${RECORD}
fs.writeFileSync('shot.png', 'picture');
`;

//endregion Constants of the fixture release

//region The disposable runner

/**
 Options that change the fixture's release or its stand-ins.
 */
type PrepareOptions = {
  /**
   Version the Linux x64 program prints; different means the archive reports another version.
   */
  readonly linuxVersion?: string;
  /**
   Whether the release page lists every expected file.
   */
  readonly omitFromPage?: readonly string[];
  /**
   Extra names the release page lists.
   */
  readonly extraOnPage?: readonly string[];
  /**
   Status of the Flatpak repository files; 404 makes the repository empty.
   */
  readonly flatpakStatus?: number;
  /**
   Page paths whose status is 404 instead of 200.
   */
  readonly missingPages?: readonly string[];
};

/**
 One asset link as the public release page renders it.

 @param name - Asset file name

 @returns The anchor element

 @example
 ```ts
 expandAssetLink('SHA256SUMS');
 ```
 */
function expandAssetLink(name: string,): string {
  return `<a href="/${REPO}/releases/download/${TAG}/${name}">${name}</a>`;
}

/**
 Writes the fixture release's served files and curl rules and the stand-ins the checks run.

 @param fixture - Disposable runner

 @param options - Changes that make one check fail

 @example
 ```ts
 await prepareFixture({ fixture, },);
 ```
 */
async function prepareFixture(
  {
    fixture,
    options = {},
  }: {
    readonly fixture: StepFixture;
    readonly options?: PrepareOptions;
  },
): Promise<void> {
  /**
   Folder with the seven invented tracks the running player lists.
   */
  const tracks = join(
    fixture.checkout,
    'package',
    'music-player',
    'desktop-app',
    'fixture',
  );
  await mkdir(
    tracks,
    { recursive: true, },
  );
  await Promise.all(Array.from(
    { length: 7, },
    async function makeTrack(
      _unused: unknown,
      index: number,
    ): Promise<void> {
      await writeFile(
        join(
          tracks,
          `track-${String(index,)}.ogg`,
        ),
        'invented track',
      );
    },
  ),);
  /**
   Rules of the stand-in curl, built in order so a specific address comes before a shorter one.
   */
  const rules: CurlRule[] = [];
  /**
   Bytes of each served file, by name, and the Linux archive's digest from the packer.
   */
  const digests = new Map<string, string>();
  for (const name of EXPECTED_FILES) {
    if (name === CHECKSUMS_RELEASE_FILE) continue;
    if (name === LINUX_ARCHIVE) {
      /**
       The packed Linux archive with its stand-in program.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture packs the Linux archive inside the setup loop.
      const archive = await fixture.makeArchive({
        name,
        top: `music-player-${VERSION}-linux-x64`,
        members: {
          'bin/music-player': `console.log("music-player ${options.linuxVersion ?? VERSION}");`,
        },
      },);
      digests.set(name, archive.sha256,);
      continue;
    }
    /**
     Contents of one release file.
     */
    const text = `contents of ${name}`;
    /**
     Path inside the served folder.
     */
    const path = join(
      fixture.served,
      name,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each release file before the checks run.
    await writeFile(
      path,
      text,
    );
    /**
     SHA-256 of that file's bytes.
     */
    digests.set(
      name,
      createHash('sha256',)
        .update(text,)
        .digest('hex',),
    );
  }
  for (const name of options.extraOnPage ?? []) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each extra file before the checks run.
    await writeFile(
      join(
        fixture.served,
        name,
      ),
      `extra ${name}`,
    );
  }
  /**
   Lines of the fixture's checksum file.
   */
  const sums = EXPECTED_FILES
    .filter(function notSums(name: string,): boolean {
      return name !== CHECKSUMS_RELEASE_FILE;
    },)
    .map(function lineOf(name: string,): string {
      return `${digests.get(name,) ?? ''}  ${name}`;
    },)
    .join('\n',);
  await writeFile(
    join(
      fixture.served,
      CHECKSUMS_RELEASE_FILE,
    ),
    `${sums}\n`,
  );
  /**
   Names the public release page lists.
   */
  const listed = [
    ...EXPECTED_FILES.filter(function notOmitted(name: string,): boolean {
      return !(options.omitFromPage ?? []).includes(name,);
    },),
    ...options.extraOnPage ?? [],
  ];
  rules.push({
    urlIncludes: `/releases/expanded_assets/${TAG}`,
    status: 200,
    body: listed.map(expandAssetLink,)
      .join('\n',),
  },);
  for (const name of [...EXPECTED_FILES, ...options.extraOnPage ?? [],]) {
    rules.push({
      urlIncludes: `/releases/download/${TAG}/${encodeURIComponent(name,)}`,
      status: 200,
      bodyFile: join(
        fixture.served,
        name,
      ),
    },);
  }
  for (const path of PAGE_PATHS) {
    rules.push({
      urlIncludes: `/blob/${TAG}/${path}`,
      status: (options.missingPages ?? []).includes(path,) ? 404 : 200,
      body: 'page',
    },);
  }
  /**
   Status of the Flatpak repository files in this run.
   */
  const flatpakStatus = options.flatpakStatus ?? 200;
  /**
   Description files, or the missing status when the repository is empty.
   */
  const repoText = `[Flatpak Repo]\nTitle=Music Player\nUrl=${FLATPAK_ORIGIN}/repo/\nDefaultBranch=stable\nGPGKey=${GPG_KEY_BASE64}\n`;
  const refText = `[Flatpak Ref]\nTitle=Music Player\nName=dev.monochromatic.musicplayer\nBranch=stable\nUrl=${FLATPAK_ORIGIN}/repo/\nSuggestRemoteName=music-player\nRuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo\nGPGKey=${GPG_KEY_BASE64}\n`;
  rules.push(
    {
      urlIncludes: '/repo/summary.sig',
      status: flatpakStatus,
      body: 'sig',
    },
    {
      urlIncludes: '/repo/summary',
      status: flatpakStatus,
      body: 'summary',
    },
    {
      urlIncludes: '/repo/config',
      status: flatpakStatus,
      body: 'config',
    },
    {
      urlIncludes: '/music-player.flatpakrepo',
      status: flatpakStatus,
      body: repoText,
    },
    {
      urlIncludes: '/music-player.flatpakref',
      status: flatpakStatus,
      body: refText,
    },
  );
  await fixture.answerCurl(rules,);
  await fixture.writeProgram({
    name: 'gh',
    source: GH,
  },);
  await fixture.writeProgram({
    name: 'gpg',
    source: GPG,
  },);
  await fixture.writeProgram({
    name: 'flatpak',
    source: FLATPAK,
  },);
  await fixture.writeProgram({
    name: 'weston',
    source: WESTON,
  },);
  await fixture.writeProgram({
    name: 'dbus-run-session',
    source: DBUS_RUN_SESSION,
  },);
  await fixture.writeProgram({
    name: 'weston-screenshooter',
    source: SCREENSHOOTER,
  },);
}

/**
 Runs the check program with the job's environment and any test overrides.

 @param fixture - Disposable runner

 @param env - Variables to add to the job's environment

 @returns What the program left

 @example
 ```ts
 const run = await runCheck({ fixture, env: {}, },);
 ```
 */
async function runCheck(
  {
    fixture,
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: {
      VERSION,
      TAG,
      REPO,
      FLATPAK_START_DEADLINE_MILLISECONDS: '2000',
      ...env,
    },
  },);
}

//endregion The disposable runner

await describe({
  name: 'music-player published release check',
  children: [
    describe({
      name: 'a release that passes every check',
      children: [
        it({
          name: 'downloads and verifies every file, starts the Linux program and the Flatpak, and asks every tag page',
          fn: async function passes() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            const run = await runCheck({ fixture, },);
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
            for (const name of EXPECTED_FILES)
              expect(run.stdout,).toContain(`attested ${name}`,);
            expect(run.stdout,).toContain(`HTTP 200 ${HELP_PAGE_PATH}`,);
            expect(run.stdout,).toContain(`Flatpak --version: music-player ${VERSION}`,);
            expect(run.stdout,).toContain(`Flatpak signing key ${PUBLISHED_FINGERPRINT}`,);
            expect(run.stdout,).toContain(`The public release ${TAG} passed its own checks`,);
            /**
             Every call of the stand-in gh, in order.
             */
            const ghCalls = await callsOf({
              fixture,
              name: 'gh',
            },);
            expect(ghCalls,).toHaveLength(EXPECTED_FILES.length,);
            for (const call of ghCalls) {
              /**
               The gh call's argument vector.
               */
              const args = call as readonly string[];
              expect(args.slice(
                0,
                2,
              ),).toEqual(['attestation', 'verify',],);
              expect(args,).toContain('--repo',);
              expect(args,).toContain(REPO,);
            }
            /**
             Every call of the stand-in flatpak's install, info, run and kill commands.
             */
            const flatpakCalls = (await callsOf({
              fixture,
              name: 'flatpak',
            },) as readonly (readonly string[])[]);
            expect(flatpakCalls,).toContainEqual([
              'install',
              '--user',
              '--noninteractive',
              '--assumeyes',
              `${FLATPAK_ORIGIN}/music-player.flatpakref`,
            ],);
            expect(flatpakCalls,).toContainEqual([
              'run',
              '--user',
              'dev.monochromatic.musicplayer',
              '--version',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'the release files',
      children: [
        it({
          name: 'names a file whose bytes changed after the checksums were recorded, and says what to do',
          fn: async function changedFile() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            await writeFile(
              join(
                fixture.served,
                WINDOWS_PROGRAM,
              ),
              'changed bytes',
            );
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`The file ${WINDOWS_PROGRAM} does not match ${CHECKSUMS_RELEASE_FILE}`,);
            expect(run.stderr,).toContain('cannot be changed or taken back',);
            expect(run.stderr,).toContain('release the next patch version',);
            expect(run.stderr,).toContain('A published entry with missing or wrong files',);
          },
        },),
        it({
          name: 'names a checksum entry the release page does not list and a published file its checksum file does not list',
          fn: async function releaseSet() {
            await using fixture = await createStepFixture();
            await prepareFixture({
              fixture,
              options: {
                omitFromPage: [ATTESTATION_FAILURE_FILE,],
                extraOnPage: ['music-player-not-of-this-release.bin',],
              },
            },);
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`${CHECKSUMS_RELEASE_FILE} lists ${ATTESTATION_FAILURE_FILE}, which the release page does not list.`,);
            expect(run.stderr,).toContain(`${CHECKSUMS_RELEASE_FILE} does not list music-player-not-of-this-release.bin`,);
          },
        },),
        it({
          name: 'names the file whose attestation check failed',
          fn: async function attestation() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            const run = await runCheck({
              fixture,
              env: { FAKE_GH_FAIL_FILE: ATTESTATION_FAILURE_FILE, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`The file ${ATTESTATION_FAILURE_FILE} failed its GitHub attestation check`,);
          },
        },),
        it({
          name: 'names malformed, duplicate and unknown checksum lines',
          fn: async function checksumLines() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            /**
             The checksum file the fixture served.
             */
            const sumsPath = join(
              fixture.served,
              CHECKSUMS_RELEASE_FILE,
            );
            /**
             Existing sums text.
             */
            const existing = await readFile(
              sumsPath,
              'utf8',
            );
            /**
             One parsed digest line to duplicate.
             */
            const firstLine = existing.split('\n',)[0] ?? '';
            await writeFile(
              sumsPath,
              [
                'not a checksum line',
                firstLine,
                firstLine,
                `${'c'.repeat(64)}  not-published-by-this-version.bin`,
                existing,
              ].join('\n',),
            );
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`${CHECKSUMS_RELEASE_FILE} line 1 is not "<sha256>  <file name>"`,);
            expect(run.stderr,).toContain('more than once',);
            expect(run.stderr,).toContain(`lists not-published-by-this-version.bin`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the Linux x64 program',
      children: [
        it({
          name: 'names the version it printed when --version differs from the release',
          fn: async function linuxVersion() {
            await using fixture = await createStepFixture();
            await prepareFixture({
              fixture,
              options: { linuxVersion: '9.9.9', },
            },);
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`The Linux x64 program of ${LINUX_ARCHIVE} printed "music-player 9.9.9" for --version; expected "music-player ${VERSION}".`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the Flatpak from the player\'s own repository',
      children: [
        it({
          name: 'says clearly that the repository is empty when its summary answers 404, and does not try to install',
          fn: async function emptyRepository() {
            await using fixture = await createStepFixture();
            await prepareFixture({
              fixture,
              options: { flatpakStatus: 404, },
            },);
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`The player's Flatpak repository at ${FLATPAK_ORIGIN} is empty or not published`,);
            expect(run.stderr,).toContain(`${FLATPAK_ORIGIN}/repo/summary (HTTP 404`,);
            expect(run.stderr,).toContain('has nothing to install',);
            expect(await callsOf({
              fixture,
              name: 'flatpak',
            },),).toHaveLength(0,);
          },
        },),
        it({
          name: 'names both keys when the installed remote trusts a different signing key than the published description',
          fn: async function signingKey() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            const run = await runCheck({
              fixture,
              env: { FAKE_GPG_TRUSTED_FPR: OTHER_FINGERPRINT, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`trusts signing key(s) ${OTHER_FINGERPRINT}`,);
            expect(run.stderr,).toContain(`music-player.flatpakref names ${PUBLISHED_FINGERPRINT}`,);
          },
        },),
        it({
          name: 'names the installed Flatpak version and program version when either differs',
          fn: async function flatpakVersion() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            const run = await runCheck({
              fixture,
              env: {
                FAKE_FLATPAK_INFO_VERSION: '9.9.9',
                FAKE_FLATPAK_RUN_VERSION: '9.9.9',
              },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('The installed Flatpak reports version "9.9.9"; the release is 0.1.21.',);
            expect(run.stderr,).toContain('The installed Flatpak program printed "music-player 9.9.9" for --version; expected "music-player 0.1.21".',);
          },
        },),
        it({
          name: 'names the documented install command when the install fails and still checks the tag pages',
          fn: async function installFailure() {
            await using fixture = await createStepFixture();
            await prepareFixture({ fixture, },);
            const run = await runCheck({
              fixture,
              env: { FAKE_FLATPAK_INSTALL_EXIT: '1', },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`The documented Flatpak install command (flatpak install --user ${FLATPAK_ORIGIN}/music-player.flatpakref) failed with exit status 1`,);
            expect(run.stdout,).toContain(`HTTP 200 ${HELP_PAGE_PATH}`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the pages at the release tag',
      children: [
        it({
          name: 'names the help page and changelog that answered 404 while the READMEs answered',
          fn: async function pages() {
            await using fixture = await createStepFixture();
            await prepareFixture({
              fixture,
              options: { missingPages: [HELP_PAGE_PATH, CHANGELOG_PATH,], },
            },);
            const run = await runCheck({ fixture, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`At tag ${TAG}, the help page the app opens for a folder it cannot write to answered HTTP 404 instead of 200: https://github.com/${REPO}/blob/${TAG}/${HELP_PAGE_PATH}.`,);
            expect(run.stderr,).toContain(`At tag ${TAG}, the changelog entry ${VERSION} answered HTTP 404 instead of 200: https://github.com/${REPO}/blob/${TAG}/${CHANGELOG_PATH}.`,);
            expect(run.stdout,).toContain('HTTP 200 package/music-player/README.md',);
          },
        },),
      ],
    },),
  ],
},);
