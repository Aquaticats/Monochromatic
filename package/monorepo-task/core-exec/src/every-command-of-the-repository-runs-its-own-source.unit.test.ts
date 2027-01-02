/**
 Guards every command of the repository against running a copy older than its source without a word.

 A new worktree takes the checkout's ignored `dist` files and `.bin` shims, so a command whose
 manifest names a bundled program runs code older than the source beside it without a word. Every
 command must therefore be one of: a manifest `bin` naming TypeScript source; a built copy under
 `dist/` that carries the start-time stale-copy guard the shared Node build adds; or a committed bundle
 under `bundle/node/`, whose CI step builds and compares it with its commit.
 Every command whose package the pnpr registry publishes must also name a built file in
 `publishConfig.bin` (or its unchanged built `bin`), never TypeScript source or a launcher.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  parse,
} from 'yaml';

//region Constants

/**
 Absolute repository root, four folders above this package's `src` folder.
 */
const REPOSITORY_ROOT = resolve(import.meta.dirname, '../../../..',);

/**
 Glob naming every workspace package manifest under `package/`.
 */
const WORKSPACE_MANIFEST_GLOB = 'package/*/*/package.json';

/**
 Marker a launcher written by the shared rolldown plugin carries.
 */
const LAUNCHER_MARKER = 'monochromatic:the-command-runs-the-source-beside-it';

/**
 Marker a built command that names its stale copy at start carries.
 */
const STALE_BUILT_COPY_MARKER = 'monochromatic:the-command-names-a-stale-built-copy';

/**
 Folder inside a workspace package holding a committed bundle the plugin-bundles push check builds and compares with its
 commit.
 */
const COMMITTED_BUNDLE_FOLDER = 'bundle/node/';

/**
 Folder node builds write their command files into.
 */
const BUILT_COMMAND_FOLDER = 'dist/';

/**
 Path of the generated pnpr config naming every package the registry publishes.
 */
const PNPR_CONFIG_PATH = 'package/config/pnpr/config.yaml';

/**
 Path of the reviewed record naming commands pnpr deliberately publishes without.
 */
const PNPR_SETTINGS_PATH = 'package/config/pnpr/src/generated-config-settings.ts';

/**
 Source endings Node runs after stripping types.
 */
const TYPESCRIPT_ENDINGS = [
  '.ts',
  '.mts',
  '.cts',
  '.tsx',
] as const;

/**
 One command target the packed manifest exposes under `publishConfig.bin`.
 */
type PublishedCommandTarget = {
  readonly path: string;
  readonly relative: string;
};

/**
 One command declared by one workspace manifest.
 */
type WorkspaceCommand = {
  readonly command: string;
  readonly packageFolder: string;
  readonly packageName: string;
  readonly targetPath: string;
  readonly targetRelative: string;
  readonly publishedTarget?: PublishedCommandTarget;
};

/**
 What one published command is: built, deliberately absent, unpublished, or a fault.
 */
type PublishedJudgment =
  | {
    readonly kind: 'built' | 'dropped' | 'notPublished';
  }
    | {
      readonly kind: 'fault';
      readonly fault: string;
    };

/**
 Reports whether one parsed value is a JSON-style record.

 @param value - value to narrow

 @returns whether the value is a non-null, non-array object

 @example
 ```ts
 isRecord({});
 // => true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 Reads the package names the generated pnpr config trusts to publish.

 @returns package names the registry publishes

 @throws Error when the generated config lacks a readable trust list

 @example
 ```ts
 const names = await publishedPackageNames();
 ```
 */
async function publishedPackageNames(): Promise<ReadonlySet<string>> {
  /**
   Parsed config document, untrusted until narrowed.
   */
  const document: unknown = parse(await readFile(join(
    REPOSITORY_ROOT,
    PNPR_CONFIG_PATH,
  ), 'utf8',),);
  /**
   Auth block of the generated config.
   */
  const auth = isRecord(document,) ? document.auth : undefined;
  /**
   First OIDC provider of the auth block.
   */
  const oidc: unknown = isRecord(auth,) && Array.isArray(auth.oidc,) ? auth.oidc[0] : undefined;
  /**
   First workload binding of the OIDC provider.
   */
  const workload: unknown = isRecord(oidc,) && Array.isArray(oidc.workloads,) ? oidc.workloads[0] : undefined;
  /**
   Package names the workload trusts.
   */
  const packages = isRecord(workload,) ? workload.packages : undefined;
  if ((!Array.isArray(packages,)) || (!packages.every(function isString(item,): item is string {
    return (typeof item) === 'string';
  },)))
    throw new Error(`${PNPR_CONFIG_PATH} has no readable auth.oidc[0].workloads[0].packages list`,);
  return new Set(packages,);
}

