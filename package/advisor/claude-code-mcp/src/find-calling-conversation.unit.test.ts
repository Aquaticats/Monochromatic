/**
 Unit tests for finding the calling conversation.

 Every test builds a Claude Code session folder by hand in a disposable home
 folder, from the record shapes in
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`
 and `probes-of-the-server-environment-and-the-session-fork.md`.
 The fixtures are stand-ins for real session files.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  appendFile,
  chmod,
  mkdir,
  mkdtempDisposable,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS,
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
  CallingConversationFinderError,
  findCallingConversation,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Project folder used by fixtures whose name has only ASCII letters, digits and
 hyphens.
 */
const PLAIN_PROJECT_FOLDER = '/work/plain-project';

/**
 Session folder name for {@link PLAIN_PROJECT_FOLDER}; the leading slash becomes
 a hyphen like every other character outside ASCII letters and digits.
 */
const PLAIN_PROJECT_FOLDER_SLUG = '-work-plain-project';

/**
 Project folder whose slash, space, underscore and dot all become hyphens.
 */
const SPECIAL_PROJECT_FOLDER = '/work/my project_with.dots';

/**
 Expected session folder name for {@link SPECIAL_PROJECT_FOLDER}.
 */
const SPECIAL_PROJECT_FOLDER_SLUG = '-work-my-project-with-dots';

/**
 Environment session id of the main fixture session.
 */
const SESSION_ID = 'session-fixture-main';

/**
 Session id of the newer file after `/clear`.
 */
const NEWER_SESSION_ID = 'session-fixture-newer';

/**
 Session id of the file written after a second `/clear`.
 */
const SECOND_NEWER_SESSION_ID = 'session-fixture-second-newer';

/**
 Direct tool-call id in the request metadata.
 */
const DIRECT_TOOL_USE_ID = 'toolu_fixture_direct';

/**
 Tool-call id for the subagent fixture call.
 */
const SUBAGENT_TOOL_USE_ID = 'toolu_fixture_subagent';

/**
 Script request id, starting `repl_` as probe six measured.
 */
const SCRIPT_TOOL_USE_ID = 'repl_fixture_script';

/**
 Tool-call id of the model's message that holds the script.
 */
const SCRIPT_STARTED_TOOL_USE_ID = 'toolu_fixture_script_started';

/**
 A tool-call id no fixture record holds.
 */
const ABSENT_TOOL_USE_ID = 'toolu_fixture_absent';

/**
 Finder reference time the fixture write times are measured back from.
 */
const TEST_REFERENCE_TIME_MS = Date.now();

/**
 Modification time written to files that must lose to a newer file while
 still sitting inside the recent-file window.
 */
const OLDER_WRITE_TIME = new Date(
  TEST_REFERENCE_TIME_MS - Math.floor(CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS / 2,),
);

/**
 Modification time written to files that must win as written last while
 still sitting inside the recent-file window.
 */
const NEWER_WRITE_TIME = new Date(
  TEST_REFERENCE_TIME_MS - Math.floor(CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS / 10,),
);

/**
 Wait limit used for cases expected to time out quickly.
 */
const SHORT_WAIT_LIMIT_MS = 40;

/**
 Poll cadence used for cases expected to time out quickly.
 */
const SHORT_POLL_INTERVAL_MS = 5;

/**
 Wait limit used while a record is appended shortly after the finder starts.
 */
const RECORD_APPEARS_WAIT_LIMIT_MS = 1_000;

/**
 Delay before appending a record in the wait test.
 */
const RECORD_APPEARS_DELAY_MS = 30;

/**
 Poll cadence used in the wait test.
 */
const RECORD_APPEARS_POLL_INTERVAL_MS = 10;

/**
 Eval id hand-written into async script placeholder fixtures.
 */
const FIXTURE_EVAL_ID = 42_424;

/**
 Script text hand-written to name the advisor tool.
 */
const RUNNING_ADVISOR_CODE = 'await mcp__advisor__advisor({ question: "fixture question" });';

//endregion Constants

//region Helpers

/**
 Recording logger so tests capture diagnostics without writing to stderr.

 @returns logger and the warnings it recorded
 */
function makeRecordingLogger(): Readonly<{
  readonly logger: Logger;
  readonly warnings: string[];
}> {
  /**
   Warnings appended by the returned logger.
   */
  const warnings: string[] = [];
  /**
   Logger whose warning method records text and whose other levels do nothing.
   */
  const logger: Logger = {
    debug: function debug() {},
    error: function error() {},
    fatal: function fatal() {},
    flush: async function flush(): Promise<void> {},
    info: function info() {},
    trace: function trace() {},
    warn: function warn(message: string,): void {
      warnings.push(message,);
    },
  };
  return {
    logger,
    warnings,
  };
}

/**
 Path of the projects root under a disposable home folder.

 @param home - disposable home folder

 @returns path of `<home>/.claude/projects`
 */
function projectsRootOf(home: string,): string {
  return join(
    home,
    '.claude',
    'projects',
  );
}

/**
 Writes a session JSONL file under one project's session folder, creating
 parent folders.

 @param home - disposable home folder

 @param sessionFolderName - folder name under `.claude/projects`

 @param fileName - JSONL file name

 @param records - hand-written record objects in file order

 @param subfolder - optional subfolder under the session folder, such as `subagents`

 @returns absolute path of the written file
 */
