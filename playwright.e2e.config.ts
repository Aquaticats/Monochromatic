import {
  defineConfig,
  devices,
  type PlaywrightTestConfig,
} from '@playwright/test';

import { activePackageTestSelection, } from './playwright/active-package-discovery.ts';

/**
 How long one case may take. The first case of each worker pays its browser's cold start: with four Chromium workers
 starting at once in the four-CPU container on a developer machine at load average 127 (2026-12-25), each first context
 took longer than Playwright's default of 30 s, and the cases after it took a few seconds. The browser suites with a
 slow first case allow the same.
 */
const CASE_TIMEOUT_MILLISECONDS = 90_000;

/**
 Whether CI was enabled through a nonempty environment value.
 */
const isCi = Boolean(process.env
  .CI,);

/**
 The end-to-end suite's active-package selection.
 */
const {
  testDir,
  testIgnore,
  testMatch,
} = activePackageTestSelection({ suffix: '.e2e.test.ts', },);

/**
 End-to-end Playwright configuration with an explicit public export type for isolated declarations.
 */
const config: PlaywrightTestConfig = defineConfig({
  // Shared active-package discovery keeps paused and deprecated trees out; see
  // playwright/active-package-discovery.ts and doc/troubleshooting/playwright-runner-image-and-e2e-discovery.md.
  testDir,
  testMatch,
  testIgnore,
  fullyParallel: true,
  timeout: CASE_TIMEOUT_MILLISECONDS,
  retries: isCi ? 2 : 0,
  reporter: [
    ['dot',],
    [
      'html',
      { open: 'never', },
    ],
  ],

  use: {
    trace: 'on-first-retry',
  },

  projects: [
    {
      name: 'chromium',
      use: { ...devices['Desktop Chrome'], },
    },
    {
      name: 'firefox',
      use: { ...devices['Desktop Firefox'], },
    },
  ],
},);

export default config;
