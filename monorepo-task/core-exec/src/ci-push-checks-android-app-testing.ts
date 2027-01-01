/**
 Built testing seam for the two checks of the Android app's job in the push checks: the app's and the Kotlin linter's.

 Like `ci-push-checks-testing.ts`, this sub-entry exists only so package tests exercise bundled code: the workflow runs the
 programs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export {
  giveTheSdkItsNdk,
  highestNdkIn,
  MACHINE_RELEASES_ADDRESS,
  ndkOfMachineList,
  newestMachineListOf,
} from './android-ndk-highest-on-github.ts';
export {
  decodedXmlText,
  xmlTagsOf,
  type XmlTag,
} from './ci-push-checks-android-app-xml.ts';
export {
  ANDROID_APP_JUNIT_FOLDER,
  ANDROID_APP_TEST_FOLDER,
  junitSuiteOf,
  junitSuitesIn,
  suiteEvidenceOf,
  testFilesIn,
  type JunitSuite,
} from './ci-push-checks-android-app-junit.ts';
export {
  ANDROID_APP_ABIS,
  cachedRustPartEvidenceOf,
  clippyEvidenceOf,
  detektEvidenceOf,
  nativeTestEvidenceOf,
  RUST_PART_CACHED_LEAD,
  typeScriptTestEvidenceOf,
} from './ci-push-checks-android-app-output-evidence.ts';
export {
  aapt2PathOf,
  ANDROID_APP_APK,
  ANDROID_APP_DEVICE_TEST_APK,
  ANDROID_APP_LINT_REPORT,
  apkEvidenceOf,
  lintReportEvidenceOf,
  type CapturedRun,
} from './ci-push-checks-android-app-file-evidence.ts';
export {
  librarySiteNoticesOf,
  REFUSED_DOWNLOAD_RECORD,
  refusedDownloadsOf,
  switchedOffLineOf,
} from './ci-push-checks-android-app-refusal.ts';
export {
  ANDROID_APP_BUILD_NATIVE_TASK,
  ANDROID_APP_RUST_BUILD_DEPENDENT_TASK,
  ANDROID_APP_RUST_CLIPPY_TASK,
  ANDROID_APP_TASKS,
  clearBefore,
  type AndroidAppTask,
} from './ci-push-checks-android-app-tasks.ts';
export {
  checkAndroidApp,
  checkTask,
  FAILING_LINE_LIMIT,
  failingLinesOf,
  refusalLineOf,
  summaryLinesOf,
  watchedRun,
  type AndroidAppResult,
  type WatchedRun,
} from './ci-push-checks-android-app-run.ts';
export {
  ANDROID_APP_COMPOSE_FROM_SLINT_TOOLS,
  ANDROID_APP_TOOLS,
  ANDROID_APP_TOOLS_OF_TASK,
  androidAppToolsOfTasks,
} from './ci-push-checks-android-app-tools.ts';
export {
  ANDROID_AVD_DEVICE,
  ANDROID_AVD_NAME,
  ANDROID_AVD_SDCARD,
  ANDROID_DEVICE_TASKS,
  DEVICE_SERIAL,
  EMULATOR_CORES,
  EMULATOR_MEMORY_MEGABYTES,
  EMULATOR_PACKAGE,
  emulatorArgumentsOf,
  instrumentedSummaryOf,
  instrumentedVerdictOf,
  SYSTEM_IMAGE_PACKAGE,
  SYSTEM_IMAGE_PATH,
} from './ci-push-checks-android-app-device-tests-logic.ts';
export { tasksOf, } from './ci-push-checks-android-app-device-tests-run.ts';
export {
  ANDROID_APP_COMPOSE_FROM_SLINT_SHARD_TASK,
  ANDROID_APP_GRADLE_FAMILIES,
  ANDROID_APP_LINTER_KOTLIN_SHARD_TASK,
  ANDROID_APP_SETUP_MILLISECONDS,
  ANDROID_APP_SHARED_GRADLE_FAMILY,
  ANDROID_APP_SHARD_TARGET_MILLISECONDS,
  androidAppMillisecondsOf,
  androidAppShardCountOf,
  androidAppShardMatrixOf,
  androidAppShardTasksOf,
} from './ci-push-checks-android-app-shards.ts';
export {
  ANDROID_APP_COMPOSE_FROM_SLINT_MILLISECONDS,
  ANDROID_APP_LINTER_KOTLIN_MILLISECONDS,
  ANDROID_APP_MILLISECONDS,
  ANDROID_APP_TASK_DEPENDENCIES,
  DEFAULT_ANDROID_APP_MILLISECONDS,
} from './ci-push-checks-android-app-times.data.ts';
export {
  GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,
  gradleBuildCacheDigestOf,
  gradleBuildCacheDirectoryOf,
  gradleBuildCacheEntryNamesFileOf,
  gradleBuildCacheEntryNamesOf,
  gradleBuildCacheFileNamesOf,
  gradleBuildCacheKeyOf,
  gradleUserHomeOf,
  readGradleBuildCacheEntryNames,
  writeGradleBuildCacheEntryNames,
  writeGradleBuildCacheLogging,
} from './ci-push-checks-android-app-gradle-build-cache-logic.ts';
export {
  trimGradleBuildCacheToUses,
  type GradleBuildCacheTrim,
} from './ci-push-checks-android-app-gradle-build-cache-trim.ts';
export {
  installAndroidAppToolchain,
  planOfTools,
} from './ci-push-checks-android-app-toolchain-logic.ts';
export {
  gradleTestsOf,
  linterKotlinReportOf,
} from './ci-push-checks-linter-kotlin-logic.ts';
export {
  ANDROID_APP_RUST_INPUTS_WORKFLOW_PATH,
  isCovered,
  rustInputPatternsOf,
  uncoveredRustInputsOf,
} from './ci-push-checks-android-app-rust-inputs.ts';
export {
  ANDROID_APP_RUST_TOOL_LOCK_ROWS,
  androidAppRustToolRowsDigestOf,
} from './ci-push-checks-android-app-rust-tool-rows.ts';
