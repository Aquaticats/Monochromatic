/**
 Records a line in the file `MVM_TEST_STARTED_PROCESS_FILE` names before the
 process this preload runs in spawns any child, so a test sees a start the
 moment the parent asks for it, without waiting for the child.

 @module
 */

import childProcess from 'node:child_process';
import { appendFileSync, } from 'node:fs';
import { syncBuiltinESMExports, } from 'node:module';

/**
 File each spawned process is recorded in, empty when unset.
 `STARTED_PROCESS_FILE_ENV` in `fixture.cli-harness.ts` names the same variable.
 */
const { MVM_TEST_STARTED_PROCESS_FILE: file = '', } = process.env;

if (file !== '') {
  /**
   Original spawn, called with the same arguments.
   */
  const original = childProcess.spawn;
  Reflect.set(
    childProcess,
    'spawn',
    function recorded(
      command: string,
      args: readonly string[] = [],
      options?: childProcess.SpawnOptions,
    ) {
      // Written before the child starts: the command may leave through `process.exit`, which drops a pending write.
      appendFileSync(
        file,
        `${String(args)}\n`,
      );
      return options === undefined
        ? original(
          command,
          args,
        )
        : original(
          command,
          args,
          options,
        );
    },
  );
  syncBuiltinESMExports();
}
