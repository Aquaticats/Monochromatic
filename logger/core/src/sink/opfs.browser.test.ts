// oxlint-disable eslint/no-await-in-loop -- browser evaluate callbacks lose type info across page boundary

import {
  expect,
  probeOpfsAvailability,
  test,
} from './opfs-browser-fixture.ts';

declare global {
  // oxlint-disable-next-line typescript/consistent-type-imports -- typeof import() cannot use import type syntax
  var moduleLoggerBrowser: typeof import('@monochromatic-dev/logger-core/browser');
}

test.describe('OPFS sink', () => {
  test.beforeEach(async ({ page, },) => {
    await page.goto('/',);
    await page.waitForFunction(() => globalThis.moduleLoggerBrowser !== undefined);
  },);

  test('createOpfsSink exposes a callable verify', async ({ page, },) => {
    const typeofVerify = await page.evaluate(() => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      return typeof createOpfsSink().verify;
    },);
    expect(typeofVerify,).toBe('function',);
  });

  test('verify resolves a boolean', async ({ page, },) => {
    const resultType = await page.evaluate(async () => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      const resolved = await createOpfsSink().verify();
      return typeof resolved;
    },);
    expect(resultType,).toBe('boolean',);
  });

  test('verify detects OPFS availability', async ({ page, },) => {
    const availability = await probeOpfsAvailability({ page, },);
    test.skip(!availability.available, `this browser has no origin private file system: ${availability.diagnostic}`,);
    const result = await page.evaluate(async () => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      return createOpfsSink().verify();
    },);
    expect(result,).toBe(true,);
  });

  test('reports a refused origin private file system as unavailable, not as a logger fault', async ({ page, },) => {
    await page.evaluate(() => {
      Object.defineProperty(navigator.storage, 'getDirectory', {
        configurable: true,
        value: async () => {
          throw new DOMException('planted OPFS refusal', 'UnknownError');
        },
      },);
    },);
    const availability = await probeOpfsAvailability({ page, },);
    expect(availability.available,).toBe(false,);
    expect(availability.diagnostic,).toContain('UnknownError',);
    expect(availability.diagnostic,).toContain('planted OPFS refusal',);
    const verificationResult = await page.evaluate(async () => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      return await createOpfsSink().verify();
    },);
    expect(verificationResult,).toBe(false,);
  });

  test('sink write method exists', async ({ page, },) => {
    const typeofSink = await page.evaluate(() => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      return typeof createOpfsSink().write;
    },);
    expect(typeofSink,).toBe('function',);
  });

  test('a verified sink writes records across levels and message shapes', async ({ page, },) => {
    const availability = await probeOpfsAvailability({ page, },);
    test.skip(!availability.available, `this browser has no origin private file system: ${availability.diagnostic}`,);
    const result = await page.evaluate(async () => {
      const { createOpfsSink, } = globalThis.moduleLoggerBrowser;
      const sink = createOpfsSink();
      const verified = await sink.verify();
      if (!verified)
        return { verified, allSucceeded: false, };
      const levels = ['trace', 'debug', 'info', 'warn', 'error', 'fatal',] as const;
      const messages = [
        'test message',
        'Hello 世界 🌍',
        '',
        '{"key": "value", "nested": {"a": 1}}',
        'line1\nline2\nline3',
      ];
      for (const level of levels) {
        for (const message of messages) {
          try {
            await Promise.resolve(sink.write({
              level,
              message,
              timestamp: Date.now(),
            },),);
          }
          catch (error: unknown) {
            console.warn('OPFS sink browser test write failed', error,);
            return { verified, allSucceeded: false, };
          }
        }
      }
      await sink.flush?.();
      return { verified, allSucceeded: true, };
    },);
    expect(result.verified,).toBe(true,);
    expect(result.allSucceeded,).toBe(true,);
  });
});
