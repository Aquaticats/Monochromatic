/**
 Build a transient scope around one argument vector. No shell parses the
 launcher arguments. The Rust monitor starts the actual executable only
 after both ends have agreed on the observed group and nonce.
 */

import type { ChildProcess, } from 'node:child_process';
import { join, } from 'node:path';

import { ResourceSetupError, } from './cgroup.ts';
import {
  launchToken,
  type Profile,
  PROFILES,
  properties,
  scopeName,
  sessionSlice,
} from './profiles.ts';
import {
  isToken,
  matchesSessionGroup,
  NONCE_VARIABLE,
  type Session,
  SESSION_VARIABLE,
} from './session-owner.ts';

//region Launch arguments

/**
 A caller supplies an executable and arguments, never a resource budget.
 For streamed commands both output channels use the same sink as Pi's Bash tool.
 */
export type Invocation = {
  readonly session: Session;
  readonly profile: Profile;
  readonly monitor: string;
  readonly executable: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly attach?: (child: ChildProcess,) => void;
  readonly onData?: (chunk: Buffer,) => void;
  readonly signal?: AbortSignal;
};

/**
 The controller knows the expected socket message before it spawns anything.
 */
export type ScopeLaunch = {
  readonly invocation: Invocation;
  readonly unit: string;
  readonly group: string;
  readonly nonce: string;
  readonly endpoint: string;
  readonly args: readonly string[];
  readonly env: Readonly<NodeJS.ProcessEnv>;
};

/**
 Build one distinct launch for each call, preserving input bytes in argv.

 @param invocation - selected executable and inherited session

 @returns one transient unit and its private handshake endpoint

 @throws ResourceSetupError if the supplied session cannot own this scope

 @example
 ```ts
 const launch = buildScope(command);
 ```
 */
export function buildScope(invocation: Invocation,): ScopeLaunch {
  /**
   Where the host and the two kinds of child scope belong.
   */
  const {
    session,
    profile,
  } = invocation;
  if ((!isToken(session.nonce,)) || (!matchesSessionGroup({
    id: session.id,
    group: session.group,
  },)))
    throw new ResourceSetupError('The Pi session identity cannot own a new scope.',);
  /**
   This id belongs to the single launch, including the session's host process.
   */
  const nonce = launchToken();
  /**
   The name of the expected leaf is independent of the command text.
   */
  const unit = scopeName({
    session: session.id,
    profile,
    nonce,
  },);
  /**
   Runtime root is private to this user. Socket names are never reused.
   */
  const endpoint = join(
    session.root,
    `${nonce}.sock`,
  );
  /**
   The host inherits limits from its parent. Commands and processes have stricter limits.
   */
  const limits = (profile === 'session') ? [] : properties(profile,);
  /**
   prlimit sets both the soft and hard descriptor ceilings before user work.
   */
  const { nofile, } = PROFILES[profile];
  /**
   Cgroup expected in the monitor's own /proc/self/cgroup.
   */
  const group = `${session.group}/${unit}`;
  return {
    invocation,
    nonce,
    unit,
    group,
    endpoint,
    env: {
      ...invocation.env,
      [SESSION_VARIABLE]: session.id,
      [NONCE_VARIABLE]: session.nonce,
    },
    args: [
      '--user',
      '--scope',
      '--collect',
      '--quiet',
      '--same-dir',
      '--expand-environment=no',
      `--slice=${sessionSlice(session.id,)}`,
      `--unit=${unit}`,
      ...limits.map(function property(setting,) {
        return `--property=${setting}`;
      },),
      '--',
      'prlimit',
      `--nofile=${nofile}:${nofile}`,
      '--',
      invocation.monitor,
      endpoint,
      nonce,
      profile,
      group,
      invocation.cwd,
      invocation.executable,
      ...invocation.args,
    ],
  };
}

//endregion Launch arguments
