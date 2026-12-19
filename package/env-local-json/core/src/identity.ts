/**
 Decryption identity resolution from sops's environment variables, then the age
 identity file under the monochromatic-dev configuration directory, with a
 fallback to the legacy mise configuration directory when the new file is
 missing.

 The order is an existing `SOPS_AGE_KEY_FILE`, `SOPS_AGE_KEY`, then
 `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/age.txt`, then
 `${XDG_CONFIG_HOME:-$HOME/.config}/mise/age.txt`. Missing identities name
 every candidate consulted.

 @module
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  AGE_IDENTITY_FILE_NAME,
  CURATED_CHILD_ENV_NAMES,
  CURATED_EDITOR_ENV_NAMES,
  LEGACY_MISE_CONFIG_DIRECTORY_NAME,
  MONOCHROMATIC_DEV_CONFIG_DIRECTORY_NAME,
} from './constants.ts';
import { isNonBlank, } from './environment.ts';
import { EnvLocalJsonMissingIdentityError, } from './errors.ts';
import type { EnvLocalJsonEnvironment, } from './types.ts';

//region Constants

/**
 Logger for identity candidate decisions; names variables and paths only.
 */
const identityLogger = tagged({ tag: 'envLocalJsonIdentity', },);

//endregion Constants

//region Types

/**
 Environment name or configuration root that supplied the identity.
 */
export type SopsIdentitySource =
  | 'SOPS_AGE_KEY_FILE'
    | 'SOPS_AGE_KEY'
    | 'monochromatic-dev-xdg-config-home'
    | 'monochromatic-dev-home-config'
    | 'legacy-mise-xdg-config-home'
    | 'legacy-mise-home-config';

/**
 One default age identity file path and where it came from.
 */
export type AgeIdentityLocation = {
  /**
   Absolute path of the age identity file.
   */
  readonly path: string;

  /**
   Configuration root that supplied the path.
   */
  readonly source: SopsIdentitySource;
};

/**
 The preferred age identity path and its legacy fallback.
 */
export type AgeIdentityLocations = {
  /**
   Identity path under the monochromatic-dev configuration directory.
   */
  readonly preferred: AgeIdentityLocation;

  /**
   Legacy identity path under the mise configuration directory.
   */
  readonly legacy: AgeIdentityLocation;
};

/**
 Resolved decryption identity.

 `value` holds the inline age key for `inline` identities and the identity
 file path for `file` identities. Neither errors nor logs ever include it.
 */
export type SopsIdentity = {
  /**
   Whether `value` is inline key material or an identity file path.
   */
  readonly kind: 'inline' | 'file';

  /**
   Candidate that supplied this identity.
   */
  readonly source: SopsIdentitySource;

  /**
   Inline key material or identity file path.
   */
  readonly value: string;
};

/**
 Options for {@link resolveSopsIdentity}.
 */
export type ResolveSopsIdentityOptions = {
  /**
   Environment whose identity names are consulted.
   */
  readonly env: EnvLocalJsonEnvironment;

  /**
   Home directory used for the default configuration path.
   */
  readonly home: string;
};

/**
 Options for {@link buildSopsChildEnv}.
 */
export type BuildSopsChildEnvOptions = {
  /**
   Parent environment to copy curated names from.
   */
  readonly env: EnvLocalJsonEnvironment;

  /**
   Home directory forwarded when the parent environment has no `HOME`.
   */
  readonly home: string;

  /**
   Identity to expose to the sops child.
   */
  readonly identity: SopsIdentity;

  /**
   Whether editor selection variables are needed for interactive editing.
   */
  readonly interactive?: boolean;
};

//endregion Types

//region Predicates

/**
 Whether the named file exists as a regular file.

 @param path - candidate identity path

 @returns `true` when the path stats as a regular file

 @example
 ```ts
 await isExistingFile({ path: identityPath });
 ```
 */
