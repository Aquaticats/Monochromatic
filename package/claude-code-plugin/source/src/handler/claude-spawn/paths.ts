/**
 File path conventions for spawn result coordination.
 
 Both the spawn-claude CLI and the hook handler use these paths to coordinate
 parent-child session relationships and result forwarding.
 
 Directory layout under `~/.claude/spawn-results/`:
 - `.by-pid/{claude_pid}`: maps Claude process PID to session identity
 - `spawns/{spawnId}.json`: spawn state for each child session
 - `spawns/{spawnId}.reported`: renamed after result injection
 
 Every path resolves from an injected environment, or the runtime home when
 the environment carries no usable HOME, at the moment the caller asks.
 
 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import type { ClaudeChild, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

/**
 Environment lookup object accepted by path helpers.
 */
type Environment = Readonly<NodeJS.ProcessEnv>;

/**
 Resolves the user's home directory from an injected environment or the runtime
 homedir when `HOME` is absent or empty.
 
 @param env - environment values to inspect
 
 @returns home directory for the current user
 
 @example
 ```ts
 userHomeDirectory({ HOME: '~' });
 ```
 */
function userHomeDirectory(env: Environment = process.env,): string {
  /**
   HOME value the environment carries, undefined when unset.
   */
  const home = env.HOME;
  return ((home === undefined) || (home === ''))
    ? homedir()
    : home;
}

/**
 Resolves root directory for all spawn coordination files.
 
 @param env - environment values to inspect
 
 @returns spawn coordination root directory
 
 @example
 ```ts
 spawnResultsDir({ HOME: '~' });
 ```
 */
function spawnResultsDir(env: Environment = process.env,): string {
  return join(
    userHomeDirectory(env,),
    '.claude',
    'spawn-results',
  );
}

/**
 Resolves directory for PID-to-session-identity mapping files.
 
 @param env - environment values to inspect
 
 @returns PID mapping directory path
 
 @example
 ```ts
 byPidDir({ HOME: '~' });
 ```
 */
function byPidDir(env: Environment = process.env,): string {
  return join(
    spawnResultsDir(env,),
    '.by-pid',
  );
}

/**
 Resolves directory for spawn state files.
 
 @param env - environment values to inspect
 
 @returns spawn state directory path
 
 @example
 ```ts
 spawnsDir({ HOME: '~' });
 ```
 */
function spawnsDir(env: Environment = process.env,): string {
  return join(
    spawnResultsDir(env,),
    'spawns',
  );
}

/**
 JSON structure for PID-to-session mapping files in `.by-pid/`.
 */
type PidMapping = {
  /**
   Claude Code session identifier from hook event data.
   */
  readonly sessionId: string;
  /**
   Absolute path to the session transcript JSONL file.
   */
  readonly transcriptPath: string;
};

/**
 JSON structure for spawn state files in `spawns/`, matching the shared
 Claude child record so the CLI and hooks read and write one schema.
 */
type SpawnState = ClaudeChild;

export {
  byPidDir,
  spawnResultsDir,
  spawnsDir,
  userHomeDirectory,
};

export type {
  Environment,
  PidMapping,
  SpawnState,
};

export type { ClaudeChild, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';
