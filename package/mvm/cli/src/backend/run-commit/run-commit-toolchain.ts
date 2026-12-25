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

import {
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_RUSTUP_HOME,
} from '../../dev-tools-recipe-paths.ts';
import { devToolsRecipeOf, } from '../../dev-tools-recipe.ts';
import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import {
  cargoShadowReadyLinesOf,
} from '../../dev-tools-recipe-cargo-shadow.ts';
import {
  androidSdkInstallLinesOf,
  quotedWord,
  RUN_COMMIT_MARKER_DIRECTORY,
} from './run-commit-android-toolchain.ts';
import type { ToolchainPins, } from './toolchain-pins.ts';

export { RUN_COMMIT_TOOLCHAIN_ROOT, } from './run-commit-android-toolchain.ts';

//region Constants

/**
 Marker recording which workspace lock the template's dependencies were installed for.
 */
const WORKSPACE_MARKER = `${RUN_COMMIT_MARKER_DIRECTORY}/prepared-workspace`;

/**
 Delimiter of the downloaded recipe script's here-document, which no recipe line
 can contain.
 */
const RECIPE_HEREDOC_END = 'MVM_DEV_TOOLS_RECIPE_END';

/**
 Path the recipe script is written to inside the guest before it runs.
 */
const RECIPE_SCRIPT_PATH = '/root/mvm-dev-tools-recipe.sh';

//endregion Constants

//region Helpers

/**
 The lines that install the workspace dependencies when the workspace lock
 differs from the one the template last installed.

 @returns the shell lines

 @example
 ```ts
 workspaceLinesOf();
 ```
 */
function workspaceLinesOf(): readonly string[] {
  return [
    'workspace_digest=$(sha256sum pnpm-lock.yaml | cut --delimiter=\' \' --fields=1)',
    `if test "$(cat ${WORKSPACE_MARKER} 2>/dev/null || true)" != "$workspace_digest" || ! test -d node_modules/.pnpm; then`,
    '  echo "mvm run-commit: installing workspace dependencies"',
    '  pnpm install --frozen-lockfile --os=linux --cpu=x64 --libc=glibc',
    `  mkdir --parents ${RUN_COMMIT_MARKER_DIRECTORY}`,
    `  printf '%s\\n' "$workspace_digest" > ${WORKSPACE_MARKER}`,
    'fi',
  ];
}

//endregion Helpers

//region Script

/**
 The environment and preparation lines embedded before a `run-commit` command.

 @param androidDigest - digest of the Android SDK and JDK pins

 @param needsAndroidSdk - whether the Android SDK and JDK must be installed

 @param needsWorkspace - whether the workspace dependencies must be installed

 @param pins - releases and digests to install

 @param root - folder holding the repository's `chromapm.lock.json`

 @returns the shell lines, in order

 @example
 ```ts
 const lines = await runCommitPreparationScriptOf({ androidDigest: 'a'.repeat(32), needsAndroidSdk: true, needsWorkspace: true, pins, root });
 ```
 */
export async function runCommitPreparationScriptOf({
  androidDigest = '',
  needsAndroidSdk = false,
  needsWorkspace,
  pins,
  root,
}: {
  readonly androidDigest?: string;
  readonly needsAndroidSdk?: boolean;
  readonly needsWorkspace: boolean;
  readonly pins: ToolchainPins;
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   The one recipe every image and run-commit machine installs its tools from.
   */
  const recipe = await devToolsRecipeOf({ root, },);
  return [
    'export HOME=/root',
    'export CARGO_HOME=/root/.cargo',
    `export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}`,
    // A machine that lives for one job keeps no shared Cargo build cache and takes no private Cargo namespace.
    'unset CARGO_SHADOW_PRIVATE_CARGO_STATE',
    'export CARGO_BUILD_BUILD_DIR=target',
    `export PATH=${DEV_TOOLS_CARGO_SHADOW_BIN_DIR}:/usr/local/sbin:/usr/local/bin:/opt/mvm-dev-tools/bin:/root/.local/bin:${RUN_COMMIT_REPOSITORY_DIR}/node_modules/.bin:/usr/bin:/sbin:/bin`,
    `echo ${quotedWord(`mvm run-commit: preparing dev tools from ${DEV_TOOLS_MANIFEST_PATH}${recipe.digest}`,)}`,
    `cat > ${RECIPE_SCRIPT_PATH} <<'${RECIPE_HEREDOC_END}'`,
    ...recipe.script
      .trimEnd()
      .split('\n',),
    RECIPE_HEREDOC_END,
    `sh ${RECIPE_SCRIPT_PATH}`,
    `rm --force ${RECIPE_SCRIPT_PATH}`,
    ...cargoShadowReadyLinesOf(),
    ...(needsAndroidSdk
      ? await androidSdkInstallLinesOf({
        androidDigest,
        pins,
      },)
      : []),
    ...(needsWorkspace ? workspaceLinesOf() : []),
  ];
}

//endregion Script