async function isExistingFile({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     Metadata of the candidate path.
     */
    const metadata = await stat(path,);
    return metadata.isFile();
  }
  catch (error) {
    identityLogger.debug(
      `identity candidate ${path} is not usable: ${caughtValueText(error,)}`,
    );
    return false;
  }
}

/**
 Describes whether a candidate environment variable is set, without echoing
 its value.

 @param value - raw environment value

 @returns short state description for the missing-identity report

 @example
 ```ts
 describeEnvironmentState(undefined); // 'unset'
 ```
 */
function describeEnvironmentState(value: unknown,): string {
  if (value === undefined)
    return 'unset';
  if (!isNonBlank(value,))
    return 'set but blank';
  return 'set';
}

//endregion Predicates

//region Configuration directory

/**
 Resolves the default age identity paths under the XDG configuration root or
 the home directory's `.config` directory.

 @param env - environment holding the optional XDG configuration override

 @param home - fallback home directory

 @returns preferred and legacy identity locations with their sources

 @example
 ```ts
 defaultAgeIdentityLocations({ env, home });
 // { preferred: { path: '/home/user/.config/monochromatic-dev/age.txt', ... }, ... }
 ```
 */
export function defaultAgeIdentityLocations({
  env,
  home,
}: {
  readonly env: EnvLocalJsonEnvironment;
  readonly home: string;
},): AgeIdentityLocations {
  /**
   XDG configuration root, when set.
   */
  const xdg = env.XDG_CONFIG_HOME;
  if (isNonBlank(xdg,)) {
    return {
      preferred: {
        path: join(
          xdg,
          MONOCHROMATIC_DEV_CONFIG_DIRECTORY_NAME,
          AGE_IDENTITY_FILE_NAME,
        ),
        source: 'monochromatic-dev-xdg-config-home',
      },
      legacy: {
        path: join(
          xdg,
          LEGACY_MISE_CONFIG_DIRECTORY_NAME,
          AGE_IDENTITY_FILE_NAME,
        ),
        source: 'legacy-mise-xdg-config-home',
      },
    };
  }
  /**
   Default configuration root under the home directory.
   */
  const configRoot = join(
    home,
    '.config',
  );
  return {
    preferred: {
      path: join(
        configRoot,
        MONOCHROMATIC_DEV_CONFIG_DIRECTORY_NAME,
        AGE_IDENTITY_FILE_NAME,
      ),
      source: 'monochromatic-dev-home-config',
    },
    legacy: {
      path: join(
        configRoot,
        LEGACY_MISE_CONFIG_DIRECTORY_NAME,
        AGE_IDENTITY_FILE_NAME,
      ),
      source: 'legacy-mise-home-config',
    },
  };
}

//endregion Configuration directory

//region Identity resolution

/**
 Resolves the decryption identity from sops's environment variables, then the
 monochromatic-dev configuration directory's `age.txt`, falling back to the
 legacy mise directory's `age.txt` when the new file is missing.

 @param env - environment holding identity variables

 @param home - home directory for the default identity paths

 @returns first usable inline or file identity

 @throws EnvLocalJsonMissingIdentityError when every candidate is unusable;
 the error lists all candidates and their state, never key material

 @example
 ```ts
 const identity = await resolveSopsIdentity({ env: process.env, home: os.homedir() });
 ```
 */
