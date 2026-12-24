/**
 The steps of `.github/actions/pants-setup` that install pnpm and then the workspace's dependencies with it.

 @module
 */

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  failWith,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  addToPath,
  registryVersion,
  RUNNER_PLATFORMS,
} from './pants-setup-values.ts';

//region pnpm itself

/**
 Installs pnpm with the npm of the installed Node and puts npm's global folder on `PATH`.

 Reads `PNPM_VERSION` and `GITHUB_PATH`.

 @throws {@link StepExitError} With status 1 for a misspelled version or a folder npm cannot name, or with the status of the
   failing `npm` or `pnpm`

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
  await runProgramOrEnd({
    file: 'npm',
    args: [
      'install',
      '--global',
      `pnpm@${version}`,
    ],
    cwd: process.cwd(),
  },);
  /**
   What npm answers for its global folder.
   */
  const prefix = await runProgram({
    file: 'npm',
    args: [
      'prefix',
      '--global',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (prefix.status !== 0)
    throw new StepExitError(prefix.status,);
  await runProgramOrEnd({
    file: 'pnpm',
    args: ['--version',],
    cwd: process.cwd(),
  },);
  await addToPath([withoutTrailingLineBreaks(prefix.stdout,),],);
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
  const runnerPlatform = requiredEnvironment('RUNNER_PLATFORM',);
  if ((choice !== 'all') && (choice !== 'runner'))
    failWith({
      message: `::error::pants-setup: native-binaries is all or runner, not ${choice}`,
      status: 1,
    },);
  /**
   Flags of this runner.
   */
  const flags = choice === 'all' ? [] : RUNNER_PLATFORMS.get(runnerPlatform,)
    ?.nativeFlags;
  if (flags === undefined)
    failWith({
      message: `::error::pants-setup: no native-binaries mapping for ${runnerPlatform}`,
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
