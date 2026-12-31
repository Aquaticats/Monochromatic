/**
 Tests for the Claude Code advisor call ledger writer and reader.

 Every test uses a disposable home under the test scratch folder, so no test
 reads or writes the owner's real call ledger.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  appendFile,
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
} from 'node:fs/promises';
import { dirname, join, resolve, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  AdvisorLedgerError,
  advisorLedgerFilePath,
  appendAdvisorLedgerEntry,
  readAdvisorLedger,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Built package URL imported by each concurrent writer process.
 */
const DIST_ENTRY_URL = pathToFileURL(
  resolve(
    import.meta.dirname,
    '../dist/final/node/index.mjs',
  ),
).href;

/**
 Fixed entry time used where tests compare the stored time.
 */
const FIXED_TIME = '2026-12-20T12:00:00.000Z';

/**
 Entries each of two concurrent writer processes appends.
 */
const ENTRIES_PER_CONCURRENT_WRITER = 12;

//endregion Constants

//region Fixtures

/**
 Ledger path under a disposable home with no XDG override.
 */
function ledgerPathForHome(home: string,): string {
  return join(
    home,
    '.local',
    'state',
    'monochromatic-dev',
    'advisor',
    'calls.jsonl',
  );
}

/**
 Base call entry for tests.
 */
const SAMPLE_ENTRY = {
  sessionId: 'session-one',
  toolCallId: 'call-one',
  model: 'fable',
  fallbackReason: 'opus answered "overloaded"',
  serializedTextBytes: 4_096,
  tokens: 1_234,
  seconds: 2.5,
  outcome: 'answered',
} as const;

/**
 Run one ledger operation and return what it threw.

 @param action - operation expected to reject

 @returns rejected value, or undefined when it resolved
 */
