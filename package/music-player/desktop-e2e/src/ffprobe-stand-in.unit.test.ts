/**
 Verify that the negative File details check detects a real extra invocation.

 @module
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { runCommand, } from './command.ts';
import { CheckFailureError, } from './errors.ts';
import {
  expectOnlyControl,
  installFfprobeStandIn,
} from './ffprobe-stand-in.ts';

await describe({
  name: installFfprobeStandIn.name,
  children: [
    it({
      name: 'proves the stand-in runs and detects a second invocation even without arguments',
      fn: async ({ expect, }) => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'ffprobe "test" ',),);
        const record = await installFfprobeStandIn(directory.path,);
        await expectOnlyControl(record,);
        const result = await runCommand({
          command: join(directory.path, 'bin', 'ffprobe',),
          args: [],
        },);
        expect(result.status,).toBe(0,);
        await expect(expectOnlyControl(record,),).rejects.toThrow(CheckFailureError,);
        await writeFile(record, '',);
        await expect(expectOnlyControl(record,),).rejects.toThrow(CheckFailureError,);
      },
      timeout: 30_000,
    },),
  ],
},);