async function writeJsonlRecords({
  home,
  sessionFolderName,
  fileName,
  records,
  subfolder,
}: {
  readonly home: string;
  readonly sessionFolderName: string;
  readonly fileName: string;
  readonly records: readonly Readonly<Record<string, unknown>>[];
  readonly subfolder?: string;
}): Promise<string> {
  /**
   Folder holding the transcript file.
   */
  const folder = subfolder === undefined
    ? join(
      projectsRootOf(home,),
      sessionFolderName,
    )
    : join(
      projectsRootOf(home,),
      sessionFolderName,
      subfolder,
    );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Absolute path of the transcript file.
   */
  const path = join(
    folder,
    fileName,
  );
  await writeFile(
    path,
    `${records.map(function toLine(record,) {
      return JSON.stringify(record,);
    },).join('\n',)}\n`,
    'utf8',
  );
  return path;
}

/**
 Writes raw text to one transcript path, creating its folder.

 @param home - disposable home folder

 @param sessionFolderName - folder name under `.claude/projects`

 @param fileName - JSONL file name

 @param text - exact file text

 @param subfolder - optional subfolder under the session folder

 @returns absolute path of the written file
 */
async function writeJsonlText({
  home,
  sessionFolderName,
  fileName,
  text,
  subfolder,
}: {
  readonly home: string;
  readonly sessionFolderName: string;
  readonly fileName: string;
  readonly text: string;
  readonly subfolder?: string;
}): Promise<string> {
  /**
   Folder holding the transcript file.
   */
  const folder = subfolder === undefined
    ? join(
      projectsRootOf(home,),
      sessionFolderName,
    )
    : join(
      projectsRootOf(home,),
      sessionFolderName,
      subfolder,
    );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Absolute path of the transcript file.
   */
  const path = join(
    folder,
    fileName,
  );
  await writeFile(
    path,
    text,
    'utf8',
  );
  return path;
}

/**
 Writes the metadata file beside one subagent transcript fixture.

 @param home - disposable home folder

 @param sessionFolderName - folder name under `.claude/projects`

 @param fileName - subagent transcript file name ending `.jsonl`

 @param description - description text the metadata records

 @returns absolute path of the written metadata file
 */
