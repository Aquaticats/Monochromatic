/**
 Staging a TypeScript-source CLI entry and its installed packages for the
 recording container.

 Node refuses to strip types for files under `node_modules`, so source
 packages are copied under `bin/.sources`, which sits at the same
 module-resolution ancestor as `bin/node_modules`, and linked from
 `bin/node_modules` by relative symlink.
 */

import {
  chmod,
  cp,
  mkdir,
  symlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  cliEntryPackageImports,
  sourcePackageImports,
} from './cli-source-imports.ts';
import {
  SKIPPED_COPY_FOLDERS,
} from './cli-source-paths.ts';
import {
  packageDirectoryOf,
  resolveInstalledPackage,
} from './cli-dependencies.ts';
import {
  STAGED_COMMAND_MODE,
} from './environment-arguments.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  runtimeDependencies,
} from './package-manifest-dependencies.ts';

//region Constants

/**
 Folder under the staged bin folder that holds source packages outside
 `node_modules`, so Node strips their TypeScript types.
 */
const STAGED_SOURCE_ROOT = '.sources';

/**
 Folder under {@link STAGED_SOURCE_ROOT} holding the CLI's own package copy,
 named with a leading dot so it cannot collide with an npm package name.
 */
const STAGED_CLI_PACKAGE = '.cli';

//endregion Constants

//region Staging

/**
 One package waiting to be copied and linked into the staged input.

 @example
 ```ts
 const entry = { name: 'yaml', fromDirectory: '/workspace/package/cli/tool' };
 ```
 */
type PendingPackage = {
  readonly name: string;
  readonly fromDirectory: string;
  readonly optional: boolean;
};

/**
 Whether a copied source path stays out of a skipped package folder.

 @param packageDirectory - root folder the copy started from

 @param sourcePath - path `cp` currently visits

 @returns whether the path may be copied
 */
function isCopyableSourcePath({
  packageDirectory,
  sourcePath,
}: {
  readonly packageDirectory: string;
  readonly sourcePath: string;
},): boolean {
  /**
   Path of the source entry relative to its package folder.
   */
  const inside = relative(
    packageDirectory,
    sourcePath,
  );
  return (inside === '')
    || (!inside.split(sep,)
      .some(function isSkipped(part,): boolean {
        return SKIPPED_COPY_FOLDERS.has(part,);
      },));
}

/**
 Copies a package tree outside `node_modules`, skipping installed and build
 folders.

 @param packageDirectory - package folder to copy

 @param destination - staged package folder

 @example
 ```ts
 await copySourcePackageTree({ packageDirectory, destination });
 ```
 */
async function copySourcePackageTree({
  packageDirectory,
  destination,
}: {
  readonly packageDirectory: string;
  readonly destination: string;
},): Promise<void> {
  await mkdir(
    destination,
    { recursive: true, },
  );
  await cp(
    packageDirectory,
    destination,
    {
      recursive: true,
      dereference: true,
      filter(sourcePath,) {
        return isCopyableSourcePath({
          packageDirectory,
          sourcePath,
        },);
      },
    },
  );
}

/**
 Creates a relative symlink from `bin/node_modules/<name>` to the package's
 staged copy under `bin/.sources`.

 @param binDirectory - staged input bin folder

 @param name - npm package name, scoped or unscoped

 @param destination - staged package folder
 */
async function linkStagedPackage({
  binDirectory,
  name,
  destination,
}: {
  readonly binDirectory: string;
  readonly name: string;
  readonly destination: string;
},): Promise<void> {
  /**
   Path of the package symlink inside the staged `node_modules`.
   */
  const linkPath = join(
    binDirectory,
    'node_modules',
    ...name.split('/',),
  );
  await mkdir(
    dirname(linkPath,),
    { recursive: true, },
  );
  /**
   Relative destination the symlink points at.
   */
  const relativeDestination = relative(
    dirname(linkPath,),
    destination,
  );
  await symlink(
    relativeDestination,
    linkPath,
  );
}

/**
 Sentinel returned when an optional source package is not installed.
 */
const SKIPPED_OPTIONAL_SOURCE_PACKAGE: unique symbol = Symbol(
  'optional source package was not installed',
);

/**
 Resolves one pending package, skipping an absent optional dependency.

 @param entry - pending package entry

 @returns real installed folder, or {@link SKIPPED_OPTIONAL_SOURCE_PACKAGE}
 */
async function resolveSourcePackageOrSkip(
  entry: PendingPackage,
): Promise<string | typeof SKIPPED_OPTIONAL_SOURCE_PACKAGE> {
  try {
    return await resolveInstalledPackage({
      name: entry.name,
      fromDirectory: entry.fromDirectory,
    },);
  }
  catch (error) {
    if (entry.optional)
      return SKIPPED_OPTIONAL_SOURCE_PACKAGE;
    throw error;
  }
}

/**
 Copies one package outside `node_modules` and links it into `bin/node_modules`.

 @param name - npm package name

 @param installedDirectory - resolved real package folder

 @param binDirectory - staged input bin folder

 @returns staged package folder
 */
