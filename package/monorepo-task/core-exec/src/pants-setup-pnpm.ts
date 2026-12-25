/**
 The steps of `.github/actions/pants-setup` that install pnpm and then the workspace's dependencies with it.

 @module
 */

import {
  link,
  mkdir,
  rm,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  annotationDataOf,
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  type ArchiveSource,
  fetchFile,
  lockedArchives,
  requireSha256,
} from './pants-setup-download.ts';
import {
  addToPath,
  oneFolder,
  registryVersion,
  RUNNER_PLATFORMS,
  runnerPlatform,
} from './pants-setup-values.ts';

//region pnpm itself

/**
 The commands npm installs for pnpm. They are one binary that reads the name it was started by: `pnpx` and `pnx` run
 `pnpm dlx`. So each name is a hard link to the binary, and a link to another name would act as `pnpm`.
 */
const PNPM_NAMES = [
  'pnpm',
  'pn',
  'pnpx',
  'pnx',
] as const;

/**
 The folder npm installs global packages into, which this step puts on `PATH` as the shell step did.

 @returns The folder

 @throws {@link StepExitError} With npm's status, or with status 1 when npm names no folder

 @example
 ```ts
 const prefix = await npmGlobalFolder();
 ```
 */
async function npmGlobalFolder(): Promise<string> {
  /**
   What npm answers.
   */
  const answer = await runProgram({
    file: 'npm',
    args: [
      'prefix',
      '--global',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (answer.status !== 0)
    throw new StepExitError(answer.status,);
  return oneFolder(withoutTrailingLineBreaks(answer.stdout,),);
}

/**
 Unpacks the locked archive and puts pnpm's commands where npm would have put them, in the global folder's `bin`. The
 archive holds the binary npm's platform package holds, beside the `dist` folder the binary reads.

 @param source - Archive the lock records

 @param version - Version installed

 @param globalFolder - npm's global folder

 @throws {@link StepExitError} With status 1 for a wrong checksum, or with the status of the failing download or `tar`

 @example
 ```ts
 await installFromArchive({ source, version, globalFolder, },);
 ```
 */
async function installFromArchive(
  {
    source,
    version,
    globalFolder,
  }: {
    readonly source: ArchiveSource;
    readonly version: string;
    readonly globalFolder: string;
  },
): Promise<void> {
  /**
   Where the download and the unpacked archive go.
   */
  const temporary = requiredEnvironment('RUNNER_TEMP',);
  /**
   Where the archive lands.
   */
  const archive = join(
    temporary,
    `pnpm-${version}.tar.gz`,
  );
  await fetchFile({
    url: source.url,
    output: archive,
  },);
  await requireSha256({
    path: archive,
    expected: source.sha256,
    recordedBy: source.recordedBy,
  },);
  /**
   Folder the archive's contents land in.
   */
  const installed = join(
    temporary,
    `pnpm-${version}`,
  );
  // A job may run the action twice, and `link` refuses a name an earlier run left, so each run starts from nothing.
  await rm(
    installed,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    installed,
    { recursive: true, },
  );
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      installed,
    ],
    cwd: process.cwd(),
  },);
  /**
   Where the commands are searched for.
   */
  const commands = join(
    globalFolder,
    'bin',
  );
  await mkdir(
    commands,
    { recursive: true, },
  );
  await Promise.all(PNPM_NAMES.map(async function provide(name: string,) {
    /**
     The command's own file beside the binary, which the binary reads its name from.
     */
    const own = join(
      installed,
      name,
    );
    if (name !== 'pnpm') {
      await link(
        join(
          installed,
          'pnpm',
        ),
        own,
      );
    }
    /**
     The entry on `PATH`.
     */
    const command = join(
      commands,
      name,
    );
    // npm replaces an earlier global install of the same command, so this does too.
    await rm(
      command,
      { force: true, },
    );
    await symlink(
      own,
      command,
    );
  },),);
}

/**
 Installs a version from the npm registry, with the npm of the installed Node.

 @param version - Version or tag to install

 @throws {@link StepExitError} With npm's status

 @example
 ```ts
 await installFromRegistry('12.30.1',);
 ```
 */
