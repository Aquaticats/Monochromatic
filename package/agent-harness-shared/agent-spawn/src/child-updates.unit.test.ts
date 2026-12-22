/**
 Built child record parsing and state update checks against real files in
 disposable injected folders. No terminal, agent, or real child state is used.
 */

import {
  mkdtempDisposable,
  readFile,
  readdir,
  rename,
  stat,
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
  SpawnStateError,
  claimChild,
  completeChild,
  discardUnclaimedChild,
  parseChildRecord,
  spawnFiles,
  type ClaudeChild,
  type PiChild,
  type SpawnRecord,
  writeInitialChild,
} from '../dist/final/node/index.mjs';

//region Fixtures

const FIXTURE_DIRECTORY = '/fixtures/spawns';
const SPAWN_ID = 'child-update-target';
const OTHER_SPAWN_ID = 'child-update-other';
const COMPLETED_SPAWN_ID = 'child-update-completed';
const STOPPED_SPAWN_ID = 'child-update-stopped';
const SESSION_ID = 'session-claim-first';
const OTHER_SESSION_ID = 'session-claim-second';
const TRANSCRIPT = '/fixtures/transcripts/child-session.jsonl';
const OTHER_TRANSCRIPT = '/fixtures/transcripts/other-child-session.jsonl';
const PARENT_SESSION_ID = 'parent-session';
const PARENT_SESSION_FILE = '/fixtures/transcripts/parent-session.jsonl';
const CHILD_CWD = '/fixtures/project';
const INITIAL_MESSAGE = 'initial child message';
const COMPLETION_MESSAGE = 'completed child message';
const LATEST_COMPLETION_MESSAGE = 'latest completion message';
const WRONG_CHILD_MESSAGE = 'wrong child completion message';
const PRIVATE_TRANSCRIPT_TEXT = 'private-transcript-text-must-not-leak';
const EXISTING_ENTRY_ERROR_CODE = 'EEXIST';
const INVALID_SPAWN_IDS = [
  '',
  '.',
  '..',
  'nested/child',
  String.raw`nested\child`,
  'nested\0child',
] as const;
const HOST_DATA = {
  hostLabel: 'host-adapter-label',
  hostMetadata: {
    source: 'host-adapter',
    flags: ['preserve',],
  },
} as const;

/**
 Build the Pi saved shape for a spawn identifier.
 */
function makePiChild(spawnId: string,): PiChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: '',
    status: 'running',
    lastMessage: INITIAL_MESSAGE,
    sessionFile: '',
    parentSessionFile: PARENT_SESSION_FILE,
    cwd: CHILD_CWD,
  };
}

/**
 Build the Claude Code saved shape for a spawn identifier.
 */
function makeClaudeChild(spawnId: string,): ClaudeChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: '',
    status: 'running',
    lastMessage: INITIAL_MESSAGE,
    transcriptPath: '',
  };
}

const SHAPE_CASES = [
  {
    name: 'Pi',
    makeRecord: makePiChild,
    transcriptField: 'sessionFile',
  },
  {
    name: 'Claude',
    makeRecord: makeClaudeChild,
    transcriptField: 'transcriptPath',
  },
] as const;

