/**
 Passes on the exports of `@monochromatic-dev/pants-task-invocation-core`.

 The files of `core-exec` that use the Pants task invocation helper import this file under its old name. The helper lives
 in a package of its own so that a change to it starts only the tests of the part that uses it. Programs of `core-exec`
 run in a job before any dependency is installed, so the package is imported by path rather than by its name, and the
 package's sources import only `node:` modules.

 @module
 */

export {
  NO_TARGET_KIND,
  NOT_A_TASK_REFERENCE,
  PANTS_CONFIG_FILE,
  PANTS_PROGRAM,
  pantsCommandLineOf,
  pantsExportCodegenArgsOf,
  pantsExportCodegenArgsOfTasks,
  pantsForwardedEnvironmentOf,
  pantsTargetAddressOf,
  pantsTargetKindOf,
  pantsTargetKindOfAddress,
  pantsTaskInvocationOf,
  repositoryRootOf,
  targetKindInBuildText,
  targetsDeclaredInBuildText,
  taskReferenceOfPantsAddress,
  type DeclaredTarget,
} from '../../../pants-task-invocation/core/src/index.ts';