async function caughtAsyncError(action: () => Promise<unknown>,): Promise<unknown> {
  try {
    await action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Run one child Node module script and wait for it to finish.

 @param script - module script text

 @returns nothing when the process exits zero
 */
async function runNodeScript(script: string,): Promise<void> {
  /**
   Child process running the writer module script.
   */
  const child = spawn(
    process.execPath,
    [
      '--input-type=module',
      '--eval',
      script,
    ],
    { stdio: 'inherit', },
  );
  await once(child, 'close',);
  if (child.exitCode !== 0)
    throw new Error(`child writer failed with exit code ${String(child.exitCode,)}`,);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: appendAdvisorLedgerEntry.name,
      children: [
        it({
          name: 'creates the ledger folder and appends one line for one call',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-write-',
            ),);
            /**
             Written entry returned by the writer.
             */
            const written = await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: {
                ...SAMPLE_ENTRY,
                time: FIXED_TIME,
              },
            },);
            expect(written,).toEqual({
              time: FIXED_TIME,
              ...SAMPLE_ENTRY,
            },);
            /**
             Ledger file path under the disposable home.
             */
            const filePath = ledgerPathForHome(directory.path,);
            /**
             File information proving the folder and file exist.
             */
            const info = await stat(filePath,);
            expect(info.isFile(),).toBe(true,);
            /**
             Raw ledger text.
             */
            const text = await readFile(
              filePath,
              'utf8',
            );
            expect(text.endsWith('\n',),).toBe(true,);
            expect(text.trim().split('\n',).length,).toBe(1,);
            expect(JSON.parse(text,),).toEqual({
              time: FIXED_TIME,
              ...SAMPLE_ENTRY,
            },);
          },
        },),
        it({
          name: 'defaults the time to now when the caller omits it',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-time-default-',
            ),);
            /**
             Written entry whose time the writer filled.
             */
            const written = await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: SAMPLE_ENTRY,
            },);
            /**
             Parsed finish time returned by the writer.
             */
            const parsedTime = Date.parse(written.time,);
            expect(Number.isNaN(parsedTime,),).toBe(false,);
          },
        },),
        it({
          name: 'appends a second call after the first',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-second-',
            ),);
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: {
                ...SAMPLE_ENTRY,
                time: FIXED_TIME,
              },
            },);
            /**
             Second entry whose call ended without an answering model.
             */
            const failedEntry = {
              time: '2026-12-20T12:01:00.000Z',
              sessionId: 'session-one',
              toolCallId: 'call-two',
              serializedTextBytes: 512,
              tokens: 0,
              seconds: 0,
              outcome: 'exhausted',
            } as const;
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: failedEntry,
            },);
            /**
             Ledger read back after both appends.
             */
            const read = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(read.skippedTornLastLine,).toBe(false,);
            expect(read.entries.length,).toBe(2,);
            expect(read.entries[0],).toEqual({
              time: FIXED_TIME,
              ...SAMPLE_ENTRY,
            },);
            expect(read.entries[1],).toEqual(failedEntry,);
            expect(read.entries[1]?.model,).toBeUndefined();
            expect(read.entries[1]?.fallbackReason,).toBeUndefined();
          },
        },),
        ...([
          {
            label: 'an empty session id',
            override: { sessionId: '', },
            expectedField: 'sessionId',
          },
          {
            label: 'a fractional byte size',
            override: { serializedTextBytes: 1.5, },
            expectedField: 'serializedTextBytes',
          },
          {
            label: 'negative token count',
            override: { tokens: -1, },
            expectedField: 'tokens',
          },
          {
            label: 'negative seconds',
            override: { seconds: -0.5, },
            expectedField: 'seconds',
          },
          {
            label: 'an empty outcome',
            override: { outcome: '', },
            expectedField: 'outcome',
          },
        ]).map(function mapInvalidEntry(testCase,) {
          return it({
            name: `refuses ${testCase.label} before writing`,
            fn: async () => {
              await using directory = await mkdtempDisposable(join(
                scratchRoot(),
                'advisor-ledger-invalid-',
              ),);
              /**
               Failure from appending the invalid entry.
               */
              const caught = await caughtAsyncError(async function appendInvalid() {
                await appendAdvisorLedgerEntry({
                  home: directory.path,
                  environment: {},
                  entry: {
                    ...SAMPLE_ENTRY,
                    ...testCase.override,
                  },
                },);
              },);
              expect(caught,).toBeInstanceOf(AdvisorLedgerError,);
              /**
               Typed ledger error for field and message checks.
               */
              const error = caught as AdvisorLedgerError;
              expect(error.message,).toContain(testCase.expectedField,);
              expect(error.message,).toContain(ledgerPathForHome(directory.path,),);
            },
          },);
        },),
        it({
          name: 'throws a file-naming error when the ledger path cannot be written',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-write-fail-',
            ),);
            /**
             Path holding a directory where the ledger file belongs.
             */
            const filePath = ledgerPathForHome(directory.path,);
            await mkdir(
              filePath,
              { recursive: true, },
            );
            /**
             Failure from appending to that path.
             */
            const caught = await caughtAsyncError(async function appendUnwritable() {
              await appendAdvisorLedgerEntry({
                home: directory.path,
                environment: {},
                entry: SAMPLE_ENTRY,
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorLedgerError,);
            /**
             Typed ledger error for message checks.
             */
            const error = caught as AdvisorLedgerError;
            expect(error.filePath,).toBe(filePath,);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('could not append',);
            expect(error.cause,).toBeDefined();
          },
        },),
        it({
          name: 'appends two writers at once without interleaving lines',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-concurrent-',
            ),);
            /**
             Build the script one child process runs to append its own entries.

             @param prefix - tool call id prefix for this writer

             @returns module script text
             */
            function scriptFor(prefix: string,): string {
              return `
import { appendAdvisorLedgerEntry } from ${JSON.stringify(DIST_ENTRY_URL,)};
for (let index = 0; index < ${String(ENTRIES_PER_CONCURRENT_WRITER,)}; index += 1) {
  await appendAdvisorLedgerEntry({
    home: ${JSON.stringify(directory.path,)},
    environment: {},
    entry: {
      sessionId: 'session-concurrent',
      toolCallId: ${JSON.stringify(prefix,)} + '-' + String(index),
      model: 'fable',
      serializedTextBytes: 100,
      tokens: 20,
      seconds: 0.25,
      outcome: 'answered',
    },
  });
}
`;
            }
            await Promise.all([
              runNodeScript(scriptFor('writer-a',),),
              runNodeScript(scriptFor('writer-b',),),
            ],);
            /**
             Ledger read after both processes finished.
             */
            const read = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(read.skippedTornLastLine,).toBe(false,);
            expect(read.entries.length,).toBe(ENTRIES_PER_CONCURRENT_WRITER * 2,);
            /**
             Every tool call id recorded by both processes.
             */
            const toolCallIds = read.entries.map(function toolCallId(entry,): string {
              return entry.toolCallId;
            },);
            expect(new Set(toolCallIds,).size,).toBe(ENTRIES_PER_CONCURRENT_WRITER * 2,);
            expect(toolCallIds.every(function fromEitherWriter(id: string,): boolean {
              return id.startsWith('writer-a-',) || id.startsWith('writer-b-',);
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: readAdvisorLedger.name,
      children: [
        it({
          name: 'returns no entries when the ledger is absent',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-absent-',
            ),);
            /**
             Ledger read from a home with no ledger file.
             */
            const read = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(read,).toEqual({
              entries: [],
              skippedTornLastLine: false,
            },);
          },
        },),
        it({
          name: 'skips a torn last line and says so, keeping earlier lines',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-torn-',
            ),);
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: {
                ...SAMPLE_ENTRY,
                time: FIXED_TIME,
              },
            },);
            /**
             Ledger file path for the raw torn-line append.
             */
            const filePath = ledgerPathForHome(directory.path,);
            await appendFile(
              filePath,
              '{"time":"2026-12-20T12:02:00.000Z","sessionId":"torn',
              'utf8',
            );
            /**
             Ledger read while the last line is torn.
             */
            const tornRead = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(tornRead.skippedTornLastLine,).toBe(true,);
            expect(tornRead.entries.length,).toBe(1,);
            expect(tornRead.entries[0]?.toolCallId,).toBe('call-one',);
            /**
             Later entry appended after the torn line.
             */
            const laterEntry = {
              time: '2026-12-20T12:03:00.000Z',
              sessionId: 'session-one',
              toolCallId: 'call-after-torn',
              serializedTextBytes: 10,
              tokens: 1,
              seconds: 0.1,
              outcome: 'answered',
            } as const;
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: laterEntry,
            },);
            /**
             Ledger read after a later writer started a fresh line.
             */
            const repairedRead = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(repairedRead.skippedTornLastLine,).toBe(false,);
            expect(repairedRead.entries.map(function id(entry,): string {
              return entry.toolCallId;
            },),).toEqual([
              'call-one',
              'call-after-torn',
            ],);
          },
        },),
        it({
          name: 'skips unreadable and malformed complete lines without hiding neighbors',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-malformed-lines-',
            ),);
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: {
                ...SAMPLE_ENTRY,
                time: FIXED_TIME,
              },
            },);
            /**
             Ledger file path for raw malformed lines.
             */
            const filePath = ledgerPathForHome(directory.path,);
            await appendFile(
              filePath,
              'not json\n[]\n{"time":"only-time"}\n',
              'utf8',
            );
            await appendAdvisorLedgerEntry({
              home: directory.path,
              environment: {},
              entry: {
                ...SAMPLE_ENTRY,
                toolCallId: 'call-last',
                time: '2026-12-20T12:04:00.000Z',
              },
            },);
            /**
             Ledger read past the damaged complete lines.
             */
            const read = await readAdvisorLedger({
              home: directory.path,
              environment: {},
            },);
            expect(read.skippedTornLastLine,).toBe(false,);
            expect(read.entries.map(function id(entry,): string {
              return entry.toolCallId;
            },),).toEqual([
              'call-one',
              'call-last',
            ],);
          },
        },),
        it({
          name: 'refuses a ledger path that cannot be read',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-ledger-unreadable-',
            ),);
            /**
             Path holding a directory where the ledger file belongs.
             */
            const filePath = ledgerPathForHome(directory.path,);
            await mkdir(
              dirname(filePath,),
              { recursive: true, },
            );
            await mkdir(
              filePath,
              { recursive: true, },
            );
            /**
             Failure from reading that path.
             */
            const caught = await caughtAsyncError(async function readUnreadable() {
              await readAdvisorLedger({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorLedgerError,);
            /**
             Typed ledger error for message checks.
             */
            const error = caught as AdvisorLedgerError;
            expect(error.filePath,).toBe(filePath,);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('could not read',);
            expect(error.cause,).toBeDefined();
          },
        },),
      ],
    },),
    describe({
      name: advisorLedgerFilePath.name,
      children: [
        it({
          name: 'uses the home state folder when XDG_STATE_HOME is unset',
          fn: async () => {
            expect(advisorLedgerFilePath({
              home: '/fixture/home',
              environment: {},
            },),).toBe('/fixture/home/.local/state/monochromatic-dev/advisor/calls.jsonl',);
          },
        },),
        it({
          name: 'uses an absolute XDG_STATE_HOME',
          fn: async () => {
            expect(advisorLedgerFilePath({
              home: '/fixture/home',
              environment: { XDG_STATE_HOME: '/fixture/xdg-state', },
            },),).toBe('/fixture/xdg-state/monochromatic-dev/advisor/calls.jsonl',);
          },
        },),
        ...([
          {
            label: 'relative',
            value: 'relative/state',
          },
          {
            label: 'empty',
            value: '',
          },
        ]).map(function mapIgnoredXdg(testCase,) {
          return it({
            name: `ignores a ${testCase.label} XDG_STATE_HOME`,
            fn: async () => {
              expect(advisorLedgerFilePath({
                home: '/fixture/home',
                environment: { XDG_STATE_HOME: testCase.value, },
              },),).toBe('/fixture/home/.local/state/monochromatic-dev/advisor/calls.jsonl',);
            },
          },);
        },),
        it({
          name: 'names the Linux ledger path',
          fn: async () => {
            expect(advisorLedgerFilePath({
              home: '/fixture/home',
              environment: {},
              platform: 'linux',
            },),).toBe('/fixture/home/.local/state/monochromatic-dev/advisor/calls.jsonl',);
          },
        },),
        it({
          name: 'names the macOS ledger path',
          fn: async () => {
            expect(advisorLedgerFilePath({
              home: '/fixture/home',
              environment: {},
              platform: 'darwin',
            },),).toBe('/fixture/home/.local/state/monochromatic-dev/advisor/calls.jsonl',);
          },
        },),
        it({
          name: 'names the Windows ledger path under LOCALAPPDATA',
          fn: async () => {
            expect(advisorLedgerFilePath({
              home: String.raw`C:\Users\example`,
              environment: { LOCALAPPDATA: String.raw`C:\Users\example\AppData\Local`, },
              platform: 'win32',
            },),).toBe(String.raw`C:\Users\example\AppData\Local\monochromatic-dev\advisor\calls.jsonl`,);
          },
        },),
      ],
    },),
  ],
},);
