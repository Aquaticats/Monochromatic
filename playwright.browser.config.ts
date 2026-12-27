import {
  defineConfig,
  devices,
  type PlaywrightTestConfig,
} from '@playwright/test';

import { activePackageTestSelection, } from './playwright/active-package-discovery.ts';

/**
 Whether CI was enabled through a nonempty environment value.
 */
const isCi = Boolean(process.env
  .CI,);

/**
 The browser suite's active-package selection.
 */
const {
  testDir,
  testIgnore,
  testMatch,
} = activePackageTestSelection({ suffix: '.browser.test.ts', },);

/**
 Browser Playwright configuration with an explicit public export type for isolated declarations.
 */
const config: PlaywrightTestConfig = defineConfig({
  testDir,
  testMatch,
  testIgnore,
  fullyParallel: true,
  retries: isCi ? 2 : 0,
  reporter: [
    ['dot',],
    [
      'html',
      { open: 'never', },
    ],
  ],

  use: {
    baseURL: 'http://localhost:3005',
    trace: 'on-first-retry',
  },

  webServer: {
    command: 'node playwright/serve.ts',
    url: 'http://localhost:3005',
    reuseExistingServer: !isCi,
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
    {
      name: 'webkit',
      use: { ...devices['Desktop Safari'], },
    },
  ],
},);

export default config;
