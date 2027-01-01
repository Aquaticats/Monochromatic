/**
 Real Pi session that runs scripted Bash calls against the built guardrail extension.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';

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
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import type { ThrowawayRepository, } from './pi-runtime-verifier-repository.ts';
import {
  CLOSING_TEXT,
  registerScriptedToolCallProvider,
  type ScriptedGitGuardProvider,
  type ScriptedToolCall,
} from './pi-runtime-verifier-scripted-provider.ts';

//region Constants

/**
 Sentence the denial must carry, naming the command to run instead.
 */
const REMEDY_SENTENCE = 'git -C <repository-root>';

/**
 Prefix the shared denial reason starts with.
 */
const DENIAL_PREFIX = 'Blocked:';

/**
 Word the denial uses for what it did to the call.
 */
const BLOCKED_CALL_TEXT = 'Blocked';

/**
 Commit message of the call the guardrail must refuse.
 */
const DENIED_COMMIT_MESSAGE = 'denied absolute-path commit';

/**
 Commit message of the same call spelled through the PATH wrapper, which must land.
 */
const ALLOWED_COMMIT_MESSAGE = 'commit through the PATH wrapper';

/**
 Commit message of the call that reassigns PATH to the real-Git folder, which must be refused.
 */
const DENIED_PATH_ASSIGNMENT_COMMIT_MESSAGE = 'denied PATH-assignment commit';

/**
 Tool whose Bash calls this verification drives.
 */
const BASH_TOOL_NAME = 'bash';

//endregion Constants

/**
 Everything the real-session verification needs from its caller.
 */
export type GuardedSessionRequest = {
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
   Throwaway repository the session works in and the Bash tool runs in.
   */
  readonly repository: ThrowawayRepository;
  /**
   Absolute path of this host's real Git binary, spelled the way a model would.
   */
  readonly realGitPath: string;
};

/**
 Open session under test and the provider that scripted its calls.
 */
export type GuardedSession = {
  /**
   Real session that owns the loaded extension and the Bash tool.
   */
  readonly session: AgentSession;
  /**
   Scripted provider, whose remaining count shows whether every call ran.
   */
  readonly provider: ScriptedGitGuardProvider;
};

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
 Creates the real Pi session that runs the scripted Bash calls.
 
 @param packageDirectory - built package directory whose manifest names its extension
 
 @param agentDirectory - disposable Pi global directory
 
 @param sessionDirectory - disposable session-file directory
 
 @param repository - throwaway repository the Bash tool runs in
 
 @param realGitPath - absolute path of this host's real Git binary
 
 @returns session and its scripted provider
 
 @throws when Pi reports extension load errors or loads a different count
 
 @example
 ```typescript
 const guarded = await openGuardedSession({ packageDirectory, agentDirectory, sessionDirectory, repository, realGitPath });
 ```
 */
async function openGuardedSession({
  packageDirectory,
  agentDirectory,
  sessionDirectory,
  repository,
  realGitPath,
}: GuardedSessionRequest,): Promise<GuardedSession> {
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
    cwd: repository.root,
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
   Bash calls the scripted model asks for, in the order the guardrail must see them.
   */
  const calls: readonly ScriptedToolCall[] = [
    {
      toolName: BASH_TOOL_NAME,
      arguments: {
        command: `${JSON.stringify(realGitPath,)} commit -m ${JSON.stringify(DENIED_COMMIT_MESSAGE,)}`,
      },
    },
    {
      toolName: BASH_TOOL_NAME,
      arguments: { command: `${JSON.stringify(realGitPath,)} status --short`, },
    },
    {
      toolName: BASH_TOOL_NAME,
      arguments: {
        command: `git commit -m ${JSON.stringify(ALLOWED_COMMIT_MESSAGE,)} ${repository.stagedFileName}`,
      },
    },
    {
      toolName: BASH_TOOL_NAME,
      arguments: {
        command: `PATH=${JSON.stringify(dirname(realGitPath,),)}:$PATH git commit `
          + `-m ${JSON.stringify(DENIED_PATH_ASSIGNMENT_COMMIT_MESSAGE,)}`,
      },
    },
  ];
  /**
   Scripted provider and its model.
   */
  const provider = registerScriptedToolCallProvider({
    modelRuntime,
    calls,
  },);
  /**
   Session storage confined to the disposable directory.
   */
  const sessionManager = SessionManager.create(
    repository.root,
    sessionDirectory,
  );
  /**
   Real session that owns the extension lifecycle and the Bash tool.
   */
  const {
    session,
    extensionsResult,
  } = await createAgentSession({
    cwd: repository.root,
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
    throw new PiGuardrailVerificationError(
      `Pi reported extension errors: ${JSON.stringify(extensionsResult.errors,)}`,
    );
  }
  if (extensionsResult.extensions
    .length
    !== 1) {
    /**
     Loaded extension count, reported before the session is let go.
     */
    const loadedCount = extensionsResult.extensions
      .length;
    session.dispose();
    throw new PiGuardrailVerificationError(
      `expected one loaded guardrail extension, Pi loaded ${String(loadedCount,)}`,
    );
  }
  return {
    session,
    provider,
  };
}

/**
 A verification run that cannot answer its question.
 */
class PiGuardrailVerificationError extends Error {
  /**
   Name printed with the message.
   */
  override readonly name = 'PiGuardrailVerificationError';
}

//endregion Session construction

export {
  ALLOWED_COMMIT_MESSAGE,
  BASH_TOOL_NAME,
  BLOCKED_CALL_TEXT,
  DENIED_COMMIT_MESSAGE,
  DENIED_PATH_ASSIGNMENT_COMMIT_MESSAGE,
  DENIAL_PREFIX,
  PiGuardrailVerificationError,
  REMEDY_SENTENCE,
  disposeSession,
  openGuardedSession,
};
