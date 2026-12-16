#!/usr/bin/env node

/**
 Writes `playwright.Dockerfile`'s `FROM` line from the Playwright version `pnpm-lock.yaml` resolves and the digest the
 image registry answers for that release's tag.

 The daily update runs this as the root task `chromapm:playwright-dockerfile-image-pin`, in the same commit as the
 dependency lock move, in the group that lands the lock
 (`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
 section "The daily update moves the Playwright image"). When the registry has no image for the moved version yet, or
 does not answer, it says so on standard output, leaves the line alone and ends with the success status so the night
 goes on; the next night tries again. The version control is
 `playwright-image-version.unit.test.ts`, and this writer's own cases are `playwright-dockerfile-image-pin.unit.test.ts`.

 Reads `MISE_MONOREPO_ROOT` (default: the current directory) and `PLAYWRIGHT_IMAGE_REGISTRY_URL` (default:
 `https://mcr.microsoft.com`; tests point it at a local server and no test asks the real registry).

 @example
 ```bash
 mise run chromapm:playwright-dockerfile-image-pin
 ```
 */

import { PLAYWRIGHT_DOCKERFILE_PATH, } from './playwright-dockerfile-bun-pin.ts';
import { writePlaywrightImagePinFromLock, } from './playwright-dockerfile-image-pin-write.ts';
import {
  PLAYWRIGHT_REGISTRY_URL,
  REGISTRY_REQUEST_TIMEOUT_MS,
} from './playwright-image-registry-digest.ts';

/**
 The repository root: mise names the monorepo root of the checkout it runs in.
 */
const repository = process.env
  .MISE_MONOREPO_ROOT
  ?? process.cwd();

/**
 Registry origin to ask: the public Microsoft registry unless a test points it at a local server.
 */
const registryBaseUrl = process.env
  .PLAYWRIGHT_IMAGE_REGISTRY_URL
  ?? PLAYWRIGHT_REGISTRY_URL;

/**
 What the writer left: whether the file changed, or why it was left alone.
 */
const result = await writePlaywrightImagePinFromLock({
  repository,
  registryBaseUrl,
  timeoutMs: REGISTRY_REQUEST_TIMEOUT_MS,
},);

if (result.outcome === 'wrote') {
  console.log(
    `chromapm:playwright-dockerfile-image-pin: wrote ${PLAYWRIGHT_DOCKERFILE_PATH} (playwright ${result.pin
      .version}, `
      + `${result.pin
        .digest})`,
  );
}
else if (result.outcome === 'unchanged') {
  console.log(
    `chromapm:playwright-dockerfile-image-pin: unchanged ${PLAYWRIGHT_DOCKERFILE_PATH} (playwright ${result.pin
      .version})`,
  );
}
else if (result.outcome === 'no-image') {
  console.log(
    `chromapm:playwright-dockerfile-image-pin: the registry has no image yet for playwright ${result.tag}, so `
      + `${PLAYWRIGHT_DOCKERFILE_PATH} is left as it was (the lock names ${result.version}); the next daily update will `
      + 'try again',
  );
}
else {
  console.log(
    `chromapm:playwright-dockerfile-image-pin: the registry did not answer for playwright ${result.tag}, so `
      + `${PLAYWRIGHT_DOCKERFILE_PATH} is left as it was (lock has ${result.version}): ${result.reason}; the next daily `
      + 'update will try again',
  );
}
