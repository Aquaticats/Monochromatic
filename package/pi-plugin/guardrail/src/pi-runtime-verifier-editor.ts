/**
 Exercises the editor refusal through a real Pi session.

 The session is Pi's own agent loop with Pi's own `bash` tool,
 loaded from the package manifest, so a refused call is refused where a model would reach it.
 One scripted call asks for an editor the tool was measured to hang on:
 the call must come back refused, with the refusal naming the editor and its remedy,
 and no editor process may stand afterwards.

 The scripted call carries the `bash` tool's own timeout,
 which exists here only so that a missing guard fails this verification instead of hanging it:
 the state under test is a call that never ends, and a verification that waited for it would be that call.
 With the refusal in place the command never starts, so the timeout never arms.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import {
  type AgentSession,
  createAgentSession,
  DefaultResourceLoader,
  ModelRuntime,
  SessionManager,
  SettingsManager,
} from '@earendil-works/pi-coding-agent';
import type {
  ImageContent,
  TextContent,
  ToolResultMessage,
} from '@earendil-works/pi-ai';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { EDITOR_PROGRAM_NAMES, } from './editor-that-waits-in-command.ts';
import {
  CLOSING_TEXT,
  registerScriptedToolCallProvider,
} from './pi-runtime-verifier-scripted-provider.ts';

//region Constants

/**
 Tool whose Bash call this verification drives.
 */
const BASH_TOOL_NAME = 'bash';

/**
 Editor the scripted call asks for, which was measured to wait for ever under this tool.
 */
const REFUSED_EDITOR_NAME = 'vim';

/**
 File the refused call names, which no editor process may be running with.
 */
const REFUSED_CALL_FILE_NAME = 'a-file-the-refused-editor-call-names.txt';

/**
 Prefix every shared denial reason starts with.
 */
const DENIAL_PREFIX = 'Blocked:';

/**
 Texts the refusal must carry: the state, where the editor's input and error stand, and its name.
 */
const REFUSAL_TEXTS: readonly string[] = [
  'never ends',
  'standard input',
  'standard error',
  `\`${REFUSED_EDITOR_NAME}\``,
];

/**
 Texts naming what to use instead, each one the refusal promises the agent.
 */
const REMEDY_TEXTS: readonly string[] = [
  '`edit`',
  '`write`',
  'sed --in-place',
  'git commit --message',
];

/**
 Seconds the scripted call hands the `bash` tool as its own timeout.

 The tool's timeout is armed only when a caller passes one, so this is what turns a missing
 guard into a failed verification rather than a verification that never returns.
 A refused call never starts its command, so with the guard in place nothing waits for it.
 */
const TOOL_TIMEOUT_SECONDS = 5;

/**
 Milliseconds given to any process the call could have started before the probe looks for editors.
 */
const EDITOR_SETTLE_MILLISECONDS = 800;

/**
 Folder this host's process filesystem is reached through, one entry per process.
 */
const PROCESS_FILESYSTEM_ROOT = '/proc';

/**
 File of a process folder that holds the words the process was started with.
 */
const COMMAND_LINE_FILE_NAME = 'cmdline';

/**
 Byte that separates the words of a process command line in the process filesystem.
 */
const COMMAND_LINE_WORD_SEPARATOR = '\u0000';

/**
 Path separators a program word is read by, so a program spelled by path is still read by its name.
 */
const PATH_SEPARATORS: readonly string[] = [
  '/',
  '\\',
];

/**
 Character range a process number is read from.
 */
const FIRST_DIGIT = '0';

/**
 Last character of the character range a process number is read from.
 */
const LAST_DIGIT = '9';

//endregion Constants

//region Types

/**
 Everything this verification needs from its caller.
 */
type EditorSessionRequest = {
  /**
   Package directory whose `pi.extensions` manifest names the built extension.
   */
  readonly packageDirectory: string;
  /**
   Disposable Pi global directory.
   */
  readonly agentDirectory: string;
  /**
   Disposable session-file directory.
   */
  readonly sessionDirectory: string;
  /**
   Working directory the session's Bash call runs in.
   */
  readonly workspaceRoot: string;
};

/**
 One message Pi reports for the session, as the harness owns it.
 */
type SessionMessage = AgentSession['messages'][number];

/**
 What this verification showed.
 */
type EditorSessionOutcome = {
  /**
   Sentence naming the refused call, the refusal's own words, and the editors found afterwards.
   */
  readonly summary: string;
};

//endregion Types

//region Errors

/**
 A verification run that cannot answer its question.
 */