async function stageSourcePackage({
  name,
  installedDirectory,
  binDirectory,
}: {
  readonly name: string;
  readonly installedDirectory: string;
  readonly binDirectory: string;
},): Promise<string> {
  /**
   Staged copy of the package under `bin/.sources`.
   */
  const destination = join(
    binDirectory,
    STAGED_SOURCE_ROOT,
    ...name.split('/',),
  );
  await copySourcePackageTree({
    packageDirectory: installedDirectory,
    destination,
  },);
  await linkStagedPackage({
    binDirectory,
    name,
    destination,
  },);
  return destination;
}

/**
 Stages a TypeScript-source CLI and its installed packages for recording.

 The CLI's package tree is copied under `bin/.sources/.cli`, a symlink named
 `commandName` in `bin` points at its entry file, and every imported package
 is copied outside `node_modules` and linked into `bin/node_modules`.

 @param cliSourcePath - entry path of the TypeScript CLI

 @param commandName - plain command name staged in `bin`

 @param binDirectory - staged input bin folder

 @throws RecordingEnvironmentError when an imported package is missing or two
   installed copies share a staged name

 @example
 ```ts
 await stageTypeScriptCli({ cliSourcePath: 'src/index.ts', commandName: 'tool', binDirectory });
 ```
 */
export async function stageTypeScriptCli({
  cliSourcePath,
  commandName,
  binDirectory,
}: {
  readonly cliSourcePath: string;
  readonly commandName: string;
  readonly binDirectory: string;
},): Promise<void> {
  /**
   Package folder owning the TypeScript entry.
   */
  const cliPackageDirectory = await packageDirectoryOf(cliSourcePath,);
  /**
   Staged copy of the CLI's own package.
   */
  const cliDestination = join(
    binDirectory,
    STAGED_SOURCE_ROOT,
    STAGED_CLI_PACKAGE,
  );
  await copySourcePackageTree({
    packageDirectory: cliPackageDirectory,
    destination: cliDestination,
  },);
  /**
   Entry file inside the staged CLI package copy.
   */
  const stagedEntry = resolve(
    cliDestination,
    relative(
      cliPackageDirectory,
      resolve(cliSourcePath,),
    ),
  );
  /**
   Staged command path in `bin` that points at the entry symlink.
   */
  const stagedCommand = join(
    binDirectory,
    commandName,
  );
  await symlink(
    relative(
      binDirectory,
      stagedEntry,
    ),
    stagedCommand,
  );
  await chmod(
    stagedEntry,
    STAGED_COMMAND_MODE,
  );

  /**
   CLI manifest runtime dependencies, keeping whether each is optional.
   */
  const cliDependencies = await runtimeDependencies(cliPackageDirectory,);
  /**
   CLI source graph package imports, each required at run time.
   */
  const cliImports = await cliEntryPackageImports(cliSourcePath,);
  /**
   De-duplicated package names the CLI starts with, mapped to optionality.
   */
  const cliNames = new Map<string, boolean>();
  for (const dependency of cliDependencies) {
    /**
     Earlier optionality recorded for this dependency name.
     */
    const existing = cliNames.get(dependency.name,);
    cliNames.set(
      dependency.name,
      existing === false ? false : dependency.optional,
    );
  }
  for (const name of cliImports) {
    cliNames.set(
      name,
      false,
    );
  }
  /**
   Packages waiting to be staged from the CLI.
   */
  const pending: PendingPackage[] = [];
  for (const [name, optional,] of cliNames)
    pending.push({
      name,
      fromDirectory: cliPackageDirectory,
      optional,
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
     Real installed folder of this package, or the skipped sentinel for an
     absent optional dependency.
     */
    const installedDirectory = await resolveSourcePackageOrSkip(entry,);
    /* oxlint-enable eslint/no-await-in-loop */
    if (installedDirectory === SKIPPED_OPTIONAL_SOURCE_PACKAGE)
      continue;
    /**
     Folder already staged under this package name, when present.
     */
    const existing = staged.get(entry.name,);
    if (existing !== undefined) {
      if (existing !== installedDirectory) {
        throw new RecordingEnvironmentError(
          `source CLI needs two installed copies of package "${entry.name}": ${existing} and ${installedDirectory}`,
        );
      }
      continue;
    }
    staged.set(
      entry.name,
      installedDirectory,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- stages pending packages one at a time.
    await stageSourcePackage({
      name: entry.name,
      installedDirectory,
      binDirectory,
    },);
    /* oxlint-disable eslint/no-await-in-loop -- reads each package's dependencies and imports before queuing them. */
    /**
     Runtime dependencies of the staged package, keeping optionality.
     */
    const dependencies = await runtimeDependencies(installedDirectory,);
    /**
     Bare imports read from the staged package's source graph.
     */
    const imports = await sourcePackageImports(installedDirectory,);
    /* oxlint-enable eslint/no-await-in-loop */
    /**
     De-duplicated dependency and import names queued for staging, mapped to optionality.
     */
    const names = new Map<string, boolean>();
    for (const dependency of dependencies) {
      /**
       Earlier optionality recorded for this dependency name.
       */
      const earlierOptionality = names.get(dependency.name,);
      names.set(
        dependency.name,
        earlierOptionality === false ? false : dependency.optional,
      );
    }
    for (const name of imports) {
      names.set(
        name,
        false,
      );
    }
    for (const [name, optional,] of names) {
      pending.push({
        name,
        fromDirectory: installedDirectory,
        optional,
      },);
    }
  }
}

//endregion Staging
