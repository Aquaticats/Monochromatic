/**
 Building this package's own built files, the way the package's own `build` task does it.

 The bundler is called directly and not through the package's `build` task, for the reason the plugin refresh calls it directly
 (`./building-every-pi-plugin-that-owes-a-build.ts`): the task runner's nested commands measured 7.6 to 7.7 s a declaring package
 against 0.6 s of rolldown, and every second here is a second a batch's start waits. What the package declares must run before its bundle is run
 first, by the same module, so a package that writes a file its bundle imports is built here as its own build would build it.

 @module
 */

import { join, } from 'node:path';
import type { PiPluginBuiltFile, } from './built-files-of-the-pi-plugins.ts';
import { buildOne, } from './building-every-pi-plugin-that-owes-a-build.ts';
import type { RunCommand, } from './run-command.ts';
import {
  BUILT_ENTRY_NAME,
  DRIVER_PACKAGE_NAME,
  builtFolderIn,
} from './the-drivers-built-files.ts';

/**
 What building this package answered: the fingerprint of its library entry either side of the build, and why the build failed when it
 did.
 */
export type DriverBuildAnswer = {
  /**
   The fingerprint of the built entry before this build, which is empty when no file was there.
   */
  readonly before: string;

  /**
   The fingerprint of the built entry after this build, which is empty when the build left none.
   */
  readonly after: string;

  /**
   Why the build failed, which is empty when it did not.
   */
  readonly reason: string;
};

/**
 Builds this package's built files.

 @param checkoutFolder - the checkout the bundler is run from

 @param driverFolder - the package's folder, which the bundler runs in

 @param run - how a command is run

 @returns what the build answered

 @example
 ```ts
 const answer = await buildTheDriversFiles({ checkoutFolder: '/repo', driverFolder: '/repo/package/pi-shared/subagent-driver', run, });
 ```
 */
export async function buildTheDriversFiles({
  checkoutFolder,
  driverFolder,
  run,
}: {
  readonly checkoutFolder: string;
  readonly driverFolder: string;
  readonly run: RunCommand;
},): Promise<DriverBuildAnswer> {
  /**
   The package as a built-file refresh reads one: its folder below the checkout, the folder it lies in, and the file its build writes.
   */
  const driver: PiPluginBuiltFile = {
    name: DRIVER_PACKAGE_NAME,
    folder: driverFolder,
    builtFile: join(
      builtFolderIn({ driverFolder, },),
      BUILT_ENTRY_NAME,
    ),
  };
  /**
   What the build answered, which carries the fingerprints either side of it and the reason it failed when it did.
   */
  const answer = await buildOne({
    mainCheckout: checkoutFolder,
    plugin: driver,
    run,
  },);
  return {
    before: answer.before,
    after: answer.after,
    reason: answer.reason,
  };
}
