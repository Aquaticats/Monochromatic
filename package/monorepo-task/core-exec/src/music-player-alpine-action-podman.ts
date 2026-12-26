/**
 The podman argument and command helpers shared by the Alpine action's build and smoke step programs.

 @module
 */

import {
  requiredEnvironment,
  runProgramOrEnd,
} from './github-actions-step-support.ts';
import { wordsOf, } from './music-player-release-action-support.ts';

/**
 Where the containers that build a crate see the repository's `package/` folder. The desktop app and the nested compositor
 name other crates by relative path, some in other packages, so the whole folder is mounted with the repository's own
 layout and a new dependency needs no change here.
 */
const PACKAGE_FOLDER_IN_CONTAINER = '/package';

/**
 Where those containers see the desktop app's crate.
 */
export const DESKTOP_APP_IN_CONTAINER: string = `${PACKAGE_FOLDER_IN_CONTAINER}/music-player/desktop-app`;

/**
 Where the container that builds the nested compositor sees its crate.
 */
export const NESTED_COMPOSITOR_IN_CONTAINER: string = `${PACKAGE_FOLDER_IN_CONTAINER}/nested-wayland-session/cli`;

/**
 The `--volume` words that give a container the repository's `package/` folder, read-only.

 @param workspace - The checked-out repository root

 @returns The words to put among the arguments of `podman run`

 @example
 ```ts
 const args = ['run', ...packageFolderVolume('/checkout',), 'image',];
 ```
 */
export function packageFolderVolume(workspace: string,): readonly string[] {
  return [
    '--volume',
    `${workspace}/package:${PACKAGE_FOLDER_IN_CONTAINER}:ro`,
  ];
}

/**
 Reads the build bounds and extra options every Alpine container command uses.

 @returns The memory, CPU count and extra option words

 @example
 ```ts
 const bounds = boundsOf();
 ```
 */
export function boundsOf(): {
  readonly memory: string;
  readonly cpus: string;
  readonly extra: readonly string[];
} {
  return {
    memory: requiredEnvironment('BUILD_MEMORY',),
    cpus: requiredEnvironment('BUILD_CPUS',),
    extra: wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
  };
}

/**
 Runs one podman command and ends the step with its status when it fails.

 @param args - Arguments after `podman`

 @throws {@link StepExitError} With podman's status

 @example
 ```ts
 await podmanOrEnd(['--version',],);
 ```
 */
export async function podmanOrEnd(args: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'podman',
    args,
    cwd: process.cwd(),
  },);
}
