/**
 The Google Cloud command, project override and listing bound that the Google
 Cloud command runner reads without loading the whole backend configuration.

 @module
 */

import { parseToolCommand, } from '../libvirt-tools.ts';

//region Command

/**
 Environment variable naming the command that runs `gcloud`, as a JSON array of
 non-empty strings, as `MVM_BEAM_COMMAND` names `beam`.
 */
export const GCLOUD_COMMAND_ENV = 'MVM_GCLOUD_COMMAND';

/**
 Advice shown when the `gcloud` command cannot be found or started.
 */
export const GCLOUD_REMEDY =
  'The gcloud backend needs the Google Cloud CLI (`gcloud`) on PATH, or MVM_GCLOUD_COMMAND set to a JSON array naming it (for example ["gcloud"]).';

/**
 The command mvm runs for every Google Cloud operation: the executable and any
 leading arguments, read from {@link GCLOUD_COMMAND_ENV} at call time so a test
 can point it at a stand-in.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 gcloudCommand(); // ['gcloud']
 ```
 */
export function gcloudCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[GCLOUD_COMMAND_ENV] ?? '';
  if (value === '') {
    return ['gcloud',];
  }
  return parseToolCommand({
    example: JSON.stringify(['gcloud',],),
    value,
    variable: GCLOUD_COMMAND_ENV,
  },);
}

//endregion Command

//region Project

/**
 Environment variable naming the project id, which takes precedence over the
 project `gcloud` itself is configured with.
 */
export const GCLOUD_PROJECT_ENV = 'MVM_GCLOUD_PROJECT';

/**
 The project id named through {@link GCLOUD_PROJECT_ENV}, or empty text when the
 environment names none.

 @returns the trimmed project id, or `''`

 @example
 ```ts
 gcloudProjectOverride(); // '' unless MVM_GCLOUD_PROJECT is set
 ```
 */
export function gcloudProjectOverride(): string {
  return (process.env[GCLOUD_PROJECT_ENV] ?? '').trim();
}

//endregion Project

//region Wait limits

/**
 Longest one `gcloud` listing command may take before mvm treats it as
 unanswered.

 The probe measured the create at 9.892 s and the delete at 52.171 s
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `2.
 Startup` and section `4. Price`); a read-only listing is bounded at sixty
 seconds, the same bound the Beam backend gives one listing read.
 */
export const LIST_TIMEOUT_MS = 60_000;

//endregion Wait limits
