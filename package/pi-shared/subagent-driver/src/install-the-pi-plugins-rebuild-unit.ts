#!/usr/bin/env node

/**
 Command-line entry of `mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit`; see
 `the-pi-plugins-rebuild-unit-command.ts` for the three steps and their options.

 @example
 ```bash
 mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install
 ```
 */

import { main, } from './the-pi-plugins-rebuild-unit-command.ts';

process.exitCode = await main({ argv: process.argv
  .slice(2,), },);
