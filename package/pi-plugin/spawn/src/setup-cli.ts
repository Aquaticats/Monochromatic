/**
 Spawn-pi PATH check and warning text.
 
 @module
 */

import { execFile, } from 'node:child_process';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';
import { promisify, } from 'node:util';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Module helpers

/**
 Module logger tagged for spawn-pi CLI lookup.
 */
const l = tagged({ tag: 'pi-spawn:setup-cli', },);

/* oxlint-disable typescript/strict-void-return -- node:util.promisify intentionally accepts execFile even though execFile also returns a ChildProcess handle; this wrapper only consumes the promise result. */
/**
 Promise-returning `execFile` used for inert command probing.
 */
const execFileAsync = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

//endregion Module helpers

//region Sentinels

/**
 Sentinel returned when `spawn-pi` is already discoverable on PATH.
 
 @example
 ```typescript
 if (warning === NO_CLI_SETUP_WARNING) return;
 ```
 */
const NO_CLI_SETUP_WARNING: unique symbol = Symbol('spawn-pi/cli-setup-ok',);

//endregion Sentinels

//region Path derivation

/**
 Resolves ancestor directory by walking a fixed number of parent links.
 
 @param startPath - path whose ancestors are inspected.
 
 @param levels - number of `dirname` steps.
 
 @returns ancestor directory path.
 
 @example
 ```typescript
 ancestorDir({ startPath: '/a/b/c', levels: 2 }); // '/a'
 ```
 */
function ancestorDir(
  {
    startPath,
    levels,
  }: {
    readonly startPath: string;
    readonly levels: number;
  },
): string {
  /**
   Path walked one parent link per remaining level.
   */
  let ancestorPath = startPath;
  /**
   Parent links still to walk before {@link ancestorPath} is the answer.
   */
  let levelsRemaining = levels;
  while (levelsRemaining > 0) {
    ancestorPath = dirname(ancestorPath,);
    levelsRemaining -= 1;
  }

  return ancestorPath;
}

/**
 Detects tsdown Node build output path shape.
 
 @param extensionPath - extension module path.
 
 @returns whether path appears under `dist/final/node`.
 
 @example
 ```typescript
 isBuiltExtensionPath('/pkg/dist/final/node/index.mjs');
 ```
 */
function isBuiltExtensionPath(extensionPath: string,): boolean {
  /**
   Directory containing extension module.
   */
  const moduleDir = dirname(extensionPath,);
  /**
   Directory one level above module directory.
   */
  const finalDir = dirname(moduleDir,);
  /**
   Directory two levels above module directory.
   */
  const distDir = dirname(finalDir,);

  return (basename(moduleDir,) === 'node')
    && (basename(finalDir,) === 'final')
    && (basename(distDir,) === 'dist');
}

/**
 Resolves package root from source or built extension path.
 
 @param extensionPath - current extension entry path.
 
 @returns package root path.
 
 @example
 ```typescript
 packageRootFromExtensionPath('/pkg/src/index.ts'); // '/pkg'
 ```
 */
function packageRootFromExtensionPath(extensionPath: string,): string {
  if (isBuiltExtensionPath(extensionPath,)) {
    return resolve(
      ancestorDir(
        {
          startPath: dirname(extensionPath,),
          levels: 3,
        },
      ),
    );
  }

  return resolve(
    dirname(extensionPath,),
    '..',
  );
}

/**
 Resolves source CLI path shipped with package.
 
 @param extensionPath - current extension entry path.
 
 @returns CLI entry path matching extension mode.
 
 @example
 ```typescript
 cliPathFromExtensionPath('/pkg/src/index.ts'); // '/pkg/src/cli.ts'
 cliPathFromExtensionPath('/pkg/dist/final/node/index.mjs'); // '/pkg/dist/final/node/cli.mjs'
 ```
 */
function cliPathFromExtensionPath(extensionPath: string,): string {
  if (isBuiltExtensionPath(extensionPath,)) {
    return join(
      dirname(extensionPath,),
      'cli.mjs',
    );
  }

  return join(
    packageRootFromExtensionPath(extensionPath,),
    'src',
    'cli.ts',
  );
}

//endregion Path derivation

//region CLI setup

/**
 Detects whether `spawn-pi` is already discoverable on PATH.
 
 @param env - environment values used for command lookup.
 
 @returns whether `which spawn-pi` succeeds.
 
 @mutates env - `execFileAsync` may inspect or retain environment storage while launching `which`.
 
 @example
 ```typescript
 if (await cliIsOnPath()) return;
 ```
 */
async function cliIsOnPath(env: NodeJS.ProcessEnv = process.env,): Promise<boolean> {
  try {
    await execFileAsync(
      'which',
      ['spawn-pi',],
      { env: { ...env, }, },
    );
    return true;
  }
  catch (error: unknown) {
    // Non-zero `which` exit means the command is not yet discoverable.
    tagged({
      tag: cliIsOnPath.name,
      l,
    },)
      .debug(`spawn-pi not found on PATH: ${String(error,)}`,);
    return false;
  }
}

/**
 Warns when `spawn-pi` is not discoverable on PATH without changing user files.
 
 @param extensionPath - current extension entry path, named in standalone instructions.
 
 @param env - environment values used for command lookup.
 
 @returns warning text, or {@link NO_CLI_SETUP_WARNING} when the command is on PATH.
 
 @mutates env - `cliIsOnPath` can pass environment storage across native process launch.
 
 @example
 ```typescript
 await autoSetupCli({ extensionPath: '/pkg/dist/final/node/index.mjs' });
 ```
 */
async function autoSetupCli(
  {
    extensionPath,
    env = process.env,
  }: {
    readonly extensionPath: string;
    env?: NodeJS.ProcessEnv;
  },
): Promise<string | typeof NO_CLI_SETUP_WARNING> {
  if (await cliIsOnPath(env,))
    return NO_CLI_SETUP_WARNING;

  /**
   CLI path named by the standalone install instruction.
   */
  const cliSource = cliPathFromExtensionPath(extensionPath,);
  return [
    '[spawn-pi] spawn-pi was not found on PATH.',
    'From the Monochromatic workspace root, add the workspace command directory to PATH:',
    '  export PATH="$PWD/node_modules/.bin:$PATH"',
    `For a standalone install, add a spawn-pi command for ${cliSource} to a directory on PATH.`,
  ].join('\n',);
}

//endregion CLI setup

export {
  autoSetupCli,
  cliIsOnPath,
  cliPathFromExtensionPath,
  isBuiltExtensionPath,
  NO_CLI_SETUP_WARNING,
  packageRootFromExtensionPath,
};
