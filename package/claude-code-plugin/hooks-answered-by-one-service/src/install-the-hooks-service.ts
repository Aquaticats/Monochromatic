#!/usr/bin/env node

/**
 Command-line entry of `node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs`;
 see `install-the-hooks-service-command.ts` for the three steps and their options.

 @example
 ```bash
 node package/claude-code-plugin/hooks-answered-by-one-service/bundle/node/install-the-hooks-service.mjs --install
 ```
 */

import {
  main,
} from './install-the-hooks-service-command.ts';

if (import.meta.main) {
  process.exitCode = await main({ argv: process.argv
    .slice(2,), },);
}
