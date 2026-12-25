/**
 Reading the project and account `gcloud` is configured with, and its cached
 access token, without starting `gcloud`.

 gcloud keeps the active configuration's name in `active_config`, the named
 configuration's properties in `configurations/config_<name>`, and cached access
 tokens in the SQLite database `access_tokens.db` under its configuration
 folder (the installed `gcloud` 596.0.1 source: `core/config.py` lines 235 to
 334 and `core/credentials/creds.py` lines 574 to 606). The folder is
 `CLOUDSDK_CONFIG` when set, otherwise `~/.config/gcloud`.

 No project id, account name or token ever appears in a message from here.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { DatabaseSync, } from 'node:sqlite';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { maskGcloudText, } from './masking.ts';
import { isRecord, } from './record-fields.ts';

//region Constants

/**
 Environment variable gcloud reads for its configuration folder.
 */
const GCLOUD_CONFIG_ENV = 'CLOUDSDK_CONFIG';

/**
 Environment variables gcloud reads for the active configuration name and the
 core project and account, each winning over the configuration files (installed
 gcloud 596.0.1 source: `core/configurations/named_configs.py` lines 494 to
 521 and `core/properties/types.py` lines 434 to 455).
 */
const GCLOUD_ACTIVE_CONFIG_ENV = 'CLOUDSDK_ACTIVE_CONFIG_NAME';

/**
 Environment variable naming gcloud's core project.
 */
const GCLOUD_CORE_PROJECT_ENV = 'CLOUDSDK_CORE_PROJECT';

/**
 Environment variable naming gcloud's core account.
 */
const GCLOUD_CORE_ACCOUNT_ENV = 'CLOUDSDK_CORE_ACCOUNT';

/**
 Prefix gcloud uses for auth settings that change who asks.
 */
const GCLOUD_AUTH_ENV_PREFIX = 'CLOUDSDK_AUTH_';

/**
 Auth settings that change who asks, in a configuration's [auth] section.
 */
const AUTH_SETTINGS: ReadonlySet<string> = new Set([
  'impersonate_service_account',
  'access_token_file',
  'credential_file_override',
]);

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 How many minutes before its expiry a cached token is used: a token that stops
 working during a read would cost a second round trip.
 */
const TOKEN_MIN_VALID_MINUTES = 5;

/**
 Milliseconds a cached token must stay valid beyond now to be used.
 */
export const GCLOUD_TOKEN_MIN_VALID_MS: number = TOKEN_MIN_VALID_MINUTES * MS_PER_MINUTE;

/**
 Number below which a stored expiry is in seconds rather than milliseconds.
 */
const EPOCH_SECONDS_LIMIT = 1_000_000_000_000;

/**
 Milliseconds in one second.
 */
const ONE_SECOND_MS = 1_000;

/**
 Length of the date part of gcloud's timestamp text.
 */
const TIMESTAMP_MIN_LENGTH = 19;

/**
 Character position of the day separator in gcloud's timestamp.
 */
const TIMESTAMP_DAY_SEPARATOR_INDEX = 4;

/**
 Character position of the month separator in gcloud's timestamp.
 */
const TIMESTAMP_MONTH_SEPARATOR_INDEX = 7;

/**
 Character position of the space before the time in gcloud's timestamp.
 */
const TIMESTAMP_SPACE_INDEX = 10;

//endregion Constants

//region Configuration folder

/**
 The folder gcloud keeps its configuration and token database in.

 @returns absolute folder path

 @example
 ```ts
 gcloudConfigurationFolder(); // '~/.config/gcloud' unless CLOUDSDK_CONFIG is set
 ```
 */
export function gcloudConfigurationFolder(): string {
  /**
   Explicit folder gcloud was pointed at.
   */
  const configured = process.env[GCLOUD_CONFIG_ENV];
  if ((configured !== undefined) && (configured !== ''))
    return configured;
  return join(
    homedir(),
    '.config',
    'gcloud',
  );
}

//endregion Configuration folder

//region Configuration properties

/**
 Reads a file as text, telling an absent file apart from one that could not be
 read.

 @param path - file to read

 @returns its text, or absence

 @throws Error when the file exists or may exist but cannot be read
 */
async function readTextOrAbsent(path: string,): Promise<{ readonly text?: string; }> {
  try {
    return {
      text: await readFile(
        path,
        'utf8',
      ),
    };
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return {};
    throw error;
  }
}

/**
 The name of gcloud's active named configuration: the trimmed contents of
 `active_config`, or `default` when that file is absent or empty.

 @param folder - gcloud configuration folder

 @returns active configuration name

 @throws Error when the file cannot be read
 */
