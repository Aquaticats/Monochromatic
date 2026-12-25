/**
 The MCP backend argument refuses the retired backend word exactly as the CLI
 flag and MVM_BACKEND do, and names auto.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND, } from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_KIND_LIST,
  backendFromArgs,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

await describe({
  name: backendFromArgs.name,
  children: [
    it({
      name: 'refuses the retired backend word with one sentence naming auto',
      fn: async () => {
        /**
         What the retired word was refused with.
         */
        let said = '';
        try {
          await backendFromArgs({ backend: RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND, },);
        }
        catch (error: unknown) {
          said = String(error,);
        }
        expect(said,).toContain('is now named "auto"',);
        expect(said,).toContain('--backend auto',);
        expect(said,).toContain('MVM_BACKEND=auto',);
        expect(said,).toContain('MCP backend argument',);
      },
    },),
    it({
      name: 'lists auto among the kinds every call may name',
      fn: async () => {
        expect(BACKEND_KIND_LIST.split(', ',),).toContain('auto',);
      },
    },),
  ],
},);
