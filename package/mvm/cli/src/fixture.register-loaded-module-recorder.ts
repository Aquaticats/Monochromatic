/**
 Registers the module load hook that records every module URL a child program
 loads into the file named by the variable the test sets.

 @module
 */

import { register, } from 'node:module';

register(
  './fixture.record-loaded-module-path.ts',
  import.meta.url,
);
