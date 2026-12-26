# The package tests check follows the files a package imports

## Purpose

This plan covers the push check `package-tests`.
A push should test a changed package and only the packages that import a changed file,
directly or through other files,
instead of every package that depends on a changed package over any number of steps.
A test file or text change still tests its own package.
The check keeps selecting packages the import graph cannot see through declared task,
tsconfig,
built-path and
program-start edges,
and keeps the present transitive rule for a package whose imports or manifest the graph cannot trust.
The plan exists so another vendor's reviewer can inspect the change before it lands.

## Changes

- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-paths.ts`,
  `-export-map.ts`,
  `-import-resolution.ts`,
  `-import-paths-in-source.ts` and `-import-graph.ts`:
  read the file import graph of one commit.
  The graph resolves relative paths,
  workspace package names through each package's `exports` including `/ts` subpaths,
  the `imports` map,
  and `type: 'text'` imports.
  It records each file's importers and built-path readers.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-selection.ts`:
  select changed package folders,
  their file importers,
  declared task and tsconfig readers,
  built-path and program-start readers,
  declared named file reads,
  and the present rule's dependents for a package with unresolved imports,
  an unparseable file or a changed watched manifest field.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-readers.ts`:
  hold `keptRedPackagesOf` and `readersOf`,
  with the `named` choice that leaves the shared workspace-sources block out.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-check.ts`:
  pass the import graph to the selection when the plan provides one,
  and keep the present rule when it does not.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-targets.ts` and
  `ci-push-checks-package-tests-declared-inputs.ts`:
  keep each test target's named reads beside its full outside reads,
  so a dependency's workspace-sources block does not select every dependent.
- `package/monorepo-task/core-exec/src/ci-push-checks-plan-package-inputs.ts`:
  build the graph once per head commit.
  It reads the checkout from disk when the checkout matches the commit,
  and reads commit blobs in batches of `SOURCE_PATHS_PER_BATCH` paths otherwise,
  so one `git cat-file --batch` answer stays under the runner's output cap.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-testing.ts`:
  expose the new graph and selection functions to the built-artifact tests.
- `package/monorepo-task/core-exec/README.md`:
  state the narrowed rule and each graph-blind edge under "What a push selects".
- Tests beside the modules:
  `ci-push-checks-package-tests-import-graph.unit.test.ts`,
  `ci-push-checks-package-tests-import-selection.unit.test.ts` and
  `ci-push-checks-package-tests-import-guard.unit.test.ts`.

## What to inspect

- The fallback boundaries in `manifestFallbackOf`,
  `unresolvedPackages`,
  `unparseablePackages` and `unreadableManifestFolders`.
- The graph-blind edges:
  task dependency folders,
  tsconfig readers,
  built-path readers,
  programs started by path in a `BUILD` file,
  and named declared reads.
- The plan-time cost of `importGraphAt` in `ci-push-checks-plan-package-inputs.ts`,
  including the batch limit and the clean-checkout read path.
- The ordinary present-rule path when `importGraph` is absent.

## How to respond

Read the listed files and the check output.
Report any selection that misses a package a push must test,
any package that is selected without a graph or declared edge,
any cost over ten seconds added to the plan job,
and any rule the change contradicts.
Name each finding with its file and line and whether it blocks landing.
