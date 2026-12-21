/**
 Optional JSON files under Pi's global agent directory and the current project.
 Keep paths independent of the Pi runtime for command-line and MCP consumers.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  basename,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

//region Paths

/**
 Inputs for a caller that supplies its own home or environment.
 */
export type PiLocation = {
  /**
   Explicit home isolates even a process that is already running a custom profile.
   */
  readonly home?: string;
  /**
   Read the real process environment at call time unless the caller injected one.
   */
  readonly env?: Readonly<NodeJS.ProcessEnv>;
};

/**
 Match the Linux host's getAgentDir and expandTildePath in pi-coding-agent's dist/config.js.
 Pi sets PI_CODING_AGENT_DIR after module load when given --agent-dir.

 @param home - explicit home takes priority over the active profile

 @param env - injected environment for an isolated reader

 @returns directory that owns settings.json and extensions

 @example
 ```ts
 const directory = piAgentDirectory();
 ```
 */
export function piAgentDirectory({
  home,
  env = process.env,
}: PiLocation = {},): string {
  if (home !== undefined)
    return join(
      home,
      '.pi',
      'agent',
    );
  /**
   Pi expands only a lone tilde or one followed by a slash on Linux.
   */
  const override = env.PI_CODING_AGENT_DIR;
  /**
   Use the runtime home when an injected environment omits HOME.
   */
  const root = env.HOME ?? homedir();
  if ((override === undefined) || (override === ''))
    return join(
      root,
      '.pi',
      'agent',
    );
  if (override === '~')
    return root;
  if (override.startsWith('~/',))
    return join(
      root,
      override.slice('~/'.length,),
    );
  if (override.startsWith('file://',))
    return fileURLToPath(override,);
  return override;
}

/**
 Resolve a global extension's own configuration file.

 @param fileName - extension's fixed JSON filename

 @returns extension file inside the active agent directory

 @example
 ```ts
 const file = piExtensionConfigPath({ fileName: 'pi-guardrail.json' });
 ```
 */
export function piExtensionConfigPath({
  fileName,
  ...location
}: PiLocation & {
  /**
   Basename supplied by the extension.
   */
  readonly fileName: string;
},): string {
  return join(
    piAgentDirectory(location,),
    'extensions',
    fileName,
  );
}

/**
 Locate the same settings file at global and project scope.
 The consumer keeps its own merge and precedence rules.

 @param cwd - project directory selected by the caller

 @param fileName - fixed name of the settings file

 @param extension - whether to use the extensions subfolder

 @returns paths for the global and project reads

 @example
 ```ts
 const paths = piConfigPaths({ cwd: process.cwd(), fileName: 'settings.json', extension: false });
 ```
 */
export function piConfigPaths({
  cwd,
  fileName,
  extension,
  ...location
}: PiLocation & {
  /**
   Project directory.
   */
  readonly cwd: string;
  /**
   File selected by the caller.
   */
  readonly fileName: string;
  /**
   Extension files live one level deeper than Pi's settings.json.
   */
  readonly extension: boolean;
},): {
  readonly globalPath: string;
  readonly projectPath: string;
} {
  /**
   Preserve the same relative location at both scopes.
   */
  const relative = extension ? join(
    'extensions',
    fileName,
  ) : fileName;
  return {
    globalPath: join(
      piAgentDirectory(location,),
      relative,
    ),
    projectPath: join(
      cwd,
      '.pi',
      relative,
    ),
  };
}

//endregion Paths

//region Optional JSON

/**
 An absent file differs from a present file containing JSON null.
 */
export type ConfigReadResult =
  | { readonly loaded: false; }
    | {
      readonly loaded: true;
      readonly value: unknown
    };

/**
 Read the whole UTF-8 file unless the consumer supplies its own reader.

 @param path - selected configuration file

 @returns text for parsing

 @example
 ```ts
 const text = await defaultReadConfigFile(path);
 ```
 */
export function defaultReadConfigFile(path: string,): Promise<string> {
  return readFile(
    path,
    'utf8',
  );
}

/**
 Report the pathname without retaining native parser details that can quote file contents.
 */
