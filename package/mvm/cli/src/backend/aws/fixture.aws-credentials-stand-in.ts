/**
 Stand-in for `aws configure export-credentials` in the credential provider's
 tests. It answers from files named by environment variables, reaches nothing,
 and counts its calls in a file.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';

/**
 File that receives one line per call, when named.
 */
const countFile = process.env
  .MVM_FAKE_CRED_COUNT
  ?? '';

/**
 Milliseconds to wait before answering, for the single-flight case.
 */
const delayMs = Number(process.env
  .MVM_FAKE_CRED_DELAY_MS
  ?? '0',);

/**
 File holding the exact standard error of a failed `export-credentials` call.
 */
const failFile = process.env
  .MVM_FAKE_CRED_FAIL_FILE
  ?? '';

/**
 File holding the standard output of a successful call.
 */
const outputFile = process.env
  .MVM_FAKE_CRED_OUTPUT_FILE
  ?? '';

if (countFile !== '')
  await appendFile(
    countFile,
    '1\n',
  );
if (delayMs > 0)
  await new Promise(function pause(resolve,) {
    setTimeout(
      resolve,
      delayMs,
    );
  },);
if (failFile !== '') {
  /**
   Exact standard error the CLI printed.
   */
  const said = await readFile(
    failFile,
    'utf8',
  );
  process.stderr
    .write(said.endsWith('\n',) ? said : `${said}\n`,);
  process.exit(Number(process.env
    .MVM_FAKE_CRED_FAIL_STATUS
    ?? '255',),);
}
if (outputFile !== '') {
  /**
   Exact standard output the CLI printed.
   */
  const printed = await readFile(
    outputFile,
    'utf8',
  );
  process.stdout
    .write(printed,);
}
