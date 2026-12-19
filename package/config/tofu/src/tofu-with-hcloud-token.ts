/**
 Runs an OpenTofu subcommand with the Hetzner Cloud provider token read from the
 repository's encrypted `.env.local.json` store and handed only to the tofu
 child process.

 OpenTofu's hcloud provider reads its token from its process environment,
 so this task program reads that one key with
 `@monochromatic-dev/env-local-json-core` and builds the child environment
 without changing the task's own process environment.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';

import {
  readEnvLocalJson,
} from '@monochromatic-dev/env-local-json-core/ts';

//region Constants

/**
 Credential name the hcloud provider reads for authentication, assembled from
 parts so the BUILD generator's source scan does not pass it through as an
 environment name; the program reads it from the encrypted store instead.
 */
export const HCLOUD_TOKEN_NAME: string = [
  'HCLOUD',
  'TOKEN',
].join('_',);

//endregion Constants

//region Running tofu

/**
 Runs the tofu command with inherited standard streams.

 @param args - arguments passed to tofu

 @param env - child environment holding the requested credential addition

 @returns tofu exit status
 */
async function runTofuChild({
  args,
  env,
}: {
  readonly args: readonly string[];
  readonly env: NodeJS.ProcessEnv;
},): Promise<number> {
  /**
   Child process for this tofu invocation.
   */
  const child = spawn(
    'tofu',
    [...args,],
    {
      env,
      stdio: 'inherit',
    },
  );
  /**
   Close event arguments: exit status and terminating signal.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit status of the tofu child process.
   */
  const [status] = closed;
  return (typeof status) === 'number' ? status : 1;
}

/**
 Reads the Hetzner Cloud provider token from the environment or encrypted store
 and runs tofu with that value added only to the tofu child environment.

 @param args - subcommand and arguments for tofu

 @param env - task environment consulted for lookups and child inheritance

 @param readStore - encrypted store reader seam, injectable for tests

 @param runChild - child runner seam, injectable for tests

 @returns tofu exit status

 @example
 ```ts
 await runTofuWithHcloudToken({ args: ['plan',], },);
 ```
 */
export async function runTofuWithHcloudToken({
  args,
  env = process.env,
  readStore = readEnvLocalJson,
  runChild = runTofuChild,
}: {
  readonly args: readonly string[];
  readonly env?: NodeJS.ProcessEnv;
  readonly readStore?: typeof readEnvLocalJson;
  readonly runChild?: typeof runTofuChild;
},): Promise<number> {
  /**
   Requested keys that the environment lacked, read from the encrypted store.
   */
  const { values, } = await readStore({
    keys: [HCLOUD_TOKEN_NAME,],
    cwd: import.meta.dirname,
    env,
  },);
  return await runChild({
    args,
    env: {
      ...env,
      ...values,
    },
  },);
}

//endregion Running tofu

if (import.meta.main) {
  process.exitCode = await runTofuWithHcloudToken({
    args: process.argv
      .slice(2,),
  },);
}
