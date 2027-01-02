/**
 The dev-tools recipe, its pins, its marker path and its image choices, exposed
 for built-artifact verification and for the backends that bake it.

 @module
 */

export {
  claimDevToolsTemplateBake,
  devToolsTemplateBakeLockPath,
  type DevToolsTemplateBakeLockHolder,
  waitForDevToolsTemplateBake,
} from './dev-tools-template-bake-lock.ts';
export {
  DEV_TOOLS_LOCK_ROOT_ENV,
  DEV_TOOLS_SYSTEM_ENV,
  devToolsImageChoiceOf,
  devToolsLockRoot,
  devToolsSystemOf,
  isDevToolsImage,
  NO_LOCK_PLAIN_CACHYOS_TEMPLATE_NOTE,
  NO_LOCK_PLAIN_TEMPLATE_NOTE,
  noLockPlainTemplateNoteOf,
  PLAIN_UBUNTU_IMAGE_NAME,
  plainUbuntuSpec,
} from './dev-tools-image.ts';
export { withVirtualizationTools, } from './dev-tools-virtualization.ts';
export { ensureTemplateAt, } from './template.ts';
export {
  CARGO_SHADOW_SOURCE_FOLDERS,
  cargoShadowBuildFromMainLinesOf,
  cargoShadowInstallLinesOf,
  cargoShadowReadyLinesOf,
  cargoShadowReleaseInLock,
  cargoShadowUseMainLinesOf,
  CARGO_SHADOW_ROW,
  type CargoShadowRelease,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-cargo-shadow.ts';
export {
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_VIRTUALIZATION_PACKAGES,
  devToolsPinsOf,
  type DevToolsRecipePins,
  type DevToolsRelease,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
export {
  DEV_TOOLS_CARGO_SHADOW_BIN_DIR,
  DEV_TOOLS_CARGO_SHADOW_BINARY,
  DEV_TOOLS_CARGO_SHADOW_DIR,
  DEV_TOOLS_DOWNLOAD_PATH,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
export {
  DEV_TOOLS_ARCHITECTURES,
  DEV_TOOLS_SYSTEMS,
  type DevToolsArchitecture,
  type DevToolsSystem,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
export {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
export { machineTracesRemovalScript, } from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
export {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAM_BUILD_LOG_PATH,
  COMPILED_PROGRAM_BUILD_TIMEOUT_ENV,
  COMPILED_PROGRAM_OLDER_KEEP_MS,
  buildOnRentedMachine,
  compiledProgramBuildTimeoutMs,
  compiledBaseOfCachyosFileName,
  compiledBaseOfCachyosImage,
  compiledProgramBuildImageOf,
  compiledProgramFolderOf,
  compiledProgramKey,
  compiledProgramRecipeEntriesOf,
  compiledSystemOfBase,
  devToolsCompiledBaseOf,
  devToolsCompiledProgramInputsOf,
  ensureCompiledProgram,
  ensureDevToolsCompiledPrograms,
  pruneOlderKeysOf,
  remoteBuildScriptOf,
  type CompiledProgramBuildProvider,
  type CompiledProgramBuilder,
  type CompiledProgramName,
  type DevToolsCompiledProgram,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-programs.ts';
export { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/pacman-hooks-in-a-container.ts';
export {
  privateMaterialFindingsIn,
  type PrivateMaterialFinding,
} from './image-private-material-scan.ts';
export {
  SHELL_HISTORY_LOCATIONS,
  type ShellHistoryLocation,
  type ShellHistoryShell,
} from '@monochromatic-dev/mvm-machine-traces/ts/shell-history-locations.ts';
export {
  DEV_TOOLS_TEMPLATE_BAKE_UNIT,
  devToolsOtherRecipeLine,
  devToolsPlainFallbackLine,
  devToolsTemplateBakeUnitOf,
  startDevToolsTemplateBake,
} from './dev-tools-template-bake-start.ts';
export {
  clearDevToolsTemplateBakeFailure,
  recordDevToolsTemplateBakeFailure,
} from './dev-tools-template-bake.ts';
export {
  DEV_TOOLS_RELEASES_SIDECAR_SUFFIX,
  NO_DEV_TOOLS_RELEASES,
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  devToolsReleasesSidecarPath,
  readDevToolsReleasesFile,
  readDevToolsTemplateReleases,
  type DevToolsReleaseRows,
  writeDevToolsReleasesFile,
  writeDevToolsTemplateReleases,
} from './dev-tools-template-releases.ts';
export {
  PODMAN_DEV_TOOLS_BAKE_UNIT,
  PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT,
  podmanDevToolsBakeUnitOf,
  podmanImagePlainFallbackLine,
  startPodmanDevToolsImageBake,
} from './backend/podman/dev-tools-image-bake-start.ts';
export {
  DEV_TOOLS_BUILD_MEMORY,
  podmanDevToolsReleasesPathOf,
} from './backend/podman/dev-tools-image.ts';
export {
  podmanImageNamed,
} from './backend/podman/image-of-a-name.ts';
export { CACHYOS_IMAGE_NAME, } from './cachyos-image-name.ts';
export { PLAIN_CACHYOS_IMAGE_NAME, } from './plain-cachyos-image-name.ts';
export {
  LOWEST_CPU_SHARES,
  LOWEST_PRIORITY_OF_A_BAKE_UNIT,
} from './priority-of-an-image-bake.ts';
export {
  imageBakeUnitCouldNotStartLine,
  imageBakeUnitRefusalReason,
  type ImageBakeUnitLimits,
  type ImageBakeUnitRefusal,
  type ImageBakeUnitStartOutcome,
  startImageBakeInItsOwnUnit,
} from './start-an-image-bake-in-its-own-unit.ts';
export {
  startWindowsDevToolsBakeUnit,
  WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC,
  type WindowsDevToolsBakeStartOutcome,
} from './windows-dev-tools-bake-start.ts';
export * from './backend/stored-cloud-images/index.ts';
export * from './backend/gcloud/exports-for-stored-image-verification.ts';
