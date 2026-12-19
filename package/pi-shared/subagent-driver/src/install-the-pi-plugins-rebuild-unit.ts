#!/usr/bin/env node

/**
 Command-line entry of `pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/install-the-pi-plugins-rebuild-unit.ts`;
 see `the-pi-plugins-rebuild-unit-command.ts` for the three steps and their options.

 @example
 ```bash
 pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/install-the-pi-plugins-rebuild-unit.ts --install
 ```
 */

import { main, } from './the-pi-plugins-rebuild-unit-command.ts';

process.exitCode = await main({ argv: process.argv
  .slice(2,), },);
