/**
 Staging the built CLI's sibling modules and the installed packages it
 imports from node_modules into the recording input folder.

 The container has no host folders mounted, so the staged CLI must carry the
 modules and packages its built entry imports. Sibling `.mjs` modules in the
 build output folder are copied beside the command, and packages reached from
 the built entry's bare imports are copied, with their installed runtime
 dependencies, dereferenced into a self-contained `node_modules` beside the
 command.
 */

import {
  copyFile,
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  declaredPackageDependencyEntries,
} from './declared-package-dependencies.ts';
import { RecordingEnvironmentError, } from './errors.ts';
import {
  copyPackageTree,
  hasPackageManifest,
  installedPackageOrSkip,
  parentDirectoryOrEmpty,
  resolveInstalledPackage,
  SKIPPED_OPTIONAL_PACKAGE,
} from './installed-package-lookup.ts';
import {
  stripModuleComments,
} from './module-text-without-comments.ts';
import { runtimeDependencies, } from './package-manifest-dependencies.ts';

/**
 Pattern matching an import specifier inside generated `.mjs` output.

 Fixed import syntax over the bundled file, scanned once per line; no
 backtracking beyond a quoted string.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed import declaration shape over generated bundle text; linear scan.
const IMPORT_SPECIFIER_PATTERN = /(?:^|[;}\n])\s*(?:import|export)\s*(?:(?:[\w$*{},\s]+)\s*from\s*)?["'](?<specifier>[^"']+)["']/gmu;

/**
 Whether a module specifier names an installed package rather than a
 relative file or a Node built-in.

 @param specifier - import specifier from built output

 @returns whether it is a bare package specifier
 */
function isBareSpecifier(specifier: string,): boolean {
  return (specifier.length > 0)
    && (!specifier.startsWith('.',))
    && (!specifier.startsWith('/',))
    && (!specifier.startsWith('node:',))
    && (!specifier.startsWith('file:',))
    && (!specifier.startsWith('data:',));
}

/**
 Package name part of a bare specifier, including a scope.

 @param specifier - bare import specifier

 @returns package name
 */
function packageNameOf(specifier: string,): string {
  /**
   Path segments of the specifier.
   */
  const parts = specifier.split('/',);
  if (specifier.startsWith('@',))
    return parts.slice(
      0,
      2,
    )
      .join('/',);
  return parts[0] ?? specifier;
}

/**
 Finds the package folder owning a built entry by walking up to its nearest
 package.json.

 @param cliExecutablePath - built CLI file path

 @returns nearest package folder

 @throws RecordingEnvironmentError when no package manifest is found

 @example
 ```ts
 const packageDirectory = await packageDirectoryOf('package/demo/cli/dist/final/node/cli.mjs');
 ```
 */
export async function packageDirectoryOf(cliExecutablePath: string,): Promise<string> {
  /**
   Folder being searched, starting beside the built entry.
   */
  for (
    let current = dirname(resolve(cliExecutablePath,),);
    current !== '';
    current = parentDirectoryOrEmpty(current,)
  ) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each parent depends on the previous folder.
    if (await hasPackageManifest(current,))
      return current;
  }
  throw new RecordingEnvironmentError(
    `cannot find a package.json above built CLI ${cliExecutablePath}`,
  );
}

/**
 Reads the import specifiers of every `.mjs` file in a built output folder.

 @param outputDirectory - folder holding the built CLI and any chunks

 @returns bare package names imported by the built output
 */
async function importedPackageNames(
  outputDirectory: string,
): Promise<readonly string[]> {
  /**
   Directory entries of the built output folder.
   */
  const entries = await readdir(
    outputDirectory,
    { withFileTypes: true, },
  );
  /**
   Unique imported package names in discovery order.
   */
  const names: string[] = [];
  /**
   Set of names already added.
   */
  const seen = new Set<string>();
  for (const entry of entries) {
    if ((!entry.isFile()) || (!entry.name
      .endsWith('.mjs',)))
      continue;
    /**
     Text of one generated module file.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- reads each generated module in discovery order.
    const text = await readFile(
      join(
        outputDirectory,
        entry.name,
      ),
      'utf8',
    );
    /**
     Module text with comments removed before import scanning.
     */
    const uncommented = stripModuleComments(text,);
    for (const match of uncommented.matchAll(IMPORT_SPECIFIER_PATTERN,)) {
      /**
       Captured import specifier.
       */
      const { specifier, } = match.groups ?? {};
      if ((specifier === undefined) || (!isBareSpecifier(specifier,)))
        continue;
      /**
       Package name the specifier imports.
       */
      const name = packageNameOf(specifier,);
      if (seen.has(name))
        continue;
      seen.add(name,);
      names.push(name,);
    }
  }
  return names;
}

/**
 Copies the `.mjs` files in the built output folder, other than the entry
 file itself, beside the staged command so split chunks resolve there.

 @param cliExecutablePath - host path of the built CLI entry

 @param entryDirectory - staged folder that holds the entry
 */
async function stageSiblingModules({
  cliExecutablePath,
  entryDirectory,
}: {
  readonly cliExecutablePath: string;
  readonly entryDirectory: string;
},): Promise<void> {
  /**
   Folder holding the built entry and its split chunks.
   */
  const outputDirectory = dirname(resolve(cliExecutablePath,),);
  /**
   File name of the built entry, which the caller stages under the command name.
   */
  const entryName = basename(resolve(cliExecutablePath,),);
  /**
   Entries of the built output folder.
   */
  const entries = await readdir(
    outputDirectory,
    { withFileTypes: true, },
  );
  for (const entry of entries) {
    if (!entry.isFile())
      continue;
    /**
     Name of this entry in the built output folder.
     */
    const fileName = entry.name;
    if (!fileName.endsWith('.mjs',))
      continue;
    if (fileName === entryName)
      continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- copies each sibling module in discovery order.
    await copyFile(
      join(
        outputDirectory,
        fileName,
      ),
      join(
        entryDirectory,
        fileName,
      ),
    );
  }
}

