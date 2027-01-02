/**
 The repository's dev-tools recipe: the pins it reads from the lock, the shell
 and PowerShell builders, and the recipe folder writer.

 @module
 */

export {
  cargoShadowBuildFromMainLinesOf,
  cargoShadowInstallLinesOf,
  cargoShadowReadyLinesOf,
  cargoShadowReleaseInLock,
  cargoShadowUseMainLinesOf,
  CARGO_SHADOW_ROW,
  CARGO_SHADOW_SOURCE_FOLDERS,
  type CargoShadowRelease,
} from './dev-tools-recipe-cargo-shadow.ts';
export {
  androidBuildToolsVersionOf,
  type DevToolsAndroidPins,
  androidCommandLineToolsBinOf,
  androidEnvironmentLinesOf,
  androidHomeOf,
  androidSdkRootOf,
  devToolsAndroidLinesOf,
  javaHomeOf,
} from './dev-tools-recipe-android.ts';
export {
  gitCompiledLinesOf,
} from './dev-tools-recipe-compiled-lines.ts';
export { compiledProgramBuildLinesOf, } from './dev-tools-recipe-compiled-program-build-lines.ts';
export {
  archiveInstallLinesOf,
  binaryInstallLinesOf,
  componentDigestOf,
  componentLinesOf,
} from './dev-tools-recipe-component-lines.ts';
export {
  guestAccountLinesOf,
  manifestLinesOf,
} from './dev-tools-recipe-guest-lines.ts';
export { lockComponentLinesOf, } from './dev-tools-recipe-lock-component-lines.ts';
export {
  DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES,
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_CACHYOS_QML_PACKAGES,
  DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
  DEV_TOOLS_DESKTOP_PACKAGES,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_QML_PACKAGES,
  DEV_TOOLS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
} from './dev-tools-recipe-packages.ts';
export {
  DEV_TOOLS_AGE_DIR,
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
  DEV_TOOLS_CARGO_NDK_DIR,
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_CARGO_SHADOW_BINARY,
  DEV_TOOLS_CARGO_SHADOW_DIR,
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_DYLINT_LINK_DIR,
  DEV_TOOLS_FILE_ENFORCER_DIR,
  DEV_TOOLS_GIT_LFS_PREFIX,
  DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR,
  DEV_TOOLS_GIT_POLICY_CLI_DIR,
  DEV_TOOLS_GIT_PREFIX,
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_LINTER_DIR,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_NEXTEST_DIR,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_PANTS_DIR,
  DEV_TOOLS_PNPM_DIR,
  DEV_TOOLS_PODMAN_ARCHIVE,
  DEV_TOOLS_PODMAN_DIR,
  DEV_TOOLS_PWSH_DIR,
  DEV_TOOLS_RIPGREP_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
  DEV_TOOLS_SLINT_VIEWER_DIR,
  DEV_TOOLS_SOPS_DIR,
  devToolsPodmanArchiveOf,
} from './dev-tools-recipe-paths.ts';
export {
  pinnedToolsLinesOf,
} from './dev-tools-recipe-pinned-tools-lines.ts';
export {
  devToolsPinsOf,
  type DevToolsRecipePins,
  type DevToolsRelease,
  type DevToolsReleaseVersion,
} from './dev-tools-recipe-pins.ts';
export {
  devToolsRecipeTemplateOf,
} from './dev-tools-recipe-shell-lines.ts';
export {
  DEV_TOOLS_ARCHITECTURES,
  DEV_TOOLS_SYSTEMS,
  devToolsPackageCleanLinesOf,
  devToolsPackageInstallLinesOf,
  devToolsPackagesForNeedsOf,
  devToolsPackagesOf,
  virtualizationInstallLinesOf,
  type DevToolsArchitecture,
  type DevToolsRecipeNeed,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
export {
  gitBuildLinesOf,
  gitLfsLinesOf,
  linksLinesOf,
  releaseFolderOf,
  rustLinesOf,
  systemGitCleanupLinesOf,
  systemGitPathLinesOf,
} from './dev-tools-recipe-tool-lines.ts';
export {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from './dev-tools-recipe.ts';
export {
  ORCA_ARCHIVE_SHA256,
  ORCA_ARCHIVE_URL,
  ORCA_INSTALL_PREFIX,
  ORCA_MAJOR,
  ORCA_RELEASE,
} from './orca-release.ts';
export {
  COMPILED_PROGRAM_BUILD_VERSION,
  COMPILED_PROGRAM_GUEST_DIR,
  type CompiledProgramRecipeEntries,
  type CompiledProgramRecipeEntry,
} from './compiled-program-recipe.ts';
export { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from './pacman-hooks-in-a-container.ts';
export {
  TOOLCHAIN_LOCK_FILE_NAME,
  downloadInLock,
  envValueInLock,
  LOCK_ARTIFACT_OF,
  packageNamesInLock,
  textInLock,
  walkOf,
  type DownloadedRelease,
} from './toolchain-lock-read.ts';
export {
  readToolchainPins,
  type AndroidSdkPins,
  type JavaPins,
  type ReadToolchainPins,
  type ToolchainPins,
} from './toolchain-pins.ts';
export { windowsNativeProgramFunctionLines, } from './windows-native-program-lines.ts';
export {
  WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
} from './windows-dev-tools-paths.ts';
export {
  GIT_WINDOWS_RELEASE,
  GIT_WINDOWS_SHA256,
  GIT_WINDOWS_URL,
  MINGW_WINDOWS_RELEASE,
  MINGW_WINDOWS_SHA256,
  MINGW_WINDOWS_URL,
  POWERSHELL_WINDOWS_RELEASE,
  POWERSHELL_WINDOWS_SHA256,
  POWERSHELL_WINDOWS_URL,
  RUSTUP_WINDOWS_RELEASE,
  RUSTUP_WINDOWS_SHA256,
  RUSTUP_WINDOWS_URL,
  VC_REDIST_WINDOWS_RELEASE,
  VC_REDIST_WINDOWS_SHA256,
  VC_REDIST_WINDOWS_URL,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL,
  WINDOWS_DEV_TOOLS_ROOT,
  WINDOWS_DEV_TOOLS_WORK_DIR,
  windowsDevToolsPinsOf,
  type WindowsDevToolsChecksumFileRelease,
  type WindowsDevToolsPins,
  type WindowsDevToolsRelease,
} from './windows-dev-tools-pins.ts';
export {
  doneStepLineOf,
  publishedChecksumDownloadLinesOf,
  publishedGitHubAssetDigestDownloadLinesOf,
  startStepLineOf,
  throwIfFailedLineOf,
  TOOL_FOLDER,
  toolFolderOf,
  verifiedDownloadLinesOf,
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
  zipToolLinesOf,
  zipToolWithPublishedChecksumLinesOf,
  zipToolWithPublishedGitHubAssetDigestLinesOf,
} from './windows-dev-tools-recipe-helpers.ts';
export {
  windowsDevToolsScriptTemplateOf,
  windowsDevToolsScriptTemplateWithExtraLinesOf,
} from './windows-dev-tools-recipe-lines.ts';
export {
  windowsDevToolsRecipeFor,
  windowsDevToolsRecipeOf,
  type WindowsDevToolsRecipe,
  type WindowsDevToolsRecipeBase,
} from './windows-dev-tools-recipe.ts';
export {
  recipeFilesOf,
  writeRecipe,
  type RecipeFolderFiles,
} from './write-recipe.ts';
