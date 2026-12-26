/**
 Records one line for every Node process a child starts, so a test can hold the
 number of processes started without timing them.

 The child names the file in `MVM_TEST_STARTED_PROCESS_FILE`; every process it
 starts inherits the variable.

 @module
 */

import {
  appendFileSync,
} from 'node:fs';

/**
 File the started process appends its line to.
 */
const file = process.env.MVM_TEST_STARTED_PROCESS_FILE ?? '';
if (file !== '') {
  appendFileSync(
    file,
    `${String(process.pid,)}\n`,
  );
}
