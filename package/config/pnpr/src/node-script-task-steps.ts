/**
 Task-run steps that start one Node script without a shell wrapper, so the
 command matches the Pants target for the same mise task.
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  access,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  sep,
} from 'node:path';

//region Types

/**
 Task-run body that runs one command in the given working directory and environment.
 */
export type NodeScriptTaskStep = (context: {
  readonly cwd: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},) => Promise<void>;

//endregion

//region Environment

/**
 Drop `node_modules/.bin` path entries whose `node_modules` directory is absent,
 so the child path matches the task environment without runner-only ancestors.

 @param env - Task environment from the runner

 @returns environment with only existing module bin entries
 */
async function environmentWithExistingModuleBins({ env, }: {
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): Promise<NodeJS.ProcessEnv> {
  /**
   Case-insensitive name of the path variable.
   */
  const pathKey = Object.keys(env,)
    .find(function findPathKey(key: string,) {
      return key.toLowerCase() === 'path';
    },)
    ?? 'PATH';
  /**
   Path entries as the runner gave them.
   */
  const entries = (env[pathKey] ?? '')
    .split(delimiter,);
  /**
   Whether each path entry belongs to a module directory that exists.
   */
  const keep = await Promise.all(entries.map(async function keepEntry(entry: string,) {
    if (!entry.endsWith(`${sep}node_modules${sep}.bin`,)) {
      return true;
    }
    try {
      await access(dirname(entry,),);
      return true;
    }
    catch (error) {
      if (!Error.isError(error)) {
        throw error;
      }
      if (!('code' in error)) {
        throw error;
      }
      if (error.code === 'ENOENT') {
        return false;
      }
      throw error;
    }
  },),);
  return {
    ...env,
    [pathKey]: entries
      .filter(function kept(
        _entry: string,
        index: number,
      ) {
        return keep[index] === true;
      },)
      .join(delimiter,),
  };
}

//endregion

//region Task steps

/**
 Build a task body that runs one package script through the Node command on `PATH`.

 @param script - Package-relative script path

 @param args - Script arguments

 @returns task body with no shell wrapper
 */
function nodeScriptTaskStep({
  script,
  args,
}: {
  readonly script: string;
  readonly args: readonly string[];
},): NodeScriptTaskStep {
  return async function runNodeScript({
    cwd,
    env,
  }: {
    readonly cwd: string;
    readonly env: Readonly<NodeJS.ProcessEnv>;
  },): Promise<void> {
    /**
     Child process running the script.
     */
    const child = spawn(
      'node',
      [
        script,
        ...args,
      ],
      {
        cwd,
        env: await environmentWithExistingModuleBins({ env, },),
        stdio: 'inherit',
      },
    );
    /**
     Exit status and signal once the child closes.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    /**
     Exit status once the child closes.
     */
    const [code,] = closed;
    if (code !== 0) {
      throw new Error(`${script} exited with ${String(code)}`,);
    }
  };
}

/**
 Task body that publishes every missing pnpr version.
 */
export const publishNodeScriptStep: NodeScriptTaskStep = nodeScriptTaskStep({
  script: 'src/publish-missing-versions.ts',
  args: [],
},);

/**
 Task body that builds and packs every missing pnpr version without publishing.
 */
export const publishDryRunNodeScriptStep: NodeScriptTaskStep = nodeScriptTaskStep({
  script: 'src/publish-missing-versions.ts',
  args: ['--dry-run',],
},);

/**
 Task body that builds the local pnpr registry image with podman.
 */
export const buildImageNodeScriptStep: NodeScriptTaskStep = nodeScriptTaskStep({
  script: 'src/build-image.ts',
  args: [],
},);

/**
 Task body that runs the local pnpr registry image with podman.
 */
export const startImageNodeScriptStep: NodeScriptTaskStep = nodeScriptTaskStep({
  script: 'src/start-image.ts',
  args: [],
},);

//endregion
