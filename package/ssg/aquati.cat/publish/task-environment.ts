/**
 Adds encrypted-store fill-ins to a publish task's child environment without
 changing the task's own process environment.

 The store is read only for names the environment lacks, with existing values
 keeping precedence, so a credential never sits in the environment every child
 of the task inherits.

 @module
 */

import {
  readEnvLocalJson,
} from '@monochromatic-dev/env-local-json-core/ts';

/**
 Returns one child environment with the requested store values filled in for
 names the task environment lacks.

 @param keys - environment names the child may need

 @param env - task environment consulted first and inherited by the child

 @param readStore - encrypted store reader seam, injectable for tests

 @param cwd - working directory used to discover the repository store

 @returns child environment with missing values added from the store

 @example
 ```ts
 const childEnvironment = await environmentWithStoredValues({ keys: ['FASTLY_API_TOKEN'], env: process.env });
 ```
 */
export async function environmentWithStoredValues({
  keys,
  env,
  readStore = readEnvLocalJson,
  cwd = import.meta.dirname,
}: {
  readonly keys: readonly string[];
  readonly env: NodeJS.ProcessEnv;
  readonly readStore?: typeof readEnvLocalJson;
  readonly cwd?: string;
},): Promise<NodeJS.ProcessEnv> {
  /**
   Values the encrypted store supplies for names the environment lacked.
   */
  const { values, } = await readStore({
    keys: [...keys,],
    cwd,
    env,
  },);
  return {
    ...env,
    ...values,
  };
}
