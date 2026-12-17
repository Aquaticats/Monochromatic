/**
 Guards every command of the repository against running a copy older than its source without a word.

 A new worktree takes the checkout's ignored `dist` files and `.bin` shims, so a command whose
 manifest names a bundled program runs code older than the source beside it without a word. Every
 command must therefore be one of: a manifest `bin` naming TypeScript source; a built copy under
 `dist/` that carries the start-time stale-copy guard the shared Node build adds; or one of the
 committed Claude Code plugin bundles, whose own CI step builds and compares them with their commit.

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
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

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
 Prefix of the Claude Code plugin packages whose committed bundles Claude Code caches without dependencies.
 */
const PLUGIN_PACKAGE_PREFIX = 'package/claude-code-plugin/';

/**
 Folder inside a Claude Code plugin package holding its committed bundle.
 */
const PLUGIN_BUNDLE_FOLDER = 'bundle/node/';

/**
 Folder node builds write their command files into.
 */
const BUILT_COMMAND_FOLDER = 'dist/';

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
 One command declared by one workspace manifest.
 */
type WorkspaceCommand = {
  readonly command: string;
  readonly packageFolder: string;
  readonly targetPath: string;
  readonly targetRelative: string;
};

/**
 What one command's target is: TypeScript source, a guarded built copy, a committed bundle or a fault.
 */
type CommandJudgment =
  | {
    readonly kind: 'source' | 'staleGuard' | 'pluginBundle';
  }
    | {
      readonly kind: 'fault';
      readonly fault: string;
    };

//endregion Constants

//region Reading workspace commands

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
     Raw bin field before narrowing.
     */
    const { bin, } = manifest as { readonly bin?: unknown; };
    if (bin === undefined)
      continue;
    if (((typeof bin) !== 'string') && (((typeof bin) !== 'object') || (bin === null)))
      throw new Error(`${manifestPath} bin field must be a string or an object`,);
    /**
     Raw package name before narrowing, used as a fallback command name for a string bin.
     */
    const rawName = (manifest as { readonly name?: unknown; }).name;
    /**
     Command name for a string bin, falling back to the manifest path when no name is present.
     */
    const stringBinCommandName = (typeof rawName) === 'string' ? rawName : manifestPath;
    /**
     Command-name and target pairs in manifest order.
     */
    const entries: readonly (readonly [string, unknown])[] = ((typeof bin) === 'string')
      ? [[stringBinCommandName, bin,],]
      : Object.entries(bin,);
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
      commands.push({
        command,
        packageFolder,
        targetPath: resolve(
          REPOSITORY_ROOT,
          packageFolder,
          targetRelative,
        ),
        targetRelative,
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
 Judges whether one command runs its source, a guarded built copy, a committed plugin bundle or an unguarded bundled program.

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
  if (command.packageFolder.startsWith(PLUGIN_PACKAGE_PREFIX,)
    && command.targetRelative.startsWith(PLUGIN_BUNDLE_FOLDER,)) {
    return { kind: 'pluginBundle', };
  }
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
      return {
        kind: 'fault',
        fault: `${faultOf({ command, })} (its built file is missing; run its package build): ${String(error)}`,
      };
    }
  }
  return {
    kind: 'fault',
    fault: faultOf({ command, }),
  };
}

//endregion Judging one command

await describe({
  name: 'every command of the repository',
  children: [
    it({
      name: 'runs its source, a guarded built copy or a committed plugin bundle',
      timeout: 60_000,
      fn: async () => {
        /**
         Every command the workspace manifests declare.
         */
        const commands = await workspaceCommands();
        expect(commands.length > 0,).toBe(true,);
        /**
         One judgment per declared command, read concurrently.
         */
        const judgments = await Promise.all(commands.map(judgeCommand,),);
        /**
         One statement per command that runs an unguarded bundled program.
         */
        const faults: string[] = [];
        /**
         Whether at least one command ran a TypeScript source directly.
         */
        let sawSource = false;
        /**
         Whether at least one command ran a built copy carrying the stale-copy guard.
         */
        let sawStaleGuard = false;
        /**
         Whether at least one command ran a committed plugin bundle.
         */
        let sawPluginBundle = false;
        for (const judgment of judgments) {
          if (judgment.kind === 'fault') {
            faults.push(judgment.fault,);
            continue;
          }
          if (judgment.kind === 'source') {
            sawSource = true;
            continue;
          }
          if (judgment.kind === 'staleGuard') {
            sawStaleGuard = true;
            continue;
          }
          sawPluginBundle = true;
        }
        expect(faults,).toEqual([],);
        expect(sawSource,).toBe(true,);
        expect(sawStaleGuard,).toBe(true,);
        expect(sawPluginBundle,).toBe(true,);
        /**
         Launcher that core-exec's own build wrote for the `task-command` shim an older install names.
         */
        const ownLauncher = await readFile(join(
          import.meta.dirname,
          '../dist/final/node/command.mjs',
        ), 'utf8',);
        expect(ownLauncher,).toContain(LAUNCHER_MARKER,);
      },
    },),
  ],
},);