/**
 Reads the commands pnpr deliberately publishes without.

 @returns package name to recorded command names

 @example
 ```ts
 const dropped = await recordedDroppedCommands();
 ```
 */
async function recordedDroppedCommands(): Promise<ReadonlyMap<string, ReadonlySet<string>>> {
  /**
   Settings module holding the reviewed record.
   */
  const settings = await import(pathToFileURL(join(
    REPOSITORY_ROOT,
    PNPR_SETTINGS_PATH,
  ),).href,) as {
    readonly PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS: Readonly<Record<string, {
      readonly commands: readonly string[];
    }>>;
  };
  /**
   Recorded package names to their dropped command names.
   */
  const recorded = new Map<string, ReadonlySet<string>>();
  for (const [packageName, acceptance,] of Object.entries(settings.PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS,)) {
    recorded.set(
      packageName,
      new Set(acceptance.commands,),
    );
  }
  return recorded;
}

/**
 What one command's target is: TypeScript source, a guarded built copy, a committed bundle or a fault.
 */
type CommandJudgment =
  | {
    readonly kind: 'source' | 'staleGuard' | 'committedBundle';
  }
    | {
      readonly kind: 'fault';
      readonly fault: string;
    };

//endregion Constants

//region Reading workspace commands

/**
 Reads one manifest bin-shaped field as command-name and target pairs.

 @param value - value of a `bin` or `publishConfig.bin` field

 @param field - dotted field name used in diagnostics

 @param stringCommandName - command name for a string-shaped field

 @param manifestPath - manifest path used in diagnostics

 @returns command-name and target pairs in declaration order

 @throws Error when the field is neither a string nor a plain object

 @example
 ```ts
 declaredBinEntries({ value: { cli: 'src/cli.ts' }, field: 'bin', stringCommandName: 'cli', manifestPath: 'package.json' });
 ```
 */
function declaredBinEntries({
  value,
  field,
  stringCommandName,
  manifestPath,
}: {
  readonly value: unknown;
  readonly field: string;
  readonly stringCommandName: string;
  readonly manifestPath: string;
},): readonly (readonly [string, unknown])[] {
  if ((typeof value) === 'string')
    return [[stringCommandName, value,],];
  if ((typeof value) !== 'object')
    throw new Error(`${manifestPath} ${field} must be a string or an object`,);
  if (value === null)
    throw new Error(`${manifestPath} ${field} must be a string or an object`,);
  if (Array.isArray(value,))
    throw new Error(`${manifestPath} ${field} must be a string or an object`,);
  return Object.entries(value,);
}

/**
 Reports whether a path ends in TypeScript source Node runs after stripping types.

 @param path - path to check

 @returns whether the path is TypeScript source

 @example
 ```ts
 isSource('src/cli.ts');
 ```
 */
function isSource(path: string,): boolean {
  return TYPESCRIPT_ENDINGS.some(function hasEnding(ending,) {
    return path.endsWith(ending,);
  },);
}

/**
 Reads every command declared by every workspace package manifest.

 @returns each command with its package folder and absolute target path

 @throws Error when a manifest is not a JSON object or its bin field is malformed

 @example
 ```ts
 const commands = await workspaceCommands();
 ```
 */
