/**
 What a change of an input the package tests check reads by its content reaches: the entries of `sandbox-deps.json`, one
 per package; the entries of `unit_test_exempt_packages.json`, one per package; and the `catalog` entries of
 `pnpm-workspace.yaml`, one per tool.

 Anything the check cannot read answers `all`, so a malformed input tests every package rather than nothing.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

export type { EntryImpact, } from './ci-push-checks-package-tests-entry-impact.ts';
export {
  sandboxDepsImpactOf,
  unitTestExemptImpactOf,
} from './ci-push-checks-package-tests-json-entry-inputs.ts';
export { workspaceImpactOf, } from './ci-push-checks-package-tests-workspace-inputs.ts';
