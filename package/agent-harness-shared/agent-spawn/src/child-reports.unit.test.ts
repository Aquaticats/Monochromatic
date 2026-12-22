/**
 Built child-result preview, filtering, preservation and consumption checks
 against real files in disposable injected folders. No terminal, agent, or
 real child state is used.
 */

import {
  mkdtempDisposable,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  NOTHING_TO_REPORT,
  completedChildren,
  formatSpawnResult,
  parseChildRecord,
  spawnFiles,
  type ClaudeChild,
  type PiChild,
} from '../dist/final/node/index.mjs';

//region Fixtures

const PARENT_SESSION_ID = 'parent-session';
const FOREIGN_PARENT_SESSION_ID = 'foreign-parent-session';
const SPAWN_ID = 'child-report';
const OTHER_SPAWN_ID = 'child-report-other';
const SESSION_ID = 'child-session';
const COMPLETION_MESSAGE = 'completed child message';
const PI_TRANSCRIPT = '/fixtures/transcripts/pi-child-session.jsonl';
const CLAUDE_TRANSCRIPT = '/fixtures/transcripts/claude-child-session.jsonl';
const PARENT_SESSION_FILE = '/fixtures/transcripts/parent-session.jsonl';
const CHILD_CWD = '/fixtures/project';
const RAW_TRANSCRIPT_CONTENT = 'private-transcript-content-must-not-appear';
const WARNING_CAPTURE_DEADLINE_MS = 5_000;
const HOST_DATA = {
  hostLabel: 'host-adapter-label',
  hostMetadata: {
    source: 'host-adapter',
    flags: ['preserve',],
  },
} as const;

/**
 Build a stopped Pi child record for a spawn identifier.
 */
function makePiChild(spawnId: string,): PiChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: SESSION_ID,
    status: 'stopped',
    lastMessage: COMPLETION_MESSAGE,
    sessionFile: PI_TRANSCRIPT,
    parentSessionFile: PARENT_SESSION_FILE,
    cwd: CHILD_CWD,
  };
}

/**
 Build a stopped Claude child record for a spawn identifier.
 */
function makeClaudeChild(spawnId: string,): ClaudeChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: SESSION_ID,
    status: 'stopped',
    lastMessage: COMPLETION_MESSAGE,
    transcriptPath: CLAUDE_TRANSCRIPT,
  };
}

const HOST_CASES = [
  {
    name: 'Pi',
    makeRecord: makePiChild,
    expectedProduct: 'Pi',
    expectedLabel: 'Session file',
    transcript: PI_TRANSCRIPT,
  },
  {
    name: 'Claude',
    makeRecord: makeClaudeChild,
    expectedProduct: 'Claude',
    expectedLabel: 'Transcript',
    transcript: CLAUDE_TRANSCRIPT,
  },
] as const;

const MALFORMED_STATE_CASES = [
  {
    name: 'malformed JSON',
    filename: 'malformed-json.json',
    text: `{"spawnId":${JSON.stringify(SPAWN_ID,)},"lastMessage":${JSON.stringify(RAW_TRANSCRIPT_CONTENT,)}`,
  },
  {
    name: 'an incomplete saved record',
    filename: 'incomplete-record.json',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      status: 'finished',
      lastMessage: RAW_TRANSCRIPT_CONTENT,
      transcriptPath: RAW_TRANSCRIPT_CONTENT,
    },),
  },
] as const;

//endregion Fixtures

//region Helpers

/**
 Write one child record directly into a host directory.
 */
async function writeChild(
  {
    directory,
    record,
  }: {
    readonly directory: string;
    readonly record: PiChild | ClaudeChild;
  },
): Promise<{
  readonly active: string;
  readonly reported: string
}> {
  const files = spawnFiles({
    directory,
    spawnId: record.spawnId,
  },);
  await writeFile(
    files.active,
    JSON.stringify(record,),
    'utf8',
  );
  return files;
}

/**
 Bound the wait for the logger's microtask-batched console warning.
 */
