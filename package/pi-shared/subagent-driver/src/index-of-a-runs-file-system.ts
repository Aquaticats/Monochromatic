/**
 What a run's unit is given to write, and what the launcher reads about it: the folders a unit may and may not write, the one path
 written as systemd reads it, and what a unit left in its run's folder. Re-exported from `index-of-starting-a-run.ts`, so the
 package's surface is unchanged.

 @module
 */

export {
  ACanonicalPathThatDidNotAnswerError,
  ENTRIES_A_RUN_NEVER_WRITES,
  AGitFolderThatIsNotThereError,
  CANONICAL_PATH_MILLISECONDS,
  type FileSystemOfARun,
  FolderAToolMakesCannotBeMadeError,
  type RealPathOf,
  WorktreeGoneError,
  fileSystemOfARun,
  fileSystemPropertiesOf,
  foldersAToolMakesIn,
  makeTheFoldersAToolMakesIn,
  refuseUnlessTheWorktreeIsThere,
  worktreeGoneWordsOf,
} from './file-system-of-a-run.ts';
export {
  PathThatIsNotAbsoluteError,
  pathInAUnitProperty,
} from './path-in-a-unit-property.ts';
export {
  type TheRunAUnitLeft,
  theRunAUnitLeftIn,
  theRunThatOutlivedItsWorktreeLineOf,
  theWorktreeThatWentLineIn,
} from './the-run-a-unit-left.ts';

export { workUntilTheUnitIsAsked, } from './work-until-the-unit-is-asked.ts';
export {
  pathOfARunThatCanStartContainers,
  pathWithThePodmanOfARun,
} from './podman-for-a-run.ts';
export {
  CONTAINER_LABEL_OF_A_RUN,
  type ContainerHandOver,
  type ContainerServiceRequest,
  handOverOf,
  handTheCommandToTheManager,
} from './hand-a-podman-command-to-the-manager.ts';
export {
  CONTAINER_SERVICE_LABEL,
  CONTAINER_SERVICE_SECONDS,
  KILL_MODE_OF_A_CONTAINER_SERVICE,
  type ContainerServicePropertiesRequest,
  containerCleanupCommandLineOf,
  containerServicePropertiesOf,
  systemdCommandWordOf,
} from './container-service-lifecycle.ts';
export {
  CONTAINER_CLEANUP_SECONDS,
  removeTheContainersOfARun,
  sayWhatTheEndLeavesAfterTheWait,
} from './containers-of-a-run-that-ended.ts';
export { runUnitOfAHandOver, } from './the-run-unit-of-a-hand-over.ts';
export {
  type ListedContainer,
  containersOfPodmanList,
} from './podman-lists-its-containers.ts';
export {
  type PodmanListQuery,
  type PodmanListQueryKey,
} from './the-containers-of-a-podman-command.ts';
export {
  type PodmanGuardDecision,
  refusalOfAPodmanCommandThatReachesOthers,
} from './the-containers-a-podman-command-reaches.ts';
export {
  type ProtectedContainer,
  PODMAN_GUARD_REFUSAL_EXIT_STATUS,
  refusalOfACommandPodmanCouldNotAnswer,
  refusalOfACommandThatReachesOthers,
} from './refusal-of-a-podman-command-that-reaches-the-containers-of-others.ts';
export {
  type PodmanEveryContainerCommand,
  type PodmanLifecycleCommand,
  type ReadingOfAPodmanCommand,
  readTheWordsOfAPodmanCommand,
} from './reading-the-words-of-a-podman-command.ts';
export {
  REFUSED_START_RECORD_NAME,
  recordARefusedStart,
} from './what-a-refused-start-kept.ts';

export {
  type OpenAFile,
  NotAnOrdinaryFileError,
  ORDINARY_FILE_READ_MILLISECONDS,
  ReadThatTookTooLongError,
  readOrdinaryFile,
  readOrdinaryFileWithin,
} from './read-ordinary-file.ts';
