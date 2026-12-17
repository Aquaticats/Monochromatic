import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS, } from './generated-config-settings.ts';

//region Dropped published bin commands

/**
 Logger root for the manifest rewrite that runs before a pnpr publish.
 */
const moduleLogger = tagged({ tag: 'pnpr-publish-plan', },);

/**
 Return value of `indexOf` when a scoped package name holds no slash separator.
 */
const SCOPE_SEPARATOR_NOT_FOUND = -1;

/**
 File name endings of TypeScript source that Node refuses to strip under `node_modules`.
 */
const TYPESCRIPT_SOURCE_ENDINGS = [
  '.ts',
  '.mts',
  '.cts',
  '.tsx',
] as const;

/**
 File name endings of declaration files, which are type metadata rather than source and stay publishable.
 */
const DECLARATION_ENDINGS = [
  '.d.ts',
  '.d.mts',
  '.d.cts',
] as const;

/**
 Reports whether a manifest path points at TypeScript source rather than loadable JavaScript or declarations.
 Issue #537: packages whose only entries were such paths published tarballs no consumer could load.

 @param path - Path from `main`, `module`, or `bin`.

 @returns Whether Node would refuse to load the path from `node_modules`.

 @example
 ```ts
 isTypeScriptSourcePath('src/index.ts');
 // => true
 ```
 */
export function isTypeScriptSourcePath(path: string,): boolean {
  return TYPESCRIPT_SOURCE_ENDINGS.some(function hasSourceEnding(ending,) {
    return path.endsWith(ending,);
  },)
    && (!DECLARATION_ENDINGS.some(function hasDeclarationEnding(ending,) {
      return path.endsWith(ending,);
    },));
}

/**
 One command whose `bin` entry named TypeScript source and was dropped from the published manifest.
 */
export type DroppedBinCommand = {
  /**
   Command word npm would link, or the unscoped package name for a string `bin` field.
   */
  readonly command: string;
  /**
   TypeScript-source path the manifest named for that command.
   */
  readonly target: string;
};

/**
 Error for a package whose manifest names commands and none remains after TypeScript-source `bin` entries are dropped.

 Publishing the manifest would install a package with no command, silently losing every command the package names.
 */
export class PnprTypeScriptBinError extends Error {
  /**
   Package name from the packed manifest.
   */
  readonly packageName: string;
  /**
   Commands and source targets dropped from the manifest.
   */
  readonly droppedCommands: readonly DroppedBinCommand[];

  /**
   Creates the error naming the package, each dropped command, and how to keep a published command.

   @param packageName - Package name from the packed manifest.

   @param droppedCommands - Commands whose targets named TypeScript source.

   @example
   ```ts
   throw new PnprTypeScriptBinError({
     packageName: '@scope/cli',
     droppedCommands: [{ command: 'cli', target: 'src/cli.ts' }],
   });
   ```
   */
  constructor(
    {
      packageName,
      droppedCommands,
    }: {
      readonly packageName: string;
      readonly droppedCommands: readonly DroppedBinCommand[];
    },
  ) {
    /**
     Human-readable command and target pairs.
     */
    const commandList = describeDroppedCommands(droppedCommands,);
    /**
     Whether the manifest named one command or several.
     */
    const oneCommand = droppedCommands.length === 1;
    super([
      `Package ${packageName} would publish no command because ${oneCommand ? 'its command names' : 'every command names'} TypeScript source, which Node refuses to run from node_modules: ${commandList}.`,
      `The package was not published. First, name a built file for ${oneCommand ? 'the command' : 'each command'} in package.json's bin field (for example dist/final/node/cli.mjs) so the build writes the command the manifest names. Second, if the package deliberately ships without ${oneCommand ? 'that command' : 'those commands'}, add the package and ${oneCommand ? 'that command' : 'its commands'} with a reason to PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS in package/config/pnpr/src/generated-config-settings.ts.`,
    ].join('\n',),);
    this.name = 'PnprTypeScriptBinError';
    this.packageName = packageName;
    this.droppedCommands = droppedCommands;
  }
}

/**
 Command word npm links for a string `bin` field, the package name without its scope.

 @param packageName - Package name from the manifest.

 @returns Unscoped command word.

 @example
 ```ts
 commandNameOfPackage('@scope/cli');
 // => 'cli'
 ```
 */
function commandNameOfPackage(packageName: string,): string {
  if (!packageName.startsWith('@',))
    return packageName;
  /**
   Position of the scope separator, or -1 for a malformed scoped name.
   */
  const slashIndex = packageName.indexOf('/',);
  if (slashIndex === SCOPE_SEPARATOR_NOT_FOUND)
    return packageName;
  return packageName.slice(slashIndex + 1,);
}

