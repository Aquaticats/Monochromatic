/**
 The absent sentinel and captured-output runner for git and gh commands.
 
 @module
 */

import spawn, { type Result, } from 'nano-spawn';

import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';

/**
 Sentinel marking a git or GitHub probe that produced no value: no GitHub
 remote, no commit date from the API, or no local commit history. A real,
 unique symbol rather than the empty string, so an absent value can never be
 confused with a genuine (if implausible) empty date or slug.
 */
export const ABSENT: unique symbol = Symbol('git dates probe returned nothing',);

/**
 Result of running a git (or gh) command with stdout captured as UTF-8.
 */
export type CommandResult = Pick<Result, 'stdout' | 'stderr'>;

/**
 Executes a command, returning captured stdout and stderr strings.
 
 Wraps `nano-spawn` so callers see a narrow return type containing only
 the stream fields they consume.
 
 @param cmd - executable name or absolute path
 
 @param args - argument vector passed without shell interpretation
 
 @returns captured stdout and stderr as strings
 
 @throws when the command exits with a non-zero status
 
 @example
 ```ts
 const { stdout } = await runCapture({ cmd: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runCapture(
  {
    cmd,
    args,
    cwd,
  }: {
    readonly cmd: string;
    readonly args: readonly string[];
    readonly cwd?: string;
  },
): Promise<CommandResult> {
  /**
   Destructured spawn result; only stdout and stderr are forwarded to the caller.
   */
  const {
    stdout,
    stderr,
  } = await spawn(
    cmd,
    args,
    { cwd, },
  );
  return {
    stdout,
    stderr,
  };
}

/**
 Runs git with the cwd pinned to the repository root, or to `repoDir`.
 
 `repoDir` exists so a test can ask about a throwaway repository: the build
 always lets the cached root lookup decide.
 
 @param args - git subcommand and arguments
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns captured stdout and stderr
 
 @example
 ```ts
 const { stdout } = await runGit({ args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runGit(
  {
    args,
    repoDir,
  }: {
    readonly args: readonly string[];
    readonly repoDir?: string;
  },
): Promise<CommandResult> {
  /**
   Directory git runs in: the caller's, or the cached repository root.
   */
  const cwd = repoDir
    ?? await findRootCached({ marker: MISE_MONOREPO, },);
  return runCapture({
    cmd: 'git',
    args,
    cwd,
  },);
}
