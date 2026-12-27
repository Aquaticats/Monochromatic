/**
 The backend command that bakes the Hyper-V Linux dev-tools base for the host
 the starting command named.
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { bakeHyperVDevToolsBase, } from './base-image-bake-on-host.ts';
import { HYPER_V_BASE_BAKE_HOST_ENV, } from './base-image-bake-on-host-start.ts';
import { bakeWindowsBaseDevTools, } from './windows-base-dev-tools-bake-entry.ts';
import { HYPER_V_WINDOWS_BASE_BAKE_HOST_ENV, } from './windows-base-dev-tools-start.ts';
import { WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV, } from '../../windows-dev-tools-template-background-bake.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Logs one progress line of the Hyper-V dev-tools base bake.

 @param line - line to log

 @example
 ```ts
 sayBaseBakeLine('baking');
 ```
 */
function sayBaseBakeLine(line: string,): void {
  tagged({
    l,
    tag: bakeHyperVDevToolsBase.name,
  },)
    .info(line,);
}

/**
 Bakes the dev-tools base for the host the starting command named.

 @throws Error when the lock is absent or the host refuses the bake

 @example
 ```ts
 await bakeHyperVDevToolsBaseFromEnvironment();
 ```
 */
export async function bakeHyperVDevToolsBaseFromEnvironment(): Promise<void> {
  /**
   Host alias the starting command named for a Windows dev-tools base bake, when any.
   */
  const windowsHost = (process.env[HYPER_V_WINDOWS_BASE_BAKE_HOST_ENV] ?? '').trim();
  if (windowsHost !== '') {
    /**
     Folder the starting create found holding the lock file, empty when absent.
     */
    const root = (process.env[WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV] ?? '').trim();
    await bakeWindowsBaseDevTools({
      alias: windowsHost,
      onLine: sayBaseBakeLine,
      ...((root === '') ? {} : { root, }),
    },);
    return;
  }
  /**
   Host alias the starting command named, when any.
   */
  const host = (process.env[HYPER_V_BASE_BAKE_HOST_ENV] ?? '').trim();
  await bakeHyperVDevToolsBase({
    ...((host === '') ? {} : { alias: host, }),
    onLine: sayBaseBakeLine,
  },);
}
