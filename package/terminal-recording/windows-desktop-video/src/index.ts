/**
 Library entry for the Windows desktop video tool.
 */

export {
  main,
  USAGE,
  type MainOptions,
  type TextWriter,
} from './cli.ts';
export {
  createRealEnvironment,
} from './environment.ts';
export {
  ScenarioError,
  WindowsDesktopVideoError,
} from './errors.ts';
export {
  isNamedKey,
  NAMED_KEYS,
  namedKeyOf,
  SENDKEY_HOLD_MS,
  typeKeyOf,
} from './keys.ts';
export {
  concatListText,
} from './frames.ts';
export {
  prepareTerminal,
} from './prepare-terminal.ts';
export {
  recordScenarioToVideo,
} from './recording.ts';
export {
  GUEST_IMAGE,
  GUEST_MEMORY_GIB,
  GUEST_NAME_PREFIX,
  GUEST_VCPUS,
  type CapturedFrame,
  type GuestCommandResult,
  type RecordedVideo,
  type RecordScenarioOptions,
  type RecordingEnvironment,
} from './recording-types.ts';
export {
  DEFAULT_ENTER_PAUSE_MS,
  DEFAULT_STABLE_SCREEN_MS,
  DEFAULT_TYPE_INTERVAL_MS,
  DEFAULT_WAIT_TIMEOUT_MS,
  type Scenario,
  type ScenarioPushFile,
  type ScenarioStep,
} from './scenario.ts';
export {
  isRecord,
  validateScenario,
} from './scenario-validation.ts';
export {
  checkScenarioSentences,
  describeSentenceCheck,
  discoverScenarioPaths,
  isTestFileName,
  loadScenarioFile,
  resolveSourceFolder,
  scenarioFolderOf,
  SCENARIO_SUFFIX,
  sourceTextOfFolder,
  stemOf,
  VIDEO_SUFFIX,
  videoPathOfScenario,
  type SentenceCheck,
} from './source-check.ts';