/**
 Stages the built CLI's sibling modules and the packages it imports, with
 their runtime dependencies, into the staged bin folder so Node resolves
 them inside the recording container without mounting any host folder.

 @param cliExecutablePath - host path of the built CLI entry

 @param binDirectory - staged folder that receives node_modules

 @param entryDirectory - staged folder of the entry, which receives its sibling
   modules; the bin folder unless the entry lies deeper

 @param declaredDependencyDirectory - package folder whose declared runtime
   dependencies are staged too, when a package loads code from its own shipped
   files and those files reach packages the built entry does not import

 @throws RecordingEnvironmentError when an imported package is missing or a
   package the built CLI itself needs resolves to two different installed
   folders

 @example
 ```ts
 await stageCliDependencies({ cliExecutablePath, binDirectory });
 ```
 */
export async function stageCliDependencies({
  cliExecutablePath,
  binDirectory,
  entryDirectory = binDirectory,
  declaredDependencyDirectory,
}: {
  readonly cliExecutablePath: string;
  readonly binDirectory: string;
  readonly entryDirectory?: string;
  readonly declaredDependencyDirectory?: string;
},): Promise<void> {
  await stageSiblingModules({
    cliExecutablePath,
    entryDirectory,
  },);
  /**
   Folder of the built CLI's own package manifest.
   */
  const cliPackageDirectory = await packageDirectoryOf(cliExecutablePath,);
  /**
   Initial package names imported by the built output.
   */
  const initialNames = await importedPackageNames(
    dirname(resolve(cliExecutablePath,),),
  );
  /**
   Package entry waiting to be staged, with the folder of the package that
   needs it when it is a dependency of another staged package.
   */
  type PendingPackage = {
    readonly name: string;
    readonly fromDirectory: string;
    readonly optional: boolean;
    readonly ownerDestination?: string;
  };
  /**
   Package entries imported by the built output.
   */
  const initialEntries: PendingPackage[] = initialNames.map(function initialEntry(name,): PendingPackage {
    return {
      name,
      fromDirectory: cliPackageDirectory,
      optional: false,
    };
  },);
  /**
   Runtime dependencies declared by the package manifest, when requested, even
   when the built entry itself never imports them.
   */
  const declaredEntries = await declaredPackageDependencyEntries(declaredDependencyDirectory,);
  /**
   Package entries waiting to be staged.
   */
  const pending: PendingPackage[] = [
    ...initialEntries,
    ...declaredEntries,
  ];
  /**
   Real installed folder copied to each staged package destination.
   */
  const staged = new Map<string, string>();
  while (pending.length > 0) {
    /**
     Package entry being staged.
     */
    const entry = pending.shift();
    if (entry === undefined)
      continue;
    /* oxlint-disable eslint/no-await-in-loop -- looks up each pending package before its copy. */
    /**
     Real installed folder of this package; a dependency of a staged package
     may be absent from the install tree when an override removed it, and is
     skipped because the staged entry imports it only when it is present.
     */
    const installedDirectory = await installedPackageOrSkip({
      ...entry,
      optional: entry.optional || (entry.ownerDestination !== undefined),
    },);
    /* oxlint-enable eslint/no-await-in-loop */
    if (installedDirectory === SKIPPED_OPTIONAL_PACKAGE)
      continue;
    /**
     Top-level destination where Node resolves the package name first.
     */
    const topLevelDestination = join(
      binDirectory,
      'node_modules',
      ...entry.name
        .split('/',),
    );
    /**
     Installed folder already copied to the top-level destination, when present.
     */
    const topLevelExisting = staged.get(topLevelDestination,);
    /**
     Destination chosen for this copy of the package.
     */
    let destination = topLevelDestination;
    if (topLevelExisting !== undefined) {
      if (topLevelExisting === installedDirectory)
        continue;
      if (entry.ownerDestination === undefined) {
        throw new RecordingEnvironmentError(
          `built CLI needs two installed copies of package "${entry.name}": ${topLevelExisting} and ${installedDirectory}`,
        );
      }
      destination = join(
        entry.ownerDestination,
        'node_modules',
        ...entry.name
          .split('/',),
      );
      /**
       Installed folder already copied to the nested destination, when present.
       */
      const nestedExisting = staged.get(destination,);
      if (nestedExisting === installedDirectory)
        continue;
      if (nestedExisting !== undefined) {
        throw new RecordingEnvironmentError(
          `package "${entry.name}" needs two nested installed copies: ${nestedExisting} and ${installedDirectory}`,
        );
      }
    }
    staged.set(
      destination,
      installedDirectory,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- copies pending packages one at a time.
    await copyPackageTree({
      sourceDirectory: installedDirectory,
      destinationDirectory: destination,
    },);
    /* oxlint-disable eslint/no-await-in-loop -- reads dependencies before queuing them. */
    /**
     Runtime dependencies of the staged package.
     */
    const dependencies = await runtimeDependencies(installedDirectory,);
    /* oxlint-enable eslint/no-await-in-loop */
    for (const dependency of dependencies) {
      pending.push({
        name: dependency.name,
        fromDirectory: installedDirectory,
        optional: dependency.optional,
        ownerDestination: destination,
      },);
    }
  }
}
