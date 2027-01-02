/**
 What the AWS backend reads from the environment, and how it runs the `aws`
 command.

 The backend's reads go over HTTPS and its writes through the AWS CLI; either
 way the sign-in stays in the CLI's own files and this backend never reads it.

 @module
 */

import { parseToolCommand, } from '../../libvirt-tools.ts';

/**
 Environment variable naming the command that runs `aws`, as a JSON array of
 non-empty strings, as `MVM_GCLOUD_COMMAND` names `gcloud`.
 */
export const AWS_COMMAND_ENV = 'MVM_AWS_COMMAND';

/**
 Environment variable naming the profile every `aws` call uses in place of
 {@link AWS_OWN_PROFILE}.
 */
export const AWS_PROFILE_ENV = 'MVM_AWS_PROFILE';

/**
 Profile every `aws` call uses when no variable names one: the sign-in made for
 mvm, which can rent machines and nothing else. The CLI's own default is never
 used unasked, since a person's default sign-in may hold every right of the
 account.
 */
export const AWS_OWN_PROFILE = 'mvm';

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
 Environment variable giving each `aws` call another deadline, in milliseconds.
 */
export const AWS_CALL_DEADLINE_ENV = 'MVM_AWS_CALL_DEADLINE_MS';

/**
 The AWS CLI's own variable for how many times it sends a request that Amazon
 refuses for coming too fast, waiting longer before each.
 */
const CLI_ATTEMPTS_ENV = 'AWS_MAX_ATTEMPTS';

/**
 Attempts mvm lets the AWS CLI make, where the environment names none.

 The CLI's own three were not enough on 2026-12-25: a first listing of the day
 asked for the on-demand price lists of 17 regions at once, and Amazon answered
 `ThrottlingException` to 15 of them after the third attempt.
 */
export const AWS_CALL_ATTEMPTS = 10;

/**
 The variables each `aws` call gets beside this process's own: the attempts
 mvm lets the CLI make, unless the environment says how many itself.

 @returns the variables to add

 @example
 ```ts
 awsCallEnvironment(); // { AWS_MAX_ATTEMPTS: '10' }
 ```
 */
export function awsCallEnvironment(): Readonly<Record<string, string>> {
  return ((process.env[CLI_ATTEMPTS_ENV]
    ?? '') === '')
    ? { [CLI_ATTEMPTS_ENV]: String(AWS_CALL_ATTEMPTS,), }
    : {};
}

/**
 Longest one `aws` call may take before mvm treats it as never ending. It is a
 last resort: the AWS CLI bounds each of its own requests, and a slow computer
 is to cost time and not a region.

 A bound of 300 s was passed on 2026-12-25, against Amazon, at a load average
 near 63: `describe-instance-types` for two far regions took longer and the
 listing left them out. One page of that call from `ap-northeast-2` took 38 s
 to arrive where `eu-west-1` took 0.9 s, and the AWS CLI took up to 64 s to
 send its first request at a load average near 115, on under 1 s of processor
 time. The same listing, whole, took 8 minutes, so 30 minutes is past what any
 one call of it can have needed.
 */
export const AWS_CALL_DEADLINE_MS = 1_800_000;

/**
 The deadline of each `aws` call.

 @returns the whole number above zero {@link AWS_CALL_DEADLINE_ENV} holds, or
 {@link AWS_CALL_DEADLINE_MS}

 @example
 ```ts
 awsCallDeadlineMs(); // 1_800_000 without the variable
 ```
 */
export function awsCallDeadlineMs(): number {
  /**
   The number the variable holds, not a number when it holds none.
   */
  const configured = Number(process.env[AWS_CALL_DEADLINE_ENV]
    ?? '',);
  return (Number.isInteger(configured,) && (configured > 0))
    ? configured
    : AWS_CALL_DEADLINE_MS;
}

/**
 Environment variable giving the wait for a machine to end another deadline,
 in milliseconds.
 */
export const AWS_WAIT_DEADLINE_ENV = 'MVM_AWS_WAIT_DEADLINE_MS';

/**
 The deadline of the wait for a machine to end after terminate.

 @returns the whole number above zero {@link AWS_WAIT_DEADLINE_ENV} holds, or
 what {@link awsCallDeadlineMs} answers

 @example
 ```ts
 awsWaitDeadlineMs(); // 1_800_000 without the variable
 ```
 */
export function awsWaitDeadlineMs(): number {
  /**
   The number the variable holds, not a number when it holds none.
   */
  const configured = Number(process.env[AWS_WAIT_DEADLINE_ENV]
    ?? '',);
  return (Number.isInteger(configured,) && (configured > 0))
    ? configured
    : awsCallDeadlineMs();
}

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

 @returns the value of {@link AWS_PROFILE_ENV}, or {@link AWS_OWN_PROFILE}

 @example
 ```ts
 awsProfile(); // 'mvm'
 ```
 */
export function awsProfile(): string {
  /**
   Profile the variable names, empty text when it names none.
   */
  const named = (process.env[AWS_PROFILE_ENV] ?? '').trim();
  return (named === '') ? AWS_OWN_PROFILE : named;
}