async function activeConfigurationName(folder: string,): Promise<string> {
  /**
   Name the environment names, empty when it names none.
   */
  const fromEnvironment = (process.env[GCLOUD_ACTIVE_CONFIG_ENV] ?? '')
    .trim();
  if (fromEnvironment !== '')
    return fromEnvironment;
  /**
   Contents of `active_config`, absent when there is no such file.
   */
  const { text, } = await readTextOrAbsent(join(
    folder,
    'active_config',
  ),);
  /**
   Trimmed configuration name.
   */
  const name = (text ?? '')
    .trim();
  return (name === '') ? 'default' : name;
}

/**
 One configuration's `[core]` property values.

 @example
 ```ts
 const values = { account: 'user@example.com', project: 'blue-example-project' };
 ```
 */
type GcloudCoreProperties = {
  /**
   Account name configured for this configuration, empty when absent.
   */
  readonly account: string;
  /**
   Auth setting that changes who asks, named as gcloud names it, or empty.
   */
  readonly authSetting: string;
  /**
   Project id configured for this configuration, empty when absent.
   */
  readonly project: string;
};

/**
 Parses the `[core]` properties of one gcloud configuration file.

 @param text - configuration file contents

 @returns project and account found there, empty when absent
 */
function corePropertiesOf(text: string,): GcloudCoreProperties {
  /**
   Whether the [core] section is being read.
   */
  let inCore = false;
  /**
   Values read so far.
   */
  const values = {
    account: '',
    authSetting: '',
    project: '',
  };
  /**
   Section currently being read.
   */
  let section = '';
  for (const rawLine of text.split('\n',)) {
    /**
     Line without leading or trailing space.
     */
    const line = rawLine.trim();
    if ((line === '') || line.startsWith('#',)
      || line.startsWith(';',))
      continue;
    if (line.startsWith('[',)) {
      section = line.slice(
        1,
        -1,
      );
      inCore = section === 'core';
      continue;
    }
    if ((!inCore) && (section !== 'auth'))
      continue;
    /**
     Position of the property separator.
     */
    const equals = line.indexOf('=',);
    if (equals <= 0)
      continue;
    /**
     Property name without whitespace.
     */
    const key = line.slice(
      0,
      equals,
    )
      .trim();
    /**
     Property value without whitespace.
     */
    const value = line.slice(equals + 1,)
      .trim();
    if (inCore && (key === 'project'))
      values.project = value;
    if (inCore && (key === 'account'))
      values.account = value;
    if ((section === 'auth') && AUTH_SETTINGS.has(key,)
      && (value !== '')
      && (values.authSetting === ''))
      values.authSetting = `auth/${key}`;
  }
  return values;
}

/**
 The values gcloud's configuration files hold for the active configuration.

 @returns project and account, empty when unset

 @throws Error when a configuration file exists but cannot be read

 @example
 ```ts
 const { account, project } = await readGcloudCoreConfiguration();
 ```
 */
export async function readGcloudCoreConfiguration(): Promise<GcloudCoreProperties> {
  /**
   Folder gcloud keeps its configuration in.
   */
  const folder = gcloudConfigurationFolder();
  /**
   Name of the active configuration.
   */
  const name = await activeConfigurationName(folder,);
  /**
   Values the configuration files hold, empty when none stand.
   */
  const holder: { values: GcloudCoreProperties; } = {
    values: {
      account: '',
      authSetting: '',
      project: '',
    },
  };
  if (name !== 'NONE') {
    /**
     Path of the active configuration file.
     */
    const path = join(
      folder,
      'configurations',
      `config_${name}`,
    );
    /**
     Text of the active configuration file, absent when it does not exist.
     */
    const { text, } = await readTextOrAbsent(path,);
    if (text !== undefined) {
      holder.values = corePropertiesOf(text,);
    }
    else {
      /**
       Legacy properties file, used by gcloud configurations created before
       named configurations existed.
       */
      const legacy = await readTextOrAbsent(join(
        folder,
        'properties',
      ),);
      if (legacy.text !== undefined)
        holder.values = corePropertiesOf(legacy.text,);
    }
  }
  /**
   Project environment override, empty when unset.
   */
  const projectEnv = (process.env[GCLOUD_CORE_PROJECT_ENV] ?? '')
    .trim();
  /**
   Account environment override, empty when unset.
   */
  const accountEnv = (process.env[GCLOUD_CORE_ACCOUNT_ENV] ?? '')
    .trim();
  /**
   Auth setting the environment names, empty when none.
   */
  const authEnv = Object.keys(process.env,)
    .find(function authVariable(variableName,) {
      return variableName.startsWith(GCLOUD_AUTH_ENV_PREFIX,)
        && ((process.env[variableName] ?? '').trim() !== '');
    },)
    ?? '';
  return {
    account: (accountEnv === '') ? holder.values
      .account : accountEnv,
    authSetting: (authEnv === '') ? holder.values
      .authSetting : authEnv,
    project: (projectEnv === '') ? holder.values
      .project : projectEnv,
  };
}

