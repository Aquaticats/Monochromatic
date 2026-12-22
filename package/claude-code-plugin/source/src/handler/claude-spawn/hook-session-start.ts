/**
 SessionStart hook handler for the claude-spawn plugin.
 
 Handles PID-to-session mapping, child spawn ownership claims, and pointing
 out a missing `spawn-claude` command on PATH.
 
 @module
 */

import type { SessionStartOutput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { constants, } from 'node:fs';
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { errorCodeIn, } from '@monochromatic-dev/type-guard-core/ts';

import {
  BY_PID_DIR,
  type PidMapping,
  parseSpawnState,
  SPAWNS_DIR,
  type SpawnState,
} from './paths.ts';

/**
 Sentinel returned by {@link autoSetupCli} when `spawn-claude` is already on PATH,
 so there is no warning to surface.
 
 A unique symbol rather than `null`: the caller narrows on identity
 (`=== NO_WARNING`), keeping the warning text free of a nullish union.
 */
const NO_WARNING: unique symbol = Symbol('claude-spawn/cli-setup-ok',);

/**
 Module logger for this hook.
 */
const loggerForSessionStart = tagged({ tag: 'claude-spawn-session-start', },);

/**
 Handles the SessionStart hook event.
 
 Writes PID-to-session mapping, claims spawn ownership for genuine child
 sessions, and warns when the `spawn-claude` CLI is absent from PATH via
 {@link autoSetupCli}.
 
 @param sessionId - Claude Code session identifier from hook event
 
 @param transcriptPath - absolute path to session transcript file
 
 @param hookDir - value of `import.meta.dirname` from compiled hook entry point,
   used to locate the plugin CLI bundle named in the warning
 
 @returns SessionStart output object; a missing-command warning is carried in `systemMessage` so the user sees it
 
 @example
 ```ts
 const output = handleSessionStart({
   sessionId: event.session_id,
   transcriptPath: event.transcript_path,
   hookDir: import.meta.dirname,
 });
 process.stdout.write(output);
 ```
 */
async function handleSessionStart({
  sessionId,
  transcriptPath,
  hookDir,
}: {
  readonly sessionId: string;
  readonly transcriptPath: string;
  readonly hookDir: string;
},): Promise<SessionStartOutput> {
  await mkdir(
    BY_PID_DIR,
    { recursive: true, },
  );

  /**
   Maps this Claude process's PID to the session identity for CLI coordination.
   */
  const mapping: PidMapping = {
    sessionId,
    transcriptPath,
  };

  await writeFile(
    join(
      BY_PID_DIR,
      String(process.ppid,),
    ),
    JSON.stringify(mapping,),
  );

  /**
   Claim ownership of the spawn file if this is a genuine child session.
   
   The CLI pre-creates `{spawnId}.json` with `sessionId: ""`. The first
   SessionStart that sees an empty `sessionId` fills it in. Sessions with
   stale `CLAUDE_SPAWN_ID` env vars (inherited from the terminal after a
   previous child exited) see a non-empty `sessionId` and skip.
   */
  const spawnId = process.env
    .CLAUDE_SPAWN_ID;

  if (spawnId !== undefined) {
    /**
     Path to the spawn-state JSON pre-created by the CLI for this child.
     */
    const jsonPath = join(
      SPAWNS_DIR,
      `${spawnId}.json`,
    );

    try {
      /**
       Existing spawn-state text on disk; parsed below before deciding to claim.
       */
      const raw = await readFile(
        jsonPath,
        'utf8',
      );
      /**
       Parsed spawn state; an empty `sessionId` field signals an unclaimed slot.
       */
      const state = parseSpawnState(raw,);

      if (state.sessionId
        === '') {
        /**
         Genuine child: claim ownership by filling in session identity.
         */
        const updated: SpawnState = {
          ...state,
          sessionId,
          transcriptPath,
        };
        await writeFile(
          jsonPath,
          JSON.stringify(updated,),
        );
      }
    }
    catch (error: unknown) {
      // A missing record is ordinary (a stale `CLAUDE_SPAWN_ID`, or a file
      // another hook already consumed); anything else means the claim never
      // happened and is worth a log line at the default level.
      tagged({
        tag: handleSessionStart.name,
        l: loggerForSessionStart,
      },)
        .debug(`spawn state not claimed: ${String(error,)}`,);
    }
  }

  /**
   Warning text when `spawn-claude` is absent from PATH, or {@link NO_WARNING} when it is present.
   */
  const cliWarning = await autoSetupCli(hookDir,);
  if (cliWarning !== NO_WARNING)
    return { systemMessage: cliWarning, };

  return {};
}

/**
 Error codes that answer "nothing here can be executed".

 `ENOENT` and `ENOTDIR` say no entry stands at the path, and `EACCES` says the
 entry exists but this process may not execute or search it. Both are answers
 about the path itself, so the caller may go on looking elsewhere.
 */
const NOT_EXECUTABLE_ERROR_CODES: ReadonlySet<string> = new Set([
  'EACCES',
  'ENOENT',
  'ENOTDIR',
],);

/**
 Tests whether a path points to an executable file.
 
 A failure that says nothing about the path itself, such as an I/O error,
 reaches the caller: claiming "not installed" from it would warn about a
 command nobody established as missing.
 
 @param path - candidate executable path
 
 @returns true when the process can execute the path
 
 @throws The probe's own failure when executability cannot be decided
 
 @example
 ```ts
 if (await isExecutablePath(join(dir, 'spawn-claude'))) skipSetup();
 ```
 */
export async function isExecutablePath(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      constants.X_OK,
    );
    return true;
  }
  catch (error) {
    loggerForSessionStart.debug(`executability probe of ${path} failed: ${String(error,)}`,);
    if (errorCodeIn({
      error,
      codes: NOT_EXECUTABLE_ERROR_CODES,
    },))
      return false;
    throw error;
  }
}

