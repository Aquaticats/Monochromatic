/**
 Records one line for every Node process a child starts, so a test can hold the
 number of processes started without timing them.

 The child names the file in `MVM_TEST_STARTED_PROCESS_FILE`; every process it
 starts inherits the variable.

 @module
 */

import {
  appendFile,
} from 'node:fs/promises';

/**
 File the started process appends its line to.
 */
const { MVM_TEST_STARTED_PROCESS_FILE: file = '', } = process.env;
if (file !== '') {
  await appendFile(
    file,
    `${String(process.pid,)}\n`,
  );
}
