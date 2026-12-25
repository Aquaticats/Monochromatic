/**
 Turning a Compute Engine refusal into the answer gcloud would have given.

 @module
 */

import { isRecord, } from './record-fields.ts';
import { UNAUTHORIZED_STATUS, } from './gcloud-https-requests.ts';
import type { GcloudAccessTokenProvider, } from './gcloud-access-token.ts';
import type { GcloudAnswer, } from './runner.ts';

/**
 Extracts the provider's own message and error reasons from an error body,
 without any token.

 @param provider - token provider whose tokens are masked
 
 @param inBody - response body
 
 @returns safe provider words, empty when none
 
 @example
 ```ts
 providerWords({ provider, inBody: '{}' });
 ```
 */
function providerWords({
  inBody,
  provider,
}: {
  readonly inBody: string;
  readonly provider: GcloudAccessTokenProvider;
},): string {
  /**
   Words collected from the answer.
   */
  const lines: string[] = [];
  try {
    /**
     Parsed error body.
     */
    const parsed: unknown = JSON.parse(inBody,);
    if (isRecord(parsed,) && isRecord(parsed.error,)) {
      /**
       Error object of the API answer.
       */
      const {error} = parsed;
      if (((typeof error.message) === 'string') && (error.message !== ''))
        lines.push(error.message,);
      if (((typeof error.status) === 'string') && (error.status !== ''))
        lines.push(`status: ${error.status}`,);
      for (const entry of Array.isArray(error.errors,) ? error.errors : []) {
        if (!isRecord(entry,))
          continue;
        /**
         Reason code the entry carries.
         */
        const reason = ((typeof entry.reason) === 'string')
          ? entry.reason
          : (((typeof entry.code) === 'string') ? entry.code : '');
        /**
         Message the entry carries.
         */
        const message = ((typeof entry.message) === 'string') ? entry.message : '';
        if ((reason !== '') && (message !== '')
          && (!lines.includes(message,)))
          lines.push(`${reason}: ${message}`,);
        else if ((reason !== '') && (lines.length === 0))
          lines.push(reason,);
      }
      if (((typeof error.status) === 'string') && (error.status === 'UNAUTHENTICATED'))
        lines.push('run `gcloud auth login` to sign in again',);
    }
  }
  catch (error: unknown) {
    // A body that is not JSON is quoted as it arrived below.
    if (Error.isError(error,)) lines.push('',);
  }
  if (lines.length === 0)
    lines.push(inBody.trim(),);
  return provider.redact(lines
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .join('; ',),);
}

/**
 Turns a non-2xx answer into the answer `gcloud` would have given.

 @param provider - token provider whose tokens are masked

 @param status - HTTP status

 @param label - gcloud operation label, such as `compute.instances.list`

 @param inBody - response body

 @returns the refusal answer

 @example
 ```ts
 refusalAnswer({ inBody: '', label: 'compute.zones.list', provider, status: 404 });
 ```
 */
export function refusalAnswer({
  inBody,
  label,
  provider,
  status,
}: {
  readonly inBody: string;
  readonly label: string;
  readonly provider: GcloudAccessTokenProvider;
  readonly status: number;
},): GcloudAnswer {
  /**
   Provider words, without any token.
   */
  const words = providerWords({
    inBody,
    provider,
  },);
  /**
   Sign-in advice a 401 needs.
   */
  const signIn = ((status === UNAUTHORIZED_STATUS) && (!words.includes('gcloud auth login',)))
    ? '; run `gcloud auth login` to sign in again'
    : '';
  return {
    status: 1,
    stderr: `ERROR: (gcloud.${label}) HTTP ${String(status,)}: ${words}${signIn}`,
    stdout: '',
    timedOut: false,
  };
}

/**
 Asks one URL, renewing the token once after a 401.

 @param context - read context

 @param url - absolute request URL

 @param label - gcloud operation label for a refusal

 @returns parsed JSON, a refusal, or the answer that ends the read
 */
