#!/usr/bin/env node

/**
 Writes `playwright.Dockerfile`'s `ARG BUN_VERSION`, `ARG BUN_SHA256_LINUX_X64` and `ARG BUN_SHA256_LINUX_ARM64` from
 `toolchain.lock.json`'s `bun` row: the runtime the Playwright image installs and the SHA-256 of each archive its two
 machine branches fetch.

 The daily update runs this as the root task `toolchain:playwright-dockerfile-bun-pin`, in the same commit as the lock
 move (the owner's choice of 2026-12-07, recorded in
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, section
 "The owner's answers on `playwright.Dockerfile`"). The control that fails when the file's values stop matching the lock
 is `root-build-file-toolchain.unit.test.ts`; this program writes, and never decides whether the result is right.

 This program writes nothing but those three lines: the `FROM` line's Playwright version is not the lock's, and a round
 moves it by hand when the Playwright lock moves.

 @example
 ```bash
 mise run toolchain:playwright-dockerfile-bun-pin
 ```
 */

import { PLAYWRIGHT_DOCKERFILE_PATH, } from './playwright-dockerfile-bun-pin.ts';
import { writeBunPinFromLock, } from './playwright-dockerfile-bun-pin-write.ts';

/**
 The repository root: mise names the monorepo root of the checkout it runs in.
 */
const repository = process.env.MISE_MONOREPO_ROOT ?? process.cwd();

/**
 Whether the file changed, and what it carries now.
 */
const { outcome, pin, } = await writeBunPinFromLock({ repository, },);

console.log(
  `toolchain:playwright-dockerfile-bun-pin: ${outcome} ${PLAYWRIGHT_DOCKERFILE_PATH} (bun ${pin.version})`,
);
