# The package tests check follows the files a package imports

Status:
unapproved and non-final,
written by Claude on 2026-12-26,
no review by another vendor has read this version,
and the owner has accepted none of it.

## Purpose

The push check `package-tests` should test a changed package
and the packages whose tests or type checks read the changed file,
directly or through other files that import each other,
instead of every package that depends on a changed package over any number of steps.

A changed package is still selected when only its test file or a text in it changed.
A `package.json` whose only change is its top-level `version` is no change for this check,
not even for its own package,
because no test or type check reads a package version for its decision.

A file can name another package's path in text,
for example to tell stack frames apart.
That text makes its own package's tests read the named path,
but it says nothing about the packages that import the naming file.
Such an edge therefore selects the package that holds the text and stops there.

The check keeps selecting packages through edges it cannot see through imports:
a task a test runs first,
a relative path in a `tsconfig.json`,
a built file named by a path,
a program started by a path in another package's `BUILD` file,
and a file a task or the root `BUILD` declares it reads.
It keeps the present transitive rule for a package whose files or manifest the graph cannot trust.

## What the check does now, in plain words

1. Read the changed paths from the range's two commits.
2. Drop a changed `package.json` whose two texts differ only in their top-level `version`.
3. Select every package that holds a changed path.
4. Build the file import graph of the head commit.
   The graph resolves relative paths,
   workspace package names through each package's `exports` including `/ts` subpaths,
   the `imports` map,
   and imports with `type: 'text'`.
5. Follow the true importers of the changed files,
   directly and through any number of files.
   Every package that holds one of those files is selected.
6. Add the packages whose files name a changed path in text,
   including built paths and folder names.
   Stop at that naming package:
   its own importers are not selected through this text edge.
7. Add the packages whose tasks,
   tests or type checks read a reached package or file through the graph-blind edges:
   a task a test runs first in a `BUILD` file,
   a relative path a `tsconfig.json` names in another package,
   an unmapped built output read through a package name,
   a program started by its path in another package's `BUILD` file,
   and a named declared file read from a task or the root `BUILD`.
   A program-start edge is left out when the program is one of the exact files the job itself runs,
   so the job-file rule decides about it alone.
8. For a package the graph cannot trust,
   use the present rule and its manifest dependents.
   The graph cannot trust a package whose file has an import it cannot resolve,
   whose file it cannot parse,
   whose manifest it cannot read,
   or whose changed `package.json` changed `exports`,
   dependencies or `scripts`.
9. Keep every red package selected,
   except one that left the tree,
   that another check now runs or that an exemption names.
10. Select every testable package when a shared input changed,
    the root `BUILD` or a lock reaches them all,
    or a file the job itself runs changed.

The files the job itself runs are read from the commit under test by
`ci-push-checks-package-tests-job-files.ts`.
They are the programs the job's steps and composite actions start,
the programs the preparation and every package's type check and test targets start,
the program on the job's search path,
and all of those together with the exact files those programs import,
directly or through other files.
They no longer take a whole source folder of a workspace package they import by name.
The rest of `package/monorepo-task/core-exec` is tested like any other package.

## What the check cannot see

- A file a program opens by a path composed at run time,
  such as a path joined from parts in a variable.
- A file a dependency reads inside its own package when only a package name is imported,
  unless the import graph resolves that package name to its source entry and follows it.
- A file another program reads when no import,
  `tsconfig.json`,
  `BUILD` task or root `BUILD` declaration names it.
- A change to a file in a package whose import graph cannot be trusted is covered by the present rule,
  but a read outside the manifest graph still depends on the declared inputs being complete.
- A `package.json` change that changes only its version is deliberately invisible to this check.
- Hidden files or generated files a test reads without any declared edge are reached only by the daily run.
- The check does not run when the push check catalogue marks the package tests check as not run for a named run,
  and the daily run still starts the whole Linux profile over the whole tree whatever changed.

## What changed

- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-paths.ts`,
  `-export-map.ts`,
  `-import-resolution.ts`,
  `-import-paths-in-source.ts` and `-import-graph.ts`:
  read the file import graph of one commit.
  A literal path in text is recorded as a naming package edge,
  not as a file importer edge,
  so following the naming file's users cannot select more packages through that text.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-selection.ts`:
  select changed package folders,
  their true file importers,
  declaring task and tsconfig readers,
  built-path and program-start readers,
  declared named file reads,
  literal path naming packages,
  and the present rule's dependents for fallback packages.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-selection-of-a-range.ts`:
  hold `selectTestedPackages`,
  which filters version-only manifests,
  passes the graph to the narrowed selection and keeps the present rule when no graph is supplied.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-check.ts`:
  hold the check entry and decision,
  passing the import graph and the batch text reader when the plan supplies them.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-manifests-version-only.ts`:
  the shared from-`main` comparison and a batch form using the plan's many-file text reader.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-job-files.ts` and
  `ci-push-checks-job-files-import-closure.ts`:
  read the job's exact imported files through the tree paths and workspace manifests,
  and share the closure with the other checks through the plan.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-readers.ts`:
  hold `keptRedPackagesOf` and `readersOf`,
  with the `named` choice that leaves the shared workspace-sources block out.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-tests-targets.ts` and
  `ci-push-checks-package-tests-declared-inputs.ts`:
  keep each test target's named reads beside its full outside reads,
  so a dependency's workspace-sources block does not select every dependent.
