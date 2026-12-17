#!/usr/bin/env node

/**
 Writes `playwright.Dockerfile`'s `ARG BUN_VERSION`, `ARG BUN_SHA256_LINUX_X64` and `ARG BUN_SHA256_LINUX_ARM64` from
 `chromapm.lock.json`'s `bun` row: the runtime the Playwright image installs and the SHA-256 of each archive its two
 machine branches fetch.

 The daily update runs this as the root task `chromapm:playwright-dockerfile-bun-pin`, in the same commit as the lock
 move (the owner's choice of 2026-12-07, recorded in
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, section
 "The owner's answers on `playwright.Dockerfile`"). The control that fails when the file's values stop matching the lock
 is `root-build-file-toolchain.unit.test.ts`; this program writes, and never decides whether the result is right.

 This program writes nothing but those three lines: the `FROM` line's Playwright version and digest are written from
 `pnpm-lock.yaml` and the registry by `chromapm:playwright-dockerfile-image-pin` in the dependency group's commit.

 @example
 ```bash
 mise run chromapm:playwright-dockerfile-bun-pin
 ```
 */

import { PLAYWRIGHT_DOCKERFILE_PATH, } from './playwright-dockerfile-bun-pin.ts';
import { writeBunPinFromLock, } from './playwright-dockerfile-bun-pin-write.ts';

/**
 The repository root: mise names the monorepo root of the checkout it runs in.
 */
const repository = process.env
  .MISE_MONOREPO_ROOT
  ?? process.cwd();

/**
 Whether the file changed, and what it carries now.
 */
const {
  outcome,
  pin,
} = await writeBunPinFromLock({ repository, },);

console.log(
  `chromapm:playwright-dockerfile-bun-pin: ${outcome} ${PLAYWRIGHT_DOCKERFILE_PATH} (bun ${pin.version})`,
);
