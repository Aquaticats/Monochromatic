/**
 A failed host read names the host's own answer, masked and cut to a readable
 message, not only its status. The ssh program is a stand-in; no host is
 reached.
 */

import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readHostNoteFiles, } from '../../../dist/final/node/index.mjs';
import { withEnv, } from './fixture.host-note-stand-in.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Longest fixed standard error the stand-in writes, above the excerpt's two ends.
 */
const LONG_SAID_CHARACTERS = 5_000;

/**
 What the stand-in had already printed of the file when the read broke.
 */
const HALF_OF_THE_FILE = 'half-of-a-key-the-file-holds';

/**
 Stand-in ssh program for this test, not a capture: it writes part of a file,
 a fixed standard error carrying an address and a long body, then exits 1.
 */
const FAILING_SSH = [
  `process.stdout.write(${JSON.stringify(HALF_OF_THE_FILE,)});`,
  `process.stderr.write(${JSON.stringify(`error near 203.0.113.7 ${'a'.repeat(LONG_SAID_CHARACTERS,)}`,)});`,
  'process.exit(1);',
]
  .join('\n',);

/**
 Short runtime folder a socket path fits in.
 */
const SHORT_RUNTIME = await (async function makeShortRuntime(): Promise<string> {
  await mkdir(
    join(
      homedir(),
      'temp',
      'agent',
    ),
    { recursive: true, },
  );
  return await mkdtemp(join(
    homedir(),
    'temp',
    'agent',
    'hf-',
  ),);
})();

await describe({
  name: 'a failed host read quotes the host answer',
  children: [
    it({
      name: 'names the status, masks identifiers, bounds a long standard error and quotes nothing of the file',
      fn: async () => {
        /**
         File holding the stand-in ssh program.
         */
        const program = join(
          SHORT_RUNTIME,
          'ssh-that-fails.ts',
        );
        await writeFile(
          program,
          FAILING_SSH,
        );
        await withEnv({
          env: {
            MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
            MVM_HOST_CONNECTION_PROBE_MS: '500',
            MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
            MVM_HOST_SSH_COMMAND: JSON.stringify([
              STAND_IN_RUNTIME,
              program,
            ],),
            XDG_RUNTIME_DIR: SHORT_RUNTIME,
          },
          fn: async () => {
            let failed: unknown;
            try {
              await readHostNoteFiles({
                alias: 'failing-host',
                folder: String.raw`C:\ProgramData\mvm\notes`,
                legacyPath: String.raw`C:\ProgramData\mvm\notes.json`,
                os: 'windows',
              },);
            }
            catch (error: unknown) {
              failed = error;
            }
            const text = String(failed,);
            expect(text,).toContain('failed with status 1',);
            expect(text,).toContain('error near <masked>',);
            expect(text,).not.toContain('203.0.113.7',);
            expect(text,).toContain('bytes left out',);
            expect(text,).not.toContain(HALF_OF_THE_FILE,);
          },
        },);
      },
    },),
  ],
},);