async function installFromRegistry(version: string,): Promise<void> {
  await runProgramOrEnd({
    file: 'npm',
    args: [
      'install',
      '--global',
      `pnpm@${version}`,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Installs pnpm and puts npm's global folder on `PATH`.

 On Linux and macOS the pinned version is the archive `chromapm.lock.json` records. The lock records no Windows archive of
 pnpm, and none of a version the `pnpm-version` input names beside the pinned one: npm installs those from its registry,
 whose integrity value it checks itself.

 Reads `PNPM_VERSION`, `RUNNER_PLATFORM`, `RUNNER_TEMP` and `GITHUB_PATH`.

 @throws {@link StepExitError} With status 1 for a misspelled version, a wrong checksum or a folder npm cannot name, or with
   the status of the failing download, `tar`, `npm` or `pnpm`

 @example
 ```ts
 await installPnpm();
 ```
 */
export async function installPnpm(): Promise<void> {
  /**
   Version to install.
   */
  const version = registryVersion(requiredEnvironment('PNPM_VERSION',),);
  /**
   The lock's answer, when it has one.
   */
  const [locked,] = await lockedArchives({
    tool: 'pnpm',
    version,
    platform: runnerPlatform(requiredEnvironment('RUNNER_PLATFORM',),),
  },);
  /**
   Where npm installs, and where the commands go either way.
   */
  const globalFolder = await npmGlobalFolder();
  await (locked === undefined
    ? installFromRegistry(version,)
    : installFromArchive({
      source: locked,
      version,
      globalFolder,
    },));
  await runProgramOrEnd({
    file: 'pnpm',
    args: ['--version',],
    cwd: process.cwd(),
  },);
  await addToPath([globalFolder,],);
}

//endregion pnpm itself

//region The workspace's dependencies

/**
 The flags that limit an install to this runner's native binaries, when the `native-binaries` input asks for that.

 Reads `NATIVE_BINARIES` and `RUNNER_PLATFORM`.

 @returns The flags, none for `all`

 @throws {@link StepExitError} With status 1 when the input is neither `all` nor `runner`, or the runner has no flags

 @example
 ```ts
 const flags = nativeFlags();
 ```
 */
function nativeFlags(): readonly string[] {
  /**
   Value of the input.
   */
  const choice = requiredEnvironment('NATIVE_BINARIES',);
  /**
   The runner platform, such as `Linux-X64`.
   */
  const runner = requiredEnvironment('RUNNER_PLATFORM',);
  if ((choice !== 'all') && (choice !== 'runner'))
    failWith({
      message: `::error::pants-setup: native-binaries is all or runner, not ${annotationDataOf({ text: choice, },)}`,
      status: 1,
    },);
  /**
   Flags of this runner.
   */
  const flags = choice === 'all' ? [] : RUNNER_PLATFORMS.get(runner,)
    ?.nativeFlags;
  if (flags === undefined)
    failWith({
      message: `::error::pants-setup: no native-binaries mapping for ${runner}`,
      status: 1,
    },);
  say(`pants-setup: native binaries ${choice} ${flags.join(' ',)}`,);
  return flags;
}

/**
 Installs from the lockfile, the whole workspace or the part the selectors name.

 @param selectors - `pnpm --filter` selectors, none for the whole workspace

 @throws {@link StepExitError} With pnpm's status

 @example
 ```ts
 await installFromLockfile([],);
 ```
 */
async function installFromLockfile(selectors: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'pnpm',
    args: [
      'install',
      '--frozen-lockfile',
      ...selectors.flatMap(function asFilter(selector: string,) {
        return [
          '--filter',
          selector,
        ];
      },),
      ...nativeFlags(),
    ],
    cwd: process.cwd(),
  },);
}

/**
 Installs the whole workspace.

 @throws {@link StepExitError} With status 1 for a wrong `native-binaries` input, or with pnpm's status

 @example
 ```ts
 await installWorkspace();
 ```
 */
export async function installWorkspace(): Promise<void> {
  await installFromLockfile([],);
}

/**
 Installs the part of the workspace `INSTALL_FILTER` names, its selectors separated by spaces.

 @throws {@link StepExitError} With status 1 for a selector holding a tab or a line break, or a wrong `native-binaries`
   input, or with pnpm's status

 @example
 ```ts
 await installFilteredPart();
 ```
 */
export async function installFilteredPart(): Promise<void> {
  /**
   The selectors of the input.
   */
  const selectors = requiredEnvironment('INSTALL_FILTER',)
    .split(' ',)
    .filter(function isWord(word: string,) {
      return word !== '';
    },);
  // On Windows the selectors pass through `cmd.exe`, which ends a command at a line break.
  if (selectors.some(function breaks(selector: string,) {
    return selector.includes('\n',) || selector.includes('\r',)
      || selector.includes('\t',);
  },))
    failWith({
      message: '::error::pants-setup: install-filter holds a tab or a line break. Write its selectors on one line, separated by spaces.',
      status: 1,
    },);
  await installFromLockfile(selectors,);
}

//endregion The workspace's dependencies
