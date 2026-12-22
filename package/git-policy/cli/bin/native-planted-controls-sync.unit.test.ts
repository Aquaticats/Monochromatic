import { rejects } from 'node:assert/strict';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import { describe, expect, it } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  plantedControlsRecordName,
  SYNC_DEADLINE_MILLISECONDS,
  writeFileAtomically,
  writePlantedControlsRecord,
} from './native-planted-controls-record.ts';
import {
  NativeVerificationError,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import { writeStandInNodePrograms } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';


/** Short deadline supplied to the real runner only for the stall test. */
const testDeadlineMilliseconds = 400;

/** Hand-written stand-in: unlike real sync, it only idles, then exits successfully. */
const standInDelayMilliseconds = testDeadlineMilliseconds * 4;

/**
 Install a private executable search path for this serial suite.

 @param bin - Directory containing the stand-in sync, or empty for a missing command

 @returns Restoration for the test's previous PATH
 */
function usePath(bin: string): Disposable {
  /** Previous search path, including whether it was set. */
  const previousPath = process.env.PATH;
  process.env.PATH = bin;
  return {
    [Symbol.dispose](): void {
      if (previousPath === undefined)
        delete process.env.PATH;
      else
        process.env.PATH = previousPath;
    },
  };
}

await describe({
  name: writePlantedControlsRecord.name,
  concurrency: 1,
  children: [
    it({
      name: 'keeps the previous evidence and removes the temporary record when sync is missing or fails',
      fn: async () => {
        /** Evidence directory and isolated executable search path for this test process. */
        await using root = await mkdtempDisposable(join(scratchRoot(), 'planted-controls-sync-'));
        /** The evidence is separate from the command fixture so its entries can be checked exactly. */
        const evidence = join(root.path, 'evidence');
        /** An empty PATH directory initially makes sync unavailable. */
        const bin = join(root.path, 'bin');
        await Promise.all([mkdir(evidence), mkdir(bin)]);
        /** Write the prior record through the real sync before replacing PATH. */
        const record = { prior: true };
        const target = await writePlantedControlsRecord({ evidence, record });
        using path = usePath(bin);
        await rejects(
          writePlantedControlsRecord({ evidence, record: { replacement: true } }),
          function missingSync(error: unknown) {
            expect(error).toBeInstanceOf(NativeVerificationError);
            expect(String(error)).toContain(target);
            expect(String(error)).toContain('sync --data');
            expect(String(error)).toContain('spawn sync ENOENT');
            return true;
          },
        );
        expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
        // What: a `sync` of the fixture's own that answers 1, in place of the distribution's `false`.
        // Why: on Ubuntu 26.04 every name under `/usr/bin` is a symbolic link into one coreutils program that runs
        // whichever program its own name selects, so a link called `sync` pointing at `false` prints that program's
        // name and runs `sync` itself, which answers 0 (measured on a rented machine on 2026-12-02, where this arm
        // answered "the writer did NOT reject").
        await writeFile(join(bin, 'sync'), `#!/bin/sh\nexit 1\n`, { mode: 0o700 });
        await rejects(
          writePlantedControlsRecord({ evidence, record: { replacement: true } }),
          function failedSync(error: unknown) {
            expect(error).toBeInstanceOf(NativeVerificationError);
            expect(String(error)).toContain(target);
            expect(String(error)).toContain('status 1');
            return true;
          },
        );
        expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
        expect(await readFile(target, 'utf8')).toBe(`${JSON.stringify(record, null, 2)}\n`);
      },
    }),
    it({
      name: 'fails a stalled sync at the command deadline and keeps the prior record',
      fn: async ctx => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'planted-controls-stall-'));
        const evidence = join(root.path, 'evidence');
        const bin = join(root.path, 'bin');
        await Promise.all([mkdir(evidence), mkdir(bin)]);
        const record = { prior: true };
        const target = await writePlantedControlsRecord({ evidence, record });
        await writeStandInNodePrograms({
          folder: bin,
          programs: { sync: `setTimeout(() => {}, ${String(standInDelayMilliseconds)});\n`, },
        },);
        using path = usePath(bin);
        // Observe the production request before shortening the deadline passed to the real runner.
        const runSync = ctx.sinon.spy(async function runWithShortDeadline(options: Parameters<typeof runCommand>[0]) {
          return await runCommand({ ...options, deadlineMilliseconds: testDeadlineMilliseconds });
        });
        await rejects(
          writeFileAtomically({ file: target, text: '{}\n', runSync }),
          function deadline(error: unknown) {
            expect(error).toBeInstanceOf(NativeVerificationError);
            expect(String(error)).toContain(target);
            // The real verification runner builds this text in package/test-container/core/src/native-verification-process.ts, in runCommand.
            expect(String(error)).toContain(`still running after ${String(testDeadlineMilliseconds)} ms`);
            return true;
          },
        );
        expect(runSync.firstCall.args[0].deadlineMilliseconds).toBe(SYNC_DEADLINE_MILLISECONDS);
        expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
        expect(await readFile(target, 'utf8')).toBe(`${JSON.stringify(record, null, 2)}\n`);
      },
    }),
    it({
      name: 'passes one option-like temporary path with spaces, quotes and a newline after --',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'planted-controls-argv-'));
        const bin = join(root.path, 'bin');
        const cwd = process.cwd();
        const evidence = `-evidence 'one' "two"\nnext`;
        const log = join(root.path, 'argv.json');
        using restoreCwd = {
          [Symbol.dispose](): void {
            process.chdir(cwd);
          },
        };
        process.chdir(root.path);
        await Promise.all([mkdir(evidence), mkdir(bin)]);
        await writeStandInNodePrograms({
          folder: bin,
          programs: {
            sync: `const { writeFileSync } = require('node:fs');
writeFileSync(${JSON.stringify(log)}, JSON.stringify(process.argv.slice(2)));
`,
          },
        },);
        using path = usePath(bin);
        const target = await writePlantedControlsRecord({ evidence, record: {} });
        const [mode, end, operand, ...extra] = JSON.parse(await readFile(log, 'utf8')) as readonly string[];
        expect([mode, end, ...extra]).toEqual(['--data', '--']);
        expect(target).toBe(join(evidence, plantedControlsRecordName));
        expect(operand?.startsWith(`${target}.`)).toBe(true);
        expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
      },
    }),
  ],
});
