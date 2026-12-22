/**
 Load the workspace Pi peer from the launcher. The extension and launcher
 expose the same runtime check for verification before changing settings.
 */

import { realpath, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import { FIRST_ARGUMENT, } from './artifacts.ts';
import { ResourceSetupError, } from './cgroup.ts';

//region Peer identity

/**
 Resolve the installed peer and version from the loaded entry point.

 @returns actual ESM path and the version exported by that module

 @example
 ```ts
 const installed = await piIdentity();
 ```
 */
export async function piIdentity(): Promise<{
  readonly path: string;
  readonly version: string
}> {
  /**
   Look up the export Node would run, including pnpm's real path.
   */
  const host = import.meta.resolve('@earendil-works/pi-coding-agent',);
  /**
   Take the release number from the imported module.
   */
  const { VERSION, } = await import('@earendil-works/pi-coding-agent');
  return {
    path: await realpath(fileURLToPath(host,),),
    version: VERSION,
  };
}

//endregion Peer identity

//region Pi entry point

/**
 Narrow the loader's untyped namespace before calling Pi's initializer.

 @param setup - module loaded beside the Pi peer

 @returns whether the installed CLI exposes its setup function
 */
function isCliSetup(setup: unknown,): setup is { readonly setupCli: () => void; } {
  return ((typeof setup) === 'object') && (setup !== null)
    && ('setupCli' in setup)
    && ((typeof setup.setupCli) === 'function');
}

/**
 Load the CLI setup next to the peer's public main. Pi 1.10.0's dist/cli.js
 initializes its HTTP dispatcher and process identity in this order.

 @throws ResourceSetupError if the host's entry points changed

 @example
 ```ts
 await invokePi();
 ```
 */
export async function invokePi(): Promise<void> {
  /**
   The application and the extension resolve the same ESM host peer.
   */
  const host = import.meta.resolve('@earendil-works/pi-coding-agent',);
  /**
   The CLI does this before parsing any argument, including --version.
   */
  const setup: unknown = await import(new URL(
    'cli/setup.js',
    host,
  ).href);
  if (!isCliSetup(setup,))
    throw new ResourceSetupError('The installed Pi does not provide its CLI setup. Rebuild the resource package with the same Pi release.',);
  /**
   Avoid loading a second copy of Pi in a supervising process.
   */
  const { main, } = await import('@earendil-works/pi-coding-agent');
  setup.setupCli();
  await main(process.argv
    .slice(FIRST_ARGUMENT,),);
}

//endregion Pi entry point
