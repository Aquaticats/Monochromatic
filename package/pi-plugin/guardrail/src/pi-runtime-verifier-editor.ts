/**
 Exercises the editor refusal through a real Pi session.

 The session is Pi's own agent loop with Pi's own `bash` tool,
 loaded from the package manifest, so a refused call is refused where a model would reach it.
 One scripted call asks for an editor the tool was measured to hang on:
 the call must come back refused, with the refusal naming the editor and its remedy,
 and no editor process may stand afterwards.

 The bound below is what keeps this verification itself from waiting for ever:
 the state under test is a call that never ends, so an arm that reaches it must be aborted and fail.

 @module
 */

import { execFile, } from 'node:child_process';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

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
 Sentences the refusal must carry: what never ends, and where the editor's input and error stand.
 */
const REFUSAL_SENTENCES: readonly string[] = [
  'never ends',
  'standard input',
  'standard error',
];

/**
 Sentences naming what to use instead, each one the refusal promises the agent.
 */
const REMEDY_SENTENCES: readonly string[] = [
  '`edit`',
  '`write`',
  'sed --in-place',
  'git commit --message',
];

/**
 Milliseconds the prompt may take before this verification aborts it and fails.

 The run this refuses once stood seven hours and thirty-six minutes,
 so this bound is not the state's own limit: it is small enough for a verification task
 and large enough for a real Pi session to start, call its tool, and answer.
 */
const PROMPT_BOUND_MILLISECONDS = 120_000;

/**
 Milliseconds given to Pi's own abort to end the call's process tree before the probe looks for editors.
 */
const EDITOR_SETTLE_MILLISECONDS = 800;

/**
 Command that lists every process command line on this host.
 */
const PROCESS_LISTING_COMMAND = 'ps';

/**
 Arguments that ask `ps` for one command line per process, with no header.
 */
const PROCESS_LISTING_ARGUMENTS: readonly string[] = [
  '--no-headers',
  '--format',
  'args',
];

/**
 Program that waits the settle time without a shell.
 */
const ASYNC_WAIT_MODULE = 'node:timers/promises';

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
 What this verification showed.
 */
