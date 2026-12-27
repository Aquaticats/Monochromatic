/**
 Amazon credentials for direct requests: one `aws configure export-credentials`
 call per profile, kept in memory only until shortly before their `Expiration`,
 shared by every request that starts at once.

 No access key, secret key, session token or account number appears in a
 message, a log line or an error from this module.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { runProviderCommand, } from '../run-provider-command.ts';
import {
  AWS_CALL_DEADLINE_ENV,
  AWS_REMEDY,
  awsCallDeadlineMs,
  awsCallEnvironment,
  awsCommand,
  awsProfile,
} from './config.ts';
import {
  AwsCallError,
  awsFailureOf,
} from './failure.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Shape

/**
 Credentials one direct request signs with.
 */
export type AwsCredentials = {
  readonly accessKeyId: string;
  readonly secretAccessKey: string;
  readonly sessionToken: string;
  /**
   When Amazon says the credentials stop working, in milliseconds since the
   Unix epoch.
   */
  readonly expiresAtMs: number;
};

/**
 A source of credentials every direct request of one read asks.
 */
export type AwsCredentialsProvider = {
  /**
   Credentials valid for a while, from memory or one `export-credentials` call.

   @returns the credentials

   @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

   @throws {@link AwsCallError} when the command fails or gives nothing usable
   */
  readonly get: () => Promise<AwsCredentials>;
};

/**
 Minutes before `Expiration` credentials are asked for again. Five minutes
 leaves time for a call already under way to end before the credentials do; the
 Google Cloud token cache keeps the same five minutes for the same reason
 (`gcloud-configuration.ts`, `TOKEN_MIN_VALID_MINUTES`).
 */
const RENEW_BEFORE_MINUTES = 5;

/**
 How long before `Expiration` credentials are asked for again.
 */
const RENEW_BEFORE_MS = RENEW_BEFORE_MINUTES * MS_PER_MINUTE;

/**
 The call as messages name it.
 */
const EXPORT_WHAT = 'configure export-credentials';

/**
 Sentinel meaning no credentials are held in memory.
 */
const NO_HELD_CREDENTIALS: unique symbol = Symbol('export-credentials has not answered yet');

/**
 Sentinel meaning no export-credentials call is under way.
 */
const NO_CALL: unique symbol = Symbol('export-credentials call is not under way');

//endregion Shape

//region Parsing

/**
 Reads the JSON `aws configure export-credentials` prints.

 @param printed - its standard output

 @returns the credentials

 @throws {@link AwsCallError} when the JSON holds no usable credentials
 */
function credentialsOfPrinted(printed: string,): AwsCredentials {
  try {
    /**
     Parsed JSON value.
     */
    const parsed: unknown = JSON.parse(printed,);
    if (!isRecord(parsed,)) {
      throw new Error('not an object',);
    }
    /**
     The four fields a request needs.
     */
    const {
      AccessKeyId: accessKeyId,
      Expiration: expiration,
      SecretAccessKey: secretAccessKey,
      SessionToken: sessionToken,
    } = parsed;
    if (((typeof accessKeyId) !== 'string') || (accessKeyId === '')
      || ((typeof secretAccessKey) !== 'string')
      || (secretAccessKey === '')
      || ((typeof sessionToken) !== 'string')
      || (sessionToken === '')
      || ((typeof expiration) !== 'string')) {
      throw new Error('missing fields',);
    }
    /**
     Expiration in milliseconds, or NaN when it is no time.
     */
    const expiresAtMs = Date.parse(expiration,);
    if (!Number.isFinite(expiresAtMs,)) {
      throw new Error('bad expiration',);
    }
    return {
      accessKeyId,
      expiresAtMs,
      secretAccessKey,
      sessionToken,
    };
  }
  catch (error: unknown) {
    // The parser's message may quote the text, which holds the keys, so only its class is logged.
    /**
     Class name of the parse failure.
     */
    const kind = Error.isError(error,) ? error.name : 'parse failure';
    l.debug(`aws ${EXPORT_WHAT}: ${kind}`,);
    throw new AwsCallError(`aws ${EXPORT_WHAT} printed something that is not usable credentials`,);
  }
}