- `package/monorepo-task/core-exec/src/ci-push-checks-plan-package-inputs.ts`,
  `ci-push-checks-commit-text-readers.ts` and `ci-push-checks-other-checks-tasks.ts`:
  build the graph once per head commit,
  expose one-file and many-file text readers,
  and keep the task lists the other checks own in their own module.
- `package/monorepo-task/core-exec/src/ci-push-checks-package-testing.ts`:
  expose the graph and selection functions to the built-artifact tests.
- `package/monorepo-task/core-exec/README.md`:
  state the narrowed rule and each graph-blind edge under "What a push selects".
- Tests beside the modules:
  `ci-push-checks-package-tests-import-graph.unit.test.ts`,
  `ci-push-checks-package-tests-import-selection.unit.test.ts`,
  `ci-push-checks-package-tests-import-guard.unit.test.ts`,
  `ci-push-checks-package-manifests-version-only.unit.test.ts` and
  `ci-push-checks-package-tests.unit.test.ts`.

## What was measured on the recorded ranges

On the ten recorded ranges,
with the causes of 2026-12-25 mended and with the job's files and the starter counting for their own package alone,
the check now chooses these numbers,
and no more:

- `76398543db7..20d27f093f1`:
  main's present rule chose all;
  with the job files as shared inputs all;
  without them 32.
- `1550e098f6b..76398543db7`:
  main chose all;
  with them all;
  without them 13.
- `afc664400b4..938a12f7558`:
  main chose 120;
  with them 79;
  without them 79.
- `8fdeba024ea..afc664400b4`:
  main chose all;
  with them all;
  without them 44.
- `fd002585053..8fdeba024ea`:
  main chose all;
  with them all;
  without them 54.
- `938a12f7558..ac84be2c789`:
  main chose all;
  with them all;
  without them all.
- `20d27f093f1..b8b7b3a8504`:
  main chose 226;
  with them 221;
  without them 221.
- `b8b7b3a8504..fd002585053`:
  main chose all;
  with them all;
  without them 161.
- `ac84be2c789..39172970b59`:
  main chose all;
  with them all;
  without them all.
- `bd2a58d0b4d..06aed1e6712`:
  main chose all;
  with them all;
  without them 17.

The ranges that still choose more than a hundred packages:

- `20d27f093f1..b8b7b3a8504` chooses 221 packages because
  `package/test-harness/core-expect/src/index.ts` and the files beside it changed.
  `package/test-harness/core/src/it.ts` and `package/test-harness/core/src/index.ts` import that package,
  and TypeScript unit tests across the repository import the test harness,
  so every package with such a test can see this change.
- `b8b7b3a8504..fd002585053` chooses 161 packages without the job files
  and all with them.
  Without them,
  131 package folders changed a `BUILD` file,
  which changes that package's own tasks and selects those packages themselves;
  importers and fallback readers add the rest.
  With them,
  `package/download-retry/core/src/download-retry.ts` and the files beside it are in the job's own import closure,
  and a change there is meant to select every package.
- `938a12f7558..ac84be2c789` selects all for its `pnpm-lock.yaml` and `pnpm-workspace.yaml` change,
  which the lock and workspace readers decide reaches every package.
- `ac84be2c789..39172970b59` selects all because the root `BUILD` and the tool lock changed,
  both shared inputs of every package's tests.

## What to inspect

- The fallback boundaries in `manifestFallbackOf`,
  `unresolvedPackages`,
  `unparseablePackages` and `unreadableManifestFolders`.
- The graph-blind edges and whether each stops at the package that names or reads it or continues:
  true import edges continue through importers;
  literal path naming edges stop at the naming package;
  declared task,
  tsconfig,
  program-start and named-read edges select their readers;
  unmapped built-output edges continue through the package readers;
  literal built-path edges stop at the naming package.
- The version-only comparison and its many-file read path in the plan,
  measured against one git call per changed manifest text.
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
