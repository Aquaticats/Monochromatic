/**
 Helpers that resolve repository placeholders, path entries and the inherited
 environment.

 @module
 */

import {
  realpath,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  EnvironmentDeclarationError,
} from './declaration-types.ts';

//region Constants

/**
 Separator between executable search path entries.
 */
const PATH_SEPARATOR = ':';

/**
 Placeholder for the checkout root in a repository variable value.
 */
const ROOT_PLACEHOLDER = '{{root}}';

/**
 Placeholder for the canonical home directory in a repository variable value.
 */
const HOME_PLACEHOLDER = '{{home}}';

/**
 Sentinel for an unset home directory.
 */
const NO_HOME: unique symbol = Symbol(
  'home directory variable is absent from the caller environment',
);

//endregion Constants

//region Home

/**
 Canonicalizes the home directory for a declaration placeholder.

 @param home - home directory text from the environment

 @returns canonical home path, falling back to the resolved spelling when canonicalization fails

 @example
 ```ts
 const home = await canonicalHome({ home: '/home/user' });
 ```
 */
async function canonicalHome(
  { home, }: { readonly home: string; },
): Promise<string> {
  try {
    return await realpath(home,);
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    return resolve(home,);
  }
}

/**
 Canonicalizes HOME when the caller sets it.

 @param env - caller environment

 @returns canonical home path or {@link NO_HOME}

 @throws EnvironmentDeclarationError when HOME is set but cannot be resolved

 @example
 ```ts
 const home = await canonicalHomeIfSet({ env: process.env });
 ```
 */
async function canonicalHomeIfSet(
  { env, }: { readonly env: Readonly<NodeJS.ProcessEnv>; },
): Promise<string | typeof NO_HOME> {
  /**
   Home directory text from the caller environment.
   */
  const home = env.HOME;
  if ((home === undefined) || (home === ''))
    return NO_HOME;
  try {
    return await canonicalHome({ home, },);
  }
  catch (error) {
    throw new EnvironmentDeclarationError({
      message: `cannot resolve HOME ${home}: ${caughtValueText(error,)}`,
    },);
  }
}

//endregion Home

//region Variables

/**
 Replaces the repository placeholders in one variable value.

 @param value - raw declaration value

 @param root - absolute checkout root

 @param home - canonical home directory when the caller sets one

 @returns value with every placeholder replaced

 @throws EnvironmentDeclarationError when `{{home}}` appears without a home directory

 @example
 ```ts
 const value = replacePlaceholders({
   value: '{{root}}/file',
   root: '/repo',
   home: '/home/user',
 });
 ```
 */
function replacePlaceholders(
  {
    value,
    root,
    home,
  }: {
    readonly value: string;
    readonly root: string;
    readonly home?: string;
  },
): string {
  /**
   Value with the checkout root placeholder already replaced.
   */
  const withRoot = value.replaceAll(
    ROOT_PLACEHOLDER,
    root,
  );
  if (!withRoot.includes(HOME_PLACEHOLDER,))
    return withRoot;
  if (home === undefined) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration variable ${JSON.stringify(value,)} uses {{home}}, but HOME is not set`,
    },);
  }
  return withRoot.replaceAll(
    HOME_PLACEHOLDER,
    home,
  );
}

/**
 Resolves every repository declaration variable against the checkout root and home.

 @param variables - raw repository declaration variables

 @param root - absolute checkout root

 @param env - caller environment supplying HOME

 @returns variables with placeholders replaced

 @throws EnvironmentDeclarationError when a placeholder cannot be resolved

 @example
 ```ts
 const variables = await resolveRepositoryVariables({ variables, root, env: process.env });
 ```
 */
export async function resolveRepositoryVariables(
  {
    variables,
    root,
    env,
  }: {
    readonly variables: Readonly<Record<string, string>>;
    readonly root: string;
    readonly env: Readonly<NodeJS.ProcessEnv>;
  },
): Promise<Record<string, string>> {
  /**
   Canonical home directory or the unset-home sentinel.
   */
  const canonical = await canonicalHomeIfSet({ env, },);
  /**
   Variables with placeholders replaced.
   */
  const resolved: Record<string, string> = {};
  for (const [name, value] of Object.entries(variables,)) {
    resolved[name] = replacePlaceholders({
      value,
      root,
      ...(((typeof canonical) === 'symbol') ? {} : { home: canonical, }),
    },);
  }
  return resolved;
}

//endregion Variables

//region Path entries

/**
 Resolves checkout-relative directory entries to absolute directories.

 @param root - absolute checkout root

 @param entries - checkout-relative directory entries

 @returns absolute directory paths in declaration order

 @example
 ```ts
 const entries = resolvePathEntries({ root, entries: ['.cache/chromapm-bin'] });
 ```
 */
export function resolvePathEntries(
  {
    root,
    entries,
  }: {
    readonly root: string;
    readonly entries: readonly string[];
  },
): string[] {
  /**
   Absolute directory paths in declaration order.
   */
  const resolved: string[] = [];
  for (const entry of entries) {
    resolved.push(join(
      root,
      entry,
    ),);
  }
  return resolved;
}

/**
 Copies the inherited environment as string entries only.

 @param env - environment from the caller

 @returns string-only environment map

 @example
 ```ts
 const inherited = copyDefinedEnvironment({ env: process.env });
 ```
 */
export function copyDefinedEnvironment(
  { env, }: { readonly env: Readonly<NodeJS.ProcessEnv>; },
): Record<string, string> {
  /**
   String-only environment map being filled.
   */
  const result: Record<string, string> = {};
  for (const [name, value] of Object.entries(env,)) {
    if ((typeof value) === 'string')
      result[name] = value;
  }
  return result;
}

/**
 Builds the final `PATH` entries from declared prefixes and the inherited path.

 @param prefixes - declared absolute prefix directories

 @param inheritedPath - caller `PATH` string when set

 @returns ordered unique `PATH` entries

 @example
 ```ts
 const entries = buildPathEntries({ prefixes: ['/repo/.cache/bin'], inheritedPath: '/usr/bin' });
 ```
 */
export function buildPathEntries(
  {
    prefixes,
    inheritedPath,
  }: {
    readonly prefixes: readonly string[];
    readonly inheritedPath?: string;
  },
): string[] {
  /**
   Unique directory entries in final search order.
   */
  const entries = new Map<string, string>();
  for (const directory of prefixes)
    entries.set(
      directory,
      directory,
    );
  if ((inheritedPath !== undefined) && (inheritedPath !== '')) {
    for (const directory of inheritedPath.split(PATH_SEPARATOR,)) {
      if (!entries.has(directory,))
        entries.set(
          directory,
          directory,
        );
    }
  }
  return Array.from(entries.values(),);
}

//endregion Path entries
