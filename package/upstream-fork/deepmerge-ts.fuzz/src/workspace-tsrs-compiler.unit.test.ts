/**
 The sidecar's workspace compiler must be `tsrs`, the compiler the package
 tasks use, not TypeScript's own `tsc`.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { WORKSPACE_TSRS, } from './workspace-tsrs-compiler.ts';

await describe({
  name: '',
  children: [
    describe({
      name: 'workspace tsrs compiler',
      children: [
        it({
          name: 'is installed and reports itself as tsrs',
          fn: async () => {
            expect(existsSync(WORKSPACE_TSRS,),).toBe(true,);
            const version = execFileSync(
              process.execPath,
              [WORKSPACE_TSRS, '--version',],
              { encoding: 'utf8', },
            );
            expect(version,).toContain('tsrs ',);
          },
        },),
      ],
    },),
  ],
},);
