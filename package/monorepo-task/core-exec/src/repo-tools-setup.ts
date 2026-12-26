#!/usr/bin/env node

/**
 The step of `.github/actions/repo-tools-setup`: fetches the prebuilt tools `chromapm.lock.json` names, checks each
 against a SHA-256 and puts the folder each program lands in on `PATH`.

 `chromapm`, `git-policy-cli`, `monochromatic-lint`, `caddy`, `uv`, `zig`, `zizmor`, `age`, `sops`,
 `tofu` and `nested-wayland-session` come from their own row in the lock, as does `ripgrep`, whose program is `rg`; all are
 checked against the SHA-256 recorded there. `file-enforcer` and `cargo-shadow` come from the release of the version the
 lock names for `cargo:monochromatic-file-enforcer-cli` and `cargo:monochromatic-cargo-shadow`, checked against the
 checksums file of that release. `nextest` has no archive in the lock: it installs through the locked `cargo-binstall`, at
 the version the lock records (`repo-tools-setup-cargo-installs.ts`), as do `cargo-about`, `cargo-fuzz`, `cargo-dylint`, `dylint-link`
 and `slint-viewer`. `pagefind` and `agent-browser` are npm packages the lock names without an archive, so they are installed
 with `npm install --global` at the lock's version, and `electron` is the package the workspace's own install holds
 (both in `repo-tools-setup-npm-installs.ts`). The developer-machine counterpart is `chromapm.ts`: the same lock row, the same
 SHA-256 check.

 Reads `TOOLS` (space-separated tool names), `RUNNER_PLATFORM` (`<runner.os>-<runner.arch>`), `RUNNER_TEMP`,
 `GITHUB_REPOSITORY` and `GITHUB_PATH` from the environment and `chromapm.lock.json` from the current directory.
 Imports only `node:` modules and sibling files that do, because the action runs on a runner that has no dependencies
 installed. `curl`, `sha256sum` and `tar` run as they did in the shell step, so their output and statuses are unchanged;
 `jq` is no longer needed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/repo-tools-setup.ts
 ```
 */