class ConfigSyntaxError extends Error {
  /**
   Preserve the error category when a caller prints the chain.
   */
  override readonly name = 'ConfigSyntaxError';

  /**
   Preserve the parser class name alone when an error is inspected with its cause.
   */
  constructor({
    configPath,
    name,
  }: {
    readonly configPath: string;
    readonly name: string
  },) {
    super(
      `${basename(configPath,)} parsing failed at ${configPath}`,
      { cause: { name, }, },
    );
  }
}

/**
 Parse a JSON configuration without including its contents in diagnostics.

 @param configPath - file to identify when the input is malformed

 @param content - text already read from the selected file

 @returns unvalidated JSON for the caller's schema

 @throws ConfigSyntaxError when the file is malformed

 @example
 ```ts
 const input = parseConfigJson({ configPath: 'settings.json', content: '{}' });
 ```
 */
export function parseConfigJson({
  configPath,
  content,
}: {
  readonly configPath: string;
  readonly content: string;
},): unknown {
  try {
    return JSON.parse(content,) as unknown;
  }
  catch (error: unknown) {
    if (!(error instanceof SyntaxError))
      throw error;
    throw new ConfigSyntaxError({
      configPath,
      name: error.name,
    },);
  }
}

/**
 Read an optional file. Only an absent path is a reason to fall back.

 @param configPath - path chosen for this scope

 @param readConfigFile - injectable reader for callers that supply the file contents

 @returns absence or the value to validate

 @throws ConfigSyntaxError when the file is malformed
 
 @throws Error when a present file cannot be read

 @example
 ```ts
 const result = await readOptionalConfigJson({ configPath });
 ```
 */
export async function readOptionalConfigJson({
  configPath,
  readConfigFile = defaultReadConfigFile,
}: {
  readonly configPath: string;
  readonly readConfigFile?: ((path: string) => Promise<string>);
},): Promise<ConfigReadResult> {
  /**
   Use one tag for both the request and the missing-file decision.
   */
  const l = tagged({ tag: readOptionalConfigJson.name, },);
  l.debug(`reading ${configPath}`,);
  try {
    /**
     Only this local binding holds the parser input.
     */
    const content = await readConfigFile(configPath,);
    return {
      loaded: true,
      value: parseConfigJson({
        configPath,
        content,
      },),
    };
  }
  catch (error: unknown) {
    if (!hasErrorCode({
      error,
      code: 'ENOENT',
    },))
      throw error;
    l.debug(`no configuration at ${configPath}: ${String(error,)}`,);
    return { loaded: false, };
  }
}

/**
 A caller naming a settings scope supplies the label shown in failures.
 */
class ScopedFileError extends Error {
  /**
   Preserve the error category when a caller prints the chain.
   */
  override readonly name = 'ScopedFileError';

  /**
   A parse error reaching this point has already discarded its input.
   */
  constructor({
    context,
    cause,
  }: {
    readonly context: string;
    readonly cause: unknown
  },) {
    super(
      `${context}: ${String(cause,)}`,
      { cause, },
    );
  }
}

/**
 Keep the caller's scope label on errors reading settings or extension configuration.

 @param path - selected global or project file

 @param label - scope as the caller describes it

 @param errorPrefix - command or extension to identify in diagnostics

 @param noun - kind of file being loaded

 @returns unvalidated JSON or undefined for a missing file

 @throws ScopedFileError when a present file cannot be read or parsed

 @example
 ```ts
 const settings = await readJsonFileOrAbsent({ path, label: 'project', errorPrefix: 'Pi', noun: 'settings' });
 ```
 */
export async function readJsonFileOrAbsent({
  path,
  label,
  errorPrefix,
  noun,
}: {
  readonly path: string;
  readonly label: string;
  readonly errorPrefix: string;
  readonly noun: 'settings' | 'config';
},): Promise<unknown> {
  try {
    /**
     The discriminant keeps a JSON null distinct from a missing file.
     */
    const result = await readOptionalConfigJson({ configPath: path, },);
    return result.loaded ? result.value : undefined;
  }
  catch (cause) {
    throw new ScopedFileError({
      context: `${errorPrefix}: failed to read ${label} ${noun} at ${path}`,
      cause,
    },);
  }
}

//endregion Optional JSON