//endregion Configuration properties

//region Token database

/**
 Parses a token expiry timestamp gcloud wrote into `access_tokens.db`. gcloud
 writes a UTC timestamp without a zone, as `2026-12-19 23:24:54.724748`.

 @param value - text or number stored in `token_expiry`

 @returns milliseconds since the Unix epoch, or NaN when it cannot be read
 */
function tokenExpiryMsOf(value: unknown,): number {
  if ((typeof value) === 'number')
    return (value < EPOCH_SECONDS_LIMIT) ? value * ONE_SECOND_MS : value;
  if ((typeof value) !== 'string')
    return Number.NaN;
  /**
   Trimmed timestamp.
   */
  const text = value.trim();
  if (text === '')
    return Number.NaN;
  /**
   Timestamp in ISO 8601 form; gcloud writes a space instead of the T and no
   zone, which SQLite and Python both treat as UTC.
   */
  const iso = ((text.length >= TIMESTAMP_MIN_LENGTH)
    && (text.charAt(TIMESTAMP_DAY_SEPARATOR_INDEX,) === '-')
    && (text.charAt(TIMESTAMP_MONTH_SEPARATOR_INDEX,) === '-')
    && (text.charAt(TIMESTAMP_SPACE_INDEX,) === ' '))
    ? `${text.replace(
      ' ',
      'T',
    )}Z`
    : text;
  return Date.parse(iso,);
}

/**
 Result of looking for a still-valid cached access token: the token, or a safe
 reason none was found.

 @example
 ```ts
 const found: GcloudCachedTokenRead = { kind: 'missing' };
 ```
 */
export type GcloudCachedTokenRead =
  | {
    readonly kind: 'no-account'
  }
    | {
      readonly kind: 'missing'
    }
    | {
      readonly kind: 'token';
      readonly token: string
    }
    | {
      readonly kind: 'unreadable'
    }
    | {
      readonly kind: 'expired'
    };

/**
 Reads the active account's cached access token from `access_tokens.db` when it
 stays valid for {@link GCLOUD_TOKEN_MIN_VALID_MS} more.

 @param account - active account name from gcloud's configuration

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the token or a safe reason none was found

 @example
 ```ts
 const cached = readGcloudCachedAccessToken({ account, nowMs: Date.now() });
 ```
 */
export function readGcloudCachedAccessToken({
  account,
  nowMs = Date.now(),
}: {
  readonly account: string;
  readonly nowMs?: number;
},): GcloudCachedTokenRead {
  if (account === '')
    return { kind: 'no-account', };
  /**
   Path of gcloud's access token database.
   */
  const path = join(
    gcloudConfigurationFolder(),
    'access_tokens.db',
  );
  try {
    /**
     Database opened read-only and closed when this scope ends.
     */
    using database = new DatabaseSync(
      path,
      {
        readOnly: true,
        timeout: 0,
      },
    );
    /**
     Row holding the active account's cached token and expiry.
     */
    const row: unknown = database.prepare(
      'SELECT access_token, token_expiry FROM access_tokens WHERE account_id = ?',
    )
      .get(account,);
    if (!isRecord(row,))
      return { kind: 'missing', };
    if (((typeof row.access_token) !== 'string') || (row.access_token
      .trim()
      === ''))
      return { kind: 'missing', };
    /**
     Expiry of the cached token in milliseconds.
     */
    const expiryMs = tokenExpiryMsOf(row.token_expiry,);
    if ((!Number.isFinite(expiryMs,)) || ((expiryMs - nowMs) < GCLOUD_TOKEN_MIN_VALID_MS))
      return { kind: 'expired', };
    return {
      kind: 'token',
      token: row.access_token
        .trim(),
    };
  }
  catch (error: unknown) {
    // A missing, locked or damaged token database is not a failure of the read
    // itself: gcloud can still renew its token.
    l.debug(`gcloud's token database could not be read: ${maskGcloudText({
      text: caughtValueText(error,),
    },)}`,);
    return { kind: 'unreadable', };
  }
}

//endregion Token database
