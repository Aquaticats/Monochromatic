/**
 The first step of `.github/actions/pants-setup`: which Node and pnpm versions the job installs.

 @module
 */

import {
  appendToRunnerFile,
  failWith,
  readJsonFile,
  requiredEnvironment,
  say,
} from './github-actions-step-support.ts';
import {
  exactVersion,
  LOCK_PATH,
  lockText,
  registryVersion,
} from './pants-setup-values.ts';

/**
 One version to install: the input's value, or the lock's when the input is empty.

 @param input - Value of the action input, empty to take the pin

 @param tool - Name of the tool's row in the lock

 @param name - How the tool is written in a message

 @returns The version, which is not checked for its spelling yet

 @throws {@link StepExitError} With status 1 when neither gives a version, or with `jq`'s status for an unreadable lock

 @example
 ```ts
 const version = await chosenVersion({ input: '', tool: 'node', name: 'Node', },);
 ```
 */
async function chosenVersion(
  {
    input,
    tool,
    name,
  }: {
    readonly input: string;
    readonly tool: string;
    readonly name: string;
  },
): Promise<string> {
  if (input !== '')
    return input;
  /**
   The pinned version.
   */
  const pinned = lockText({
    lock: await readJsonFile(LOCK_PATH,),
    keys: [
      'tools',
      tool,
      'version',
    ],
  },);
  if (pinned === '')
    failWith({
      message: `::error::pants-setup: no ${name} version to install. The ${tool}-version input is empty and ${LOCK_PATH} records no .tools.${tool}.version; run 'chromapm update', or pass the input.`,
      status: 1,
    },);
  return pinned;
}

/**
 Writes the `node-version` and `pnpm-version` outputs the later steps read.

 Reads `NODE_VERSION_INPUT` and `PNPM_VERSION_INPUT`, each empty to take the version `chromapm.lock.json` records.

 @throws {@link StepExitError} With status 1 when a version is missing or misspelled

 @example
 ```ts
 await resolveVersions();
 ```
 */
export async function resolveVersions(): Promise<void> {
  /**
   Node version of this job.
   */
  const node = exactVersion({
    version: await chosenVersion({
      input: requiredEnvironment('NODE_VERSION_INPUT',),
      tool: 'node',
      name: 'Node',
    },),
    what: 'the Node version',
  },);
  /**
   pnpm version of this job.
   */
  const pnpm = registryVersion(await chosenVersion({
    input: requiredEnvironment('PNPM_VERSION_INPUT',),
    tool: 'pnpm',
    name: 'pnpm',
  },),);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `node-version=${node}\npnpm-version=${pnpm}\n`,
  },);
  say(`pants-setup: node ${node}, pnpm ${pnpm}`,);
}