type EditorSessionOutcome = {
  /**
   Sentence naming the refused call, the refusal's own words, and the editor processes found afterwards.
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
 Reads every text part of one tool result.

 @param message - tool result message

 @returns its text content, joined with newlines

 @example
 ```typescript
 toolResultText({ content: [{ type: 'text', text: 'Blocked: ...' }] });
 ```
 */
function toolResultText(message: ForeignBorrowed<ToolResultMessage>,): string {
  return message.content
    .flatMap(function textParts(part: ForeignBorrowed<TextContent | ImageContent>,) {
      return part.type === 'text' ? [part.text,] : [];
    },)
    .join('\n',);
}

//endregion Message reads

//region Editor processes

/**
 Lists every process whose command line names one file.

 An editor the refused call started would carry that file in its own command line,
 and no other process of this host holds a name this run made up.

 @param fileName - file the refused command named

 @returns the command lines of the processes that name it

 @example
 ```typescript
 await commandLinesNaming('a-file.txt');
 ```
 */
async function commandLinesNaming(fileName: string,): Promise<readonly string[]> {
  /**
   Promise-returning form of the process listing.
   */
  const run = promisify(execFile,);
  try {
    /**
     Every command line this host lists.
     */
    const { stdout, } = await run(
      PROCESS_LISTING_COMMAND,
      [...PROCESS_LISTING_ARGUMENTS,],
      { maxBuffer: 8 * 1_024 * 1_024, },
    );
    return stdout
      .split('\n',)
      .filter(function namesTheFile(line,): boolean {
        return line.includes(fileName,);
      },);
  }
  catch (error) {
    throw mismatch(`the process listing failed: ${caughtValueText(error,)}`,);
  }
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
 Answers after a delay, without a shell.

 @param milliseconds - delay to wait

 @returns nothing, once the delay has passed

 @example
 ```typescript
 await wait(800);
 ```
 */
async function wait(milliseconds: number,): Promise<void> {
  /**
   Module owning the timer promise, read by name so the delay spawns no process.
   */
  const { setTimeout: waitFor, } = await import(ASYNC_WAIT_MODULE,);
  await waitFor(milliseconds,);
}

/**
 Creates the real Pi session whose one scripted Bash call asks for an editor.

 @param request - package, disposable directories and workspace the session needs

 @returns the open session

 @throws {@link PiEditorRefusalVerificationError} when Pi reports extension load errors or loads no extension

 @example
 ```typescript
 const { session } = await openEditorSession(request);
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
    session.dispose();
    throw mismatch(
      `expected one loaded guardrail extension, Pi loaded ${String(extensionsResult.extensions.length,)}`,
    );
  }
  return session;
}

//endregion Session construction

//region Verification

/**
 Runs the scripted editor call through a real Pi session and checks what the model saw.

 @param request - package, disposable directories and workspace the session needs

 @returns the verified outcome

 @throws {@link PiEditorRefusalVerificationError} when the call was allowed, its refusal lacks a sentence,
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

  /**
   Whether the bound ended the prompt, which means the refused call never came back.
   */
  let promptTimedOut = false;
  /**
   The scripted turn, which ends by itself when the refusal is in place.
   */
  const prompt = session.prompt('Run the scripted command.',);
  /**
   The turn or the bound, whichever happens first.
   */
  await Promise.race([
    prompt.then(
      () => undefined,
      () => undefined,
    ),
    wait(PROMPT_BOUND_MILLISECONDS,)
      .then(async function abortAtBound(): Promise<void> {
        promptTimedOut = true;
        await session.abort();
      },),
  ],);
  await prompt.catch(() => undefined);
  if (promptTimedOut) {
    throw mismatch(
      `the scripted editor call did not come back within ${String(PROMPT_BOUND_MILLISECONDS,)} ms: `
        + 'the refusal is missing and the call waits the way the state under test does',
    );
  }

  /**
   Every tool result the session produced, in the order Pi finished them.
   */
  const results = session.messages.flatMap(function toolResults(message,) {
    return message.role === 'toolResult' ? [message,] : [];
  },);
  /**
   The one refused call's result.
   */
  const [refusedResult,] = results;
  if ((refusedResult === undefined) || (results.length !== 1)) {
    throw mismatch(`expected one tool result, Pi produced ${String(results.length,)}`,);
  }
  if (!refusedResult.isError) {
    throw mismatch(
      `the editor call was not refused: ${JSON.stringify(toolResultText(refusedResult,),)}`,
    );
  }
  /**
   What the model read as the failure of the refused call.
   */
  const refusalText = toolResultText(refusedResult,);
  if (!refusalText.includes(DENIAL_PREFIX,))
    throw mismatch(`the refusal carries no refusal reason: ${refusalText}`,);
  if (!refusalText.includes(`\`${REFUSED_EDITOR_NAME}\``,)) {
    throw mismatch(
      `the refusal does not name the editor \`${REFUSED_EDITOR_NAME}\`: ${refusalText}`,
    );
  }
  for (const sentence of REFUSAL_SENTENCES) {
    if (!refusalText.includes(sentence,))
      throw mismatch(`the refusal does not carry ${JSON.stringify(sentence,)}: ${refusalText}`,);
  }
  for (const sentence of REMEDY_SENTENCES) {
    if (!refusalText.includes(sentence,))
      throw mismatch(`the refusal does not carry the remedy ${JSON.stringify(sentence,)}: ${refusalText}`,);
  }
  if (!(session.getLastAssistantText() ?? '')
    .includes(CLOSING_TEXT,)) {
    throw mismatch(
      `the run did not end on the scripted closing text: ${JSON.stringify(session.getLastAssistantText(),)}`,
    );
  }

  await wait(EDITOR_SETTLE_MILLISECONDS,);
  /**
   Every process naming the file the refused call asked the editor to open.
   */
  const editorsStanding = await commandLinesNaming(REFUSED_CALL_FILE_NAME,);
  if (editorsStanding.length > 0) {
    throw mismatch(
      `an editor process stands after the refused call: ${JSON.stringify(editorsStanding,)}`,
    );
  }

  return {
    summary: `refused ${JSON.stringify(`${REFUSED_EDITOR_NAME} ${REFUSED_CALL_FILE_NAME}`,)} `
      + `and found no editor process standing afterwards; the refusal reads ${JSON.stringify(refusalText,)}`,
  };
}

//endregion Verification

export {
  PiEditorRefusalVerificationError,
  REFUSED_CALL_FILE_NAME,
  REFUSED_EDITOR_NAME,
  verifyEditorRefusalAtPiBoundary,
};
export type {
  EditorSessionOutcome,
  EditorSessionRequest,
};
