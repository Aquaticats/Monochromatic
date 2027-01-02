/**
 Controls for reading a `chromapm install` failure line and putting the failed lock rows back by themselves.

 The JSON line is built here the way `failed_rows_json_line` in
 `package/chromapm/cli/src/toolchain/sync_report_text.rs` builds it: one JSON object with the field `chromapmInstall`,
 holding a `failed` list whose entries have an `id` and a `reason`.

 @module
 */

import {
  createHash,
} from 'node:crypto';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  LOCK_ROWS_NOT_PUT_BACK,
  NO_INSTALL_FAILURES,
  putFailedRowsBackInLock,
  readInstallFailures,
} from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 The lock schema version the fixtures write.
 */
const SCHEMA_VERSION = 1;

/**
 The plan name the fixtures record.
 */
const GENERATED_FROM = 'chromapm.plan.jsonc';

/**
 The plan indent the fixtures use.
 */
const JSON_INDENT = 2;

/**
 One tool id that failed on the night.
 */
const FAILED_ID = 'github:openinterpreter/openinterpreter';

/**
 One tool id that installed on the night.
 */
const INSTALLED_ID = 'alpha';

/**
 A reason holding a line break, which the JSON line escapes.
 */
const FAILED_REASON = 'bin install (i) failed: the archive holds a link\nsecond line';

/**
 A lock text holding the given row versions and a digest built the way chromapm builds it.

 @param versionOf - version of each tool id

 @returns the lock text
 */
function lockText(versionOf: Readonly<Record<string, string>>,): string {
  /**
   The rows the lock holds.
   */
  const tools = Object.fromEntries(Object.entries(versionOf,)
    .toSorted(function byId([left,], [right,],) {
      return left.localeCompare(right,);
    },)
    .map(function rowOf([id, version,],) {
      return [
        id,
        {
          request: `github:example/${id}@latest`,
          version,
          route: 'archive',
          bins: [id,],
          env: {},
          options: {},
          artifacts: {},
        },
      ] as const;
    },),);
  /**
   The lock body the digest covers.
   */
  const body = {
    schemaVersion: SCHEMA_VERSION,
    generatedFrom: GENERATED_FROM,
    tools,
  };
  /**
   The digest chromapm records last.
   */
  const digest = `sha256:${createHash('sha256',)
    .update(JSON.stringify(body,),)
    .digest('hex',)}`;
  return `${JSON.stringify({
    ...body,
    digest,
  }, undefined, JSON_INDENT,)}\n`;
}

/**
 The JSON line `chromapm install` prints after its prose report for failed rows.

 @param id - failed tool id

 @param reason - its failure reason

 @returns the line without a newline
 */
function installLine({
  id,
  reason,
}: {
  readonly id: string;
  readonly reason: string;
},): string {
  return JSON.stringify({ chromapmInstall: { failed: [{ id, reason, },], }, },);
}

//endregion Fixtures

await describe({
  name: 'reading the install failure answer and putting failed rows back',
  children: [
    //region Reading the answer
    it({
      name: 'reads the failed tools out of the last JSON line and escapes a newline in a reason',
      fn: async () => {
        /**
         Output with prose lines before the JSON answer.
         */
        const output = [
          'chromapm install: 1 installed, 0 unchanged, 1 failed, 0 stayed behind',
          `chromapm install: ${FAILED_ID} failed: ${FAILED_REASON}`,
          installLine({
            id: FAILED_ID,
            reason: FAILED_REASON,
          },),
          'chromapm install: folders list /home/user/.chromapm/environment.list unchanged',
          '',
        ].join('\n',);
        expect(readInstallFailures(output,),).toEqual([
          {
            id: FAILED_ID,
            reason: FAILED_REASON,
            heldBy: 'install',
          },
        ],);
      },
    },),
    it({
      name: 'answers no failures for empty output, prose without a JSON line, and every malformed answer',
      fn: async () => {
        expect(readInstallFailures('',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('chromapm install: it failed\n',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{not json}\n',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"other":1}\n',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"chromapmInstall":{}}\n',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"chromapmInstall":{"failed":[{"id":"a"}]}}\n',),).toBe(NO_INSTALL_FAILURES,);
        expect(readInstallFailures('{"chromapmInstall":{"failed":[3]}}\n',),).toBe(NO_INSTALL_FAILURES,);
      },
    },),
    //endregion Reading the answer
    //region Putting rows back
    it({
      name: 'puts an old row back for a failed tool and keeps every installed tool new',
      fn: async () => {
        /**
         The old lock.
         */
        const before = lockText({
          [FAILED_ID]: '0.0.71',
          [INSTALLED_ID]: '1.0.0',
        },);
        /**
         The update's new lock.
         */
        const current = lockText({
          [FAILED_ID]: '0.0.75',
          [INSTALLED_ID]: '2.0.0',
        },);
        /**
         The lock expected after only the failed row goes back.
         */
        const expected = lockText({
          [FAILED_ID]: '0.0.71',
          [INSTALLED_ID]: '2.0.0',
        },);
        expect(putFailedRowsBackInLock({
          currentText: current,
          beforeText: before,
          failed: [{
            id: FAILED_ID,
            reason: FAILED_REASON,
            heldBy: 'install',
          },],
        },),).toBe(expected,);
      },
    },),
    it({
      name: 'leaves out the row of a newly added tool that failed and refuses an answer about no row or every row',
      fn: async () => {
        /**
         The old lock with no row for the new tool.
         */
        const before = lockText({ [INSTALLED_ID]: '1.0.0', },);
        /**
         The update's new lock with the new failed tool.
         */
        const current = lockText({
          [FAILED_ID]: '0.0.75',
          [INSTALLED_ID]: '2.0.0',
        },);
        expect(putFailedRowsBackInLock({
          currentText: current,
          beforeText: before,
          failed: [{
            id: FAILED_ID,
            reason: FAILED_REASON,
            heldBy: 'install',
          },],
        },),).toBe(lockText({ [INSTALLED_ID]: '2.0.0', },),);
        expect(putFailedRowsBackInLock({
          currentText: current,
          beforeText: before,
          failed: [],
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
        expect(putFailedRowsBackInLock({
          currentText: current,
          beforeText: before,
          failed: [{
            id: 'no-row',
            reason: FAILED_REASON,
            heldBy: 'install',
          },],
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
        expect(putFailedRowsBackInLock({
          currentText: current,
          beforeText: before,
          failed: [
            {
              id: FAILED_ID,
              reason: FAILED_REASON,
              heldBy: 'install',
            },
            {
              id: INSTALLED_ID,
              reason: FAILED_REASON,
              heldBy: 'install',
            },
          ],
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
      },
    },),
    it({
      name: 'refuses lock text that is not JSON or lacks its schema fields',
      fn: async () => {
        /**
         The old lock.
         */
        const before = lockText({ [INSTALLED_ID]: '1.0.0', },);
        /**
         A failed row list naming the tool.
         */
        const failed = [{
          id: INSTALLED_ID,
          reason: FAILED_REASON,
          heldBy: 'install',
        },] as const;
        expect(putFailedRowsBackInLock({
          currentText: 'not json',
          beforeText: before,
          failed,
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
        expect(putFailedRowsBackInLock({
          currentText: before,
          beforeText: 'not json',
          failed,
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
        expect(putFailedRowsBackInLock({
          currentText: '{"tools":{}}',
          beforeText: before,
          failed,
        },),).toBe(LOCK_ROWS_NOT_PUT_BACK,);
      },
    },),
    //endregion Putting rows back
  ],
},);
