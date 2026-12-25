/**
 Gives each module the side effects its package declares, however it was first loaded.

 Rolldown creates a module from what its first load knows. A plugin that reaches one with `this.load` before its import
 is resolved, as the declaration plugin does for files that declarations import, gives no word of the package, and the
 module counts as having side effects. Which load comes first differs from build to build, so the same sources built
 other bytes. This asks the resolver about the module's own file and states `false` when that is what it says
 (`doc/troubleshooting/rolldown-with-rolldown-plugin-dts-builds-different-javascript-from-the-same-sources.md`).

 @module
 */

import { isAbsolute, } from 'node:path';

import { isDeclarationFile, } from './bundle-import-resolution.ts';

import type { Plugin, } from 'rolldown';

/**
 Name this plugin carries.
 */
export const SIDE_EFFECTS_AS_THE_PACKAGE_SAYS_PLUGIN_NAME = 'monochromatic:side-effects-as-the-package-says';

/**
 Restate, for each module of a package that declares it has no side effects, that it has none.

 @returns the plugin

 @example
 ```ts
 plugins: [dts({ generator: 'oxc', },), sideEffectsAsThePackageSaysPlugin(),];
 ```
 */
export function sideEffectsAsThePackageSaysPlugin(): Plugin {
  return {
    name: SIDE_EFFECTS_AS_THE_PACKAGE_SAYS_PLUGIN_NAME,
    transform: {
      // After every transform of the code, so what is stated here is the last word on the module.
      order: 'post',
      async handler(
        _code,
        id,
      ): Promise<{ readonly moduleSideEffects?: false; }> {
        // Only a file has a package; a plugin's own virtual module and a declaration have their own say.
        // Nothing stated leaves the module as it is.
        if ((!isAbsolute(id,)) || isDeclarationFile(id,)) return {};
        /**
         What the resolver says of the file: it reads the package's declaration, a list of files included.
         The module is named as its own importer so that no plugin takes the question for an entry.
         */
        const resolved = await this.resolve(
          id,
          id,
          { skipSelf: true, },
        );
        return resolved?.moduleSideEffects === false ? { moduleSideEffects: false, } : {};
      },
    },
  };
}
