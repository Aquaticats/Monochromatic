/**
 Controls for the `cargo-shadow` release one dev-tools machine installs: the
 generated shell lines run in a throwaway home against a stand-in `curl`, so a
 failed download and a differing checksum are shown to stop the preparation with
 a sentence saying the command does not start, and a matching archive is shown
 to install the program and its `cargo` link.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import {
  access,
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  cargoShadowBuildFromMainLinesOf,
  cargoShadowInstallLinesOf,
  cargoShadowMainCommitOf,
  cargoShadowReadyLinesOf,
  cargoShadowUseMainLinesOf,
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_CARGO_SHADOW_BINARY,
  DEV_TOOLS_DOWNLOAD_PATH,
  devToolsRecipeOf,
  readToolchainPins,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Writes the stand-in `curl` that copies one checked file or fails like an
 unreachable release.

 @param bin - folder the stand-in is written into

 @returns the folder added to `PATH`

 @example
 ```ts
 const bin = await standInCurl('/scratch/bin');
 ```
 */
async function standInCurl(bin: string,): Promise<string> {
  await mkdir(bin, { recursive: true, },);
  await writeFile(
    join(bin, 'curl',),
    [
      '#!/bin/sh',
      'if test -n "$FAKE_CURL_FAIL"; then',
      '  echo "curl: (7) Failed to connect to the release" >&2',
      '  exit 7',
      'fi',
      'out=""',
      'while test "$#" -gt 0; do',
      '  if test "$1" = "--output"; then out="$2"; shift 2; else shift; fi',
      'done',
      'cp "$FAKE_CURL_SOURCE" "$out"',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  return bin;
}

/**
 Turns the recipe paths into paths under one throwaway home.

 @param lines - generated shell lines

 @param home - throwaway home the lines run in

 @returns one shell script with the paths under the home

 @example
 ```ts
 const script = scriptInHome({ home, lines });
 ```
 */
function scriptInHome({
  home,
  lines,
}: {
  readonly home: string;
  readonly lines: readonly string[];
},): string {
  return lines.join('\n',)
    .replaceAll('/opt/mvm-dev-tools', join(home, 'opt',),)
    .replaceAll(DEV_TOOLS_DOWNLOAD_PATH, join(home, 'download',),)
    .replaceAll('/usr/local/sbin', join(home, 'sbin',),)
    .replaceAll('/usr/local/bin', join(home, 'bin',),)
    .replaceAll('/etc/profile.d', join(home, 'profile.d',),)
    .replaceAll('/root/mvm-cargo-shadow', join(home, 'mvm-cargo-shadow',),);
}

/**
 Rust release word the stand-in toolchain folder uses.
 */
const TEST_RUST_RELEASE = 'nightly-test';

/**
 Rust target triple the stand-in toolchain folder uses.
 */
const TEST_RUST_TARGET = 'x86_64-test';

/**
 Writes stand-ins for `git` and the Rust toolchain's `cargo` that let the
 cargo-shadow main build succeed or fail on request.

 @param home - throwaway home the lines run in

 @returns folder added to PATH and the file the stand-in cargo records its arguments in

 @example
 ```ts
 const standIns = await installMainBuildStandIns({ home });
 ```
 */
async function installMainBuildStandIns({
  home,
}: {
  readonly home: string;
},): Promise<{
  readonly argsFile: string;
  readonly bin: string;
}> {
  /**
   Folder holding the stand-in programs.
   */
  const bin = join(home, 'bin',);
  await mkdir(bin, { recursive: true, },);
  /**
   File the stand-in cargo writes its arguments into.
   */
  const argsFile = join(home, 'cargo-args',);
  await writeFile(
    join(bin, 'git',),
    [
      '#!/bin/sh',
      'if test -n "$FAKE_GIT_FAIL"; then',
      '  echo "fatal: fetch failed" >&2',
      '  exit 128',
      'fi',
      String.raw`if test "$1" = -C && test "$3" = rev-parse; then printf "%s\n" "$FAKE_COMMIT"; exit 0; fi`,
      'exit 0',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  /**
   Folder holding the stand-in Rust toolchain cargo.
   */
  const cargoBin = join(
    home,
    'opt',
    'rustup',
    'toolchains',
    `${TEST_RUST_RELEASE}-${TEST_RUST_TARGET}`,
    'bin',
  );
  await mkdir(cargoBin, { recursive: true, },);
  await writeFile(
    join(cargoBin, 'cargo',),
    [
      '#!/bin/sh',
      `printf '%s\\n' "$@" > ${JSON.stringify(argsFile,)}`,
      'if test -n "$FAKE_CARGO_FAIL"; then',
      '  echo "error: cargo build failed" >&2',
      '  exit 101',
      'fi',
      'mkdir --parents "$CARGO_TARGET_DIR/release"',
      String.raw`printf "%s\n" "#!/bin/sh" "echo from main" > "$CARGO_TARGET_DIR/release/cargo-shadow"`,
      'chmod 0755 "$CARGO_TARGET_DIR/release/cargo-shadow"',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  return {
    argsFile,
    bin,
  };
}

/**
 Runs one generated cargo-shadow install script in a throwaway home.

 @param home - throwaway home

 @param lines - shell lines to run

 @param environment - extra environment for the stand-in curl or failure switch

 @returns the finished process with its standard error

 @example
 ```ts
 const run = runLines({ home, lines, environment: {} });
 ```
 */
function runLines({
  home,
  lines,
  environment = {},
}: {
  readonly home: string;
  readonly lines: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
},): {
  readonly status: number;
  readonly stderr: string;
} {
  /**
   Folder holding the stand-in curl.
   */
  const bin = join(home, 'bin',);
  /**
   Finished subprocess answer.
   */
  const answer = spawnSync(
    'sh',
    [
      '-eu',
      '-c',
      scriptInHome({ home, lines, },),
    ],
    {
      env: {
        PATH: `${bin}:${process.env.PATH ?? ''}`,
        ...environment,
      },
      encoding: 'utf8',
    },
  );
  return {
    status: ((typeof answer.status) === 'number') ? answer.status : -1,
    stderr: answer.stderr,
  };
}

/**
 Reads a symbolic link's target, or empty text when the path is not a link.

 @param path - path to read

 @returns target or empty text

 @example
 ```ts
 await linkTargetOf('/scratch/cargo');
 ```
 */
async function linkTargetOf(path: string,): Promise<string> {
  try {
    return await readlink(path,);
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    return '';
  }
}

/**
 Whether one path stands.

 @param path - path to test

 @returns whether it exists

 @example
 ```ts
 await exists('/scratch/file');
 ```
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch {
    return false;
  }
}

/**
 Folder with a stand-in curl and an empty home for one control.

 @returns home folder and its stand-in curl folder

 @example
 ```ts
 const { home, bin } = await homeWithStandInCurl();
 ```
 */
async function homeWithStandInCurl(): Promise<{
  readonly home: string;
  readonly bin: string;
}> {
  /**
   Throwaway home of this control.
   */
  const home = await mkdtemp(join(scratchRoot(), 'mvm-cargo-shadow-install-',),);
  await mkdir(join(home, 'profile.d',), { recursive: true, },);
  await mkdir(join(home, 'sbin',), { recursive: true, },);
  return {
    bin: await standInCurl(join(home, 'bin',),),
    home,
  };
}

await describe({
  name: 'cargo-shadow install lines of the dev-tools recipe',
  children: [
    it({
      name: 'says the command does not start when the release cannot be downloaded',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const release = {
          release: '0.1.5-alpha.66',
          sha256: 'a'.repeat(64,),
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: { FAKE_CURL_FAIL: '1', },
          home,
          lines: cargoShadowInstallLinesOf({ release, },),
        });
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('could not be fetched',);
        expect(run.stderr,).toContain('the command is not started and no bare cargo runs',);
        const target = await linkTargetOf(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),);
        expect(target,).toBe('',);
      },
    },),
    it({
      name: 'says the command does not start when the archive checksum differs',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const archive = join(home, 'wrong-archive',);
        await writeFile(archive, 'not the release',);
        const release = {
          release: '0.1.5-alpha.66',
          sha256: 'b'.repeat(64,),
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: { FAKE_CURL_SOURCE: archive, },
          home,
          lines: cargoShadowInstallLinesOf({ release, },),
        });
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('different checksum than chromapm.lock.json names',);
        expect(run.stderr,).toContain('the command is not started and no bare cargo runs',);
        const target = await linkTargetOf(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),);
        expect(target,).toBe('',);
      },
    },),
    it({
      name: 'installs the finished program, links cargo in its own folder and places that folder on PATH',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const archiveRoot = join(home, 'archive-root',);
        const packageFolder = join(archiveRoot, 'package',);
        await mkdir(packageFolder, { recursive: true, },);
        const program = join(packageFolder, 'cargo-shadow',);
        await writeFile(program, '#!/bin/sh\necho cargo-shadow\n',);
        await chmod(program, 0o755,);
        const archive = join(home, 'cargo-shadow.tar.gz',);
        const tar = spawnSync('tar', [
          '--create',
          '--gzip',
          '--file',
          archive,
          '-C',
          archiveRoot,
          'package',
        ],);
        expect(tar.status,).toBe(0,);
        const sha256 = createHash('sha256',)
          .update(await readFile(archive,),)
          .digest('hex',);
        const release = {
          release: '0.1.5-alpha.66',
          sha256,
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: { FAKE_CURL_SOURCE: archive, },
          home,
          lines: cargoShadowInstallLinesOf({ release, },),
        });
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(
          await readlink(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),),
        ).toBe(join(home, 'opt', 'cargo-shadow', 'cargo-shadow',),);
        expect(
          await readFile(join(home, 'profile.d', 'mvm-dev-tools-cargo-shadow.sh',), 'utf8',),
        ).toContain(`export PATH=${join(home, 'opt', 'cargo-shadow-bin',)}:$PATH`,);
        expect(
          await readlink(join(home, 'sbin', 'cargo',),),
        ).toBe(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),);
      },
    },),
    it({
      name: 'says the command does not start when the cargo link on PATH is not the shadow',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const shadowBin = join(home, 'opt', 'cargo-shadow-bin',);
        await mkdir(shadowBin, { recursive: true, },);
        const shadow = join(shadowBin, 'cargo',);
        await writeFile(shadow, '#!/bin/sh\n', { mode: 0o755, },);
        const otherBin = join(home, 'other-bin',);
        await mkdir(otherBin, { recursive: true, },);
        const otherCargo = join(otherBin, 'cargo',);
        await writeFile(otherCargo, '#!/bin/sh\n', { mode: 0o755, },);
        const answer = spawnSync(
          '/bin/sh',
          ['-eu', '-c', scriptInHome({ home, lines: cargoShadowReadyLinesOf(), },),],
          {
            encoding: 'utf8',
            env: { PATH: otherBin, },
          },
        );
        expect(answer.status,).toBe(1,);
        expect(answer.stderr,).toContain('cargo on PATH is not cargo-shadow',);
        expect(answer.stderr,).toContain('the command is not started and no bare cargo runs',);
      },
    },),
    it({
      name: 'says the command does not start when the shadow link is missing',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const answer = spawnSync(
          '/bin/sh',
          ['-eu', '-c', scriptInHome({ home, lines: cargoShadowReadyLinesOf(), },),],
          {
            encoding: 'utf8',
            env: { PATH: join(home, 'bin',), },
          },
        );
        expect(answer.status,).toBe(1,);
        expect(answer.stderr,).toContain('cargo-shadow is not installed in',);
        expect(answer.stderr,).toContain('the command is not started and no bare cargo runs',);
      },
    },),
    it({
      name: 'builds cargo-shadow from main once the toolchain stands and records the commit',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const standIns = await installMainBuildStandIns({ home, },);
        const released = join(home, 'opt', 'cargo-shadow', 'cargo-shadow',);
        await mkdir(join(home, 'opt', 'cargo-shadow',), { recursive: true, },);
        await writeFile(released, '#!/bin/sh\necho from release\n', { mode: 0o755, },);
        await mkdir(join(home, 'opt', 'cargo-shadow-bin',), { recursive: true, },);
        const commit = 'a'.repeat(40,);
        const release = {
          release: '0.1.5-alpha.66',
          sha256: 'a'.repeat(64,),
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: {
            FAKE_COMMIT: commit,
            PATH: `${standIns.bin}:${process.env.PATH ?? ''}`,
          },
          home,
          lines: [
            ...cargoShadowBuildFromMainLinesOf({
              commit,
              release,
              rustRelease: TEST_RUST_RELEASE,
              rustTarget: TEST_RUST_TARGET,
            },),
            ...cargoShadowUseMainLinesOf(),
          ],
        });
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        const mainBinary = join(home, 'opt', 'cargo-shadow-main', 'cargo-shadow',);
        expect(await readFile(mainBinary, 'utf8',),).toContain('echo from main',);
        expect(
          await readFile(join(home, 'opt', 'cargo-shadow-main', 'main-commit',), 'utf8',),
        ).toBe(`${commit}\n`,);
        expect(await exists(join(home, 'opt', 'cargo-shadow-main', 'main-commit-time',),),).toBe(false,);
        expect(
          await linkTargetOf(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),),
        ).toBe(mainBinary,);
        expect(await readFile(standIns.argsFile, 'utf8',),).toContain('build');
        expect(await readFile(standIns.argsFile, 'utf8',),).toContain('--release');
        expect(await readFile(standIns.argsFile, 'utf8',),).toContain('package/cargo-shadow/cli/Cargo.toml');
      },
    },),
    it({
      name: 'builds cargo-shadow from main from a fetched practice repository with the recipe toolchain on PATH',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        await mkdir(join(home, 'opt', 'cargo-shadow-bin',), { recursive: true, },);
        const practice = join(home, 'practice',);
        const packageFolder = join(practice, 'package', 'cargo-shadow', 'cli',);
        await mkdir(packageFolder, { recursive: true, },);
        await writeFile(join(packageFolder, 'Cargo.toml',), '[package]\nname = "practice"\n',);
        await writeFile(join(packageFolder, 'Cargo.lock',), '# practice lock\n',);
        const gitEnvironment = {
          ...fixtureGitEnvironment(),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          HOME: home,
        };
        function git(args: readonly string[],): string {
          const answer = spawnSync(standingGitProgram, args, { encoding: 'utf8', env: gitEnvironment, },);
          expect(answer.status,).toBe(0,);
          return answer.stdout.trim();
        }
        git(['init', '--quiet', '--initial-branch=main', practice,],);
        git(['-C', practice, 'config', 'user.email', 'test@example.invalid',],);
        git(['-C', practice, 'config', 'user.name', 'Test',],);
        git([
          '-C',
          practice,
          'add',
          '--',
          'package/cargo-shadow/cli/Cargo.toml',
          'package/cargo-shadow/cli/Cargo.lock',
        ],);
        git(['-C', practice, 'commit', '--quiet', '--message', 'practice', '--', 'package/cargo-shadow',],);
        const commit = git(['-C', practice, 'rev-parse', 'HEAD',],);
        const gitConfig = join(home, 'gitconfig',);
        await writeFile(
          gitConfig,
          [
            `[url "file://${practice}"]`,
            '\tinsteadOf = https://github.com/Aquaticats/Monochromatic.git',
            '[protocol "file"]',
            '\tallow = always',
            '',
          ].join('\n',),
        );
        await symlink(standingGitProgram, join(home, 'bin', 'git',),);
        const toolchainBin = join(
          home,
          'opt',
          'rustup',
          'toolchains',
          `${TEST_RUST_RELEASE}-${TEST_RUST_TARGET}`,
          'bin',
        );
        await mkdir(toolchainBin, { recursive: true, },);
        await writeFile(join(toolchainBin, 'rustc',), '#!/bin/sh\nexit 0\n', { mode: 0o755, },);
        await writeFile(
          join(toolchainBin, 'cargo',),
          [
            '#!/bin/sh',
            'rustc_found="$(command -v rustc || true)"',
            'if test "$rustc_found" != "$(dirname "$0")/rustc"; then',
            '  echo "error: could not execute process `rustc -vV` (never executed)" >&2',
            '  echo "Caused by:" >&2',
            '  echo "  No such file or directory (os error 2)" >&2',
            '  exit 101',
            'fi',
            'mkdir --parents "$CARGO_TARGET_DIR/release"',
            `printf '%s\\n' '#!/bin/sh' 'echo from main' > "$CARGO_TARGET_DIR/release/cargo-shadow"`,
            'chmod 0755 "$CARGO_TARGET_DIR/release/cargo-shadow"',
            '',
          ].join('\n',),
          { mode: 0o755, },
        );
        const release = {
          release: '0.1.5-alpha.66',
          sha256: 'a'.repeat(64,),
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: {
            GIT_CONFIG_GLOBAL: gitConfig,
            GIT_CONFIG_NOSYSTEM: '1',
            HOME: home,
            PATH: `${join(home, 'bin',)}:${process.env.PATH ?? ''}`,
          },
          home,
          lines: [
            ...cargoShadowBuildFromMainLinesOf({
              commit,
              release,
              rustRelease: TEST_RUST_RELEASE,
              rustTarget: TEST_RUST_TARGET,
            },),
            ...cargoShadowUseMainLinesOf(),
          ],
        });
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(
          await readFile(join(home, 'opt', 'cargo-shadow-main', 'main-commit',), 'utf8',),
        ).toBe(`${commit}\n`,);
        expect(
          await readFile(join(home, 'opt', 'cargo-shadow-main', 'cargo-shadow',), 'utf8',),
        ).toContain('echo from main',);
      },
    },),
    it({
      name: 'keeps the released cargo-shadow and names the reason when the main build fails',
      fn: async () => {
        await Promise.all(['FAKE_GIT_FAIL', 'FAKE_CARGO_FAIL',].map(async function failingArm(failing,) {
          const { home, } = await homeWithStandInCurl();
          const standIns = await installMainBuildStandIns({ home, },);
          const released = join(home, 'opt', 'cargo-shadow', 'cargo-shadow',);
          await mkdir(join(home, 'opt', 'cargo-shadow',), { recursive: true, },);
          await writeFile(released, '#!/bin/sh\necho from release\n', { mode: 0o755, },);
          await mkdir(join(home, 'opt', 'cargo-shadow-bin',), { recursive: true, },);
          await symlink(released, join(home, 'opt', 'cargo-shadow-bin', 'cargo',),);
          const release = {
            release: '0.1.5-alpha.66',
            sha256: 'a'.repeat(64,),
            url: 'https://example.invalid/cargo-shadow.tar.gz',
          };
          const run = runLines({
            environment: {
              [failing]: '1',
              FAKE_COMMIT: 'b'.repeat(40,),
              PATH: `${standIns.bin}:${process.env.PATH ?? ''}`,
            },
            home,
            lines: [
              ...cargoShadowBuildFromMainLinesOf({
                commit: 'b'.repeat(40,),
                release,
                rustRelease: TEST_RUST_RELEASE,
                rustTarget: TEST_RUST_TARGET,
              },),
              ...cargoShadowUseMainLinesOf(),
            ],
          });
          expect(run.status,).toBe(0,);
          const reason = (failing === 'FAKE_GIT_FAIL')
            ? 'fatal: fetch failed'
            : 'error: cargo build failed';
          const fallbackLine = run.stderr
            .split('\n',)
            .find((line) => line.includes('cargo-shadow from main could not be built',),);
          expect(fallbackLine,).toBeDefined();
          expect(fallbackLine,).toContain('released 0.1.5-alpha.66',);
          expect(fallbackLine,).toContain(reason,);
          expect(run.stderr,).toContain(reason,);
          expect(
            await linkTargetOf(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),),
          ).toBe(released,);
        }),);
      },
    },),
    it({
      name: 'does not build cargo-shadow from main when the recipe runs as a preparation',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const standIns = await installMainBuildStandIns({ home, },);
        const release = {
          release: '0.1.5-alpha.66',
          sha256: 'a'.repeat(64,),
          url: 'https://example.invalid/cargo-shadow.tar.gz',
        };
        const run = runLines({
          environment: {
            FAKE_COMMIT: 'c'.repeat(40,),
            MVM_DEV_TOOLS_PREPARATION: '1',
            PATH: `${standIns.bin}:${process.env.PATH ?? ''}`,
          },
          home,
          lines: cargoShadowBuildFromMainLinesOf({
            commit: 'c'.repeat(40,),
            release,
            rustRelease: TEST_RUST_RELEASE,
            rustTarget: TEST_RUST_TARGET,
          },),
        });
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        expect(await exists(standIns.argsFile,),).toBe(false,);
        expect(await exists(join(home, 'opt', 'cargo-shadow-main', 'main-commit',),),).toBe(false,);
      },
    },),
    it({
      name: 'links the main build even when an old build time file says it is stale',
      fn: async () => {
        const { home, } = await homeWithStandInCurl();
        const mainBinary = join(home, 'opt', 'cargo-shadow-main', 'cargo-shadow',);
        await mkdir(join(home, 'opt', 'cargo-shadow-main',), { recursive: true, },);
        await writeFile(mainBinary, '#!/bin/sh\necho from main\n', { mode: 0o755, },);
        await writeFile(join(home, 'opt', 'cargo-shadow-main', 'main-commit-time',), '0\n',);
        await mkdir(join(home, 'opt', 'cargo-shadow-bin',), { recursive: true, },);
        const run = runLines({
          home,
          lines: cargoShadowUseMainLinesOf(),
        });
        expect(run.status,).toBe(0,);
        expect(await linkTargetOf(join(home, 'opt', 'cargo-shadow-bin', 'cargo',),),).toBe(mainBinary,);
      },
    },),
    it({
      name: 'names the commit that last touched cargo-shadow or a crate it uses, not the commit of main',
      fn: async () => {
        const home = await mkdtemp(join(scratchRoot(), 'mvm-cargo-shadow-commit-',),);
        const work = join(home, 'work',);
        await mkdir(join(work, 'package', 'cargo-shadow', 'cli',), { recursive: true, },);
        await mkdir(join(work, 'package', 'old-leftover-removal', 'core-rust',), { recursive: true, },);
        const env = {
          ...fixtureGitEnvironment(),
          GIT_CONFIG_GLOBAL: '/dev/null',
          GIT_CONFIG_NOSYSTEM: '1',
          HOME: home,
        };
        function git(args: readonly string[],): string {
          const answer = spawnSync(standingGitProgram, args, { encoding: 'utf8', env, },);
          expect(answer.status,).toBe(0,);
          return answer.stdout.trim();
        }
        git(['init', '--quiet', '--initial-branch=main', work,],);
        git(['-C', work, 'config', 'user.email', 'test@example.invalid',],);
        git(['-C', work, 'config', 'user.name', 'Test',],);
        await writeFile(join(work, 'package', 'cargo-shadow', 'cli', 'a',), 'one\n',);
        git(['-C', work, 'add', 'package/cargo-shadow/cli/a',],);
        git(['-C', work, 'commit', '--quiet', '--message', 'cargo', '--', 'package/cargo-shadow/cli/a',],);
        const cargoCommit = git(['-C', work, 'rev-parse', 'HEAD',],);
        await writeFile(join(work, 'unrelated',), 'two\n',);
        git(['-C', work, 'add', 'unrelated',],);
        git(['-C', work, 'commit', '--quiet', '--message', 'other', '--', 'unrelated',],);
        const otherCommit = git(['-C', work, 'rev-parse', 'HEAD',],);
        git(['-C', work, 'update-ref', 'refs/remotes/origin/main', otherCommit,],);
        expect(otherCommit,).not.toBe(cargoCommit,);
        expect(await cargoShadowMainCommitOf({ root: work, },),).toBe(cargoCommit,);
        await writeFile(join(work, 'package', 'old-leftover-removal', 'core-rust', 'b',), 'three\n',);
        git(['-C', work, 'add', 'package/old-leftover-removal/core-rust/b',],);
        git(['-C', work, 'commit', '--quiet', '--message', 'crate', '--', 'package/old-leftover-removal/core-rust/b',],);
        const crateCommit = git(['-C', work, 'rev-parse', 'HEAD',],);
        git(['-C', work, 'update-ref', 'refs/remotes/origin/main', crateCommit,],);
        expect(await cargoShadowMainCommitOf({ root: work, },),).toBe(crateCommit,);
      },
    },),
    it({
      name: 'puts the shadow folder before the toolchain on the run-commit PATH and turns off host shared state',
      fn: async () => {
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          needsAndroidSdk: false,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain(`export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:`,);
        expect(script,).toContain('unset CARGO_SHADOW_PRIVATE_CARGO_STATE',);
        expect(script,).toContain('export CARGO_BUILD_BUILD_DIR=target',);
        expect(script,).toContain('mvm run-commit: cargo on PATH is not cargo-shadow',);
        expect(script,).toContain('MVM_DEV_TOOLS_PREPARATION=1 sh ',);
        expect(cargoShadowReadyLinesOf().join('\n',),).toContain('command -v cargo',);
        const recipe = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(recipe.script,).toContain(
          `ln --force --symbolic ${DEV_TOOLS_CARGO_SHADOW_BINARY} ${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}/cargo`,
        );
        expect(recipe.script,).toContain('mvm dev tools: installing cargo-shadow ',);
        expect(recipe.script,).toContain('cargo build --release --locked');
        expect(recipe.script,).toContain('if test -z "${MVM_DEV_TOOLS_PREPARATION:-}"; then');
        expect(recipe.script,).not.toContain('main-commit-time');
        expect(recipe.script,).toContain('Aquaticats/Monochromatic.git');
        expect(recipe.script.indexOf('cargo build --release --locked',),).toBeGreaterThan(
          recipe.script.indexOf(`mvm dev tools: installing Rust ${pins.rust.release}`,),
        );
        expect(script,).toContain('cargo-shadow from main could not be built');
      },
    },),
  ],
},);