class PiEditorRefusalVerificationError extends Error {
  /**
   Name printed with the message.
   */
  override readonly name = 'PiEditorRefusalVerificationError';
}

/**
 Reports one mismatch between what Pi answered and what the guardrail promises.

 @param problem - what differed, in plain words

 @returns the error to throw

 @example
 ```typescript
 throw mismatch(`expected a refused call, Pi answered ${text}`);
 ```
 */
function mismatch(problem: string,): PiEditorRefusalVerificationError {
  return new PiEditorRefusalVerificationError(problem,);
}

//endregion Errors

//region Message reads

/**
 Reads every text part of one message part list.

 @param content - content parts of a tool result

 @returns its text content, joined with newlines

 @example
 ```typescript
 textOfContent([{ type: 'text', text: 'Blocked: ...' }]);
 ```
 */
function textOfContent(content: readonly ForeignBorrowed<TextContent | ImageContent>[],): string {
  return content
    .flatMap(function textParts(part,) {
      return part.type === 'text' ? [part.text,] : [];
    },)
    .join('\n',);
}

//endregion Message reads

//region Editor processes

/**
 Lists every editor command line on this host that names one file.

 An editor the refused call started would carry that file in its own command line,
 with the editor's own name as the program word.
 A process that only mentions the file, such as a reader of this verification's own log,
 is not an editor and is not counted:
 this check first failed on exactly such a process, its own reader's shell.

 @param fileName - file the refused command named

 @returns the command lines of the editor processes that name it

 @throws {@link PiEditorRefusalVerificationError} when the process listing itself fails

 @example
 ```typescript
 commandLinesNaming('a-file.txt');
 ```
 */
