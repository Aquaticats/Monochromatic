# `@monochromatic-dev/pants-task-invocation-core`

Builds the Pants invocation for one task line the push checks or a workflow step names,
and reads which kind of Pants target a committed `BUILD` file declares under a target name.

A task reference keeps the colon-separated task name its `BUILD` target declares,
while Pants target names replace each colon with a dot.
A `run_shell_command` target takes forwarded words after `pants run <target> --`;
an `adhoc_tool` target has a static argument list,
so its forwarded flags become the `usage_*` environment variables the generated task reads.

The source imports only `node:` modules,
so `package/monorepo-task/core-exec` programs that run in a job before any dependency is installed
load it from source by path.

## Exports

Import the TypeScript source with the `/ts` subpath,
such as `@monochromatic-dev/pants-task-invocation-core/ts`.
- `PANTS_PROGRAM`,
  `pantsTargetAddressOf`,
  `pantsTargetKindOf`,
  `pantsExportCodegenArgsOf`,
  `pantsExportCodegenArgsOfTasks`,
  `pantsTaskInvocationOf`,
  `pantsCommandLineOf`,
  `pantsForwardedEnvironmentOf`,
  `taskReferenceOfPantsAddress` and `NOT_A_TASK_REFERENCE`:
  turn task references into Pants addresses,
  arguments,
  environment additions and command lines.
- `NO_TARGET_KIND`,
  `PANTS_CONFIG_FILE`,
  `repositoryRootOf`,
  `targetsDeclaredInBuildText`,
  `targetKindInBuildText`,
  `pantsTargetKindOfAddress`
  and `DeclaredTarget`:
  read the target kinds a committed `BUILD` file declares.

## Verification

`pants --no-pantsd export-codegen //package/pants-task-invocation/core:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/pants-task-invocation/core:lint` runs the package's lint checks.