async function writeSubagentMeta({
  home,
  sessionFolderName,
  fileName,
  description,
}: {
  readonly home: string;
  readonly sessionFolderName: string;
  readonly fileName: string;
  readonly description: string;
},): Promise<string> {
  /**
   Folder holding the subagent transcript and its metadata.
   */
  const folder = join(
    projectsRootOf(home,),
    sessionFolderName,
    SESSION_ID,
    'subagents',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Path of the sibling metadata file.
   */
  const metaPath = join(
    folder,
    `${fileName.slice(0, -'.jsonl'.length)}.meta.json`,
  );
  await writeFile(
    metaPath,
    JSON.stringify({ description, },),
    'utf8',
  );
  return metaPath;
}

/**
 Sets a file's modification time to one fixture timestamp.

 @param path - file whose times are written

 @param time - modification time to set
 */
async function setWrittenAt({
  path,
  time,
}: {
  readonly path: string;
  readonly time: Date;
},): Promise<void> {
  await utimes(
    path,
    time,
    time,
  );
}

/**
 Builds an assistant record holding one tool-call block.

 @param uuid - record uuid

 @param toolUseId - tool-call id in the `tool_use` block

 @param sessionId - the record's own `sessionId`

 @param sessionIdField - optional `session_id` naming the calling process's id

 @param madeBy - value of `madeBy`, defaulting to `model`

 @returns hand-written assistant record
 */
function assistantToolCallRecord({
  uuid,
  toolUseId,
  sessionId = SESSION_ID,
  sessionIdField,
  madeBy = 'model',
}: {
  readonly uuid: string;
  readonly toolUseId: string;
  readonly sessionId?: string;
  readonly sessionIdField?: string;
  readonly madeBy?: string;
}): Readonly<Record<string, unknown>> {
  return {
    type: 'assistant',
    uuid,
    parentUuid: 'user-fixture-1',
    isSidechain: false,
    madeBy,
    sessionId,
    ...(sessionIdField === undefined ? {} : { session_id: sessionIdField, }),
    message: {
      role: 'assistant',
      content: [{
        type: 'tool_use',
        name: 'mcp__advisor__advisor',
        id: toolUseId,
        input: {},
      },],
    },
  };
}

/**
 Builds a user record with a string prompt.

 @param uuid - record uuid

 @param sessionId - the record's own `sessionId`

 @param sessionIdField - optional `session_id` naming the calling process's id

 @returns hand-written user record
 */
function userRecord({
  uuid,
  sessionId = SESSION_ID,
  sessionIdField,
}: {
  readonly uuid: string;
  readonly sessionId?: string;
  readonly sessionIdField?: string;
}): Readonly<Record<string, unknown>> {
  return {
    type: 'user',
    uuid,
    parentUuid: null,
    sessionId,
    ...(sessionIdField === undefined ? {} : { session_id: sessionIdField, }),
    message: {
      role: 'user',
      content: 'fixture prompt',
    },
  };
}

/**
 Builds a `call-started` record naming one tool call.

 @param toolUseId - tool-call id the started call carries

 @param sessionId - the record's own `sessionId`

 @param sessionIdField - optional `session_id` naming the calling process's id

 @returns hand-written `call-started` record
 */
function callStartedRecord({
  toolUseId,
  sessionId = SESSION_ID,
  sessionIdField,
}: {
  readonly toolUseId: string;
  readonly sessionId?: string;
  readonly sessionIdField?: string;
}): Readonly<Record<string, unknown>> {
  return {
    type: 'call-started',
    sessionId,
    ...(sessionIdField === undefined ? {} : { session_id: sessionIdField, }),
    timestamp: '2026-12-20T10:00:00.000Z',
    toolUseId,
    name: 'REPL',
    input: {},
    promptUuid: 'user-fixture-1',
    lastRowUuid: 'assistant-fixture-last',
  };
}

/**
 Builds an assistant REPL script record whose script text may name the advisor tool.

 @param uuid - record uuid

 @param toolUseId - REPL tool-call id

 @param code - script text

 @param timestamp - record timestamp

 @returns hand-written assistant script record
 */
function replScriptRecord({
  uuid,
  toolUseId,
  code = RUNNING_ADVISOR_CODE,
  timestamp = '2026-12-20T10:00:00.000Z',
}: {
  readonly uuid: string;
  readonly toolUseId: string;
  readonly code?: string;
  readonly timestamp?: string;
},): Readonly<Record<string, unknown>> {
  return {
    type: 'assistant',
    uuid,
    parentUuid: 'user-fixture-1',
    isSidechain: false,
    madeBy: 'model',
    sessionId: SESSION_ID,
    timestamp,
    message: {
      role: 'assistant',
      content: [{
        type: 'tool_use',
        name: 'REPL',
        id: toolUseId,
        input: { code, description: 'fixture script', },
      },],
    },
  };
}

/**
 Builds the early async placeholder result a running REPL script writes.

 @param uuid - record uuid

 @param toolUseId - REPL tool-call id

 @param evalId - hand-written eval id

 @returns hand-written user record holding the placeholder result
 */
function asyncScriptPlaceholderRecord({
  uuid,
  toolUseId,
  evalId = FIXTURE_EVAL_ID,
}: {
  readonly uuid: string;
  readonly toolUseId: string;
  readonly evalId?: number;
},): Readonly<Record<string, unknown>> {
  return {
    type: 'user',
    uuid,
    parentUuid: 'user-fixture-1',
    sessionId: SESSION_ID,
    timestamp: '2026-12-20T10:00:00.100Z',
    detachedToolUseIds: [toolUseId,],
    message: {
      role: 'user',
      content: [{
        type: 'tool_result',
        tool_use_id: toolUseId,
        content: 'fixture async placeholder',
      },],
    },
    toolUseResult: {
      code: '',
      result: 'fixture async placeholder',
      stdout: '',
      stderr: '',
      evalId,
      asyncDispatched: true,
    },
  };
}

/**
 Builds a later poll result record that delivers one script's eval id.

 @param uuid - record uuid

 @param evalId - eval id delivered by the later result

 @returns hand-written user record delivering the eval id
 */
function evalDeliveryRecord({
  uuid,
  evalId = FIXTURE_EVAL_ID,
}: {
  readonly uuid: string;
  readonly evalId?: number;
},): Readonly<Record<string, unknown>> {
  return {
    type: 'user',
    uuid,
    parentUuid: 'user-fixture-1',
    sessionId: SESSION_ID,
    timestamp: '2026-12-20T10:05:00.000Z',
    message: {
      role: 'user',
      content: [{
        type: 'tool_result',
        tool_use_id: 'toolu_fixture_poll',
        content: `<event nonce="fixture" kind="repl-eval" at="2026-12-20T10:05:00.000Z" eval="${String(evalId,)}" ms="10" status="settled">fixture result</event>`,
      },],
    },
    toolUseResult: {
      content: `<event nonce="fixture" kind="repl-eval" at="2026-12-20T10:05:00.000Z" eval="${String(evalId,)}" ms="10" status="settled">fixture result</event>`,
    },
  };
}

/**
 Builds the event opening tag text for a fixture eval end.

 @param evalId - eval id the event reports

 @returns opening tag with the fixture attributes
 */
function replEvalTag(evalId: number | string,): string {
  return `<event nonce="fixture" kind="repl-eval" at="2026-12-20T10:05:00.000Z" eval="${String(evalId,)}" ms="10" status="settled">`;
}

/**
 Builds a later user tool result carrying arbitrary text beside a script.

 @param uuid - record uuid

 @param content - result text

 @returns hand-written user record with one tool result
 */
function laterTextResultRecord({
  uuid,
  content,
}: {
  readonly uuid: string;
  readonly content: string;
},): Readonly<Record<string, unknown>> {
  return {
    type: 'user',
    uuid,
    parentUuid: 'user-fixture-1',
    sessionId: SESSION_ID,
    timestamp: '2026-12-20T10:05:00.000Z',
    message: {
      role: 'user',
      content: [{
        type: 'tool_result',
        tool_use_id: 'toolu_fixture_poll',
        content,
      },],
    },
    toolUseResult: {
      content,
    },
  };
}

/**
 Builds a later record delivering a `repl-eval` event element.

 @param uuid - record uuid

 @param content - result content holding the event

 @returns hand-written user tool result record
 */
function eventDeliveryRecord({
  uuid,
  content,
}: {
  readonly uuid: string;
  readonly content: string;
},): Readonly<Record<string, unknown>> {
  return laterTextResultRecord({
    uuid,
    content,
  },);
}

/**
 Builds a `derived-from` record naming one cleared session.

 @param previousSessionId - session id the record's `sessions` list holds

 @param sessionId - the record's own `sessionId`

 @returns hand-written `derived-from` record
 */
function derivedFromRecord({
  previousSessionId,
  sessionId,
}: {
  readonly previousSessionId: string;
  readonly sessionId: string;
}): Readonly<Record<string, unknown>> {
  return {
    type: 'derived-from',
    v: 1,
    sessionId,
    sessions: [{
      type: 'claude_code_session',
      id: previousSessionId,
      via: 'compact',
    },],
  };
}

/**
 Awaits a finder call expected to throw and returns its finder error.

 @param promise - finder call expected to refuse

 @returns caught finder error
 */
async function caughtFinderError(
  promise: Promise<unknown>,
): Promise<CallingConversationFinderError> {
  /**
   Caught thrown value.
   */
  let caught: unknown;
  try {
    await promise;
  }
  catch (error: unknown) {
    caught = error;
  }
  expect(caught,).toBeInstanceOf(CallingConversationFinderError,);
  if (!(caught instanceof CallingConversationFinderError)) {
    throw new Error('expected CallingConversationFinderError',);
  }
  return caught;
}

//endregion Helpers

await describe({
  name: findCallingConversation.name,
  children: [
    it({
      name: 'finds a direct call at once in the file the environment names',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Session file named by the environment id.
         */
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'user-1', },),
            callStartedRecord({ toolUseId: DIRECT_TOOL_USE_ID, },),
            assistantToolCallRecord({
              uuid: 'assistant-call',
              toolUseId: DIRECT_TOOL_USE_ID,
            },),
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(path,);
        expect(result.endRecord.uuid,).toBe('assistant-call',);
        expect(result.endRecordUuid,).toBe('assistant-call',);
        expect(result.foundBy,).toBe('call-record',);
        expect(result.foundIn,).toBe('environment-named-file',);
      },
    },),
    it({
      name: 'waits for a direct call record that appears after the finder starts',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Session file that holds only a prompt at first.
         */
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'user-1', },),],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder call waiting for the assistant record.
         */
        const pending = findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: RECORD_APPEARS_WAIT_LIMIT_MS,
          pollIntervalMs: RECORD_APPEARS_POLL_INTERVAL_MS,
        },);
        await wait(RECORD_APPEARS_DELAY_MS,);
        await appendFile(
          path,
          `${JSON.stringify(assistantToolCallRecord({
            uuid: 'assistant-after-wait',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),)}\n`,
          'utf8',
        );
        /**
         Finder result after the record appeared.
         */
        const result = await pending;
        expect(result.transcriptPath,).toBe(path,);
        expect(result.endRecord.uuid,).toBe('assistant-after-wait',);
        expect(result.foundBy,).toBe('call-record',);
        expect(result.foundIn,).toBe('environment-named-file',);
      },
    },),
    it({
      name: 'ignores a half-written trailing assistant line holding the call id until its newline arrives',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Complete user line followed by an unterminated assistant line holding the id.
         */
        const path = await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          text: `${JSON.stringify(userRecord({ uuid: 'user-1', },),)}\n${JSON.stringify(assistantToolCallRecord({
            uuid: 'assistant-half-written',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),)}`,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal before the trailing line has a newline.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('call-record-not-found',);
        expect(error.message,).toContain(DIRECT_TOOL_USE_ID,);
        await appendFile(
          path,
          '\n',
          'utf8',
        );
        /**
         Finder result once the trailing line is complete.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },);
        expect(result.endRecord.uuid,).toBe('assistant-half-written',);
        expect(result.foundBy,).toBe('call-record',);
      },
    },),
    it({
      name: 'finds a complete call record before a half-written trailing line',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Complete call line followed by an unterminated line.
         */
        await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          text: `${JSON.stringify(assistantToolCallRecord({
            uuid: 'assistant-complete',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),)}\n{"type":"assistant","uuid":"half`,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the complete earlier line.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.endRecord.uuid,).toBe('assistant-complete',);
        expect(result.foundBy,).toBe('call-record',);
      },
    },),
    it({
      name: 'does not open a stale session file that would fail if opened',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         File changed before the recent-file window whose session_id would
         name this process if it were opened.
         */
        const stalePath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'stale-unrelated.jsonl',
          records: [
            userRecord({
              uuid: 'stale-user',
              sessionId: 'other-process',
              sessionIdField: SESSION_ID,
            },),
            assistantToolCallRecord({
              uuid: 'stale-call',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: 'other-process',
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: stalePath,
          time: new Date(Date.now() - (CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS * 2)),
        },);
        await chmod(stalePath, 0o000,);
        /**
         Recent file named by the environment that holds the call.
         */
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [assistantToolCallRecord({
            uuid: 'recent-call',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the recent file.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(path,);
        expect(result.endRecord.uuid,).toBe('recent-call',);
        expect(result.foundIn,).toBe('environment-named-file',);
      },
    },),
    it({
      name: 'does not open a stale environment-named file while waiting for the call',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Environment-named file changed before the recent-file window and
         impossible to open.
         */
        const stalePath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [assistantToolCallRecord({
            uuid: 'stale-env-call',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),],
        },);
        await setWrittenAt({
          path: stalePath,
          time: new Date(Date.now() - (CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS * 2)),
        },);
        await chmod(stalePath, 0o000,);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal after the bounded wait, proving the stale file was never opened.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('call-record-not-found',);
        expect(error.message,).toContain(stalePath,);
      },
    },),
    it({
      name: 'finds the call without reading a malformed early line outside the tail window',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Padding record whose line pushes the malformed first line before the
         first tail window.
         */
        const paddingLine = JSON.stringify({
          type: 'user',
          uuid: 'padding-user',
          parentUuid: null,
          sessionId: SESSION_ID,
          message: {
            role: 'user',
            content: 'x'.repeat(CALLING_CONVERSATION_TAIL_WINDOW_BYTES,),
          },
        },);
        /**
         Malformed line before the window, then padding, then the call at the end.
         */
        await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          text: `not a json line\n${paddingLine}\n${JSON.stringify(assistantToolCallRecord({
            uuid: 'assistant-tail-call',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),)}\n`,
        },);
        /**
         Recording logger and the warnings it captured.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Finder result from the tail window alone.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.endRecord.uuid,).toBe('assistant-tail-call',);
        expect(result.foundBy,).toBe('call-record',);
        expect(warnings,).toEqual([],);
      },
    },),
    it({
      name: 'finds the call in a record larger than the first tail window at the end',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Assistant record whose serialized line is larger than the first tail window.
         */
        const hugeRecord = {
          ...assistantToolCallRecord({
            uuid: 'assistant-huge',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),
          hugePadding: 'x'.repeat(CALLING_CONVERSATION_TAIL_WINDOW_BYTES,),
        };
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'user-before-huge', },),
            hugeRecord,
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result after the tail window grew to hold the whole record.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.endRecord.uuid,).toBe('assistant-huge',);
        expect(result.endRecordUuid,).toBe('assistant-huge',);
        expect(result.foundBy,).toBe('call-record',);
      },
    },),
    it({
      name: 'reports the tail search bound when the direct call lies before it',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Call record followed by a filler line larger than the search limit.
         */
        const fillerLine = JSON.stringify({
          type: 'user',
          uuid: 'huge-tail-filler',
          parentUuid: null,
          sessionId: SESSION_ID,
          message: {
            role: 'user',
            content: 'x'.repeat(CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,),
          },
        },);
        /**
         Path of the recent file whose early call lies beyond the bound.
         */
        const path = await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          text: `${JSON.stringify(assistantToolCallRecord({
            uuid: 'assistant-before-bound',
            toolUseId: DIRECT_TOOL_USE_ID,
          },),)}\n${fillerLine}\n`,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal naming the bound and the file.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('call-record-not-found',);
        expect(error.message,).toContain(String(CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,),);
        expect(error.message,).toContain(path,);
      },
    },),
    it({
      name: 'refuses a recent file whose session_id lies before the tail search bound',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Filler line larger than the search limit that carries no session_id.
         */
        const fillerLine = JSON.stringify({
          type: 'user',
          uuid: 'huge-unmarked-filler',
          parentUuid: null,
          sessionId: 'other-process',
          message: {
            role: 'user',
            content: 'x'.repeat(CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,),
          },
        },);
        /**
         Recent file whose session_id record sits before the bound.
         */
        const path = await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'recent-session-name-before-bound.jsonl',
          text: `${JSON.stringify(userRecord({
            uuid: 'names-before-bound',
            sessionIdField: SESSION_ID,
          },),)}\n${fillerLine}\n`,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal naming the tail search bound and the file.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },),);
        expect(error.kind,).toBe('session-file-search-bound-reached',);
        expect(error.message,).toContain(String(CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,),);
        expect(error.message,).toContain(path,);
      },
    },),
    it({
      name: 'finds a script call in the main conversation whose running script names the advisor tool',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'user-1', },),
            callStartedRecord({ toolUseId: SCRIPT_STARTED_TOOL_USE_ID, },),
            replScriptRecord({ uuid: 'assistant-main-script', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'placeholder-main', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(path,);
        expect(result.endRecord.uuid,).toBe('assistant-main-script',);
        expect(result.foundBy,).toBe('newest-started-call',);
        expect(result.conversationKind,).toBe('main-conversation',);
      },
    },),
    it({
      name: 'finds a script call in one subagent transcript and names it by the description beside it',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'parent-user-1', },),],
        },);
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-script-subagent.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'subagent-user-1', },),
            replScriptRecord({ uuid: 'subagent-script-record', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'subagent-placeholder', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
          ],
        },);
        await writeSubagentMeta({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-script-subagent.jsonl',
          description: 'finish the fixture repair',
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
        expect(result.endRecord.uuid,).toBe('subagent-script-record',);
        expect(result.foundBy,).toBe('running-script',);
        expect(result.conversationKind,).toBe('subagent-conversation',);
        expect(result.conversationDescription,).toBe('finish the fixture repair',);
      },
    },),
    it({
      name: 'searches two subagent transcripts and reads the one whose running script names the advisor tool',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'parent-user-1', },),],
        },);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-other.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'other-user-1', },),
            replScriptRecord({
              uuid: 'other-script-record',
              toolUseId: 'toolu_other_script',
              code: 'console.log("fixture");',
            },),
          ],
        },);
        const holderPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-holder.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'holder-user-1', },),
            replScriptRecord({ uuid: 'holder-script-record', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
          ],
        },);
        await writeSubagentMeta({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-holder.jsonl',
          description: 'the holding subagent',
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(holderPath,);
        expect(result.conversationKind,).toBe('subagent-conversation',);
      },
    },),
    it({
      name: 'disambiguates two running subagent scripts by focus question text',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'parent-user-1', },),],
        },);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-first.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'first-user-1', },),
            replScriptRecord({
              uuid: 'first-script',
              toolUseId: 'toolu_first_script',
              code: 'mcp__advisor__advisor({ question: "first fixture question" });',
            }),
          ],
        },);
        /**
         Second subagent file whose script asks a different focus question.
         */
        const secondPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-second.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'second-user-1', },),
            replScriptRecord({
              uuid: 'second-script',
              toolUseId: 'toolu_second_script',
              code: 'mcp__advisor__advisor({ question: "which fixture question" });',
            }),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          question: 'which fixture question',
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(secondPath,);
      },
    },),
    it({
      name: 'refuses two running script candidates when no question tells them apart',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'parent-user-1', },),],
        },);
        const firstPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-first.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'first-user-1', },),
            replScriptRecord({ uuid: 'first-script', toolUseId: 'toolu_first_script', }),
          ],
        },);
        const secondPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-second.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'second-user-1', },),
            replScriptRecord({ uuid: 'second-script', toolUseId: 'toolu_second_script', }),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('script-call-ambiguous',);
        expect(error.message,).toContain(firstPath,);
        expect(error.message,).toContain(secondPath,);
        expect(error.message,).toContain('Pass a focus question',);
      },
    },),
    it({
      name: 'ignores a finished script whose eval id a later result delivered',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'parent-user-1', },),],
        },);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-finished.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'finished-user-1', },),
            replScriptRecord({ uuid: 'finished-script', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'finished-placeholder', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            evalDeliveryRecord({ uuid: 'finished-delivery', },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('script-call-record-not-found',);
        expect(error.message,).toContain('REPL tool_use',);
        expect(error.message,).toContain('Call the advisor tool directly',);
      },
    },),
    it({
      name: 'keeps a script running when a later record holds only its bare eval number',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'bare-root-user', },),],
        },);
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-bare-number.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'bare-user-1', },),
            replScriptRecord({ uuid: 'bare-script', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'bare-placeholder', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            laterTextResultRecord({
              uuid: 'bare-later',
              content: `fixture line number ${String(FIXTURE_EVAL_ID,)} after the call`,
            },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
      },
    },),
    it({
      name: 'keeps a script running when a quoted repl-eval event names its number inside a delivered event',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'quoted-root-user', },),],
        },);
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-quoted-event.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'quoted-user-1', },),
            replScriptRecord({ uuid: 'quoted-script', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'quoted-placeholder', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            eventDeliveryRecord({
              uuid: 'quoted-later',
              content: `${replEvalTag('99_999',)}fixture result quoting ${replEvalTag(FIXTURE_EVAL_ID,)}other event</event></event>`,
            },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
      },
    },),
    it({
      name: 'keeps a script running when a later status line says its eval is pending',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'pending-root-user', },),],
        },);
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-pending-status.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'pending-user-1', },),
            replScriptRecord({ uuid: 'pending-script', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            asyncScriptPlaceholderRecord({ uuid: 'pending-placeholder', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
            laterTextResultRecord({
              uuid: 'pending-later',
              content: `1 eval pending: #${String(FIXTURE_EVAL_ID,)} running for 5s. Poll again to keep waiting.`,
            },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
      },
    },),
    it({
      name: 'leaves out a script started before the server when a newer running script remains',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'stale-root-user', },),],
        },);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-stale.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'stale-user-1', },),
            replScriptRecord({
              uuid: 'stale-script',
              toolUseId: 'toolu_stale_script',
              timestamp: '2026-12-20T09:00:00.000Z',
            },),
          ],
        },);
        const freshPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-fresh.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'fresh-user-1', },),
            replScriptRecord({
              uuid: 'fresh-script',
              toolUseId: SCRIPT_STARTED_TOOL_USE_ID,
              timestamp: '2026-12-20T10:00:00.000Z',
            },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          serverStartedAtMs: Date.parse('2026-12-20T09:30:00.000Z',),
        },);
        expect(result.transcriptPath,).toBe(freshPath,);
        expect(result.endRecord.uuid,).toBe('fresh-script',);
      },
    },),
    it({
      name: 'refuses two running scripts both started after the server',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'after-root-user', },),],
        },);
        const firstPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-after-first.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'after-first-user', },),
            replScriptRecord({
              uuid: 'after-first-script',
              toolUseId: 'toolu_after_first',
              timestamp: '2026-12-20T10:00:00.000Z',
            },),
          ],
        },);
        const secondPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-after-second.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'after-second-user', },),
            replScriptRecord({
              uuid: 'after-second-script',
              toolUseId: 'toolu_after_second',
              timestamp: '2026-12-20T10:01:00.000Z',
            },),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          serverStartedAtMs: Date.parse('2026-12-20T09:30:00.000Z',),
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('script-call-ambiguous',);
        expect(error.message,).toContain(firstPath,);
        expect(error.message,).toContain(secondPath,);
        expect(error.message,).toContain('started before this server');
      },
    },),
    it({
      name: 'waits briefly for a running script message written late',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'late-root-user', },),],
        },);
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-late.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [userRecord({ uuid: 'late-user-1', },),],
        },);
        const { logger, } = makeRecordingLogger();
        const pending = findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: RECORD_APPEARS_WAIT_LIMIT_MS,
          pollIntervalMs: RECORD_APPEARS_POLL_INTERVAL_MS,
        },);
        await wait(RECORD_APPEARS_DELAY_MS,);
        await appendFile(
          subagentPath,
          `${JSON.stringify(replScriptRecord({ uuid: 'late-script-record', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, },),)}\n`,
          'utf8',
        );
        const result = await pending;
        expect(result.transcriptPath,).toBe(subagentPath,);
        expect(result.endRecord.uuid,).toBe('late-script-record',);
      },
    },),
    it({
      name: 'ignores a running script message cut off in the middle of a line',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'cut-root-user', },),],
        },);
        const fullRecord = replScriptRecord({ uuid: 'cut-script-record', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, },);
        const fullLine = JSON.stringify(fullRecord,);
        const subagentPath = await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-cut.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          text: `${JSON.stringify(userRecord({ uuid: 'cut-user-1', },),)}\n${fullLine.slice(0, -8)}`,
        },);
        const { logger, } = makeRecordingLogger();
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('script-call-record-not-found',);
        await writeJsonlText({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-cut.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          text: `${JSON.stringify(userRecord({ uuid: 'cut-user-1', },),)}\n${fullLine}\n`,
        },);
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
        expect(result.endRecord.uuid,).toBe('cut-script-record',);
      },
    },),
    it({
      name: 'finds a running script candidate near the end of a very long subagent transcript',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [userRecord({ uuid: 'long-root-user', },),],
        },);
        const filler = userRecord({ uuid: 'long-filler', },);
        const longFiller = {
          ...filler,
          message: {
            role: 'user',
            content: 'x'.repeat(CALLING_CONVERSATION_TAIL_WINDOW_BYTES * 2,),
          },
        };
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-long.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            longFiller,
            replScriptRecord({ uuid: 'long-script-record', toolUseId: SCRIPT_STARTED_TOOL_USE_ID, }),
          ],
        },);
        const { logger, } = makeRecordingLogger();
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SCRIPT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
        expect(result.endRecord.uuid,).toBe('long-script-record',);
      },
    },),
    it({
      name: 'finds a subagent call in its own file under the session subagents folder',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Parent session file holding the Agent call but not the subagent call id.
         */
        const parentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'parent-user-1', },),
            assistantToolCallRecord({
              uuid: 'parent-agent-call',
              toolUseId: 'toolu_fixture_agent',
            },),
          ],
        },);
        /**
         Subagent file holding the call the server received.
         */
        const subagentPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'agent-fixture-subagent.jsonl',
          subfolder: join(SESSION_ID, 'subagents',),
          records: [
            userRecord({ uuid: 'subagent-user-1', },),
            assistantToolCallRecord({
              uuid: 'subagent-call-record',
              toolUseId: SUBAGENT_TOOL_USE_ID,
            },),
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the subagent file.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: SUBAGENT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(subagentPath,);
        expect(result.transcriptPath,).not.toBe(parentPath,);
        expect(result.endRecord.uuid,).toBe('subagent-call-record',);
        expect(result.foundBy,).toBe('call-record',);
        expect(result.foundIn,).toBe('environment-named-file',);
        expect(result.conversationKind,).toBe('subagent-conversation',);
      },
    },),
    it({
      name: 'finds the newer file after /clear when the environment names the stale file',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Old session file the environment id still names.
         */
        const oldPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'old-user', },),
            assistantToolCallRecord({
              uuid: 'old-record',
              toolUseId: 'toolu_fixture_old_call',
            },),
          ],
        },);
        await setWrittenAt({
          path: oldPath,
          time: OLDER_WRITE_TIME,
        },);
        /**
         New session file written after /clear, naming the old id as session_id.
         */
        const newPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${NEWER_SESSION_ID}.jsonl`,
          records: [
            derivedFromRecord({
              previousSessionId: SESSION_ID,
              sessionId: NEWER_SESSION_ID,
            },),
            userRecord({
              uuid: 'new-user',
              sessionId: NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
            assistantToolCallRecord({
              uuid: 'new-record',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: newPath,
          time: NEWER_WRITE_TIME,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the new file.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(newPath,);
        expect(result.endRecord.uuid,).toBe('new-record',);
        expect(result.foundIn,).toBe('environment-naming-file',);
      },
    },),
    it({
      name: 'picks the file written last when two files both name the environment id',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Older file naming the environment id as session_id and holding the call.
         */
        const olderPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${NEWER_SESSION_ID}.jsonl`,
          records: [
            assistantToolCallRecord({
              uuid: 'older-naming-record',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: olderPath,
          time: OLDER_WRITE_TIME,
        },);
        /**
         Newer file naming the environment id as session_id and holding the call.
         */
        const newerPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SECOND_NEWER_SESSION_ID}.jsonl`,
          records: [
            assistantToolCallRecord({
              uuid: 'newer-naming-record',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: SECOND_NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: newerPath,
          time: NEWER_WRITE_TIME,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the newer file.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(newerPath,);
        expect(result.endRecord.uuid,).toBe('newer-naming-record',);
        expect(result.foundIn,).toBe('environment-naming-file',);
      },
    },),
    it({
      name: 'follows the chain through two clears where derived-from names only the previous file',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         File the environment id names, from before the first clear.
         */
        const firstPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            assistantToolCallRecord({
              uuid: 'first-file-record',
              toolUseId: DIRECT_TOOL_USE_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: firstPath,
          time: OLDER_WRITE_TIME,
        },);
        /**
         File written after the first clear, naming the environment id.
         */
        const middlePath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${NEWER_SESSION_ID}.jsonl`,
          records: [
            derivedFromRecord({
              previousSessionId: SESSION_ID,
              sessionId: NEWER_SESSION_ID,
            },),
            assistantToolCallRecord({
              uuid: 'middle-file-record',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: middlePath,
          time: OLDER_WRITE_TIME,
        },);
        /**
         File written after the second clear: its derived-from names only the
         middle file, while its records still carry the environment id.
         */
        const lastPath = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SECOND_NEWER_SESSION_ID}.jsonl`,
          records: [
            derivedFromRecord({
              previousSessionId: NEWER_SESSION_ID,
              sessionId: SECOND_NEWER_SESSION_ID,
            },),
            assistantToolCallRecord({
              uuid: 'last-file-record',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: SECOND_NEWER_SESSION_ID,
              sessionIdField: SESSION_ID,
            },),
          ],
        },);
        await setWrittenAt({
          path: lastPath,
          time: NEWER_WRITE_TIME,
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result from the file written after the second clear.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(lastPath,);
        expect(result.endRecord.uuid,).toBe('last-file-record',);
        expect(result.foundIn,).toBe('environment-naming-file',);
      },
    },),
    it({
      name: 'maps characters outside ASCII letters and digits in the project folder to hyphens',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Session file under the slug for the project folder with special characters.
         */
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: SPECIAL_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            assistantToolCallRecord({
              uuid: 'special-folder-record',
              toolUseId: DIRECT_TOOL_USE_ID,
            },),
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result for the project folder with special characters.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: SPECIAL_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.transcriptPath,).toBe(path,);
        expect(result.endRecordUuid,).toBe('special-folder-record',);
      },
    },),
    it({
      name: 'reports a missing session folder and the path it looked for',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal for the missing project session folder.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },),);
        expect(error.kind,).toBe('session-folder-not-found',);
        expect(error.message,).toContain(join(
          projectsRootOf(home.path,),
          PLAIN_PROJECT_FOLDER_SLUG,
        ),);
        expect(error.message,).toContain(PLAIN_PROJECT_FOLDER,);
        expect(error.sessionId,).toBe(SESSION_ID,);
        expect(error.projectFolder,).toBe(PLAIN_PROJECT_FOLDER,);
        expect(error.toolUseId,).toBe(DIRECT_TOOL_USE_ID,);
      },
    },),
    it({
      name: 'reports a session folder that exists without a file tied to the session',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Unrelated session file in the project's folder.
         */
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: 'unrelated-session.jsonl',
          records: [
            userRecord({
              uuid: 'unrelated-user',
              sessionId: 'unrelated-session',
            },),
            assistantToolCallRecord({
              uuid: 'unrelated-assistant',
              toolUseId: DIRECT_TOOL_USE_ID,
              sessionId: 'unrelated-session',
            },),
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal for no participant session file.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },),);
        expect(error.kind,).toBe('session-file-not-found',);
        expect(error.message,).toContain(SESSION_ID,);
        expect(error.message,).toContain(join(
          projectsRootOf(home.path,),
          PLAIN_PROJECT_FOLDER_SLUG,
        ),);
      },
    },),
    it({
      name: 'reports a session folder path that is not a readable folder',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         File placed where the project's session folder belongs.
         */
        const wrongPath = join(
          projectsRootOf(home.path,),
          PLAIN_PROJECT_FOLDER_SLUG,
        );
        await mkdir(
          projectsRootOf(home.path,),
          { recursive: true, },
        );
        await writeFile(
          wrongPath,
          'not a folder',
          'utf8',
        );
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal reading the unusable session folder.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },),);
        expect(error.kind,).toBe('session-folder-unreadable',);
        expect(error.message,).toContain(wrongPath,);
      },
    },),
    it({
      name: 'times out when no record ever holds the direct call id',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Session file whose records never hold the requested tool-call id.
         */
        const path = await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [
            userRecord({ uuid: 'user-1', },),
            callStartedRecord({ toolUseId: 'toolu_fixture_other_call', },),
          ],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Refusal after the bounded wait.
         */
        const error = await caughtFinderError(findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: ABSENT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
          waitLimitMs: SHORT_WAIT_LIMIT_MS,
          pollIntervalMs: SHORT_POLL_INTERVAL_MS,
        },),);
        expect(error.kind,).toBe('call-record-not-found',);
        expect(error.message,).toContain(ABSENT_TOOL_USE_ID,);
        expect(error.message,).toContain(SESSION_ID,);
        expect(error.message,).toContain(path,);
        expect(error.message,).toContain(String(SHORT_WAIT_LIMIT_MS,),);
      },
    },),
    it({
      name: 'returns an end record without a uuid when the assistant record carries none',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Assistant record holding the call without a uuid field.
         */
        const record = assistantToolCallRecord({
          uuid: 'unused-uuid',
          toolUseId: DIRECT_TOOL_USE_ID,
        },);
        delete (record as Record<string, unknown>).uuid;
        await writeJsonlRecords({
          home: home.path,
          sessionFolderName: PLAIN_PROJECT_FOLDER_SLUG,
          fileName: `${SESSION_ID}.jsonl`,
          records: [record,],
        },);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Finder result without an end record uuid.
         */
        const result = await findCallingConversation({
          sessionId: SESSION_ID,
          projectFolder: PLAIN_PROJECT_FOLDER,
          toolUseId: DIRECT_TOOL_USE_ID,
          homeFolder: home.path,
          logger,
        },);
        expect(result.endRecord.uuid,).toBeUndefined();
        expect(result.endRecordUuid,).toBeUndefined();
        expect(result.foundBy,).toBe('call-record',);
      },
    },),
    it({
      name: 'refuses blank session id, project folder or tool-call id',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'find-calling-conversation-',),);
        /**
         Recording logger passed to the finder.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Blank finder input cases that must each be refused.
         */
        const blankCases = [
          {
            name: 'session id',
            options: {
              sessionId: '   ',
              projectFolder: PLAIN_PROJECT_FOLDER,
              toolUseId: DIRECT_TOOL_USE_ID,
            },
            message: 'CLAUDE_CODE_SESSION_ID',
          },
          {
            name: 'project folder',
            options: {
              sessionId: SESSION_ID,
              projectFolder: '',
              toolUseId: DIRECT_TOOL_USE_ID,
            },
            message: 'CLAUDE_PROJECT_DIR',
          },
          {
            name: 'tool-call id',
            options: {
              sessionId: SESSION_ID,
              projectFolder: PLAIN_PROJECT_FOLDER,
              toolUseId: '',
            },
            message: 'claudecode/toolUseId',
          },
        ];
        await Promise.all(blankCases.map(async function checkBlank(testCase,) {
          /**
           Refusal for this blank input.
           */
          const error = await caughtFinderError(findCallingConversation({
            ...testCase.options,
            homeFolder: home.path,
            logger,
          },),);
          expect(error.kind,).toBe('invalid-input',);
          expect(error.message,).toContain(testCase.message,);
        },),);
      },
    },),
    it({
      name: 'exports a measured wait bound and poll cadence',
      fn: async () => {
        expect(CALLING_CONVERSATION_WAIT_LIMIT_MS,).toBeGreaterThan(0,);
        expect(CALLING_CONVERSATION_POLL_INTERVAL_MS,).toBeGreaterThan(0,);
        expect(CALLING_CONVERSATION_WAIT_LIMIT_MS,).toBeGreaterThanOrEqual(CALLING_CONVERSATION_POLL_INTERVAL_MS,);
      },
    },),
  ],
},);
