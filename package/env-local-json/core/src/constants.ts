/**
 Shared names and bounds for the encrypted environment store reader.

 @module
 */

//region Store and identity names

/**
 File name of the sops/age-encrypted environment store.
 */
export const STORE_FILE_NAME = '.env.local.json';

/**
 Environment variable that overrides store discovery with an authoritative
 explicit path.
 */
export const ENV_PATH_VARIABLE_NAME = 'ENV_LOCAL_JSON_PATH';

/**
 File name of the age identity inside a configuration directory.
 */
export const AGE_IDENTITY_FILE_NAME = 'age.txt';

/**
 Directory under the XDG configuration root that holds this repository's
 configuration, including the age identity.
 */
export const MONOCHROMATIC_DEV_CONFIG_DIRECTORY_NAME = 'monochromatic-dev';

/**
 Legacy directory under the XDG configuration root that holds the older mise
 age identity, read as a fallback when the new identity file is missing.
 */
export const LEGACY_MISE_CONFIG_DIRECTORY_NAME = 'mise';

/**
 Key groups that prove a parsed store carries sops metadata for a supported
 backend.
 */
export const SOPS_KEY_GROUPS: readonly string[] = [
  'age',
  'pgp',
  'kms',
  'gcp_kms',
  'azure_kv',
  'hc_vault',
];

/**
 Prefix sops leaves on values it could not decrypt. A decrypted store must
 never contain one.
 */
export const SOPS_ENCRYPTED_VALUE_PREFIX = 'ENC[';

//endregion Store and identity names

//region Bounds

/**
 Deadline for one sops child process of the reader.

 Measured on 2026-11-27T18:30:20-05:00 on this machine as it was found (load
 average 9.46 over the minute, four other Pi runs and two other Claude runs in
 the process list), over 20 calls per arm: a `sops --decrypt` child took
 slowest 11.9 ms, and a whole `readEnvLocalJson` call against a disposable
 store slowest 78.4 ms. Fifteen seconds is 191 times that slowest read, so only
 a stalled disk reaches it: a 4 KiB write-and-sync probe saw 2,564 ms on
 2026-11-17.
 */
export const SOPS_TIMEOUT_MS = 15_000;

/**
 Maximum bytes captured from one sops child process.
 */
export const MAX_SOPS_OUTPUT_BYTES: number = (2 ** 10) * (2 ** 10)
  * (2 ** 2);

/**
 Environment names copied into the curated child environment. Anything else,
 including credentials for other backends, stays out of the child.
 */
export const CURATED_CHILD_ENV_NAMES: readonly string[] = [
  'PATH',
  'HOME',
  'XDG_CONFIG_HOME',
  'TMPDIR',
  'LANG',
  'LANGUAGE',
  'LC_ALL',
  'LC_CTYPE',
];

/**
 Interactive-only environment names copied for the `edit` CLI so the user's
 chosen editor is preserved.
 */
export const CURATED_EDITOR_ENV_NAMES: readonly string[] = [
  'EDITOR',
  'VISUAL',
] as const;

//endregion Bounds
