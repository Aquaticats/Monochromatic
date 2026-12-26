/**
 Shared dev-only fixtures for the oxlint plugin unit tests.
 
 This file intentionally lives outside the published plugin packages. It is
 imported only by colocated unit tests, so shared test process setup stays in
 one place without adding runtime code to any shipped plugin.
 
 @module
 */

export {
  type FixtureConfigPathParams,
  type FixturePackageRootParams,
  fixtureConfigPath,
  fixturePackageRoot,
  fixtureSourceRoot,
  OXLINT_PLUGIN_TEST_ROOT,
  resolveFixtureTarget,
  type ResolveFixtureTargetParams,
} from './fixture-paths.ts';
export {
  type OxlintProcessOutput,
  outputFromSpawnError,
  OxlintOutputParseError,
} from './oxlint-process-output.ts';
export {
  type CreateTempFixtureFileParams,
  createTempFixtureFile,
  type OxlintFixMode,
  type OxlintRuleDiagnostic,
  runOxlintFixture,
  type RunOxlintFixtureParams,
  type TempFixtureFile,
  uniqueRuleCodes,
} from './fixture-runs.ts';
export {
  type RuleOptionsByRule,
  runPluginRulesThroughOxlint,
} from './run-plugin-rules-through-oxlint.ts';
