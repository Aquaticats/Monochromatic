/**
 The paths whose change selects every TypeScript package's Oxlint lint, which the catalogue and the check's own selection
 both read.

 A path is here only when a package whose own files did not change can get another lint answer because that path
 changed: the job's workflow and setup actions, the settings and generated inputs the job's tools read, the root Oxlint
 configuration, the shared configuration package and its rolldown build configuration, the plugin packages and the
 workspace packages their sources import, the TypeScript configuration packages the type-aware rules read, and the task
 folder the job runs its own programs from. The two lock files are read by their content instead
 (`ci-push-checks-oxlint-shared-inputs.ts`), every changed `package.json` is read by its content
 (`ci-push-checks-package-manifests-version-only.ts`), and the root `BUILD` is read by its content when it is read
 (`ci-push-checks-what-a-root-build-change-reaches.ts`).

 @module
 */

/**
 The paths whose change selects every package's lint.

 Comments say what reads each path where the machine cannot read it off the program imports that
 `ci-push-checks-job-files-as-shared-inputs.ts` follows.
 */
export const OXLINT_SHARED_INPUT_PATTERNS: readonly string[] = [
  // The workflow defines the Oxlint job, and these two composite actions are the only ones its steps use.
  '.github/workflows/push-checks.yml',
  '.github/actions/pants-setup/',
  '.github/actions/repo-tools-setup/',
  // Pants reads its settings, and the job runs Pants targets through it.
  'pants.toml',
  // Read by content when the plan has the reader; kept here so a caller without one still selects every package.
  'BUILD',
  // pnpm reads its workspace settings and its hooks on install; the linter's workspace root and the shared configuration
  // build read the workspace file too.
  'pnpm-workspace.yaml',
  '.pnpmfile.mjs',
  '.pnpmfile.policies.json',
  // pnpm install links these packages in place of blocked dependencies, so their source is what an importing package
  // resolves.
  'package/pnpm-override/',
  // `file-enforcer write` reads its configuration and `.gitignore` output scopes in the prepare step.
  'file-enforcer.config.jsonc',
  '.gitignore',
  // `file-enforcer write` resolves `.browserslistrc` against the pinned data, and the shared rolldown configuration reads
  // the resolved targets while the Oxlint configuration is built.
  '.browserslistrc',
  'browserslist-data.lock.json',
  // pnpm reads the root manifest on install, and Node reads its module type for the root `oxlint.config.ts`.
  'package.json',
  // Oxlint loads the root configuration, and its walker reads `.eslintignore` before its own ignore patterns.
  'oxlint.config.ts',
  '.eslintignore',
  // The shared Oxlint configuration package, its build configuration and its plugin packages. `test-support` is left out:
  // no configuration or plugin entry imports it.
  'package/config/oxlint/',
  'package/config/rolldown/',
  'package/oxlint-plugin/no-restricted-syntax/',
  'package/oxlint-plugin/prefer-readonly-parameter-type/',
  'package/oxlint-plugin/shared/',
  'package/oxlint-plugin/stylistic/',
  'package/oxlint-plugin/test-import/',
  'package/oxlint-plugin/tsdoc/',
  // Workspace packages the shared configuration and plugins import, so their sources change every package's rules.
  'package/async-time/core/',
  'package/caught-value/core/',
  'package/logger/core/',
  'package/or-throw/core/',
  'package/ownership-marker/foreign-borrowed/',
  'package/type-guard/core/',
  // The type-aware rules read the packages' `tsconfig.json`, which extends these compiler options.
  'package/config/typescript/',
  // The job's task folder, replaced by the files its job runs when those are read.
  'package/monorepo-task/',
];