async function workspaceCommands(): Promise<readonly WorkspaceCommand[]> {
  /**
   Repository-relative manifest paths in directory-listing order.
   */
  const manifestPaths = await Array.fromAsync(glob(
    WORKSPACE_MANIFEST_GLOB,
    { cwd: REPOSITORY_ROOT, },
  ),);
  /**
   Parsed manifests in directory-listing order.
   */
  const manifests = await Promise.all(manifestPaths.toSorted().map(async function readManifest(
    manifestPath,
  ): Promise<{ readonly manifestPath: string; readonly manifest: unknown; }> {
    const manifest: unknown = JSON.parse(await readFile(join(
      REPOSITORY_ROOT,
      manifestPath,
    ), 'utf8',),);
    return { manifestPath, manifest, };
  },),);
  /**
   Commands collected from every manifest.
   */
  const commands: WorkspaceCommand[] = [];
  for (const { manifestPath, manifest, } of manifests) {
    if (((typeof manifest) !== 'object') || (manifest === null))
      throw new Error(`${manifestPath} must parse to an object`,);
    /**
     Raw manifest fields before narrowing.
     */
    const { bin, publishConfig, name, } = manifest as {
      readonly bin?: unknown;
      readonly publishConfig?: unknown;
      readonly name?: unknown;
    };
    if (bin === undefined)
      continue;
    /**
     Package name used for a string bin's fallback command name and for published-package lookup.
     */
    const packageName = (typeof name) === 'string' ? name : manifestPath;
    /**
     Command-name and target pairs in manifest order.
     */
    const entries = declaredBinEntries({
      value: bin,
      field: 'bin',
      stringCommandName: packageName,
      manifestPath,
    },);
    /**
     Raw published bin field from `publishConfig`, before narrowing.
     */
    const publishedBin = (((typeof publishConfig) === 'object') && (publishConfig !== null) && (!Array.isArray(publishConfig,)))
      ? (publishConfig as { readonly bin?: unknown; }).bin
      : undefined;
    /**
     Published command-name and target pairs, or undefined when `publishConfig.bin` is absent.
     */
    const publishedEntries = publishedBin === undefined
      ? undefined
      : declaredBinEntries({
        value: publishedBin,
        field: 'publishConfig.bin',
        stringCommandName: packageName,
        manifestPath,
      },);
    /**
     Package folder relative to the repository root.
     */
    const packageFolder = manifestPath.slice(
      0,
      -'/package.json'.length,
    );
    for (const [command, target,] of entries) {
      if ((typeof target) !== 'string')
        throw new Error(`${manifestPath} bin target for ${command} must be a string`,);
      /**
       Normalized package-relative target path with forward slashes.
       */
      const slashed = target.replaceAll(
        '\\',
        '/',
      );
      const targetRelative = slashed.startsWith('./',) ? slashed.slice(2,) : slashed;
      /**
       Base command record shared by the checkout and published judgments.
       */
      const commandBase = {
        command,
        packageFolder,
        packageName,
        targetPath: resolve(
          REPOSITORY_ROOT,
          packageFolder,
          targetRelative,
        ),
        targetRelative,
      };
      /**
       Raw published target paired with this command, or this command's checkout target when no
       publishConfig.bin override exists.
       */
      let publishedTargetRaw: unknown = target;
      /**
       Whether the packed manifest names a published target for this command.
       */
      let hasPublishedTarget = true;
      if (publishedEntries !== undefined) {
        /**
         Published command declaration paired with this command, when the override keeps it.
         */
        const matching = publishedEntries.find(function matchesCommand([candidate,],) {
          return candidate === command;
        },);
        if (matching === undefined)
          hasPublishedTarget = false;
        else {
          const [, matchingTarget,] = matching;
          publishedTargetRaw = matchingTarget;
        }
      }
      if (!hasPublishedTarget) {
        commands.push(commandBase,);
        continue;
      }
      if ((typeof publishedTargetRaw) !== 'string')
        throw new Error(`${manifestPath} publishConfig.bin target for ${command} must be a string`,);
      /**
       Published target path with forward slashes.
       */
      const publishedSlashed = publishedTargetRaw.replaceAll(
        '\\',
        '/',
      );
      const publishedTargetRelative = publishedSlashed.startsWith('./',) ? publishedSlashed.slice(2,) : publishedSlashed;
      commands.push({
        ...commandBase,
        publishedTarget: {
          relative: publishedTargetRelative,
          path: resolve(
            REPOSITORY_ROOT,
            packageFolder,
            publishedTargetRelative,
          ),
        },
      },);
    }
  }
  return commands;
}

//endregion Reading workspace commands

//region Judging one command

/**
 Names the fault in one command whose target is an unguarded bundled program.

 @param command - workspace command being judged

 @returns one sentence naming the command, its file and how to fix it

 @example
 ```ts
 const message = faultOf({ command });
 ```
 */
function faultOf({ command, }: { readonly command: WorkspaceCommand; }): string {
  return `${command.command} (${command.packageFolder}/${command.targetRelative}) starts a bundled program older than its source: name the TypeScript source in ${command.packageFolder}/package.json's bin field so the build writes a launcher, or build the package through @monochromatic-dev/config-rolldown so a built command names its stale copy at start`;
}

