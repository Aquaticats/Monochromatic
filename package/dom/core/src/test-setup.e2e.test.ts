/**
 E2e tests for the harness the DOM bundle tests load.
 
 @module
 */

import {
  expect,
  test,
} from '@playwright/test';

import { loadHarness, } from './test-setup.ts';

test.describe('test harness bridge', () => {
  test('exposes the bundle on the package-named global', async ({ page, },) => {
    await loadHarness({ page, },);

    const bridgeType = await page.evaluate(function readBridge() {
      return typeof globalThis.domCore;
    },);

    expect(bridgeType,).toBe('object',);
  });
});
