/**
 Exercises the note before heavy work through a real Pi session.

 The session is Pi's own agent loop with Pi's own `bash` tool and the built extension.
 The computer it reads is a stand-in whose memory is nearly full,
 so the arm needs no load of its own.
 The one scripted call searches from the top of a checkout, which is heavy and harmless:
 it must run, and the result the model reads must end with the note.

 The stand-in replaces file reads for the rest of the process, so this arm runs after the others.

 @module
 */

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
} from '@earendil-works/pi-ai';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { registerScriptedToolCallProvider, } from './pi-runtime-verifier-scripted-provider.ts';

//region Constants

/**
 Heavy and harmless call: a search from the top of a checkout that finds nothing.
 */
const HEAVY_CALL = 'find . -name no-such-file';

/**
 Memory in use on the stand-in computer, in percent.
 */
const MEMORY_USED_PERCENT = 90;

/**
 Texts the result must carry: what is how busy, and the command for this very work.
 */
const NOTE_TEXTS: readonly string[] = [
  `memory ${String(MEMORY_USED_PERCENT,)}% used`,
  `mvm --backend beam run-commit -- '${HEAVY_CALL}'`,
];

//endregion Constants

//region Types

/**
 Everything this verification needs from its caller.
 */
type HeavyWorkSessionRequest = {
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
   Empty disposable folder the arm makes into a checkout.
   */
  readonly workspaceRoot: string;
};

/**
 What this verification showed.
 */
type HeavyWorkSessionOutcome = {
  /**
   Sentence naming the call and what the model read.
   */
  readonly summary: string;
};

//endregion Types

//region Errors

/**
 A verification run whose answer differs from what the extension promises.
 */
class PiHeavyWorkNoteVerificationError extends Error {
  /**
   Name printed with the message.
   */
  override readonly name = 'PiHeavyWorkNoteVerificationError';
}

//endregion Errors

//region Verification

/**
 One message Pi reports for the session, as the harness owns it.
 */
type SessionMessage = AgentSession['messages'][number];

/**
 Creates the real Pi session whose one scripted call is heavy.

 @param packageDirectory - built package directory whose manifest names its extension

 @param agentDirectory - disposable Pi global directory

 @param sessionDirectory - disposable session-file directory

 @param workspaceRoot - checkout the call runs in

 @returns the open session

 @throws {@link PiHeavyWorkNoteVerificationError} when Pi reports extension load errors

 @example
 ```ts
 const session = await openHeavyWorkSession(request);
 ```
 */
async function openHeavyWorkSession({
  packageDirectory,
  agentDirectory,
  sessionDirectory,
  workspaceRoot,
}: HeavyWorkSessionRequest,): Promise<AgentSession> {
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
   Scripted provider and its model, which asks for the one call and then closes the run.
   */
  const provider = registerScriptedToolCallProvider({
    modelRuntime,
    calls: [
      {
        toolName: 'bash',
        arguments: { command: HEAVY_CALL, },
      },
    ],
  },);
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
    tools: ['bash',],
    resourceLoader,
    modelRuntime,
    settingsManager,
    sessionManager: SessionManager.create(
      workspaceRoot,
      sessionDirectory,
    ),
  },);
  if (extensionsResult.errors
    .length
    > 0) {
    session.dispose();
    throw new PiHeavyWorkNoteVerificationError(`Pi reported extension errors: ${JSON.stringify(extensionsResult.errors,)}`,);
  }
  return session;
}

/**
 Runs one heavy call through a real Pi session on a loaded stand-in computer and checks what the model read.

 @param request - package, disposable directories and workspace the session needs

 @returns the verified outcome

 @throws {@link PiHeavyWorkNoteVerificationError} when the call did not run or its result lacks the note

 @example
 ```ts
 await verifyHeavyWorkNoteAtPiBoundary({ packageDirectory, agentDirectory, sessionDirectory, workspaceRoot });
 ```
 */
async function verifyHeavyWorkNoteAtPiBoundary(request: HeavyWorkSessionRequest,): Promise<HeavyWorkSessionOutcome> {
  await mkdir(join(
    request.workspaceRoot,
    '.git',
  ),);
  // The stand-in reads its memory figure from the environment when it loads.
  process.env
    .STAND_IN_MEMORY_USED_PERCENT = String(MEMORY_USED_PERCENT,);
  await import('./fixture.stand-in-load-of-a-computer.ts');
  /**
   Open session under test.
   */
  const session = await openHeavyWorkSession(request,);
  /**
   Releases the session on every exit path of this verification.
   */
  using _owner = {
    [Symbol.dispose]: function release(): void {
      session.dispose();
    },
  };

  await session.prompt('Run the scripted command.',);
  /**
   Session storage the run keeps its messages in.
   */
  const { messages, } = session;
  /**
   Every tool result the session produced.
   */
  const results = messages.flatMap(function toolResultOf(message: ForeignBorrowed<SessionMessage>,) {
    return message.role === 'toolResult' ? [message,] : [];
  },);
  /**
   The only result of the one call.
   */
  const [result,] = results;
  if ((result === undefined) || (results.length !== 1))
    throw new PiHeavyWorkNoteVerificationError(`expected one tool result, Pi produced ${String(results.length,)}`,);
  /**
   Everything the model read as the result.
   */
  const text = result.content
    .flatMap(function textParts(part: ForeignBorrowed<TextContent | ImageContent>,) {
      return part.type === 'text' ? [part.text,] : [];
    },)
    .join('\n',);
  if (result.isError)
    throw new PiHeavyWorkNoteVerificationError(`the heavy call did not run: ${text}`,);
  for (const expected of NOTE_TEXTS) {
    if (!text.includes(expected,))
      throw new PiHeavyWorkNoteVerificationError(`the result does not carry ${JSON.stringify(expected,)}: ${text}`,);
  }
  return {
    summary: `ran ${JSON.stringify(HEAVY_CALL,)} on a loaded computer and the model read ${JSON.stringify(text,)}`,
  };
}

//endregion Verification

export {
  PiHeavyWorkNoteVerificationError,
  verifyHeavyWorkNoteAtPiBoundary,
};
export type {
  HeavyWorkSessionOutcome,
  HeavyWorkSessionRequest,
};