/**
 File that says how a package builds its commands.
 */
const NODE_BUILD_CONFIGURATION = 'rolldown.node.config.ts';

/**
 Package whose build puts the guard against stale copies into every command.
 */
const SHARED_CONFIGURATION = '@monochromatic-dev/config-rolldown';

/**
 Tells from its configuration whether a package's build puts the guard into its commands.

 @param packageFolder - folder of the package, from the top of the repository

 @returns whether it builds through the shared configuration

 @example
 ```ts
 await buildsWithTheSharedConfiguration('package/pi-plugin/spawn'); // true
 ```
 */
async function buildsWithTheSharedConfiguration(packageFolder: string,): Promise<boolean> {
  try {
    return (await readFile(
      join(
        REPOSITORY_ROOT,
        packageFolder,
        NODE_BUILD_CONFIGURATION,
      ),
      'utf8',
    )).includes(SHARED_CONFIGURATION,);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT')) return false;
    throw error;
  }
}

/**
 Judges whether one command runs its source, a guarded built copy, a committed bundle or an unguarded bundled program.

 @param command - workspace command to judge

 @returns its kind, or the fault statement naming it and its remedy

 @example
 ```ts
 const judgment = await judgeCommand(command);
 ```
 */
async function judgeCommand(command: WorkspaceCommand,): Promise<CommandJudgment> {
  if (isSource(command.targetPath,)) {
    try {
      await readFile(command.targetPath, 'utf8',);
      return { kind: 'source', };
    }
    catch (error) {
      return {
        kind: 'fault',
        fault: `${command.command} (${command.packageFolder}/${command.targetRelative}) names a TypeScript source that does not exist: ${String(error)}`,
      };
    }
  }
  if (command.targetRelative.startsWith(COMMITTED_BUNDLE_FOLDER,))
    return { kind: 'committedBundle', };
  if (command.targetRelative.startsWith(BUILT_COMMAND_FOLDER,)) {
    try {
      /**
       Built command's text, which the plugin markers or a bundle tell apart.
       */
      const builtText = await readFile(command.targetPath, 'utf8',);
      if (builtText.includes(LAUNCHER_MARKER,)) {
        return {
          kind: 'fault',
          fault: `${faultOf({ command, })} (its built file still holds a launcher, so this manifest's built target is the old shape)`,
        };
      }
      if (builtText.includes(STALE_BUILT_COPY_MARKER,)) {
        return { kind: 'staleGuard', };
      }
    }
    catch (error) {
      // Nobody has built the package here. What its build would write is known from the configuration it builds with, so
      // this test needs no builds of other packages.
      if (await buildsWithTheSharedConfiguration(command.packageFolder,)) return { kind: 'staleGuard', };
      return {
        kind: 'fault',
        fault: `${faultOf({ command, })} (its built file is missing and its ${NODE_BUILD_CONFIGURATION} does not build through ${SHARED_CONFIGURATION}): ${String(error)}`,
      };
    }
  }
  return {
    kind: 'fault',
    fault: faultOf({ command, }),
  };
}

/**
 Names the fault in one command whose packed manifest would not expose a built file.

 @param command - workspace command being judged

 @returns one sentence naming the command and its published target fault

 @example
 ```ts
 const message = publishedFaultOf({ command, reason: 'it names TypeScript source' });
 ```
 */
function publishedFaultOf({ command, reason, }: {
  readonly command: WorkspaceCommand;
  readonly reason: string;
},): string {
  /**
   Published target path the fault names, or the checkout target when none exists.
   */
  const relative = command.publishedTarget === undefined
    ? command.targetRelative
    : command.publishedTarget.relative;
  return `${command.command} (${command.packageFolder}/${relative}) is what a packed manifest publishes, but ${reason}`;
}

/**
 Judges whether one published command exposes a built file once the package is packed.

 @param command - workspace command to judge

 @param publishedNames - package names the pnpr registry publishes

 @param recordedDropped - commands pnpr deliberately publishes without

 @returns whether the published command is built, dropped by record, unpublished, or a fault

 @example
 ```ts
 const judgment = await judgePublishedCommand(command, { publishedNames, recordedDropped });
 ```
 */
