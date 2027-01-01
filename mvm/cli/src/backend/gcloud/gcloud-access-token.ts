/**
 The access token one Google Cloud HTTPS read sends, taken from gcloud's own
 token database while a valid token is cached there, and otherwise renewed once
 by starting `gcloud auth print-access-token`.

 No token ever appears in a message, a log line or an error from this module.

 @module
 */

import {
  GCLOUD_REMEDY,
  gcloudCommand,
  LIST_TIMEOUT_MS,
} from './config.ts';
import {
  readGcloudCachedAccessToken,
  readGcloudCoreConfiguration,
} from './gcloud-configuration.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { maskGcloudText, } from './masking.ts';
import { runProviderCommand, } from '../run-provider-command.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 The made-up token sent only to a local test server named through
 MVM_GCLOUD_COMPUTE_API_URL; it is never a gcloud token.
 */
export const GCLOUD_LOCAL_TEST_TOKEN = 'made-up-token-for-the-local-test-server';

//region Shape

/**
 A token could not be read from gcloud's cache or renewed through `gcloud`; the
 HTTP read falls back to the `gcloud` command with a line saying so.
 */
export class GcloudTokenUnavailableError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudTokenUnavailableError';
}

/**
 The access token shared by the requests of one HTTPS read.

 @example
 ```ts
 const provider = createGcloudAccessTokenProvider();
 const token = await provider.get();
 ```
 */
export type GcloudAccessTokenProvider = {
  /**
   The token to send: gcloud's cached token when one is valid for a few minutes
   more, otherwise one `gcloud auth print-access-token` run.
   */
  readonly get: () => Promise<string>;
  /**
   Renews the token after a 401, starting `gcloud` once even when several
   requests saw the same rejected token.
   */
  readonly refreshAfterUnauthorized: (rejectedToken: string,) => Promise<string>;
  /**
   Replaces every token this read used with a marker.
   */
  readonly redact: (text: string,) => string;
};

//endregion Shape

//region Factory

/**
 Makes the token provider for one HTTPS read.

 @returns the provider

 @throws {@link GcloudTokenUnavailableError} through its methods when no token
 can be obtained

 @example
 ```ts
 const provider = createGcloudAccessTokenProvider();
 ```
 */