const INVALID_RECORD_CASES = [
  {
    name: 'a non-object JSON value',
    text: 'null',
  },
  {
    name: 'a JSON array',
    text: '[]',
  },
  {
    name: 'a non-string spawn identifier',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      spawnId: null,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a non-string session identifier',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      sessionId: null,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a non-string parent session identifier',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      parentSessionId: null,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a non-string last message',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      lastMessage: null,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'an unknown status',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      status: 'finished',
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a Pi record with a non-string session file',
    text: JSON.stringify({
      ...makePiChild(SPAWN_ID,),
      sessionFile: null,
      parentSessionFile: PRIVATE_TRANSCRIPT_TEXT,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a Pi record with a non-string parent session file',
    text: JSON.stringify({
      ...makePiChild(SPAWN_ID,),
      sessionFile: PRIVATE_TRANSCRIPT_TEXT,
      parentSessionFile: null,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a Pi record with a non-string working directory',
    text: JSON.stringify({
      ...makePiChild(SPAWN_ID,),
      sessionFile: PRIVATE_TRANSCRIPT_TEXT,
      cwd: null,
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
  {
    name: 'a Claude record with a non-string transcript path',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: null,
    },),
  },
] as const;

const MALFORMED_RECORD_TEXT =
  `{"spawnId":${JSON.stringify(SPAWN_ID,)},"lastMessage":${JSON.stringify(PRIVATE_TRANSCRIPT_TEXT,)}`;

const BROKEN_STATE_CASES = [
  {
    name: 'malformed JSON',
    text: MALFORMED_RECORD_TEXT,
  },
  {
    name: 'an incomplete saved record',
    text: JSON.stringify({
      ...makeClaudeChild(SPAWN_ID,),
      status: 'finished',
      lastMessage: PRIVATE_TRANSCRIPT_TEXT,
      transcriptPath: PRIVATE_TRANSCRIPT_TEXT,
    },),
  },
] as const;

//endregion Fixtures

//region Helpers

/**
 Capture one expected state error while allowing both synchronous and async operations.
 */
async function captureSpawnStateError(
  action: () => unknown,
): Promise<SpawnStateError> {
  try {
    await action();
  }
  catch (error) {
    expect(error,).toBeInstanceOf(SpawnStateError,);
    if (error instanceof SpawnStateError) return error;
    throw error;
  }
  throw new Error('Expected SpawnStateError but the operation succeeded.',);
}

/**
 Read and validate the active child record from disk.
 */
async function readActiveRecord(active: string,): Promise<SpawnRecord> {
  return parseChildRecord(await readFile(active, 'utf8',),);
}

//endregion Helpers

await describe({
  name: '',
  children: [
    //region Spawn file paths

    describe({
      name: spawnFiles.name,
      children: [
        it({
          name: 'returns the active and reported sibling paths',
          fn: async () => {
            const paths = spawnFiles({
              directory: FIXTURE_DIRECTORY,
              spawnId: SPAWN_ID,
            },);
            expect(paths.active,).toBe(join(FIXTURE_DIRECTORY, `${SPAWN_ID}.json`,),);
            expect(paths.reported,).toBe(join(FIXTURE_DIRECTORY, `${SPAWN_ID}.reported`,),);
          },
        },),
        ...INVALID_SPAWN_IDS.map(function mapInvalidSpawnId(spawnId,) {
          return it({
            name: `rejects the spawn identifier ${JSON.stringify(spawnId,)}`,
            fn: async () => {
              const error = await captureSpawnStateError(
                () => spawnFiles({
                  directory: FIXTURE_DIRECTORY,
                  spawnId,
                },),
              );
              expect(error.message,).toContain(JSON.stringify(spawnId,),);
            },
          },);
        },),
        it({
          name: 'rejects invalid spawn identifiers before touching the filesystem',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-invalid-',),
            );
            const directory = join(fixture.path, 'spawns',);
            const invalidSpawnId = '../escaped';
            const record = makePiChild(invalidSpawnId,);
            await captureSpawnStateError(
              () => writeInitialChild({ directory, record, },),
            );
            await captureSpawnStateError(
              () => claimChild({
                directory,
                spawnId: invalidSpawnId,
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              },),
            );
            await captureSpawnStateError(
              () => completeChild({
                directory,
                spawnId: invalidSpawnId,
                sessionId: SESSION_ID,
                lastMessage: COMPLETION_MESSAGE,
              },),
            );
            await captureSpawnStateError(
              () => discardUnclaimedChild({ directory, spawnId: invalidSpawnId, },),
            );
            expect(await readdir(fixture.path,),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion Spawn file paths

    //region Record parsing

    describe({
      name: parseChildRecord.name,
      children: [
        ...SHAPE_CASES.map(function mapParsedShape(shape,) {
          return it({
            name: `parses the saved ${shape.name} shape and keeps unknown host fields`,
            fn: async () => {
              const record = {
                ...shape.makeRecord(SPAWN_ID,),
                ...HOST_DATA,
              };
              const serialized = JSON.stringify(record,);
              expect(parseChildRecord(serialized,),).toEqual(record,);
            },
          },);
        },),
        ...INVALID_RECORD_CASES.map(function mapInvalidRecord(sample,) {
          return it({
            name: `rejects ${sample.name} without leaking text`,
            fn: async () => {
              const error = await captureSpawnStateError(
                () => parseChildRecord(sample.text,),
              );
              expect(error.message,).not.toContain(PRIVATE_TRANSCRIPT_TEXT,);
              expect(error.message,).not.toContain(sample.text,);
            },
          },);
        },),
        it({
          name: 'rejects malformed JSON without exposing the parser message',
          fn: async () => {
            let parserMessage = '';
            try {
              JSON.parse(MALFORMED_RECORD_TEXT,);
            }
            catch (error) {
              if (!(error instanceof SyntaxError)) throw error;
              parserMessage = error.message;
            }
            expect(parserMessage,).not.toBe('',);
            const error = await captureSpawnStateError(
              () => parseChildRecord(MALFORMED_RECORD_TEXT,),
            );
            expect(error.message,).not.toContain(PRIVATE_TRANSCRIPT_TEXT,);
            expect(error.message,).not.toContain(parserMessage,);
          },
        },),
      ],
    },),

    //endregion Record parsing

    //region Initial records

    describe({
      name: writeInitialChild.name,
      children: [
        ...SHAPE_CASES.map(function mapInitialShape(shape,) {
          return it({
            name: `writes the ${shape.name} shape as the exclusive active record`,
            fn: async () => {
              await using fixture = await mkdtempDisposable(
                join(scratchRoot(), 'child-updates-initial-',),
              );
              const directory = join(fixture.path, 'spawns',);
              const record = shape.makeRecord(SPAWN_ID,);
              await writeInitialChild({ directory, record, },);
              const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
              const savedText = await readFile(active, 'utf8',);
              expect(parseChildRecord(savedText,),).toEqual(record,);
              expect(await readdir(directory,),).toEqual([basename(active,),],);
            },
          },);
        },),
        it({
          name: 'refuses a second initial record for the same spawn identifier',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-exclusive-',),
            );
            const directory = fixture.path;
            const record = makePiChild(SPAWN_ID,);
            await writeInitialChild({ directory, record, },);
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            const beforeText = await readFile(active, 'utf8',);
            const beforeInode = (await stat(active, { bigint: true, },)).ino;
            const replacement = {
              ...makePiChild(SPAWN_ID,),
              lastMessage: 'replacement attempt',
            };

            let caught: unknown;
            try {
              await writeInitialChild({ directory, record: replacement, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect(caught,).toHaveProperty('code', EXISTING_ENTRY_ERROR_CODE,);
            expect(await readFile(active, 'utf8',),).toBe(beforeText,);
            expect((await stat(active, { bigint: true, },)).ino,).toBe(beforeInode,);
            expect(await readdir(directory,),).toEqual([basename(active,),],);
          },
        },),
      ],
    },),

    //endregion Initial records

    //region Claims and completions

    describe({
      name: claimChild.name,
      children: [
        ...SHAPE_CASES.map(function mapClaimShape(shape,) {
          return it({
            name: `claims the first session while keeping the ${shape.name} shape`,
            fn: async () => {
              await using fixture = await mkdtempDisposable(
                join(scratchRoot(), 'child-updates-claim-',),
              );
              const directory = fixture.path;
              const initialRecord = shape.makeRecord(SPAWN_ID,);
              await writeInitialChild({ directory, record: initialRecord, },);
              const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
              await claimChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              },);
              const expected = shape.transcriptField === 'sessionFile'
                ? {
                  ...initialRecord,
                  sessionFile: TRANSCRIPT,
                  sessionId: SESSION_ID,
                }
                : {
                  ...initialRecord,
                  transcriptPath: TRANSCRIPT,
                  sessionId: SESSION_ID,
                };
              const claimed = await readActiveRecord(active,);
              expect(claimed,).toEqual(expected,);
              const absentField = shape.transcriptField === 'sessionFile'
                ? 'transcriptPath'
                : 'sessionFile';
              expect(claimed,).not.toHaveProperty(absentField,);
            },
          },);
        },),
        it({
          name: 'does not claim a stopped record or accept an empty session',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-claim-guard-',),
            );
            const directory = fixture.path;
            await writeInitialChild({
              directory,
              record: {
                ...makePiChild(SPAWN_ID,),
                status: 'stopped',
              },
            },);
            await writeInitialChild({
              directory,
              record: makeClaudeChild(OTHER_SPAWN_ID,),
            },);
            const stoppedPath = spawnFiles({
              directory,
              spawnId: SPAWN_ID,
            },).active;
            const runningPath = spawnFiles({
              directory,
              spawnId: OTHER_SPAWN_ID,
            },).active;
            const stoppedBefore = await readFile(stoppedPath, 'utf8',);
            const runningBefore = await readFile(runningPath, 'utf8',);
            await claimChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              transcript: TRANSCRIPT,
            },);
            await claimChild({
              directory,
              spawnId: OTHER_SPAWN_ID,
              sessionId: '',
              transcript: TRANSCRIPT,
            },);
            expect(await readFile(stoppedPath, 'utf8',),).toBe(stoppedBefore,);
            expect(await readFile(runningPath, 'utf8',),).toBe(runningBefore,);
          },
        },),
        ...SHAPE_CASES.map(function mapHostDataShape(shape,) {
          return it({
            name: `preserves additional host data through updates for the ${shape.name} shape`,
            fn: async () => {
              await using fixture = await mkdtempDisposable(
                join(scratchRoot(), 'child-updates-host-data-',),
              );
              const directory = fixture.path;
              const initialRecord = {
                ...shape.makeRecord(SPAWN_ID,),
                ...HOST_DATA,
              };
              await writeInitialChild({ directory, record: initialRecord, },);
              const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
              await claimChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              },);
              const claimed = await readActiveRecord(active,);
              expect(claimed,).toMatchObject(HOST_DATA,);
              await completeChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                lastMessage: COMPLETION_MESSAGE,
              },);
              const completed = await readActiveRecord(active,);
              const expected = shape.transcriptField === 'sessionFile'
                ? {
                  ...initialRecord,
                  sessionFile: TRANSCRIPT,
                  sessionId: SESSION_ID,
                  status: 'stopped',
                  lastMessage: COMPLETION_MESSAGE,
                }
                : {
                  ...initialRecord,
                  transcriptPath: TRANSCRIPT,
                  sessionId: SESSION_ID,
                  status: 'stopped',
                  lastMessage: COMPLETION_MESSAGE,
                };
              expect(completed,).toEqual(expected,);
            },
          },);
        },),
        it({
          name: 'serializes two simultaneous claims and ignores the losing child',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-race-',),
            );
            const directory = fixture.path;
            const initialRecord = makePiChild(SPAWN_ID,);
            await writeInitialChild({ directory, record: initialRecord, },);
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            await Promise.all([
              claimChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              },),
              claimChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: OTHER_SESSION_ID,
                transcript: OTHER_TRANSCRIPT,
              },),
            ]);
            const afterClaims = await readActiveRecord(active,);
            const winnerIsFirst = afterClaims.sessionId === SESSION_ID;
            expect(
              winnerIsFirst || (afterClaims.sessionId === OTHER_SESSION_ID),
            ).toBe(true,);
            const winner = winnerIsFirst
              ? {
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              }
              : {
                sessionId: OTHER_SESSION_ID,
                transcript: OTHER_TRANSCRIPT,
              };
            const loser = winnerIsFirst
              ? {
                sessionId: OTHER_SESSION_ID,
                transcript: OTHER_TRANSCRIPT,
              }
              : {
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              };
            expect(afterClaims,).toMatchObject({
              ...initialRecord,
              sessionId: winner.sessionId,
              sessionFile: winner.transcript,
            },);
            const rawAfterClaims = await readFile(active, 'utf8',);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: loser.sessionId,
              lastMessage: WRONG_CHILD_MESSAGE,
            },);
            expect(await readFile(active, 'utf8',),).toBe(rawAfterClaims,);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: winner.sessionId,
              lastMessage: COMPLETION_MESSAGE,
            },);
            const afterCompletion = await readActiveRecord(active,);
            expect(afterCompletion,).toMatchObject({
              ...initialRecord,
              sessionId: winner.sessionId,
              sessionFile: winner.transcript,
              status: 'stopped',
              lastMessage: COMPLETION_MESSAGE,
            },);
            const rawAfterCompletion = await readFile(active, 'utf8',);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: loser.sessionId,
              lastMessage: WRONG_CHILD_MESSAGE,
            },);
            expect(await readFile(active, 'utf8',),).toBe(rawAfterCompletion,);
          },
        },),
      ],
    },),

    describe({
      name: completeChild.name,
      children: [
        it({
          name: 'keeps the latest message across repeated same-child completions before consumption',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-complete-repeat-',),
            );
            const directory = fixture.path;
            const initialRecord = makeClaudeChild(SPAWN_ID,);
            await writeInitialChild({ directory, record: initialRecord, },);
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            await claimChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              transcript: TRANSCRIPT,
            },);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: COMPLETION_MESSAGE,
            },);
            const afterFirst = await readActiveRecord(active,);
            expect(afterFirst,).toMatchObject({
              ...initialRecord,
              transcriptPath: TRANSCRIPT,
              sessionId: SESSION_ID,
              status: 'stopped',
              lastMessage: COMPLETION_MESSAGE,
            },);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: LATEST_COMPLETION_MESSAGE,
            },);
            const afterSecond = await readActiveRecord(active,);
            expect(afterSecond,).toMatchObject({
              ...initialRecord,
              transcriptPath: TRANSCRIPT,
              sessionId: SESSION_ID,
              status: 'stopped',
              lastMessage: LATEST_COMPLETION_MESSAGE,
            },);
            expect(await readdir(directory,),).toEqual([basename(active,),],);
          },
        },),
        it({
          name: 'does not complete a record before a child claims it',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-unclaimed-',),
            );
            const directory = fixture.path;
            const initialRecord = makePiChild(SPAWN_ID,);
            await writeInitialChild({ directory, record: initialRecord, },);
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            const before = await readFile(active, 'utf8',);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: COMPLETION_MESSAGE,
            },);
            expect(await readFile(active, 'utf8',),).toBe(before,);
          },
        },),
      ],
    },),

    //endregion Claims and completions

    //region Cleanup and missing state

    describe({
      name: discardUnclaimedChild.name,
      children: [
        it({
          name: 'discards only an unclaimed running attempt',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-discard-',),
            );
            const directory = fixture.path;
            await writeInitialChild({
              directory,
              record: makePiChild(SPAWN_ID,),
            },);
            await writeInitialChild({
              directory,
              record: makeClaudeChild(OTHER_SPAWN_ID,),
            },);
            await claimChild({
              directory,
              spawnId: OTHER_SPAWN_ID,
              sessionId: OTHER_SESSION_ID,
              transcript: OTHER_TRANSCRIPT,
            },);
            await writeInitialChild({
              directory,
              record: makePiChild(COMPLETED_SPAWN_ID,),
            },);
            await claimChild({
              directory,
              spawnId: COMPLETED_SPAWN_ID,
              sessionId: SESSION_ID,
              transcript: TRANSCRIPT,
            },);
            await completeChild({
              directory,
              spawnId: COMPLETED_SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: COMPLETION_MESSAGE,
            },);
            await writeInitialChild({
              directory,
              record: {
                ...makeClaudeChild(STOPPED_SPAWN_ID,),
                status: 'stopped',
              },
            },);
            const claimedPath = spawnFiles({
              directory,
              spawnId: OTHER_SPAWN_ID,
            },).active;
            const completedPath = spawnFiles({
              directory,
              spawnId: COMPLETED_SPAWN_ID,
            },).active;
            const stoppedPath = spawnFiles({
              directory,
              spawnId: STOPPED_SPAWN_ID,
            },).active;
            const claimedBefore = await readFile(claimedPath, 'utf8',);
            const completedBefore = await readFile(completedPath, 'utf8',);
            const stoppedBefore = await readFile(stoppedPath, 'utf8',);

            const discarded = await discardUnclaimedChild({
              directory,
              spawnId: SPAWN_ID,
            },);
            expect(discarded,).toBe(true,);
            expect(await readdir(directory,),).toEqual([
              basename(claimedPath,),
              basename(completedPath,),
              basename(stoppedPath,),
            ].toSorted(),);
            expect(await readFile(claimedPath, 'utf8',),).toBe(claimedBefore,);
            expect(await readFile(completedPath, 'utf8',),).toBe(completedBefore,);
            expect(await readFile(stoppedPath, 'utf8',),).toBe(stoppedBefore,);

            expect(await discardUnclaimedChild({
              directory,
              spawnId: OTHER_SPAWN_ID,
            },),).toBe(false,);
            expect(await discardUnclaimedChild({
              directory,
              spawnId: COMPLETED_SPAWN_ID,
            },),).toBe(false,);
            expect(await discardUnclaimedChild({
              directory,
              spawnId: STOPPED_SPAWN_ID,
            },),).toBe(false,);
            expect(await readFile(claimedPath, 'utf8',),).toBe(claimedBefore,);
            expect(await readFile(completedPath, 'utf8',),).toBe(completedBefore,);
            expect(await readFile(stoppedPath, 'utf8',),).toBe(stoppedBefore,);
          },
        },),
        it({
          name: 'does not remove a record stored for a different spawn identifier',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-mismatch-',),
            );
            const directory = fixture.path;
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            const mismatched = JSON.stringify(makePiChild(OTHER_SPAWN_ID,),);
            await writeFile(active, mismatched, 'utf8',);
            const discarded = await discardUnclaimedChild({
              directory,
              spawnId: SPAWN_ID,
            },);
            expect(discarded,).toBe(false,);
            expect(await readdir(directory,),).toEqual([basename(active,),],);
            expect(await readFile(active, 'utf8',),).toBe(mismatched,);
          },
        },),
      ],
    },),

    describe({
      name: 'missing and consumed entries',
      children: [
        it({
          name: 'never recreates missing state for claims, completions, or discards',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-missing-',),
            );
            const directory = fixture.path;
            await claimChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              transcript: TRANSCRIPT,
            },);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: COMPLETION_MESSAGE,
            },);
            const discarded = await discardUnclaimedChild({
              directory,
              spawnId: SPAWN_ID,
            },);
            expect(discarded,).toBe(false,);
            expect(await readdir(directory,),).toEqual([],);
          },
        },),
        it({
          name: 'never recreates consumed state or changes the reported marker',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-consumed-',),
            );
            const directory = fixture.path;
            await writeInitialChild({
              directory,
              record: makePiChild(SPAWN_ID,),
            },);
            await claimChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              transcript: TRANSCRIPT,
            },);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: COMPLETION_MESSAGE,
            },);
            const { active, reported, } = spawnFiles({
              directory,
              spawnId: SPAWN_ID,
            },);
            await rename(active, reported,);
            const reportedBefore = await readFile(reported, 'utf8',);
            await claimChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: OTHER_SESSION_ID,
              transcript: OTHER_TRANSCRIPT,
            },);
            await completeChild({
              directory,
              spawnId: SPAWN_ID,
              sessionId: SESSION_ID,
              lastMessage: LATEST_COMPLETION_MESSAGE,
            },);
            const discarded = await discardUnclaimedChild({
              directory,
              spawnId: SPAWN_ID,
            },);
            expect(discarded,).toBe(false,);
            expect(await readdir(directory,),).toEqual([basename(reported,),],);
            expect(await readFile(reported, 'utf8',),).toBe(reportedBefore,);
          },
        },),
      ],
    },),

    describe({
      name: 'broken saved state',
      children: BROKEN_STATE_CASES.map(function mapBrokenState(sample,) {
        return it({
          name: `leaves ${sample.name} unchanged and does not leak parser text`,
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'child-updates-broken-',),
            );
            const directory = fixture.path;
            const { active, } = spawnFiles({ directory, spawnId: SPAWN_ID, },);
            await writeFile(active, sample.text, 'utf8',);
            const before = await readFile(active, 'utf8',);

            const claimError = await captureSpawnStateError(
              () => claimChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                transcript: TRANSCRIPT,
              },),
            );
            expect(claimError.message,).not.toContain(PRIVATE_TRANSCRIPT_TEXT,);
            expect(await readFile(active, 'utf8',),).toBe(before,);

            const completeError = await captureSpawnStateError(
              () => completeChild({
                directory,
                spawnId: SPAWN_ID,
                sessionId: SESSION_ID,
                lastMessage: COMPLETION_MESSAGE,
              },),
            );
            expect(completeError.message,).not.toContain(PRIVATE_TRANSCRIPT_TEXT,);
            expect(await readFile(active, 'utf8',),).toBe(before,);

            const discardError = await captureSpawnStateError(
              () => discardUnclaimedChild({ directory, spawnId: SPAWN_ID, },),
            );
            expect(discardError.message,).not.toContain(PRIVATE_TRANSCRIPT_TEXT,);
            expect(await readFile(active, 'utf8',),).toBe(before,);
            expect(await readdir(directory,),).toEqual([basename(active,),],);
          },
        },);
      },),
    },),

    //endregion Cleanup and missing state
  ],
},);
