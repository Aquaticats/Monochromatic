#!/usr/bin/env node

/**
 Command-line entry of `pants --no-pantsd export-codegen //:chromapm.timer.install`; see
 `daily-update-timer-install-logic.ts` for the options.

 @example
 ```bash
 pants --no-pantsd export-codegen //:chromapm.timer.install
 ```
 */

import { main, } from './daily-update-timer-install-logic.ts';

process.exitCode = await main({ argv: process.argv
  .slice(2,), },);
