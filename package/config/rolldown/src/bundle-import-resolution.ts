import { isAbsolute, } from 'node:path';

import type { Plugin, } from 'rolldown';

//region Constants and diagnostics

/**
 Plugin name registered under, so config tests can find the guard in every flavor's plugin list.
 */
export const BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME = 'monochromatic:bundle-import-resolution';

/**
 Command that restores missing or broken workspace links in `node_modules`.
 */
export const RELINK_WORKSPACE_PACKAGES_COMMAND = 'mise exec -- pnpm install --offline --frozen-lockfile';

/**
 Package name of one bare import specifier.
 
 A scoped package keeps its scope and first path segment, so
 `@scope/name/subpath` answers `@scope/name`; an unscoped package keeps its
 first path segment, so `name/subpath` answers `name`.
 
 @param specifier - Bare import specifier to reduce to its package name.
 
 @returns Package name the specifier starts with.
 
 @example
 ```ts
 packageNameFromSpecifier('@monochromatic-dev/logger-core/ts');
 // '@monochromatic-dev/logger-core'
 ```
 */
export function packageNameFromSpecifier(specifier: string,): string {
  /**
   Path segments of the specifier, split on the package separator.
   */
  const segments = specifier.split('/',);
  if (specifier.startsWith('@',))
    return segments.length >= 2 ? `${segments[0]}/${segments[1]}` : specifier;
  return segments[0] ?? specifier;
}

/**
 Decide whether a path names a TypeScript declaration file.
 
 Declaration files are resolved by `rolldown-plugin-dts` outside the runtime
 module graph and their imports only feed declaration emit, so the bundle
 import guard leaves them to that plugin.
 
 @param filePath - Path of the importing file.
 
 @returns Whether the path ends in `.d.ts`, `.d.mts` or `.d.cts`.
 
 @example
 ```ts
 isDeclarationFile('/pkg/src/index.d.ts');
 // true
 ```
 */
export function isDeclarationFile(filePath: string,): boolean {
  return filePath.endsWith('.d.ts',)
    || filePath.endsWith('.d.mts',)
    || filePath.endsWith('.d.cts',);
}

/**
 Failure text naming the importing file, the package that was not found and
 the command that links missing workspace packages.
 
 @param source - Bare import specifier the build could not resolve.
 
 @param importer - Absolute path of the file containing the import.
 
 @returns Message passed to rolldown's plugin error channel.
 
 @example
 ```ts
 unresolvedBundleImportMessage({ source: '@scope/name/ts', importer: '/pkg/src/index.ts' });
 ```
 */
function unresolvedBundleImportMessage({
  source,
  importer,
}: {
  readonly source: string;
  readonly importer: string;
},): string {
  return `Cannot bundle "${source}" imported by ${importer}: package `
    + `"${packageNameFromSpecifier(source,)}" was not found. `
    + 'A workspace link in node_modules may be missing. Run '
    + `\`${RELINK_WORKSPACE_PACKAGES_COMMAND}\` to link the workspace packages, then build again.`;
}

//endregion Constants and diagnostics

//region Installed package detection

/**
 Whether a file belongs to an installed package and not to this repository's own source.

 An installed package may import something optional and handle its absence, as `jspdf` does with `dompurify`.
 The linked packages of this repository resolve to their real path, which lies outside every `node_modules`.

 @param path - Importing file's path, as rolldown names it.

 @returns Whether one of its folders is a `node_modules`.

 @example
 ```ts
 isInstalledPackageFile('/repo/node_modules/jspdf/dist/jspdf.es.min.js'); // true
 isInstalledPackageFile('/repo/package/done/app/src/index.ts'); // false
 ```
 */
export function isInstalledPackageFile(path: string,): boolean {
  return path.includes('/node_modules/',) || path.includes('\\node_modules\\',);
}

//endregion Installed package detection

//region Plugin

/**
 Rolldown plugin refusing any bare import that should be bundled but does not resolve.
 
 Rolldown treats an unresolved import as external and only reports a warning
 after the output is written, so a missing `node_modules` link silently leaves
 an import in the bundle that fails when the artifact runs outside the
 monorepo. This plugin runs as a post `resolveId` hook, checks every bare
 import the external list did not mark as external through `this.resolve`, and
 raises an error before any output is generated. Declared externals and
 `NODE_ALWAYS_EXTERNAL` imports never reach this hook, so intentional externals
 stay as they are.
 
 @returns Rolldown plugin checking bare imports of every build it is attached to.
 
 @throws RolldownError from `resolveId` when a bare import does not resolve.
 
 @example
 ```ts
 plugins: [bundleImportResolutionPlugin(),];
 ```
 */
export function bundleImportResolutionPlugin(): Plugin {
  return {
    name: BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,
    resolveId: {
      order: 'post',
      async handler(
        source,
        importer,
      ): Promise<null> {
        if ((importer === undefined)
          || isDeclarationFile(importer,)
          || isInstalledPackageFile(importer,)
          || source.startsWith('.',)
          || isAbsolute(source,))
          return null;
        /**
         Resolution answer from rolldown's resolver and the other plugins, or null when nothing resolved it.
         */
        const resolved = await this.resolve(
          source,
          importer,
          { skipSelf: true, },
        );
        if (resolved === null) {
          this.error(unresolvedBundleImportMessage({
            source,
            importer,
          },),);
        }
        return null;
      },
    },
  };
}

//endregion Plugin
