/**
 Registers the module load hook that records every module URL a child program
 loads into the file named by `MVM_LOADED_MODULE_LOG`.

 @module
 */

import { register, } from 'node:module';

register(
  './fixture.record-loaded-module-path.ts',
  import.meta.url,
);
