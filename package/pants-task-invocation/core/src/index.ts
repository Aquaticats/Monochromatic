/**
 Builds the Pants invocation for one task line the push checks or a workflow step names, and reads which kind of Pants
 target a committed BUILD file declares under a target name.

 Imports only `node:` modules and sibling files that do, because a push-check or step program runs right after checkout,
 before any dependency is installed, with the Node the runner provides.

 @module
 */

export {
  NOT_A_TASK_REFERENCE,
  PANTS_PROGRAM,
  pantsCommandLineOf,
  pantsExportCodegenArgsOf,
  pantsExportCodegenArgsOfTasks,
  pantsForwardedEnvironmentOf,
  pantsTargetAddressOf,
  pantsTargetKindOf,
  pantsTaskInvocationOf,
  taskReferenceOfPantsAddress,
} from './pants-task-invocation.ts';
export {
  NO_TARGET_KIND,
  PANTS_CONFIG_FILE,
  pantsTargetKindOfAddress,
  repositoryRootOf,
  targetKindInBuildText,
  targetsDeclaredInBuildText,
  type DeclaredTarget,
} from './pants-target-kind-of-build.ts';