async function judgePublishedCommand(
  command: WorkspaceCommand,
  {
    publishedNames,
    recordedDropped,
  }: {
    readonly publishedNames: ReadonlySet<string>;
    readonly recordedDropped: ReadonlyMap<string, ReadonlySet<string>>;
  },
): Promise<PublishedJudgment> {
  if (!publishedNames.has(command.packageName,))
    return { kind: 'notPublished', };
  /**
   Commands pnpr deliberately publishes without for this package.
   */
  const dropped = recordedDropped.get(command.packageName,);
  if ((dropped !== undefined) && dropped.has(command.command,))
    return { kind: 'dropped', };
  /**
   Built file the packed manifest names for this command, when present.
   */
  const { publishedTarget, } = command;
  if (publishedTarget === undefined) {
    return {
      kind: 'fault',
      fault: `${command.command} (${command.packageFolder}/package.json) is published but its publishConfig.bin names no built file for it; add its built file to publishConfig.bin`,
    };
  }
  if (isSource(publishedTarget.relative,)) {
    return {
      kind: 'fault',
      fault: publishedFaultOf({
        command,
        reason: `it is TypeScript source; name the built file in ${command.packageFolder}/package.json's publishConfig.bin`,
      },),
    };
  }
  try {
    /**
     Published target text, which reveals a launcher standing in for a built program.
     */
    const publishedText = await readFile(publishedTarget.path, 'utf8',);
    if (publishedText.includes(LAUNCHER_MARKER,)) {
      return {
        kind: 'fault',
        fault: publishedFaultOf({
          command,
          reason: 'it is a launcher that imports source beside the build; publish the bundled program under publishConfig.bin',
        },),
      };
    }
  }
  catch (error) {
    // Nobody has built the package here. The shared build refuses to write a launcher where a published command belongs
    // (`the-command-runs-the-source-beside-it.ts`), so a package that builds through it cannot have this fault.
    if (await buildsWithTheSharedConfiguration(command.packageFolder,)) return { kind: 'built', };
    return {
      kind: 'fault',
      fault: publishedFaultOf({
        command,
        reason: `its built file is missing or unreadable and its ${NODE_BUILD_CONFIGURATION} does not build through ${SHARED_CONFIGURATION}: ${String(error)}`,
      },),
    };
  }
  return { kind: 'built', };
}

//endregion Judging one command

await describe({
  name: 'every command of the repository',
  children: [
    it({
      name: 'runs its source, a guarded built copy or a committed bundle',
      timeout: 60_000,
      fn: async () => {
        /**
         Every command the workspace manifests declare.
         */
        const commands = await workspaceCommands();
        expect(commands.length > 0,).toBe(true,);
        /**
         Package names the pnpr registry publishes.
         */
        const publishedNames = await publishedPackageNames();
        /**
         Commands pnpr deliberately publishes without.
         */
        const recordedDropped = await recordedDroppedCommands();
        /**
         Checkout and published judgments for every declared command, read concurrently.
         */
        const judgments = await Promise.all(commands.map(async function judgeBoth(command,) {
          return {
            checkout: await judgeCommand(command,),
            published: await judgePublishedCommand(command, {
              publishedNames,
              recordedDropped,
            },),
          };
        },),);
        /**
         One statement per command that runs an unguarded bundled program in the checkout.
         */
        const faults: string[] = [];
        /**
         One statement per published command that exposes no built file.
         */
        const publishedFaults: string[] = [];
        /**
         Whether at least one command ran a TypeScript source directly.
         */
        let sawSource = false;
        /**
         Whether at least one command ran a built copy carrying the stale-copy guard.
         */
        let sawStaleGuard = false;
        /**
         Whether at least one command ran a committed bundle.
         */
        let sawCommittedBundle = false;
        /**
         Whether at least one published command exposes a built file.
         */
        let sawPublishedBuilt = false;
        for (const { checkout, published, } of judgments) {
          if (checkout.kind === 'fault')
            faults.push(checkout.fault,);
          else if (checkout.kind === 'source')
            sawSource = true;
          else if (checkout.kind === 'staleGuard')
            sawStaleGuard = true;
          else
            sawCommittedBundle = true;
          if (published.kind === 'fault')
            publishedFaults.push(published.fault,);
          else if (published.kind === 'built')
            sawPublishedBuilt = true;
        }
        expect(faults,).toEqual([],);
        expect(publishedFaults,).toEqual([],);
        expect(sawSource,).toBe(true,);
        expect(sawStaleGuard,).toBe(true,);
        expect(sawCommittedBundle,).toBe(true,);
        expect(sawPublishedBuilt,).toBe(true,);
      },
    },),
  ],
},);
