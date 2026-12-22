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
  cp,
  mkdir,
  readFile,
  readdir,
  realpath,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import { RecordingEnvironmentError, } from './errors.ts';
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
 Parent directory of a folder, or empty text at the filesystem root.

 @param directory - folder being walked

 @returns parent path, or empty text at the root
 */
function parentDirectoryOrEmpty(directory: string,): string {
  /**
   Parent folder one level above.
   */
  const parent = dirname(directory,);
  return parent === directory ? '' : parent;
}

/**
 Checks whether a package manifest exists in a folder.

 @param directory - candidate package directory

 @returns whether it holds a package.json
 */
async function hasPackageManifest(directory: string,): Promise<boolean> {
  try {
    await readFile(
      join(
        directory,
        'package.json',
      ),
      'utf8',
    );
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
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
 Resolves an installed package folder using Node's `node_modules` lookup
 order, dereferencing pnpm's link into the package directory.

 @param name - package name

 @param fromDirectory - folder whose `node_modules` and ancestors are searched

 @returns real path of the installed package folder

 @throws RecordingEnvironmentError when the package is not installed

 @example
 ```ts
 await resolveInstalledPackage({ name: 'yaml', fromDirectory: '/repo/package/demo' });
 ```
 */
export async function resolveInstalledPackage({
  name,
  fromDirectory,
}: {
  readonly name: string;
  readonly fromDirectory: string;
},): Promise<string> {
  /**
   Folder being searched and each of its ancestors.
   */
  for (
    let current = resolve(fromDirectory,);
    current !== '';
    current = parentDirectoryOrEmpty(current,)
  ) {
    /**
     Candidate package folder under this ancestor's node_modules.
     */
    const candidate = join(
      current,
      'node_modules',
      ...name.split('/',),
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- each parent depends on the previous folder.
    if (await hasPackageManifest(candidate,)) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- resolves the matching package.
      return await realpath(candidate,);
    }
  }
  throw new RecordingEnvironmentError(
    `built CLI imports package "${name}", which is not installed from ${fromDirectory}`,
  );
}

/**
 Reads the bare package names imported by one module's text.

 @param text - module source text

 @returns unique bare package names in discovery order

 @example
 ```ts
 barePackageNamesInModuleText('import { parse } from "yaml";'); // ['yaml']
 ```
 */
export function barePackageNamesInModuleText(text: string,): readonly string[] {
  /**
   Unique imported package names in discovery order.
   */
  const names: string[] = [];
  /**
   Set of names already added.
   */
  const seen = new Set<string>();
  for (const match of text.matchAll(IMPORT_SPECIFIER_PATTERN,)) {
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
  return names;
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
    for (const name of barePackageNamesInModuleText(text,)) {
      if (seen.has(name))
        continue;
      seen.add(name,);
      names.push(name,);
    }
  }
  return names;
}

/**
 Copies one installed package into the staged `node_modules`, without nested
 `node_modules` folders and with symlinks materialized as files.

 @param sourceDirectory - real path of the installed package

 @param destinationDirectory - staged package folder
 */
async function copyPackageTree({
  sourceDirectory,
  destinationDirectory,
}: {
  readonly sourceDirectory: string;
  readonly destinationDirectory: string;
},): Promise<void> {
  await mkdir(
    destinationDirectory,
    { recursive: true, },
  );
  await cp(
    sourceDirectory,
    destinationDirectory,
    {
      recursive: true,
      dereference: true,
      filter(sourcePath,) {
        /**
         Path of the source entry relative to its package folder.
         */
        const inside = relative(
          sourceDirectory,
          sourcePath,
        );
        return (inside === '')
          || (!inside.split(sep,)
            .includes('node_modules',));
      },
    },
  );
}

/**
 Sentinel returned when an optional dependency is not installed.
 */
const SKIPPED_OPTIONAL_PACKAGE: unique symbol = Symbol('optional package was not installed',);

/**
 Resolves one pending package, skipping an absent optional dependency.

 @param entry - pending package entry

 @returns real installed folder, or {@link SKIPPED_OPTIONAL_PACKAGE}
 */
async function installedPackageOrSkip(entry: {
  readonly name: string;
  readonly fromDirectory: string;
  readonly optional: boolean;
},): Promise<string | typeof SKIPPED_OPTIONAL_PACKAGE> {
  try {
    return await resolveInstalledPackage({
      name: entry.name,
      fromDirectory: entry.fromDirectory,
    },);
  }
  catch (error) {
    if (entry.optional)
      return SKIPPED_OPTIONAL_PACKAGE;
    throw error;
  }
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

 @throws RecordingEnvironmentError when an imported package is missing or a
   package name resolves to two different installed folders

 @example
 ```ts
 await stageCliDependencies({ cliExecutablePath, binDirectory });
 ```
 */
export async function stageCliDependencies({
  cliExecutablePath,
  binDirectory,
  entryDirectory = binDirectory,
}: {
  readonly cliExecutablePath: string;
  readonly binDirectory: string;
  readonly entryDirectory?: string;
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
   Package names waiting to be staged.
   */
  const pending: {
    readonly name: string;
    readonly fromDirectory: string;
    readonly optional: boolean;
  }[] = initialNames.map(function initialEntry(name,): {
    readonly name: string;
    readonly fromDirectory: string;
    readonly optional: boolean;
  } {
    return {
      name,
      fromDirectory: cliPackageDirectory,
      optional: false,
    };
  },);
  /**
   Installed folder chosen for each staged package name.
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
     Real installed folder of this package.
     */
    const installedDirectory = await installedPackageOrSkip(entry,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (installedDirectory === SKIPPED_OPTIONAL_PACKAGE)
      continue;
    /**
     Folder already staged under this package name, when present.
     */
    const existing = staged.get(entry.name,);
    if (existing !== undefined) {
      if (existing !== installedDirectory) {
        throw new RecordingEnvironmentError(
          `built CLI needs two installed copies of package "${entry.name}": ${existing} and ${installedDirectory}`,
        );
      }
      continue;
    }
    staged.set(
      entry.name,
      installedDirectory,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- copies pending packages one at a time.
    await copyPackageTree({
      sourceDirectory: installedDirectory,
      destinationDirectory: join(
        binDirectory,
        'node_modules',
        ...entry.name
          .split('/',),
      ),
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
      },);
    }
  }
}