async function editorCommandLinesNaming(fileName: string,): Promise<readonly string[]> {
  try {
    /**
     Every entry of the process filesystem, one per process.
     */
    const entries = await readdir(PROCESS_FILESYSTEM_ROOT,);
    /**
     Entries whose names are process numbers, which are the only ones holding a command line.
     */
    const processNumbers = entries.filter(function processNumber(entry,): boolean {
      return holdsOnlyDigits(entry,);
    },);
    /**
     Every command line the walk could read, each settled on its own,
     because a process that ends while the walk runs has none left to read.
     */
    const settled = await Promise.allSettled(processNumbers.map(function readCommandLine(processNumber,) {
      return commandLineOf(processNumber,);
    },),);
    return settled
      .flatMap(function commandLineWords(result: ForeignBorrowed<PromiseSettledResult<string>>,) {
        return result.status === 'fulfilled' ? [result.value,] : [];
      },)
      .filter(function namesTheFile(commandLine,): boolean {
        return commandLine.includes(fileName,);
      },)
      .filter(function startsAnEditor(commandLine,): boolean {
        return EDITOR_PROGRAM_NAMES.has(programNameOf(commandLine,),);
      },);
  }
  catch (error) {
    throw mismatch(`the process listing failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Reads the program name of one process command line.

 @param commandLine - words of the command line, separated by the process filesystem's own byte

 @returns the last path segment of the first word, which is the program the process runs

 @example
 ```typescript
 programNameOf('/usr/bin/vim\u0000a-file.txt\u0000'); // 'vim'
 ```
 */
function programNameOf(commandLine: string,): string {
  /**
   First word of the command line, which is the program the process runs.
   */
  const [firstWord = '',] = commandLine.split(COMMAND_LINE_WORD_SEPARATOR,);
  /**
   Offset of the last path separator in that word, or -1 when it carries none.
   */
  const separatorIndex = Math.max(
    ...PATH_SEPARATORS.map(function separatorOffset(separator,): number {
      return firstWord.lastIndexOf(separator,);
    },),
  );
  return separatorIndex === (-1)
    ? firstWord
    : firstWord.slice(separatorIndex + 1,);
}

/**
 Checks whether one process folder's name is a process number.

 @param entry - one name the process filesystem lists

 @returns whether every character of the name is a decimal digit

 @example
 ```typescript
 holdsOnlyDigits('1946428'); // true
 holdsOnlyDigits('sys'); // false
 ```
 */
function holdsOnlyDigits(entry: string,): boolean {
  for (const character of entry) {
    if ((character < FIRST_DIGIT)
      || (character > LAST_DIGIT))
      return false;
  }
  return entry.length > 0;
}

/**
 Reads the words one process was started with.

 A process that ends between the listing and this read has no command line left,
 so the read rejects and the caller's settled set drops it.

 @param processNumber - name of the process's folder in the process filesystem

 @returns the process's command line

 @example
 ```typescript
 await commandLineOf('1946428');
 ```
 */
async function commandLineOf(processNumber: string,): Promise<string> {
  return await readFile(
    join(
      PROCESS_FILESYSTEM_ROOT,
      processNumber,
      COMMAND_LINE_FILE_NAME,
    ),
    'utf8',
  );
}

//endregion Editor processes

//region Session construction

/**
 Releases the session and everything it holds.

 @param session - session to release

 @returns disposable owner for `using`

 @example
 ```typescript
 using _owner = disposeSession(session);
 ```
 */
function disposeSession(session: AgentSession,): Disposable {
  return {
    [Symbol.dispose](): void {
      session.dispose();
    },
  };
}

/**
 Creates the real Pi session whose one scripted Bash call asks for an editor.

 @param packageDirectory - built package directory whose manifest names its extension

 @param agentDirectory - disposable Pi global directory

 @param sessionDirectory - disposable session-file directory

 @param workspaceRoot - working directory the session's Bash call runs in

 @returns the open session

 @throws {@link PiEditorRefusalVerificationError} when Pi reports extension load errors or loads no extension

 @example
 ```typescript
 const session = await openEditorSession(request);
 ```
 */
async function openEditorSession({
  packageDirectory,
  agentDirectory,
  sessionDirectory,
  workspaceRoot,
}: EditorSessionRequest,): Promise<AgentSession> {
  /**
   Settings with no compaction and no retry, so one scripted turn ends where it says.
   */
  const settingsManager = SettingsManager.inMemory({
    compaction: { enabled: false, },
    retry: {
      enabled: false,
      provider: { maxRetries: 0, },
    },
  },);
  /**
   Loader that discovers the package manifest and loads its declared extension.
   */
  const resourceLoader = new DefaultResourceLoader({
    cwd: workspaceRoot,
    agentDir: agentDirectory,
    settingsManager,
    additionalExtensionPaths: [packageDirectory,],
  },);
  await resourceLoader.reload();
  /**
   Model registry isolated from this host's credentials and model files.
   */
  const modelRuntime = await ModelRuntime.create({
    authPath: join(
      agentDirectory,
      'auth.json',
    ),
    modelsPath: join(
      agentDirectory,
      'models.json',
    ),
  },);
  /**
   Scripted provider and its model, which asks for one editor start and then closes the run.
   */
  const provider = registerScriptedToolCallProvider({
    modelRuntime,
    calls: [
      {
        toolName: BASH_TOOL_NAME,
        arguments: {
          command: `${REFUSED_EDITOR_NAME} ${REFUSED_CALL_FILE_NAME}`,
          timeout: TOOL_TIMEOUT_SECONDS,
        },
      },
    ],
  },);
  /**
   Session storage confined to the disposable directory.
   */
  const sessionManager = SessionManager.create(
    workspaceRoot,
    sessionDirectory,
  );
  /**
   Real session that owns the extension lifecycle and the Bash tool.
   */
  const {
    session,
    extensionsResult,
  } = await createAgentSession({
    cwd: workspaceRoot,
    agentDir: agentDirectory,
    model: provider.model,
    tools: [BASH_TOOL_NAME,],
    resourceLoader,
    modelRuntime,
    settingsManager,
    sessionManager,
  },);
  if (extensionsResult.errors
    .length
    > 0) {
    session.dispose();
    throw mismatch(`Pi reported extension errors: ${JSON.stringify(extensionsResult.errors,)}`,);
  }
  if (extensionsResult.extensions
    .length
    !== 1) {
    /**
     Extensions Pi loaded, read before the session is let go.
     */
    const loadedCount = extensionsResult.extensions
      .length;
    session.dispose();
    throw mismatch(
      `expected one loaded guardrail extension, Pi loaded ${String(loadedCount,)}`,
    );
  }
  return session;
}

//endregion Session construction

//region Verification

/**
 Reads one message as the tool result it holds, or as nothing when it holds none.

 @param message - one message of the session

 @returns the message itself when it is a tool result, and no message otherwise

 @example
 ```typescript
 session.messages.flatMap(toolResultOf);
 ```
 */
function toolResultOf(message: ForeignBorrowed<SessionMessage>,): readonly ForeignBorrowed<ToolResultMessage>[] {
  return message.role === 'toolResult' ? [message,] : [];
}

/**
 Reads the one tool result of the scripted turn, failing the test when Pi produced another count.

 @param results - every tool result message the session produced

 @returns the one result

 @throws {@link PiEditorRefusalVerificationError} when Pi produced no result or more than one

 @example
 ```typescript
 const result = requireOneResult(session.messages.flatMap(toolResultsOf));
 ```
 */
function requireOneResult(
  results: readonly ForeignBorrowed<ToolResultMessage>[],
): ForeignBorrowed<ToolResultMessage> {
  /**
   The only result, when the session produced exactly one.
   */
  const [only,] = results;
  if ((only === undefined) || (results.length !== 1)) {
    throw mismatch(`expected one tool result, Pi produced ${String(results.length,)}`,);
  }
  return only;
}

/**
 Runs the scripted editor call through a real Pi session and checks what the model saw.

 @param request - package, disposable directories and workspace the session needs

 @returns the verified outcome

 @throws {@link PiEditorRefusalVerificationError} when the call was allowed, its refusal lacks a text,
 or an editor process stands afterwards

 @example
 ```typescript
 await verifyEditorRefusalAtPiBoundary({ packageDirectory, agentDirectory, sessionDirectory, workspaceRoot });
 ```
 */
async function verifyEditorRefusalAtPiBoundary(request: EditorSessionRequest,): Promise<EditorSessionOutcome> {
  /**
   Open session under test.
   */
  const session = await openEditorSession(request,);
  /**
   Releases the session on every exit path of this verification.
   */
  using _owner = disposeSession(session,);

  await session.prompt('Run the scripted command.',);
  /**
   Session storage the run keeps its messages in.
   */
  const { messages, } = session;
  /**
   Every tool result the session produced, in the order Pi finished them.
   */
  const results = messages.flatMap(toolResultOf,);
  /**
   The one refused call's result.
   */
  const refusedResult = requireOneResult(results,);
  if (!refusedResult.isError) {
    throw mismatch(
      `the editor call was not refused: ${JSON.stringify(textOfContent(refusedResult.content,),)}`,
    );
  }
  /**
   What the model read as the failure of the refused call.
   */
  const refusalText = textOfContent(refusedResult.content,);
  /**
   What the `bash` tool says when its own timeout ended a call instead of a refusal.
   */
  const toolTimeoutText = `Command timed out after ${String(TOOL_TIMEOUT_SECONDS,)} seconds`;
  if (refusalText.includes(toolTimeoutText,)) {
    throw mismatch(
      `the editor call was allowed and the tool's own timeout had to end it: ${refusalText}`,
    );
  }
  if (!refusalText.includes(DENIAL_PREFIX,))
    throw mismatch(`the refusal carries no refusal reason: ${refusalText}`,);
  for (const text of REFUSAL_TEXTS) {
    if (!refusalText.includes(text,))
      throw mismatch(`the refusal does not carry ${JSON.stringify(text,)}: ${refusalText}`,);
  }
  for (const text of REMEDY_TEXTS) {
    if (!refusalText.includes(text,))
      throw mismatch(`the refusal does not carry the remedy ${JSON.stringify(text,)}: ${refusalText}`,);
  }
  /**
   Last text of the run, which must be the scripted closing sentence.
   */
  const lastAssistantText = session.getLastAssistantText() ?? '';
  if (!lastAssistantText.includes(CLOSING_TEXT,)) {
    throw mismatch(
      `the run did not end on the scripted closing text: ${JSON.stringify(lastAssistantText,)}`,
    );
  }

  await wait(EDITOR_SETTLE_MILLISECONDS,);
  /**
   Every process naming the file the refused call asked the editor to open.
   */
  const editorsStanding = await editorCommandLinesNaming(REFUSED_CALL_FILE_NAME,);
  if (editorsStanding.length > 0) {
    throw mismatch(
      `an editor process stands after the refused call: ${JSON.stringify(editorsStanding,)}`,
    );
  }

  return {
    summary: [
      `refused ${JSON.stringify(`${REFUSED_EDITOR_NAME} ${REFUSED_CALL_FILE_NAME}`,)}`,
      'and found no editor process standing afterwards;',
      `the refusal reads ${JSON.stringify(refusalText,)}`,
    ].join(' ',),
  };
}

//endregion Verification

export {
  PiEditorRefusalVerificationError,
  REFUSED_CALL_FILE_NAME,
  REFUSED_EDITOR_NAME,
  TOOL_TIMEOUT_SECONDS,
  verifyEditorRefusalAtPiBoundary,
};
export type {
  EditorSessionOutcome,
  EditorSessionRequest,
};
