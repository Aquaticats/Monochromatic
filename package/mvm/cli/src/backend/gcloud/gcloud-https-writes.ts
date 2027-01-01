/**
 Sending the Compute Engine writes mvm needs over HTTPS with `fetch`, the same
 client the reads use, so no write starts `gcloud`.

 An insert, delete or patch answers an operation, which is waited for by its
 own name through the zone's operations wait call until its status is DONE; a
 DONE operation carrying `error` becomes the refusal answer. Every request
 carries a `requestId` query parameter (Compute Engine API request IDs,
 https://cloud.google.com/compute/docs/api/how-tos/api-requests-responses#request_ids),
 derived from the method, path and body, so a repeat after a lost answer sends
 the same id and makes nothing twice.

 A refusal is classified from the fields of the answer, never from its prose:
 the HTTP status and the `error.errors[].reason` and `error.errors[].code`
 values become the codes the existing classifiers match (`QUOTA_EXCEEDED`,
 `ZONE_RESOURCE_POOL_EXHAUSTED`, `alreadyExists`, `notFound`) and the
 provider's own message fields become the words a person reads. A 5xx, a 429 or
 a broken connection answers as a call that got no answer, so the caller's
 retry asks again with the same requestId.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  createGcloudAccessTokenProvider,
  createLocalGcloudAccessTokenProvider,
  GcloudTokenUnavailableError,
} from './gcloud-access-token.ts';
import { readGcloudCoreConfiguration, } from './gcloud-configuration.ts';
import {
  COMPUTE_API_URL,
  flagValue,
  GCLOUD_COMPUTE_API_URL_ENV,
} from './gcloud-https-requests.ts';
import type { ReadContext, } from './gcloud-https-request-context.ts';
import { isLocalComputeApiUrl, } from './gcloud-https-read-flags.ts';
import { sendStep, } from './gcloud-https-write-steps.ts';
import { translateGcloudHttpsWrite, } from './gcloud-https-write-translator.ts';
import { isGcloudHttpsWriteCandidate, } from './gcloud-https-write-plan-types.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Outcomes

/**
 What the HTTPS write path answered for one gcloud command.
 */
export type GcloudHttpsWriteOutcome =
  | {
    readonly kind: 'answer';
    readonly answer: GcloudAnswer
  }
    | {
      readonly kind: 'fallback';
      readonly reason: string
    }
    | { readonly kind: 'not-write' };

//endregion Outcomes
//region Entry

/**
 Leading gcloud words named in a write's line.
 */
const WRITE_WORDS = 3;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Answers a compute write over the Compute Engine HTTPS API, or says why
 `gcloud` must run it.

 @param answerWhenAccepted - whether a delete is answered when Google returned
 its operation, without waiting for the operation to finish

 @param args - gcloud words after the executable

 @param deadlineMs - milliseconds the write may take, or omitted

 @param projectIdOf - resolves the configured project id

 @param signal - abort signal that ends the write

 @returns the answer, a fallback reason, or that this is not a write

 @example
 ```ts
 const outcome = await writeGcloudOverHttps({ args, projectIdOf });
 ```
 */
export async function writeGcloudOverHttps({
  answerWhenAccepted,
  args,
  deadlineMs,
  projectIdOf,
  quiet,
  requestId,
  signal,
}: {
  readonly answerWhenAccepted?: boolean;
  readonly args: readonly string[];
  readonly deadlineMs?: number;
  readonly projectIdOf: () => Promise<string>;
  readonly quiet?: boolean;
  readonly requestId?: string;
  readonly signal?: AbortSignal;
},): Promise<GcloudHttpsWriteOutcome> {
  if (!isGcloudHttpsWriteCandidate(args,))
    return { kind: 'not-write', };
  /**
   Local test API address from the environment, empty when unset.
   */
  const apiUrlValue = (process.env[GCLOUD_COMPUTE_API_URL_ENV] ?? '')
    .trim();
  /**
   Whether this write goes to a local test server.
   */
  const localServer = apiUrlValue !== '';
  if (localServer && (!isLocalComputeApiUrl(apiUrlValue,))) {
    return {
      kind: 'fallback',
      reason: `${GCLOUD_COMPUTE_API_URL_ENV} may name only http://127.0.0.1:<port> or http://localhost:<port>`,
    };
  }
  try {
    /**
     Active configuration, to see whether a setting changes who asks.
     */
    const configured = await readGcloudCoreConfiguration();
    if (configured.authSetting !== '') {
      return {
        kind: 'fallback',
        reason: `gcloud's ${configured.authSetting} setting changes who asks, so gcloud runs it`,
      };
    }
    /**
     Explicit `--project`, possibly the image project.
     */
    const explicitProject = flagValue({
      args,
      name: 'project',
    },);
    /**
     Project the request path names.
     */
    const project = (explicitProject !== '') ? explicitProject : await projectIdOf();
    if (project === '') {
      return {
        kind: 'fallback',
        reason: 'no project id was given for the compute API write',
      };
    }
    /**
     Translated write, or why it stays with gcloud.
     */
    const translated = translateGcloudHttpsWrite({
      args,
      project,
    },);
    if (translated.kind === 'fallback') {
      return {
        kind: 'fallback',
        reason: translated.reason,
      };
    }
    /**
     Context every request of this write shares.
     */
    const context: ReadContext = {
      baseUrl: localServer ? apiUrlValue : COMPUTE_API_URL,
      ...((deadlineMs === undefined) ? {} : {
        deadlineAt: Date.now() + deadlineMs,
        deadlineMs,
      }),
      provider: localServer
        ? createLocalGcloudAccessTokenProvider()
        : createGcloudAccessTokenProvider(),
      ...((signal === undefined) ? {} : { callerSignal: signal, }),
    };
    /**
     What the write came to.
     */
    const answer = await sendStep({
      ...((answerWhenAccepted === true) ? { answerWhenAccepted: true, } : {}),
      context,
      label: translated.label,
      project,
      ...((requestId === undefined) ? {} : { requestId, }),
      write: translated.write,
    },);
    if (quiet !== true) {
      l.info(`the Google Cloud write ${args
        .slice(
          0,
          WRITE_WORDS,
        )
        .join(' ')} went over HTTPS`,);
    }
    return {
      answer,
      kind: 'answer',
    };
  }
  catch (error: unknown) {
    if (error instanceof GcloudTokenUnavailableError) {
      return {
        kind: 'fallback',
        reason: 'no access token could be read from gcloud\'s token database or from gcloud auth print-access-token',
      };
    }
    // An unexpected failure here leaves the write to gcloud, with its reason
    // kept free of tokens and provider identifiers.
    return {
      kind: 'fallback',
      reason: `the HTTPS write could not be made (${Error.isError(error,) ? error.name : 'unknown error'})`,
    };
  }
}

//endregion Entry