export async function resolveSopsIdentity({
  env,
  home,
}: ResolveSopsIdentityOptions,): Promise<SopsIdentity> {
  /**
   Ordered descriptions of every candidate consulted, for the error report.
   */
  const candidates: string[] = [];

  /**
   Identity file named by sops's own file variable.
   */
  const sopsKeyFile = env.SOPS_AGE_KEY_FILE;
  if (isNonBlank(sopsKeyFile,)) {
    if (await isExistingFile({ path: sopsKeyFile, },)) {
      identityLogger.debug(`using SOPS_AGE_KEY_FILE ${sopsKeyFile}`,);
      return {
        kind: 'file',
        source: 'SOPS_AGE_KEY_FILE',
        value: sopsKeyFile,
      };
    }
    candidates.push(`SOPS_AGE_KEY_FILE (${sopsKeyFile}, missing)`,);
  }
  else {
    candidates.push(`SOPS_AGE_KEY_FILE (${describeEnvironmentState(sopsKeyFile,)})`,);
  }

  /**
   Inline key from sops's own variable.
   */
  const sopsInlineKey = env.SOPS_AGE_KEY;
  if (isNonBlank(sopsInlineKey,)) {
    identityLogger.debug('using SOPS_AGE_KEY as inline identity',);
    return {
      kind: 'inline',
      source: 'SOPS_AGE_KEY',
      value: sopsInlineKey,
    };
  }
  candidates.push(`SOPS_AGE_KEY (${describeEnvironmentState(sopsInlineKey,)})`,);

  /**
   Preferred and legacy default identity locations.
   */
  const {
    preferred,
    legacy,
  } = defaultAgeIdentityLocations({
    env,
    home,
  },);

  if (await isExistingFile({ path: preferred.path, },)) {
    identityLogger.debug(`using monochromatic-dev identity ${preferred.path}`,);
    return {
      kind: 'file',
      source: preferred.source,
      value: preferred.path,
    };
  }
  candidates.push(`${preferred.path} (monochromatic-dev identity default, missing)`,);

  if (await isExistingFile({ path: legacy.path, },)) {
    identityLogger.debug(`using legacy mise identity ${legacy.path}`,);
    return {
      kind: 'file',
      source: legacy.source,
      value: legacy.path,
    };
  }
  candidates.push(`${legacy.path} (legacy mise identity fallback, missing)`,);

  throw new EnvLocalJsonMissingIdentityError({ candidates, },);
}

//endregion Identity resolution

//region Child environment

/**
 Builds the curated environment passed to every sops child process.

 Only the named allow-list, the identity variable, and (for interactive
 editing) the editor selection variables reach sops; unrelated credentials
 in the parent environment never do.

 @param env - parent environment

 @param home - home directory forwarded when the parent lacks `HOME`

 @param identity - identity chosen by {@link resolveSopsIdentity}

 @param interactive - whether editor selection variables are forwarded

 @returns read-only child environment

 @example
 ```ts
 const childEnv = buildSopsChildEnv({ env: process.env, home: os.homedir(), identity });
 ```
 */
export function buildSopsChildEnv({
  env,
  home,
  identity,
  interactive = false,
}: BuildSopsChildEnvOptions,): Readonly<Record<string, string>> {
  /**
   Curated child environment being assembled.
   */
  const childEnv: Record<string, string> = {};

  for (const name of CURATED_CHILD_ENV_NAMES) {
    if (name === 'HOME')
      continue;
    /**
     Parent value for this allow-listed name.
     */
    const value = env[name];
    if (isNonBlank(value,))
      childEnv[name] = value;
  }

  /**
   Parent home if set, otherwise the caller-provided home.
   */
  const parentHome = env.HOME;
  childEnv.HOME = isNonBlank(parentHome,)
    ? parentHome
    : home;

  if (childEnv.PATH === undefined) {
    /**
     Windows-cased PATH fallback from the parent environment.
     */
    const windowsPath = env.Path;
    if (isNonBlank(windowsPath,))
      childEnv.PATH = windowsPath;
  }

  if (interactive) {
    for (const name of CURATED_EDITOR_ENV_NAMES) {
      /**
       Parent value for this editor variable.
       */
      const value = env[name];
      if (isNonBlank(value,))
        childEnv[name] = value;
    }
  }

  if (identity.kind === 'inline')
    childEnv.SOPS_AGE_KEY = identity.value;
  else
    childEnv.SOPS_AGE_KEY_FILE = identity.value;

  return childEnv;
}

//endregion Child environment