async function waitForWarning(printed: Promise<void>,): Promise<void> {
  const deadline = Promise.withResolvers<'deadline'>();
  const timer = setTimeout(
    function expireWarningWait() {
      deadline.resolve('deadline',);
    },
    WARNING_CAPTURE_DEADLINE_MS,
  );
  timer.unref();
  await using cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      clearTimeout(timer,);
    },
  };
  const outcome = await Promise.race([
    printed.then(function markPrinted() {
      return 'printed' as const;
    },),
    deadline.promise,
  ],);
  expect(outcome,).toBe('printed',);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region Parent output formatting

    describe({
      name: formatSpawnResult.name,
      children: [
        ...HOST_CASES.map(function mapHostFormat(host,) {
          return it({
            name: `uses the ${host.name} product label and transcript field`,
            fn: async () => {
              const record = {
                ...host.makeRecord(SPAWN_ID,),
                ...HOST_DATA,
              };
              const expected = [
                `Spawned ${host.expectedProduct} session completed (spawnId: ${SPAWN_ID}):`,
                `Session ID: ${SESSION_ID}`,
                `${host.expectedLabel}: ${host.transcript}`,
                `Last assistant message:\n${COMPLETION_MESSAGE}`,
              ].join('\n',);
              expect(formatSpawnResult(record,),).toBe(expected,);
            },
          },);
        },),
        it({
          name: 'uses the fallback when no assistant message was produced',
          fn: async () => {
            const record = {
              ...makePiChild(SPAWN_ID,),
              lastMessage: '',
            };
            const lines = formatSpawnResult(record,)
              .split('\n',);
            expect(lines.at(-1,),).toBe('No assistant message was produced.',);
          },
        },),
      ],
    },),

    //endregion Parent output formatting

    //region Preview and consumption

    describe({
      name: completedChildren.name,
      children: [
        it({
          name: 'previews a completed child without renaming it before consumption',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-reports-preview-',),
            );
            const record = makePiChild(SPAWN_ID,);
            const { active, reported, } = await writeChild({
              directory: fixture.path,
              record,
            },);
            const before = await readFile(active, 'utf8',);

            const preview = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: false,
            },);
            expect(preview,).toBe(formatSpawnResult(record,),);
            expect(await readFile(active, 'utf8',),).toBe(before,);
            expect(await readdir(fixture.path,),).toEqual([basename(active,),],);

            const consumed = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: true,
            },);
            expect(consumed,).toBe(formatSpawnResult(record,),);
            expect(await readdir(fixture.path,),).toEqual([basename(reported,),],);
            expect(await readFile(reported, 'utf8',),).toBe(before,);
          },
        },),
        ...HOST_CASES.map(function mapHostPreservation(host,) {
          return it({
            name: `delivers the ${host.name} result and preserves unknown host fields`,
            fn: async () => {
              await using fixture = await mkdtempDisposable(
                join(scratchRoot(), 'child-reports-host-fields-',),
              );
              const record = {
                ...host.makeRecord(SPAWN_ID,),
                ...HOST_DATA,
              };
              const { active, reported, } = await writeChild({
                directory: fixture.path,
                record,
              },);
              const before = await readFile(active, 'utf8',);

              const result = await completedChildren({
                directory: fixture.path,
                parentSessionId: PARENT_SESSION_ID,
                consume: true,
              },);
              expect(result,).toBe(formatSpawnResult(record,),);
              expect(await readdir(fixture.path,),).toEqual([basename(reported,),],);
              const reportedText = await readFile(reported, 'utf8',);
              expect(reportedText,).toBe(before,);
              expect(parseChildRecord(reportedText,),).toEqual(record,);
            },
          },);
        },),
        it({
          name: 'delivers only stopped children of the calling parent',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-reports-filter-',),
            );
            const stopped = makePiChild(SPAWN_ID,);
            const running = {
              ...makeClaudeChild(OTHER_SPAWN_ID,),
              status: 'running',
            } as const;
            const foreign = makeClaudeChild('child-report-foreign',);
            const foreignWithParent = {
              ...foreign,
              parentSessionId: FOREIGN_PARENT_SESSION_ID,
            };
            const stoppedFiles = await writeChild({
              directory: fixture.path,
              record: stopped,
            },);
            const runningFiles = await writeChild({
              directory: fixture.path,
              record: running,
            },);
            const foreignFiles = await writeChild({
              directory: fixture.path,
              record: foreignWithParent,
            },);
            const runningBefore = await readFile(runningFiles.active, 'utf8',);
            const foreignBefore = await readFile(foreignFiles.active, 'utf8',);

            const result = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: true,
            },);
            expect(result,).toBe(formatSpawnResult(stopped,),);
            expect(await readFile(runningFiles.active, 'utf8',),).toBe(runningBefore,);
            expect(await readFile(foreignFiles.active, 'utf8',),).toBe(foreignBefore,);
            expect(await readdir(fixture.path,),).toEqual([
              basename(runningFiles.active,),
              basename(foreignFiles.active,),
              basename(stoppedFiles.reported,),
            ].toSorted(),);
          },
        },),
        it({
          name: 'never consumes or previews over an existing reported marker',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-reports-marker-',),
            );
            const record = makePiChild(SPAWN_ID,);
            const { active, reported, } = await writeChild({
              directory: fixture.path,
              record,
            },);
            const sentinel = 'another file already owns this reported path';
            await writeFile(reported, sentinel, 'utf8',);
            const activeBefore = await readFile(active, 'utf8',);

            const preview = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: false,
            },);
            expect(preview,).toBe(NOTHING_TO_REPORT,);

            const consumed = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: true,
            },);
            expect(consumed,).toBe(NOTHING_TO_REPORT,);
            expect(await readFile(active, 'utf8',),).toBe(activeBefore,);
            expect(await readFile(reported, 'utf8',),).toBe(sentinel,);
            expect(await readdir(fixture.path,),).toEqual([
              basename(active,),
              basename(reported,),
            ].toSorted(),);
          },
        },),
        it({
          name: 'delivers exactly one report to two real concurrent consumers',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-reports-race-',),
            );
            const record = makeClaudeChild(SPAWN_ID,);
            const { active, reported, } = await writeChild({
              directory: fixture.path,
              record,
            },);
            expect(await readdir(fixture.path,),).toEqual([basename(active,),],);

            const outcomes = await Promise.all([
              completedChildren({
                directory: fixture.path,
                parentSessionId: PARENT_SESSION_ID,
                consume: true,
              },),
              completedChildren({
                directory: fixture.path,
                parentSessionId: PARENT_SESSION_ID,
                consume: true,
              },),
            ],);
            const delivered = outcomes.filter(function isReport(value,): value is string {
              return (typeof value) === 'string';
            },);
            expect(delivered,).toEqual([formatSpawnResult(record,),],);
            expect(
              outcomes.filter(function isNothing(value,) {
                return value === NOTHING_TO_REPORT;
              },),
            ).toEqual([NOTHING_TO_REPORT,],);
            expect(await readdir(fixture.path,),).toEqual([basename(reported,),],);
            const reportedText = await readFile(reported, 'utf8',);
            expect(parseChildRecord(reportedText,),).toEqual(record,);
          },
        },),
        it({
          name: 'skips malformed state without leaking its raw content or block an unrelated result',
          fn: async (ctx,) => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-reports-malformed-',),
            );
            const good = makePiChild(SPAWN_ID,);
            const goodFiles = await writeChild({
              directory: fixture.path,
              record: good,
            },);
            const malformedFiles = await Promise.all(
              MALFORMED_STATE_CASES.map(async function writeMalformed(sample,) {
                const files = spawnFiles({
                  directory: fixture.path,
                  spawnId: sample.filename.slice(0, -'.json'.length),
                },);
                await writeFile(
                  files.active,
                  sample.text,
                  'utf8',
                );
                return {
                  ...sample,
                  active: files.active,
                };
              },),
            );
            const warning = Promise.withResolvers<void>();
            const warn = ctx.sinon.stub(console, 'warn',)
              .callsFake(function captureWarning(text: unknown,): void {
                if (String(text,).includes('spawn state unreadable',)) warning.resolve();
              },);

            const result = await completedChildren({
              directory: fixture.path,
              parentSessionId: PARENT_SESSION_ID,
              consume: true,
            },);
            await waitForWarning(warning.promise,);

            expect(result,).toBe(formatSpawnResult(good,),);
            expect(await readFile(goodFiles.reported, 'utf8',),)
              .toBe(JSON.stringify(good,),);
            const malformedContents = await Promise.all(
              malformedFiles.map(function readMalformed(sample,) {
                return readFile(sample.active, 'utf8',);
              },),
            );
            expect(malformedContents,).toEqual(
              malformedFiles.map(function expectedMalformed(sample,) {
                return sample.text;
              },),
            );
            const diagnostic = warn.getCalls()
              .map(function textOf(call,) {
                return call.args.map(String,)
                  .join(' ',);
              },)
              .join('\n',);
            expect(diagnostic,).toContain('spawn state unreadable',);
            for (const sample of malformedFiles)
              expect(diagnostic,).toContain(sample.filename,);
            expect(diagnostic,).not.toContain(RAW_TRANSCRIPT_CONTENT,);
            for (const sample of MALFORMED_STATE_CASES)
              expect(diagnostic,).not.toContain(sample.text,);
          },
        },),
      ],
    },),

    //endregion Preview and consumption
  ],
},);