//endregion Parsing

//region Provider

/**
 Runs `aws configure export-credentials` once.

 @returns the credentials it printed

 @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

 @throws {@link AwsCallError} when the call fails or prints nothing usable
 */
async function exportCredentials(): Promise<AwsCredentials> {
  /**
   Profile every call names.
   */
  const profile = awsProfile();
  /**
   Milliseconds the command may run.
   */
  const deadlineMs = awsCallDeadlineMs();
  /**
   Moment the credential command starts.
   */
  const exportStarted = performance.now();
  /**
   What the command answered.
   */
  const answer = await runProviderCommand({
    args: [
      'configure',
      'export-credentials',
      '--profile',
      profile,
    ],
    command: awsCommand(),
    deadlineMs,
    env: awsCallEnvironment(),
    remedy: AWS_REMEDY,
  },);
  l.debug(`aws timing configure export-credentials: credentialMs=${(performance.now() - exportStarted).toFixed(1,)}`,);
  if (answer.timedOut) {
    throw new AwsCallError(
      `aws ${EXPORT_WHAT} did not finish before its ${String(deadlineMs,)}ms deadline; set ${AWS_CALL_DEADLINE_ENV} to give it longer`,
    );
  }
  if (answer.status !== 0) {
    throw awsFailureOf({
      profile,
      said: answer.stderr,
      ...((answer.status === undefined) ? {} : { status: answer.status, }),
      what: EXPORT_WHAT,
    },);
  }
  return credentialsOfPrinted(answer.stdout,);
}

/**
 Makes a provider that asks the AWS CLI once and keeps the credentials in memory.

 The first caller asks; callers that arrive while that call stands wait for it
 and share its answer. A call that fails clears itself so the next caller asks
 again.

 @returns the provider

 @example
 ```ts
 const provider = createAwsCredentialsProvider();
 const credentials = await provider.get();
 ```
 */
export function createAwsCredentialsProvider(): AwsCredentialsProvider {
  /**
   Credentials held in memory and the call under way.
   */
  const state: {
    asked: Promise<AwsCredentials> | typeof NO_CALL;
    held: AwsCredentials | typeof NO_HELD_CREDENTIALS;
  } = {
    asked: NO_CALL,
    held: NO_HELD_CREDENTIALS,
  };
  /**
   Asks the CLI once, keeps its answer and clears the standing call on both
   outcomes.

   @returns the credentials that call printed

   @throws {@link AwsSignInError} when nobody is signed in or the sign-in has ended

   @throws {@link AwsCallError} when the call fails or prints nothing usable
   */
  async function askOnce(): Promise<AwsCredentials> {
    try {
      /**
       Credentials the call printed.
       */
      const credentials = await exportCredentials();
      state.held = credentials;
      state.asked = NO_CALL;
      return credentials;
    }
    catch (error: unknown) {
      state.asked = NO_CALL;
      l.debug(`aws ${EXPORT_WHAT} failed: ${caughtValueText(error,)}`,);
      throw error;
    }
  }
  return {
    async get(): Promise<AwsCredentials> {
      /**
       Credentials held in memory, when there are any.
       */
      const { held, } = state;
      if ((held !== NO_HELD_CREDENTIALS)
        && ((held.expiresAtMs - RENEW_BEFORE_MS) > Date.now())) {
        return held;
      }
      /**
       Call already under way, when there is one.
       */
      const pending = state.asked;
      if (pending !== NO_CALL) {
        return await pending;
      }
      /**
       New call this caller starts.
       */
      const started = askOnce();
      state.asked = started;
      return await started;
    },
  };
}

/**
 The provider every direct request uses unless one is handed in.
 */
const sharedProvider = createAwsCredentialsProvider();

/**
 The shared credentials provider of this process.

 @returns the provider

 @example
 ```ts
 const credentials = await awsCredentialsProvider().get();
 ```
 */
export function awsCredentialsProvider(): AwsCredentialsProvider {
  return sharedProvider;
}

//endregion Provider
