/**
 A Playwright `test` whose browser context keeps its website data on disk.

 WebKit serves the origin private file system only from a website data store that persists. An ephemeral store,
 which is what `browser.newContext()` creates for every browser, has no storage directory, so
 `navigator.storage.getDirectory()` rejects with `UnknownError` ("The operation failed for an unknown transient
 reason (e.g. out of memory)") without a single byte being written. Chromium and Firefox serve OPFS from memory, so
 the ephemeral default hides the difference: a test that asserts OPFS availability passes on two browsers for a
 reason the third cannot share (measurements and the WebKit call chain:
 `doc/troubleshooting/webkit-opfs-needs-a-persistent-data-store.md`).

 A test that exercises the origin private file system therefore imports this `test` instead of the one from
 `@playwright/test`. Every browser then runs against the kind of website data store a real session has, in a
 directory of this test's own under the scratch root, removed with the context, so no run inherits another one's
 storage.

 @example
 ```ts
 import { expect, test, } from './opfs-browser-fixture.ts';
 ```
 */

import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  chromium,
  firefox,
  test as base,
  webkit,
  type BrowserContext,
  type BrowserType,
  type Page,
  type PlaywrightTestArgs,
  type PlaywrightTestOptions,
  type PlaywrightWorkerArgs,
  type PlaywrightWorkerOptions,
  type TestType,
} from '@playwright/test';

//region Browser types

/**
 Thrown when a project runs a browser this fixture has no type for.
 */
class UnknownBrowserNameError extends Error {
  /**
   Puts the browser name in the message a failed run shows.

   @param typeName - Playwright's name for the browser a project runs
   */
  constructor(typeName: string,) {
    super(`No browser type is named ${typeName}, so this test cannot launch a persistent context.`,);
    this.name = 'UnknownBrowserNameError';
  }
}

/**
 Browser type of the project under test.

 @param typeName - Playwright's name for the browser a project runs

 @returns the browser type of that name

 @throws when no browser type carries the name
 */
function browserTypeNamed(typeName: string,): BrowserType {
  if (typeName === 'chromium')
    return chromium;
  if (typeName === 'firefox')
    return firefox;
  if (typeName === 'webkit')
    return webkit;
  throw new UnknownBrowserNameError(typeName,);
}

//endregion Browser types

//region Capability probe

/**
 Result of probing whether this browser can round-trip an origin private file system file.
 */
export type OpfsAvailability = {
  /**
   Whether the page opened an OPFS file, wrote it, read the bytes back, and removed it.
   */
  readonly available: boolean;
  /**
   Browser refusal text when unavailable, or an empty string when available.
   */
  readonly diagnostic: string;
};

/**
 In-page probe body, declared as a named function so the page boundary receives one self-contained function.

 @returns whether OPFS round-trips a write, and the browser's own refusal text otherwise
 */
async function probeInPage(): Promise<OpfsAvailability> {
  /**
   Storage manager the page exposes, or undefined on a browser without the Storage API.
   */
  const storage = globalThis.navigator
    ?.storage;
  if (storage === undefined) {
    return {
      available: false,
      diagnostic: 'navigator.storage is unavailable',
    };
  }
  if ((typeof storage.getDirectory) !== 'function') {
    return {
      available: false,
      diagnostic: 'navigator.storage.getDirectory is unavailable',
    };
  }
  try {
    /**
     Origin private file system root for this page's origin.
     */
    const root = await storage.getDirectory();
    /**
     Unique probe file name kept outside the logger's own log-file family.
     */
    const probeName = `monochromatic-opfs-probe-${Date.now()}.tmp`;
    /**
     Handle for the probe file this capability check creates and removes.
     */
    const handle = await root.getFileHandle(
      probeName,
      { create: true, },
    );
    /**
     Writable stream used to persist the probe bytes before reading them back.
     */
    const writable = await handle.createWritable();
    await writable.write('opfs-probe',);
    await writable.close();
    /**
     Bytes read back after closing the writable stream.
     */
    const readBack = await (await handle.getFile()).text();
    await root.removeEntry(probeName,);
    if (readBack === 'opfs-probe') {
      return {
        available: true,
        diagnostic: '',
      };
    }
    return {
      available: false,
      diagnostic: `OPFS probe read back ${JSON.stringify(readBack,)}`,
    };
  }
  catch (error: unknown) {
    return {
      available: false,
      diagnostic: String(error,),
    };
  }
}

/**
 Independent storage probe run in the page, without calling the logger sink, so a test can tell a
 browser without origin private file system storage from a logger regression.

 @param page - Playwright page already loaded on the harness origin

 @returns whether OPFS round-trips a write, and the browser's own refusal text otherwise

 @example
 ```ts
 const availability = await probeOpfsAvailability({ page });
 ```
 */
export async function probeOpfsAvailability({ page, }: { readonly page: Page; }): Promise<OpfsAvailability> {
  return await page.evaluate(probeInPage,);
}

//endregion Capability probe

//region Fixture

/**
 Playwright `test` whose `context` keeps its website data on disk, in a scratch directory of its own per test.

 The runner's own context options (base URL, viewport, user agent, locale) reach the launched context through the
 same hook `browser.newContext()` goes through, so `page.goto('/')` keeps resolving against the configured base URL.
 */
export const test: TestType<PlaywrightTestArgs & PlaywrightTestOptions & { context: BrowserContext; }, PlaywrightWorkerArgs & PlaywrightWorkerOptions> = base.extend<{ context: BrowserContext; }>({
  context: async function persistentContext(
    { browserName, },
    use,
  ): Promise<void> {
    /**
     Directory holding every byte of this context's website data.
     */
    const userDataDirectory = await mkdtemp(join(
      scratchRoot(),
      'monochromatic-browser-context-',
    ),);
    /**
     Removes that directory when this test's scope ends, declared before the context so the context closes first,
     since disposables run in reverse declaration order.
     */
    await using _directory = {
      async [Symbol.asyncDispose](): Promise<void> {
        await rm(
          userDataDirectory,
          {
            recursive: true,
            force: true,
          },
        );
      },
    };
    /**
     Context launched on disk, which is what gives WebKit an origin private file system to open.
     */
    const context = await browserTypeNamed(browserName,)
      .launchPersistentContext(userDataDirectory,);
    /**
     Closes the context when this test's scope ends, before the directory holding its data goes away.
     */
    await using _context = {
      async [Symbol.asyncDispose](): Promise<void> {
        await context.close();
      },
    };
    await use(context,);
  },
},);

//endregion Fixture

export { expect, } from '@playwright/test';
