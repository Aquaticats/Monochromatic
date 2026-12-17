import {
  defineConfig,
  devices,
  type PlaywrightTestConfig,
} from '@playwright/test';

import { activePackageTestSelection, } from './playwright/active-package-discovery.ts';

/**
 End-to-end Playwright configuration with an explicit public export type for isolated declarations.
 */
const { testDir, testIgnore, testMatch, } = activePackageTestSelection({ suffix: '.e2e.test.ts', },);

const config: PlaywrightTestConfig = defineConfig({
  // Shared active-package discovery keeps paused and deprecated trees out; see
  // playwright/active-package-discovery.ts and doc/troubleshooting/playwright-runner-image-and-e2e-discovery.md.
  testDir,
  testMatch,
  testIgnore,
  fullyParallel: true,
  retries: process.env
    .CI ? 2 : 0,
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
