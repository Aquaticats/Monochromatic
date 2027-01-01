#!/usr/bin/env node

/**
 CLI tool that spawns steerable child Claude Code sessions in terminal windows.
 
 Launches a child Claude session via `terminal-exec` with a pre-created spawn
 state file. `CLAUDE_SPAWN_ID` is what the child's SessionStart and Stop hooks
 use to fill in session info and report completion, and `CLAUDE_SPAWN_DEPTH`
 carries the spawn generation so the recursion guard can refuse a chain that
 reaches its limit.
 
 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  launchTerminal,
  TerminalLaunchError,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

// TODO: deprecate Optique
import { object, } from '@optique/core/constructs';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { optional, } from '@optique/core/modifiers';
// TODO: deprecate Optique
import {
  argument,
  option,
} from '@optique/core/primitives';
// TODO: deprecate Optique
import { string, } from '@optique/core/valueparser';
// TODO: deprecate Optique
import { runSync, } from '@optique/run';

import {
  spawnsDir,
  type SpawnState,
} from '../handler/claude-spawn/paths.ts';
import {
  findCallingSession,
  SESSION_NOT_FOUND,
} from '../handler/claude-spawn/session-finder.ts';
import {
  SPAWN_DEPTH_ENV,
  spawnChainDecision,
} from '../handler/claude-spawn/spawn-recursion-guard.ts';
import { splitWhitespace, } from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

/**
 Marker the claude-spawn plugin's CLI shim imports so a bundler keeps this
 module's top-level program instead of treating the import as side-effect-free.
 */
const SPAWN_CLAUDE_CLI_MODULE: string = 'spawn-claude';

/**
 TODO: deprecate Optique
 Optique parser for the spawn-claude CLI.
 
 @example
 ```
 spawn-claude "implement feature X"
 spawn-claude --cwd /some/path "fix the bug"
 spawn-claude --extra-arguments "--model sonnet" "refactor module Y"
 ```
 */
const parser = object({
  cwd: optional(option(
    '--cwd',
    string({ metavar: 'DIR', },),
    {
      description:
        message`Working directory for the child session. Defaults to current directory.`,
    },
  ),),
  extraArguments: optional(option(
    '--extra-arguments',
    string({ metavar: 'ARGS', },),
    {
      description:
        message`Additional CLI arguments passed directly to the claude command (e.g. "--model sonnet --allowedTools Edit,Bash").`,
    },
  ),),
  prompt: argument(
    string({ metavar: 'PROMPT', },),
    {
      description: message`Initial prompt for the spawned Claude session.`,
    },
  ),
},);

/**
 TODO: deprecate Optique
 Parsed CLI arguments from the spawn-claude command invocation.
 */
const args = runSync(
  parser,
  {
    programName: 'spawn-claude',
    help: 'option',
    brief:
      message`Spawn a steerable child Claude Code session in a visible terminal instance.`,
  },
);

/**
 Launcher binary the child session is started through.
 */
const LAUNCHER = 'terminal-exec' as const;

/**
 Thrown when the calling Claude session cannot be found, so no child session
 can be tied to a parent.
 */
class SessionNotFoundError extends Error {
  /**
   @param detail - what the person must check before trying again
   */
  constructor(detail: string,) {
    super(detail,);
    this.name = 'SessionNotFoundError';
  }
}

/**
 Resolved session identity of the calling Claude instance.
 */
const identity = await findCallingSession();

if (identity === SESSION_NOT_FOUND)
  throw new SessionNotFoundError(
    'Could not find calling Claude session. Ensure the claude-spawn plugin hooks are active and SessionStart has fired.',
  );

/**
 Working directory for the child session, defaulting to the current directory.
 */
const workingDirectory = args.cwd
  ?? process
    .cwd();

/**
 Extra args split on whitespace, filtering empty strings.
 */
const additionalArguments = splitWhitespace(args.extraArguments
  ?? '',);

/**
 Launches the child session in a terminal window and reports its identifier.
 
 The spawn state file is written before the launcher runs, because the child's
 SessionStart hook claims it. A launcher that never starts would leave that
 record at status `running` for every hook event to re-read, so a launch failure
 removes it.
 
 @param childDepth - spawn generation the child occupies, handed to it through {@link SPAWN_DEPTH_ENV}
 
 @param cwd - working directory for the child session
 
 @param extraArgs - additional arguments for the child's `claude` command
 
 @param parentSessionId - session identifier of the parent this child reports to
 
 @param prompt - initial prompt for the child session
 */
async function launchChildSession({
  childDepth,
  cwd,
  extraArgs,
  parentSessionId,
  prompt,
}: {
  readonly childDepth: number;
  readonly cwd: string;
  readonly extraArgs: readonly string[];
  readonly parentSessionId: string;
  readonly prompt: string;
},): Promise<void> {
  /**
   Unique identifier for this spawn, used to coordinate state between parent and child.
   */
  const spawnId = randomUUID();

  /**
   Pre-create the spawn state file before launching the child.
   
   `sessionId` starts empty; the first SessionStart that sees it empty
   claims ownership. Subsequent sessions with stale `CLAUDE_SPAWN_ID`
   env vars see a non-empty `sessionId` and skip registration.
   */
  const initialState: SpawnState = {
    spawnId,
    sessionId: '',
    transcriptPath: '',
    parentSessionId,
    status: 'running',
    lastMessage: '',
  };

  try {
    await launchTerminal({
      product: 'claude',
      command: LAUNCHER,
      args: [
        '--',
        'claude',
        ...extraArgs,
        prompt,
      ],
      cwd,
      env: {
        ...process.env,
        [SPAWN_DEPTH_ENV]: String(childDepth,),
        CLAUDE_SPAWN_ID: spawnId,
      },
      pending: {
        directory: spawnsDir(),
        record: initialState,
      },
    },);
  } catch (error) {
    if (!(error instanceof TerminalLaunchError)) throw error;
    process.stderr
      .write(`${error.message}\n`,);
    process.exitCode = 1;
    return;
  }
  console.log(JSON.stringify({ spawnId, },),);
}

/**
 Recursion guard decision for this attempt: a child generation, or the refusal to print.
 */
const chain = spawnChainDecision(process.env,);

if ('diagnostic' in chain) {
  process.stderr
    .write(`${chain.diagnostic}\n`,);
  process.exitCode = 1;
}
else {
  await launchChildSession({
    childDepth: chain.childDepth,
    cwd: workingDirectory,
    extraArgs: additionalArguments,
    parentSessionId: identity.sessionId,
    prompt: args.prompt,
  },);
}

export { SPAWN_CLAUDE_CLI_MODULE, };