import {
  mkdir,
  mkdtemp,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  BARE_PROGRAM_TOOLS,
  KNOWN_TOOLS,
  fetchTool,
  programOf,
  type PlatformNames,
  unpack,
} from './repo-tools-setup-archives.ts';
import { placeProgram, } from './repo-tools-setup-without-tar.ts';
import {
  CARGO_INSTALL_TOOLS,
  installCargoInstallTool,
} from './repo-tools-setup-cargo-installs.ts';
import {
  NPM_INSTALL_TOOLS,
  WORKSPACE_NPM_TOOLS,
  installNpmTool,
  installWorkspaceNpmTool,
} from './repo-tools-setup-npm-installs.ts';
import {
  appendToRunnerFile,
  isExecutable,
  readJsonFile,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region What each runner platform downloads

/**
 Runner platforms that have prebuilt archives, by `<runner.os>-<runner.arch>`.
 */
const PLATFORMS: ReadonlyMap<string, PlatformNames> = new Map([
  [
    'Linux-X64',
    {
      lockPlatform: 'linux-x64',
      target: 'x86_64-unknown-linux-gnu',
    },
  ],
  [
    'Linux-ARM64',
    {
      lockPlatform: 'linux-arm64',
      target: 'aarch64-unknown-linux-gnu',
    },
  ],
]);

/**
 Where the tools' versions and archives are recorded, relative to the checkout the step runs in.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 Tools a runner may already carry a working program of, whose download would buy nothing: GitHub's Ubuntu images ship
 PowerShell 7, and the tests of `package/async-prompt/cli` need a working `pwsh` rather than the locked version.
 */
const TOOLS_A_RUNNER_ALREADY_HAS: ReadonlySet<string> = new Set(['pwsh',],);

/**
 Whether a program of this name is executable in one folder of `PATH`.

 @param name - Program name to find

 @returns Whether `PATH` holds an executable of that name

 @example
 ```ts
 const present = await programAlreadyOnPath('pwsh',);
 ```
 */
async function programAlreadyOnPath(name: string,): Promise<boolean> {
  /**
   The raw `PATH` value this process has, empty when it has none.
   */
  const pathValue = process.env
    .PATH
    ?? '';
  /**
   The folders `PATH` lists, in search order.
   */
  const folders = pathValue
    .split(':',)
    .filter(function nonEmpty(folder: string,): boolean {
      return folder !== '';
    },);
  /**
   Which of those folders hold an executable of that name.
   */
  const found = await Promise.all(folders.map(function check(folder: string,): Promise<boolean> {
    return isExecutable(join(
      folder,
      name,
    ),);
  },),);
  return found.includes(true,);
}

//endregion What each runner platform downloads

//region The whole step

/**
 Reads the lock the first time a tool needs it and remembers it, so a step that installs nothing never opens it.

 @param cache - Holds the lock under one key once it is read

 @returns The parsed lock

 @throws {@link StepExitError} With status 2 when the lock cannot be read as JSON

 @example
 ```ts
 const lock = await lockOnce(new Map(),);
 ```
 */
async function lockOnce(cache: Map<string, unknown>,): Promise<unknown> {
  if (!cache.has(LOCK_PATH,))
    cache.set(
      LOCK_PATH,
      await readJsonFile(LOCK_PATH,),
    );
  return cache.get(LOCK_PATH,);
}

/**
 Fetches, checks and unpacks one requested tool, or installs it through the installer route its lock row names.

 @param tool - Name from the `tools` input

 @param platform - Names this runner platform has in the lock and in archives

 @param binDirectory - Folder that receives the program of an archive tool

 @param cabinet - Cargo root the installer of a `cargo-binstall`-route tool installs that tool into

 @param lockCache - Holds the lock once read

 @returns The folder that holds the installed program, which goes on `PATH`

 @throws {@link StepExitError} With the status the shell step would have ended with

 @example
 ```ts
 const folder = await installOneTool({ tool: 'chromapm', platform, binDirectory, cabinet, lockCache: new Map(), },);
 ```
 */
async function installOneTool(
  {
    tool,
    platform,
    binDirectory,
    cabinet,
    lockCache,
  }: {
    readonly tool: string;
    readonly platform: PlatformNames;
    readonly binDirectory: string;
    readonly cabinet: string;
    readonly lockCache: Map<string, unknown>;
  },
): Promise<string> {
  if (!KNOWN_TOOLS.has(tool,)) {
    sayOnStandardError(
      `::error::repo-tools-setup: unknown tool '${tool}'. The tools input takes names separated by blanks, from: ${[...KNOWN_TOOLS,].join(', ',)}.`,
    );
    throw new StepExitError(1,);
  }
  /**
   The program this tool installs, which is the name searched for on `PATH` when the runner may already have it.
   */
  const program = programOf(tool,);
  if (TOOLS_A_RUNNER_ALREADY_HAS.has(tool,) && (await programAlreadyOnPath(program,))) {
    say(`repo-tools-setup: ${program} is already on PATH, so it is not downloaded`,);
    return binDirectory;
  }
  /**
   Empty folder this tool installs into, under the runner's own temporary folder.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'tool-',
  ),);
  /**
   Where this tool stands in the workspace, when its own install holds it rather than the lock.
   */
  const workspaceTool = WORKSPACE_NPM_TOOLS.get(tool,);
  if (workspaceTool !== undefined) {
    return await installWorkspaceNpmTool({
      tool,
      source: workspaceTool,
      binDirectory,
    },);
  }
  /**
   The lock, which every other route reads.
   */
  const lock = await lockOnce(lockCache,);
  /**
   The package this tool is, when the lock names the tool an npm package rather than an archive.
   */
  const npmPackage = NPM_INSTALL_TOOLS.get(tool,);
  if (npmPackage !== undefined) {
    return await installNpmTool({
      lock,
      tool,
      npmPackage,
      work,
    },);
  }
  /**
   The crate this tool is, when the lock names the tool a `cargo-binstall` route rather than an archive.
   */
  const crate = CARGO_INSTALL_TOOLS.get(tool,);
  if (crate !== undefined) {
    return await installCargoInstallTool({
      lock,
      crate,
      platform,
      cabinet,
      work,
    },);
  }
  /**
   The words that print the version of a tool published as the program itself, or nothing for a tool in an archive.
   */
  const versionArguments = BARE_PROGRAM_TOOLS.get(tool,);
  if (versionArguments !== undefined) {
    await placeProgram({
      versionArguments,
      downloaded: await fetchTool({
        lock,
        tool,
        platform,
        work,
      },),
      binDirectory,
      program: programOf(tool,),
    },);
    return binDirectory;
  }
  await unpack({
    archive: await fetchTool({
      lock,
      tool,
      platform,
      work,
    },),
    binDirectory,
    program: programOf(tool,),
    archiveLabel: tool,
    // Zig's archive keeps `lib` beside `zig` and prints its version with the `version` subcommand rather than
    // `--version`, so its whole top folder stays together.
    ...(tool === 'zig'
      ? {
        versionArguments: ['version',],
        extractWholeFolder: true,
      }
      : {}),
    // age's archive holds `age-keygen` beside `age`, and a job that encrypts needs both.
    ...(tool === 'age' ? { extractWholeFolder: true, } : {}),
    // PowerShell's archive is flat at its root, with `pwsh` beside the DLLs and modules it loads.
    ...(tool === 'pwsh' ? { extractWholeFolder: true, } : {}),
  },);
  return binDirectory;
}

/**
 Installs every requested tool, one after another, and puts the folders their programs landed in on `PATH` through
 `GITHUB_PATH`.

 @throws {@link StepExitError} With the status the shell step would have ended with

 @example
 ```ts
 await installRepositoryTools();
 ```
 */
async function installRepositoryTools(): Promise<void> {
  /**
   The runner platform, such as `Linux-X64`.
   */
  const runnerPlatform = requiredEnvironment('RUNNER_PLATFORM',);
  /**
   Names of this platform in the lock and in archives.
   */
  const platform = PLATFORMS.get(runnerPlatform,);
  if (platform === undefined) {
    sayOnStandardError(
      `::error::repo-tools-setup: no prebuilt archive for runner ${runnerPlatform}. The tools are published for ${[...PLATFORMS.keys(),].join(' and ',)} only; run the job on one of those runners.`,
    );
    throw new StepExitError(1,);
  }
  /**
   Folder the archive tools are extracted into.
   */
  const binDirectory = join(
    requiredEnvironment('RUNNER_TEMP',),
    'repo-tools-bin',
  );
  await mkdir(
    binDirectory,
    { recursive: true, },
  );
  /**
   Cargo root the installer of a `cargo-binstall`-route tool installs into, apart from the archives' folder.
   */
  const cabinet = join(
    requiredEnvironment('RUNNER_TEMP',),
    'repo-tools-cargo',
  );
  /**
   The lock, held once read.
   */
  const lockCache = new Map<string, unknown>();
  /**
   Folders this step puts on `PATH`: the archives' folder first, then one per installer route.
   */
  const pathFolders = [binDirectory,];
  // The shell step split the input on blanks and line breaks, and a failed tool ended it before the next began.
  await requiredEnvironment('TOOLS',)
    .replaceAll(
    '\t',
    ' ',
    )
    .replaceAll(
    '\n',
    ' ',
    )
    .split(' ',)
    .filter(function isWord(word: string,) {
      return word !== '';
    },)
    .reduce(
    async function afterPrevious(
      previous: Promise<void>,
      tool: string,
    ) {
      await previous;
      /**
       The folder this tool's program landed in.
       */
      const folder = await installOneTool({
        tool,
        platform,
        binDirectory,
        cabinet,
        lockCache,
      },);
      if (!pathFolders.includes(folder,))
        pathFolders.push(folder,);
    },
    Promise.resolve(),
    );
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${pathFolders.join('\n',)}\n`,
  },);
}

//endregion The whole step

await runStep(installRepositoryTools,);
