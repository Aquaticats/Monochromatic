/**
 The guest preparation `mvm run-commit` embeds before the caller's command: the
 shared dev-tools recipe, the Android SDK and JDK a command needs, and the
 workspace's dependency install.

 The shared recipe is the one `devToolsRecipeOf` builds for every image, so a
 run-commit machine and a baked image install the same releases the same way.
 Android stays outside the image because of its size and keeps its own marker
 under `/root/.mvm`.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_RUSTUP_HOME,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import { devToolsRecipeOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import {
  cargoShadowReadyLinesOf,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-cargo-shadow.ts';
import {
  androidSdkInstallLinesOf,
} from './run-commit-android-toolchain.ts';
import type { ToolchainPins, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/toolchain-pins.ts';
import type { DevToolsArchitecture, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';

export { RUN_COMMIT_TOOLCHAIN_ROOT, } from './run-commit-android-toolchain.ts';

//region Constants

/**
 Delimiter of the downloaded recipe script's here-document, which no recipe line
 can contain.
 */
const RECIPE_HEREDOC_END = 'MVM_DEV_TOOLS_RECIPE_END';

//endregion Constants

//region Helpers

/**
 The lines that install the workspace dependencies when the workspace lock
 differs from the one the template last installed.

 @param home - home folder holding the workspace marker

 @returns the shell lines

 @example
 ```ts
 workspaceLinesOf('/root');
 ```
 */
function workspaceLinesOf({
  architecture = 'x64',
  home,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly home: string;
},): readonly string[] {
  /**
   Marker inside the home holding the workspace lock the template was installed for.
   */
  const workspaceMarker = `${home}/.mvm/prepared-workspace`;
  /**
   pnpm processor word for the machine's architecture.
   */
  const pnpmCpu = architecture === 'arm64' ? 'arm64' : 'x64';
  return [
    'workspace_digest=$(sha256sum pnpm-lock.yaml | cut --delimiter=\' \' --fields=1)',
    `if test "$(cat ${workspaceMarker} 2>/dev/null || true)" != "$workspace_digest" || ! test -d node_modules/.pnpm; then`,
    '  echo "mvm run-commit: installing workspace dependencies"',
    `  pnpm install --frozen-lockfile --os=linux --cpu=${pnpmCpu} --libc=glibc`,
    `  mkdir --parents ${home}/.mvm`,
    `  printf '%s\\n' "$workspace_digest" > ${workspaceMarker}`,
    'fi',
  ];
}

//endregion Helpers

//region Script

/**
 The environment and preparation lines embedded before a `run-commit` command.

 @param androidDigest - digest of the Android SDK and JDK pins

 @param needsAndroidSdk - whether the Android SDK and JDK must be installed

 @param needsPinnedTools - whether the command asked for the repository's pinned tools, so every locked tool is installed and our Git program stands first on PATH

 @param needsWorkspace - whether the workspace dependencies must be installed

 @param pins - releases and digests to install

 @param root - folder holding the repository's `chromapm.lock.json`

 @param home - home folder the preparation gives the command, `/root` when omitted

 @returns the shell lines, in order

 @example
 ```ts
 const lines = await runCommitPreparationScriptOf({ androidDigest: 'a'.repeat(32), needsAndroidSdk: true, needsWorkspace: true, pins, root });
 ```
 */
export async function runCommitPreparationScriptOf({
  androidDigest = '',
  architecture = 'x64',
  javaDigest = androidDigest,
  needsAndroidSdk = false,
  needsDesktop = false,
  needsJava = false,
  needsQmlRuntime = false,
  needsWindowsTarget = false,
  needsPinnedTools = false,
  needsWorkspace,
  pins,
  root,
  home = '/root',
}: {
  readonly androidDigest?: string;
  readonly architecture?: DevToolsArchitecture;
  readonly javaDigest?: string;
  readonly needsAndroidSdk?: boolean;
  readonly needsDesktop?: boolean;
  readonly needsJava?: boolean;
  readonly needsQmlRuntime?: boolean;
  readonly needsWindowsTarget?: boolean;
  readonly needsPinnedTools?: boolean;
  readonly needsWorkspace: boolean;
  readonly pins: ToolchainPins;
  readonly root: string;
  readonly home?: string;
},): Promise<readonly string[]> {
  /**
   The one recipe every image and run-commit machine installs its tools from.
   */
  const recipe = await devToolsRecipeOf({
    architecture,
    needs: [
      ...((needsDesktop) ? ['desktop',] as const : []),
      ...((needsPinnedTools) ? ['pinned-tools',] as const : []),
      ...((needsQmlRuntime) ? ['qml',] as const : []),
      ...((needsWindowsTarget) ? ['windows-target',] as const : []),
    ],
    root,
  },);
  /**
   Path the recipe script is written to inside the guest before it runs.
   */
  const recipeScriptPath = `${home}/mvm-dev-tools-recipe.sh`;
  return [
    `export HOME=${shellQuote(home,)}`,
    `export CARGO_HOME=${shellQuote(`${home}/.cargo`,)}`,
    `export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}`,
    // A machine that lives for one job keeps no shared Cargo build cache and takes no private Cargo namespace.
    'unset CARGO_SHADOW_PRIVATE_CARGO_STATE',
    'export CARGO_BUILD_BUILD_DIR=target',
    `export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:/usr/local/sbin:/usr/local/bin:/opt/mvm-dev-tools/bin:${shellQuote(`${home}/.local/bin`,)}:${shellQuote(`${RUN_COMMIT_REPOSITORY_DIR}/node_modules/.bin`,)}:/usr/bin:/sbin:/bin`,
    `echo ${shellQuote(`mvm run-commit: preparing dev tools from ${DEV_TOOLS_MANIFEST_PATH}${recipe.digest}`,)}`,
    `cat > ${recipeScriptPath} <<'${RECIPE_HEREDOC_END}'`,
    ...recipe.script
      .trimEnd()
      .split('\n',),
    RECIPE_HEREDOC_END,
    // A preparation without an image installs the released cargo-shadow and compiles none from main.
    `MVM_DEV_TOOLS_PREPARATION=1 sh ${recipeScriptPath}`,
    `rm --force ${recipeScriptPath}`,
    ...cargoShadowReadyLinesOf(),
    ...((needsAndroidSdk || needsJava)
      ? await androidSdkInstallLinesOf({
        androidDigest,
        home,
        javaDigest,
        javaOnly: !needsAndroidSdk,
        pins,
      },)
      : []),
    ...(needsWorkspace
      ? workspaceLinesOf({
        architecture,
        home,
      },)
      : []),
    ...(needsPinnedTools
      ? [`export PATH=${shellQuote(DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR,)}:$PATH`,]
      : []),
  ];
}

//endregion Script
