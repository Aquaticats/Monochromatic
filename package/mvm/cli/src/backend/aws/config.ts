/**
 What the AWS backend reads from the environment, and how it runs the `aws`
 command.

 The backend drives the AWS CLI rather than the HTTP APIs, so the sign-in stays
 in the CLI's own files and this backend never reads it.

 @module
 */

import { parseToolCommand, } from '../../libvirt-tools.ts';

/**
 Environment variable naming the command that runs `aws`, as a JSON array of
 non-empty strings, as `MVM_GCLOUD_COMMAND` names `gcloud`.
 */
export const AWS_COMMAND_ENV = 'MVM_AWS_COMMAND';

/**
 Environment variable naming the profile every `aws` call uses; unset leaves the
 choice to the AWS CLI.
 */
export const AWS_PROFILE_ENV = 'MVM_AWS_PROFILE';

/**
 Environment variable naming an instance type outright, the backend's word for
 `--server-type`.
 */
export const AWS_INSTANCE_TYPE_ENV = 'MVM_AWS_INSTANCE_TYPE';

/**
 Advice shown when the `aws` command cannot be found or started.
 */
export const AWS_REMEDY =
  'The aws backend needs the AWS CLI version 2 (`aws`) on PATH, or MVM_AWS_COMMAND set to a JSON array naming it (for example ["aws"]).';

/**
 Region asked about the account as a whole: which regions are enabled, and the
 Price List Query API, which answers in few regions whatever region it is asked
 about.
 */
export const AWS_ACCOUNT_REGION = 'us-east-1';

/**
 Longest one `aws` call may take before mvm treats it as unanswered.

 On 2026-12-25, with a load average near 120, sixteen calls of AWS CLI 2.37.9
 against a server on the same computer took 164 s, about ten seconds each. A
 price list or instance type call pages through many requests, so the bound is
 thirty times one such call. No call against Amazon has been timed.
 */
export const AWS_CALL_TIMEOUT_MS = 300_000;

/**
 The command mvm runs for every AWS operation, read at call time so a test can
 point it at a stand-in.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 awsCommand(); // ['aws']
 ```
 */
export function awsCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[AWS_COMMAND_ENV] ?? '';
  if (value === '')
    return ['aws',];
  return parseToolCommand({
    example: JSON.stringify(['aws',],),
    value,
    variable: AWS_COMMAND_ENV,
  },);
}

/**
 The profile every call names.

 @returns the value of {@link AWS_PROFILE_ENV}, or empty text

 @example
 ```ts
 awsProfile(); // ''
 ```
 */
export function awsProfile(): string {
  return (process.env[AWS_PROFILE_ENV] ?? '').trim();
}
