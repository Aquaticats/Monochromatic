/**
 Built testing seam for task utility implementation helpers.
 
 This sub-entry exists only so package tests exercise bundled code. Every
 re-exported declaration is internal and carries no compatibility promise.
 
 @module
 */

export { executeWithCollapsedOutput, } from './depends-exec.ts';
export {
  FOLLOWED_REPOSITORIES,
  newestCommitOf,
  RUST_CATALOG_PATH,
  updateCatalogBranchRevisions,
} from './update-catalog-branch-revisions.ts';
export {
  firstGlobMetaIndex,
} from './depends-resolve-glob.ts';
export {
  augmentOxlintOutput,
  extractRuleName,
  formatGuidanceLine,
  isHelpLine,
  NO_RULE,
  stripAnsi,
} from './oxlint-augment.ts';
export {
  detectNativeAnalysisCrash,
  NO_NATIVE_ANALYSIS_CRASH,
  type NativeAnalysisCrash,
} from './oxlint-analysis-crash.ts';
export { filesWithoutSemanticEvidence, } from './oxlint-semantic-evidence-loss.ts';
export {
  fixUntilStable,
  MAX_AUTOFIX_PASSES,
  normalizeForConvergence,
  type OxlintRunResult,
} from './oxlint-fix-loop.ts';
export { RULE_GUIDANCE, } from './oxlint-guidance.ts';
export {
  pinTypeAwareBackend,
  TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE,
} from './oxlint-type-aware-backend-path.ts';
export {
  ensurePlaywrightImage,
  PLAYWRIGHT_IMAGE_PLATFORM,
  PLAYWRIGHT_LOCAL_IMAGE,
  PLAYWRIGHT_REGISTRY_IMAGE,
  PLAYWRIGHT_TAG_LENGTH,
  PlaywrightImageError,
  type PlaywrightImageSource,
  type Podman,
  type PodmanResult,
  playwrightImageTag,
} from './playwright-image-logic.ts';
export {
  type CycleManifestLookup,
  type CyclePackageManifest,
  filterPnpmOutput,
  isAllowedCycleWarning,
} from './pnpm-output-filter.ts';
export {
  atTypesNameOfPackage,
  importedSpecifiers,
  packageNameOfSpecifier,
  type SourceImport,
} from './import-specifiers-in-source.ts';
export {
  type DependencySpecifiers,
  type PackageFileSet,
  type PackageManifest,
  trackedPackageFileSets,
  trackedRepositoryFiles,
} from './repository-package-files.ts';
export {
  processIdsWithCmdline,
  type ProcessTableReads,
} from './process-ids-by-cmdline.ts';
export { buildTsrsArgs, } from './tsrs-args.ts';
export {
  type CapturedSubprocessFailure,
  UnjudgedAnalysisError,
  isCapturedSubprocessFailure,
  ToolKilledBySignalError,
  ToolNotStartedError,
} from './tool-failure.ts';
export {
  filterTsrsOutput,
  isContinuationLine,
  isDiagnosticLine,
  isNodeModulesDiagnostic,
} from './tsrs-output-filter.ts';
export {
  PLAYWRIGHT_BASE_IMAGE_PREFIX,
  PLAYWRIGHT_IMAGE_TAG_SUFFIX,
  type PlaywrightImagePin,
  playwrightDockerfileWithImagePin,
  playwrightImagePinFromDockerfile,
  playwrightBaseImageTag,
  playwrightVersionFromPnpmLock,
  PNPM_LOCK_PATH,
} from './playwright-dockerfile-image-pin.ts';
export {
  type PlaywrightImagePinWrite,
  writePlaywrightImagePinFromLock,
} from './playwright-dockerfile-image-pin-write.ts';
export {
  type FetchLike,
  type PlaywrightImageLookup,
  PLAYWRIGHT_REGISTRY_URL,
  REGISTRY_REQUEST_TIMEOUT_MS,
  resolvePlaywrightImageDigest,
} from './playwright-image-registry-digest.ts';
export {
  pnpmReleaseFromLock,
  type WindowsPnpmChecksumWrite,
  windowsPnpmChecksumFileText,
  windowsPnpmChecksumFromText,
  writeWindowsPnpmChecksumFromLock,
} from './windows-pnpm-checksum.ts';
export {
  PNPM_WINDOWS_ARCHIVE_NAME,
  publishedPnpmWindowsSha256,
  type WindowsPnpmArchiveChecksum,
  type WindowsPnpmChecksumFetch,
  WINDOWS_PNPM_CHECKSUM_PATH,
  WINDOWS_PNPM_CHECKSUM_REQUEST_TIMEOUT_MS,
} from './windows-pnpm-release-digest.ts';

export { availableProcessors, } from './processor-allowance.ts';
export {
  NO_REFUSAL,
  pantsCommandRefusalOf,
  REFUSAL_EXIT_CODE,
  RUN_ONLY_TARGET_KINDS,
} from './pants-goal-refusal.ts';
export {
  GUARD_STARTS_VARIABLE,
  MOST_GUARD_STARTS_IN_ONE_CHAIN,
} from './pants-program-on-search-path.ts';
export {
  NO_TARGET_KIND,
  pantsTargetKindOfAddress,
  targetKindInBuildText,
  targetsDeclaredInBuildText,
} from './pants-target-kind-of-build.ts';
export {
  type BackendUsability,
  defaultImageBackendProbe,
  executableOnPath,
  IMAGE_KEEPING_BACKENDS,
  type ImageBackendProbe,
  imageBackendUsability,
  type ImageKeepingBackend,
  KVM_DEVICE_PATH,
} from './daily-update-image-backends.ts';
export {
  IMAGE_UPDATE_PASSED_ENVIRONMENT_KEYS,
  IMAGE_UPDATE_START_TIMEOUT_MS,
  IMAGE_UPDATE_UNIT_PREFIX,
  IMAGE_UPDATE_UNIT_RUNTIME_MAX_SEC,
  imageUpdateSetenvWords,
  imageUpdateUnitCommand,
  imageUpdateUnitName,
  LOWEST_PRIORITY_OF_AN_IMAGE_UPDATE_UNIT,
  updateMvmImages,
} from './daily-update-image-updates.ts';

export {
  clearImageUpdateFailure,
  type ImageUpdateFailureRecord,
  imageUpdateFailureFile,
  imageUpdateFailureProblem,
  takeImageUpdateFailure,
} from './daily-update-image-update-failures.ts';
export * from './testing-daily-update.ts';
export * from './testing-daily-update-merge-guard.ts';
export * from './testing-daily-update-failed-steps-and-patch-holds.ts';
export {
  runCargoBinstall,
  type CargoBinstallRequest,
} from './cargo-binstall-run.ts';
