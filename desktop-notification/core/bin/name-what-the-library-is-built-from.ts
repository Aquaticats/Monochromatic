#!/usr/bin/env node
/**
 The step of `.github/actions/desktop-notification-library` that writes what the Rust library is built from into
 `GITHUB_OUTPUT`, so a job takes a library an earlier run compiled only when it is exactly the one it would compile itself.

 Imports only `node:` modules and a sibling file that does, because the job may run it before any package is installed.

 @example
 ```bash
 node package/desktop-notification/core/bin/name-what-the-library-is-built-from.ts
 ```

 @module
 */

import { appendFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  environmentWithOnly,
  VARIABLES_OF_THE_BUILD_TASK,
  whatTheLibraryIsBuiltFrom,
} from '../src/what-the-library-is-built-from.ts';

/**
 File GitHub reads a step's results from.
 */
const { GITHUB_OUTPUT: output = '', } = process.env;
if (output === '')
  throw new Error('GITHUB_OUTPUT is not set. This program is a step of a GitHub workflow, which sets it.',);

/**
 What names the library.
 */
const {
  digest,
  compiler,
} = await whatTheLibraryIsBuiltFrom({
  packageFolder: join(
    import.meta.dirname,
    '..',
  ),
  environment: environmentWithOnly({
    environment: process.env,
    names: VARIABLES_OF_THE_BUILD_TASK,
  },),
},);
await appendFile(
  output,
  `digest=${digest}\ncompiler=${compiler}\n`,
);
console.log(`the desktop notification library is built from ${digest} by rustc ${compiler}`,);
