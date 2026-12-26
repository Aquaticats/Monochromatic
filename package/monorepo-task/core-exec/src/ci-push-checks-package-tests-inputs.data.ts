/**
 The paths whose change selects every package of the package tests check, and the inputs the check reads by their content
 instead.

 The check's own programs and the targets its job runs are read from the commit under test
 (`ci-push-checks-package-tests-job-files.ts`), so no path of them is written here. A change to one selects
 `package/monorepo-task/core-exec`, what the push reaches and the sample of test ways
 (`ci-push-checks-package-tests-sample.ts`). What remains are the tools' own configuration and inputs that no JavaScript
 line of the job opens, each named with what reads it.

 The daily run tests every package whatever changed, whatever is left out here
 (`ci-push-checks-per-package-decision.ts`, the `schedule` branch).

 @module
 */

import { PNPM_OVERRIDE_FOLDER, } from './ci-push-checks-catalogue.data.ts';

//region Paths the check's selection names

/**
 The root `BUILD`, which Pants reads to find every target and the check reads by its content for the targets the job runs
 (`ci-push-checks-what-a-root-build-change-reaches.ts`).
 */
const ROOT_BUILD_PATH = 'BUILD';

/**
 The settings Pants reads on every invocation: the environments, the system binary paths and the formatter arguments.
 */
const PANTS_SETTINGS_PATH = 'pants.toml';

/**
 The compiler options every package's `tsconfig.json` extends, which the type check's `tsrs` process reads.
 */
const SHARED_COMPILER_OPTIONS_FOLDER = 'package/config/typescript/';

/**
 The browserslist query file: `file-enforcer write`, which the job runs as `//:prepare.pnpm`'s last step, reads it through
 the `browserslist` rule of `file-enforcer.config.jsonc` and writes `.browserslistrc.resolved.local.json`, which every
 package's build reads through `package/config/rolldown/src/browserslist-targets.ts`.
 */
const BROWSERSLIST_QUERY_PATH = '.browserslistrc';

/**
 The browserslist data lock the same `browserslist` rule resolves the query against.
 */
const BROWSERSLIST_LOCK_PATH = 'browserslist-data.lock.json';

/**
 The lock of the workspace's dependencies, whose change the check reads by its content: the packages whose own entry or
 resolved dependencies changed (`ci-push-checks-per-package-lock-impact.ts`).
 */
export const PNPM_LOCK_PATH = 'pnpm-lock.yaml';

/**
 The lock of the repository's tools, whose change the check reads by its content: the rows of the tools that run the
 tests, `node`, `pnpm` and `pants` (`testToolsOf`).
 */
export const TOOL_LOCK_PATH = 'chromapm.lock.json';

/**
 The workspace settings, whose `catalog` entries hold one tool each. The check reads it by its content: a catalog entry
 selects the packages whose manifest declares that tool from the catalog, and any other change selects every package.
 */
export const PNPM_WORKSPACE_PATH = 'pnpm-workspace.yaml';

/**
 The manifest Pants sandbox setup reads to link each package's dependencies, one entry per package
 (`package/monorepo-task/pants-build/src/sandbox-setup.ts`). The check reads it by its content: an entry's change selects
 that package and its dependents.
 */
export const SANDBOX_DEPS_PATH = 'sandbox-deps.json';

/**
 The list of packages excused from a test kind, one entry per package, which `root-unit-test-discovery.ts` reads on every
 package's `test.unit` run. The check reads it by its content: an entry's change selects that package.
 */
export const UNIT_TEST_EXEMPT_PATH = 'unit_test_exempt_packages.json';

//endregion Paths the check's selection names

//region The check's inputs

/**
 The paths whose change selects every package's type check and tests: Pants's own `BUILD` and `pants.toml`, the compiler
 options every package reads, the `link:` override packages pnpm puts in place of others in every sandbox, and the
 browserslist query and data lock every build's targets come from.
 */
export const PACKAGE_TESTS_SHARED_INPUT_PATTERNS: readonly string[] = [
  ROOT_BUILD_PATH,
  PANTS_SETTINGS_PATH,
  SHARED_COMPILER_OPTIONS_FOLDER,
  PNPM_OVERRIDE_FOLDER,
  BROWSERSLIST_QUERY_PATH,
  BROWSERSLIST_LOCK_PATH,
];

/**
 The inputs the check reads by their content rather than selecting every package: the two lock files, the workspace
 settings whose catalog holds one entry per tool, the sandbox dependency manifest whose entries are one per package, and
 the exemption list whose entries are one per package.
 */
export const PACKAGE_TESTS_INPUTS_READ_BY_CONTENT: ReadonlySet<string> = new Set([
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
  PNPM_WORKSPACE_PATH,
  SANDBOX_DEPS_PATH,
  UNIT_TEST_EXEMPT_PATH,
],);

//endregion The check's inputs