/**
 Formats dropped commands and their targets for a diagnostic or log line.

 @param droppedCommands - Commands whose targets name TypeScript source.

 @returns Comma-separated command and target pairs.

 @example
 ```ts
 describeDroppedCommands([{ command: 'cli', target: 'src/cli.ts' }]);
 // => 'cli (src/cli.ts)'
 ```
 */
function describeDroppedCommands(droppedCommands: readonly DroppedBinCommand[],): string {
  return droppedCommands
    .map(function describeCommand(entry,) {
      return `${entry.command} (${entry.target})`;
    },)
    .join(', ',);
}

/**
 Reports whether a reviewed record names every dropped command for the package.

 @param packageName - Package name from the manifest.

 @param droppedCommands - Commands whose targets name TypeScript source.

 @returns Whether the package is recorded as published without all those commands.

 @example
 ```ts
 isPublishedWithoutCommandsAccepted({ packageName: '@scope/cli', droppedCommands: [] });
 ```
 */
function isPublishedWithoutCommandsAccepted(
  {
    packageName,
    droppedCommands,
  }: {
    readonly packageName: string;
    readonly droppedCommands: readonly DroppedBinCommand[];
  },
): boolean {
  /**
   Reviewed acceptance for this package's dropped commands, when one exists.
   */
  const acceptance = PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS[packageName];
  if (acceptance === undefined)
    return false;
  return droppedCommands.every(function isRecorded(entry,) {
    return acceptance.commands
      .includes(entry.command,);
  },);
}

/**
 Keeps only bin entries npm can link to loadable files; publishes a package accepted without its dropped
 TypeScript-source commands and prints them, and refuses when any dropped command is not accepted.

 @param bin - Value of the manifest `bin` field.

 @param packageName - Package name for diagnostics.

 @returns Object spreading the kept `bin` into the tarball manifest, empty when the manifest declared none.

 @throws {@link PnprTypeScriptBinError} when commands were named and every one pointed at TypeScript source without an accepted record for every command.

 @example
 ```ts
 loadableBinFieldForPnpr({ bin: { built: 'dist/cli.mjs' }, packageName: '@scope/cli' });
 // => { bin: { built: 'dist/cli.mjs' } }
 ```
 */
export function loadableBinFieldForPnpr(
  {
    bin,
    packageName,
  }: {
    readonly bin: unknown;
    readonly packageName: string;
  },
): Readonly<Record<string, unknown>> {
  if ((typeof bin) === 'string') {
    if (!isTypeScriptSourcePath(bin,))
      return { bin, };
    /**
     The command a string `bin` field declares, dropped because its target is TypeScript source.
     */
    const dropped = [{
      command: commandNameOfPackage(packageName,),
      target: bin,
    },];
    if (!isPublishedWithoutCommandsAccepted({
      packageName,
      droppedCommands: dropped,
    },))
      throw new PnprTypeScriptBinError({
        packageName,
        droppedCommands: dropped,
      },);
    moduleLogger.warn(`${packageName}: published without TypeScript-source commands accepted in PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS: ${describeDroppedCommands(dropped,)}`,);
    return {};
  }
  if (((typeof bin) !== 'object') || (bin === null)
    || Array.isArray(bin,))
    return bin === undefined ? {} : { bin, };
  /**
   Commands dropped because their target names TypeScript source, in manifest order.
   */
  const dropped: readonly DroppedBinCommand[] = Object.entries(bin,)
    .filter(function isDroppedBin([, target,],): boolean {
      return ((typeof target) === 'string') && isTypeScriptSourcePath(target,);
    },)
    .map(function toDropped([command, target,],) {
      return {
        command,
        target: String(target,),
      };
    },);
  /**
   Entries kept in the rewritten manifest.
   */
  const keptEntries = Object.entries(bin,)
    .filter(function isLoadableBin([, target,],): boolean {
      return ((typeof target) !== 'string') || (!isTypeScriptSourcePath(target,));
    },);
  /**
   Human-readable dropped command and target pairs.
   */
  const droppedList = describeDroppedCommands(dropped,);
  if ((dropped.length > 0) && (keptEntries.length === 0)) {
    if (!isPublishedWithoutCommandsAccepted({
      packageName,
      droppedCommands: dropped,
    },))
      throw new PnprTypeScriptBinError({
        packageName,
        droppedCommands: dropped,
      },);
    moduleLogger.warn(`${packageName}: published without TypeScript-source commands accepted in PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS: ${droppedList}`,);
    return {};
  }
  if (dropped.length > 0) {
    /**
     Command words that remain in the published manifest.
     */
    const keptCommands = keptEntries
      .map(function toCommand([command,],) {
        return command;
      },)
      .join(', ',);
    moduleLogger.warn(`${packageName}: dropped commands naming TypeScript source: ${droppedList}; kept commands: ${keptCommands}`,);
  }
  return keptEntries.length === 0 ? {} : { bin: Object.fromEntries(keptEntries,), };
}

//endregion Dropped published bin commands