export function createGcloudAccessTokenProvider(): GcloudAccessTokenProvider {
  /**
   Absence of a token held so far.
   */
  const NO_TOKEN: unique symbol = Symbol('NO_TOKEN: token not obtained yet',);
  /**
   Absence of a renewal in progress.
   */
  const NO_RENEWAL: unique symbol = Symbol('NO_RENEWAL: renewal not in progress',);
  /**
   State shared by this read's requests.
   */
  const state: {
    renewing: Promise<string> | typeof NO_RENEWAL;
    token: string | typeof NO_TOKEN;
  } = {
    renewing: NO_RENEWAL,
    token: NO_TOKEN,
  };
  /**
   Every token this read has held, so no message or body can repeat one.
   */
  const tokens = new Set<string>();
  /**
   Replaces every token this read used with a marker.

   @param text - text that may carry one

   @returns the text with no token of this read in it
   */
  function redactText(text: string,): string {
    /**
     Text with tokens replaced so far.
     */
    let redacted = text;
    for (const token of tokens)
      redacted = redacted.split(token,)
        .join('<masked>',);
    return redacted;
  }
  /**
   Remembers one token and returns it.

   @param obtained - token read from the database or printed by gcloud

   @returns the same token
   */
  function remember(obtained: string,): string {
    state.token = obtained;
    tokens.add(obtained,);
    return obtained;
  }
  /**
   Runs `gcloud auth print-access-token` once and keeps the token it prints.

   @returns the token

   @throws {@link GcloudTokenUnavailableError} when `gcloud` gives no token
   */
  async function runGcloudPrintAccessToken(): Promise<string> {
    try {
      /**
       What `gcloud auth print-access-token` answered.
       */
      const answer = await runProviderCommand({
        args: [
          'auth',
          'print-access-token',
        ],
        command: gcloudCommand(),
        deadlineMs: LIST_TIMEOUT_MS,
        remedy: GCLOUD_REMEDY,
      },);
      /**
       Trimmed token text.
       */
      const printed = answer.stdout
        .trim();
      if (answer.timedOut
        || ((answer.status !== undefined) && (answer.status !== 0))
        || (printed === '')
        || printed.includes(' ',)
        || printed.includes('\n',)) {
        throw new GcloudTokenUnavailableError(
          'gcloud auth print-access-token gave no usable access token',
        );
      }
      return remember(printed,);
    }
    catch (error: unknown) {
      if (error instanceof GcloudTokenUnavailableError)
        throw error;
      throw new GcloudTokenUnavailableError(
        'gcloud auth print-access-token could not be started or gave no usable access token',
        { cause: error, },
      );
    }
  }
  /**
   Starts one `gcloud auth print-access-token`, sharing a renewal already under
   way.

   @returns the new token

   @throws {@link GcloudTokenUnavailableError} when `gcloud` gives no token
   */
  async function renew(): Promise<string> {
    if (state.renewing !== NO_RENEWAL)
      return await state.renewing;
    /**
     Renewal this call started.
     */
    const started = runGcloudPrintAccessToken();
    state.renewing = started;
    try {
      /**
       New token the renewal printed.
       */
      const renewed = await started;
      state.renewing = NO_RENEWAL;
      return renewed;
    }
    catch (error: unknown) {
      state.renewing = NO_RENEWAL;
      throw error;
    }
  }
  return {
    async get(): Promise<string> {
      if (state.token !== NO_TOKEN)
        return state.token;
      try {
        /**
         Active account from gcloud's configuration files.
         */
        const { account, } = await readGcloudCoreConfiguration();
        /**
         Cached token read for that account.
         */
        const cached = readGcloudCachedAccessToken({
          account,
        },);
        if (cached.kind === 'token')
          return remember(cached.token,);
      }
      catch (error: unknown) {
        // Unreadable configuration files are a reason to renew through gcloud.
        l.debug(`gcloud's configuration for its cached token could not be read: ${redactText(maskGcloudText({
          text: caughtValueText(error,),
        },),)}`,);
        return await renew();
      }
      return await renew();
    },
    async refreshAfterUnauthorized(rejectedToken: string,): Promise<string> {
      if ((state.token !== NO_TOKEN) && (state.token !== rejectedToken))
        return state.token;
      return await renew();
    },
    redact(text: string,): string {
      return redactText(text,);
    },
  };
}

//endregion Factory

/**
 Replaces the made-up test token with a marker.

 @param text - text that may carry it

 @returns the text with the token removed

 @example
 ```ts
 redactLocalTestToken(`Bearer ${GCLOUD_LOCAL_TEST_TOKEN}`); // 'Bearer <masked>'
 ```
 */
function redactLocalTestToken(text: string,): string {
  return text.split(GCLOUD_LOCAL_TEST_TOKEN,)
    .join('<masked>',);
}

/**
 Answers the made-up local test token.

 @returns the made-up test token

 @example
 ```ts
 await getLocalToken();
 ```
 */
function getLocalToken(): Promise<string> {
  return Promise.resolve(GCLOUD_LOCAL_TEST_TOKEN,);
}

/**
 Renews the made-up local test token after a 401.

 @returns the same made-up test token

 @example
 ```ts
 await refreshLocalToken();
 ```
 */
function refreshLocalToken(): Promise<string> {
  return Promise.resolve(GCLOUD_LOCAL_TEST_TOKEN,);
}

/**
 Makes the provider used only against a local test server: every request sends
 the same made-up test token and no gcloud token database or command is read.

 @returns the provider

 @example
 ```ts
 const provider = createLocalGcloudAccessTokenProvider();
 ```
 */
export function createLocalGcloudAccessTokenProvider(): GcloudAccessTokenProvider {
  return {
    get: getLocalToken,
    refreshAfterUnauthorized: refreshLocalToken,
    redact: redactLocalTestToken,
  };
}