/**
 Detects whether `spawn-claude` is already discoverable on PATH.
 
 @returns true when an executable `spawn-claude` exists in any PATH directory
 
 @example
 ```ts
 if (await cliIsOnPath()) skipWarning();
 ```
 */
async function cliIsOnPath(): Promise<boolean> {
  /**
   PATH entries searched for the spawn-claude executable.
   */
  const pathDirs = (process.env
    .PATH
    ?? '').split(':',);
  /**
   Executable checks for every PATH entry.
   */
  const checks = await Promise.all(
    pathDirs.map(function checkDir(dir,): Promise<boolean> {
      return isExecutablePath(join(
        dir,
        'spawn-claude',
      ),);
    },),
  );
  return checks.includes(true,);
}

/**
 Warns when `spawn-claude` is not discoverable on PATH without changing user files.
 
 @param hookDir - directory of the compiled hook entry point, used to locate the
   plugin root and CLI bundle named in standalone instructions
 
 @returns warning text for `systemMessage`, or {@link NO_WARNING} when the command is on PATH
 
 @example
 ```ts
 const warning = autoSetupCli(import.meta.dirname);
 if (warning !== NO_WARNING) console.warn(warning);
 ```
 */
async function autoSetupCli(hookDir: string,): Promise<string | typeof NO_WARNING> {
  if (await cliIsOnPath())
    return NO_WARNING;

  /**
   Resolve plugin root from the compiled hook's location.
   Hook binary: `${PLUGIN_ROOT}/bundle/node/index.mjs`
   CLI binary:  `${PLUGIN_ROOT}/bundle/node/cli.mjs`
   */
  const pluginRoot = resolve(
    hookDir,
    '..',
    '..',
  );
  /**
   Absolute path to the self-contained CLI bundle named in standalone instructions.
   */
  const cliBundle = join(
    pluginRoot,
    'bundle',
    'node',
    'cli.mjs',
  );
  return [
    '[claude-spawn] spawn-claude was not found on PATH.',
    'From the Monochromatic workspace root, add the workspace command directory to PATH:',
    '  export PATH="$PWD/node_modules/.bin:$PATH"',
    `For a standalone install, add a spawn-claude command for ${cliBundle} to a directory on PATH.`,
  ]
    .join('\n',);
}

export {
  handleSessionStart,
};
