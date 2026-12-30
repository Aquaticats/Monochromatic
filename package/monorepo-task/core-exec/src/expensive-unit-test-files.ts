/**
 The active `*.expensive.unit.test.ts` files that run together in the `expensive-unit-tests` push check, and the active
 ones left out with their reason.

 The list is explicit and never a pattern over `package/`: three files under `package/mvm/cli` rent billed cloud
 machines, and the one under `package/llm/image-diff` calls paid embedding APIs, so a pattern would pick them up.

 @module
 */

/**
 Repository-relative paths of the expensive unit test files the check runs.
 */
export const EXPENSIVE_UNIT_TEST_FILES: readonly string[] = [
  'package/monorepo-task/core-exec/src/tsrs-filter.expensive.unit.test.ts',
  'package/pi-plugin/bash-poke/src/tui.expensive.unit.test.ts',
  'package/monorepo-task/core-exec/src/daily-update-whole-path.expensive.unit.test.ts',
];

/**
 One active expensive unit test file the check leaves out, with why.
 */
export type ExpensiveUnitTestLeftOut = {
  /**
   Repository-relative path of the expensive unit test file.
   */
  readonly path: string;
  /**
   Why the check leaves it out.
   */
  readonly reason: string;
};

/**
 The active expensive unit test files left out of the check, with the reason each is left out.
 */
export const EXPENSIVE_UNIT_TESTS_LEFT_OUT: readonly ExpensiveUnitTestLeftOut[] = [
  {
    path: 'package/llm/image-diff/src/client.expensive.unit.test.ts',
    reason: 'calls the paid Voyage and Gemini embedding APIs, which need their API keys and a network service, so a GitHub runner holds none of what it needs',
  },
  {
    path: 'package/mvm/cli/src/backend/gcloud/provision.expensive.unit.test.ts',
    reason: 'rents a billed Google Cloud machine, so it needs an account and spends money and must never be selected by a pattern',
  },
  {
    path: 'package/mvm/cli/src/backend/hetzner/provision.expensive.unit.test.ts',
    reason: 'rents a billed Hetzner machine, so it needs an account and spends money and must never be selected by a pattern',
  },
  {
    path: 'package/mvm/cli/src/backend/ovh/provision.expensive.unit.test.ts',
    reason: 'rents a billed OVHcloud machine, so it needs an account and spends money and must never be selected by a pattern',
  },
];
