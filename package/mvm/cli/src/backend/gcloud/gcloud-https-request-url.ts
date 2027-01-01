/**
 One authenticated Compute Engine HTTPS request, renewing the token on 401.

 @module
 */

import {
  FIRST_SERVER_ERROR_STATUS,
  FORBIDDEN_STATUS,
  isStop,
  LAST_SERVER_ERROR_STATUS,
  timedOutAnswer,
  TOO_MANY_REQUESTS_STATUS,
  UNAUTHORIZED_STATUS,
  unansweredAnswer,
  type HttpOutcome,
} from './gcloud-https-requests.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  NO_REQUEST_SIGNAL,
  requestSignal,
  type ReadContext,
} from './gcloud-https-request-context.ts';
import {
  isRateLimitRefusal,
  refusalAnswer,
} from './gcloud-https-refusal.ts';

/**
 Sends one authenticated GET request with one token.

 @param token - bearer token to send
        
 @param context - read context
        
 @param label - gcloud operation label for a refusal
        
 @param url - absolute request URL
        
 @returns unauthorized marker, parsed JSON, refusal, or stop answer

 @example
 ```ts
 await sendRequest({ context, label, token, url });
 ```
 */
export async function sendRequest({
  body,
  context,
  label,
  method = 'GET',
  token,
  url,
}: {
  readonly body?: string;
  readonly context: ReadContext;
  readonly label: string;
  readonly method?: string;
  readonly token: string;
  readonly url: string;
},): Promise<{ readonly kind: 'unauthorized'; } | HttpOutcome> {
    /**
     Signal combined from the deadline and the caller's abort signal.
     */
  const signal = requestSignal(context,);
  try {
      /**
       Response of this attempt.
       */
    const response = await fetch(
      url,
      {
        headers: {
          Accept: 'application/json',
          Authorization: `Bearer ${token}`,
          ...((body === undefined) ? {} : { 'Content-Type': 'application/json', }),
        },
        method,
        ...((body === undefined) ? {} : { body, }),
        ...((signal === NO_REQUEST_SIGNAL) ? {} : { signal, }),
      },
    );
      /**
       Body of this response.
       */
    const text = await response.text();
    if (response.status === UNAUTHORIZED_STATUS)
      return { kind: 'unauthorized', };
    if ((response.status === TOO_MANY_REQUESTS_STATUS)
      || ((response.status === FORBIDDEN_STATUS) && isRateLimitRefusal(text,))
      || ((response.status >= FIRST_SERVER_ERROR_STATUS) && (response.status <= LAST_SERVER_ERROR_STATUS))) {
      return {
        answer: unansweredAnswer(
          context.provider
            .redact(`the Google Cloud API answered HTTP ${String(response.status,)}`),
        ),
        kind: 'stop',
      };
    }
    if (!response.ok) {
      return {
        kind: 'refusal',
        status: response.status,
        stderr: refusalAnswer({
          inBody: text,
          label,
          provider: context.provider,
          status: response.status,
        },)
          .stderr,
      };
    }
    if (text.trim() === '') {
      return {
        kind: 'json',
        value: null,
      };
    }
    try {
      return {
        kind: 'json',
        value: JSON.parse(text,),
      };
    }
    catch (error: unknown) {
      if (Error.isError(error,)) context.provider
        .redact(error.message);
      return {
        answer: {
          status: 0,
          stderr: '',
          stdout: context.provider
            .redact(text),
          timedOut: false,
        },
        kind: 'stop',
      };
    }
  }
  catch (error: unknown) {
      /**
       Whether the caller's signal ended this request.
       */
    const callerEnded = context.callerSignal
      ?.aborted
      === true;
      /**
       Whether the deadline ended this request.
       */
    const deadlineEnded = (!callerEnded)
      && (context.deadlineAt !== undefined)
      && ((Date.now() >= context.deadlineAt)
        || ((error instanceof DOMException) && (error.name === 'TimeoutError'))
        || ((signal !== NO_REQUEST_SIGNAL) && (error === signal.reason)));
    if (callerEnded || deadlineEnded) {
      return {
        answer: timedOutAnswer({
          deadlineEnded,
          ...((context.deadlineMs === undefined) ? {} : { deadlineMs: context.deadlineMs, }),
        },),
        kind: 'stop',
      };
    }
    /**
     Words of the connection error, with no token.
     */
    const message = context.provider
      .redact(caughtValueText(error,),);
    return {
      answer: unansweredAnswer(`the request to the Google Cloud API got no answer: ${message}`),
      kind: 'stop',
    };
  }
}

/**
 Asks one URL, renewing the token once after a 401.

 @param context - read context
 
 @param label - gcloud operation label for a refusal
 
 @param url - absolute request URL
 
 @returns parsed JSON, a refusal, or the answer that ends the read

 @example
 ```ts
 await requestUrl({ context, label, url });
 ```
 */
export async function requestUrl({
  body,
  context,
  label,
  method,
  url,
}: {
  readonly body?: string;
  readonly context: ReadContext;
  readonly label: string;
  readonly method?: string;
  readonly url: string;
},): Promise<HttpOutcome> {
  /**
   Token the first attempt sends.
   */
  const firstToken = await context.provider
    .get();
  /**
   Outcome of the first attempt.
   */
  const first = await sendRequest({
    ...((body === undefined) ? {} : { body, }),
    context,
    label,
    ...((method === undefined) ? {} : { method, }),
    token: firstToken,
    url,
  },);
  if (first.kind !== 'unauthorized')
    return first;
  /**
   Token renewed after the 401.
   */
  const renewedToken = await context.provider
    .refreshAfterUnauthorized(firstToken,);
  /**
   Outcome of the retry with the renewed token.
   */
  const second = await sendRequest({
    ...((body === undefined) ? {} : { body, }),
    context,
    label,
    ...((method === undefined) ? {} : { method, }),
    token: renewedToken,
    url,
  },);
  if (second.kind !== 'unauthorized')
    return second;
  return {
    kind: 'refusal',
    status: UNAUTHORIZED_STATUS,
    stderr: refusalAnswer({
      inBody: '{"error":{"message":"invalid authentication credentials","status":"UNAUTHENTICATED"}}',
      label,
      provider: context.provider,
      status: UNAUTHORIZED_STATUS,
    },)
      .stderr,
  };
}
