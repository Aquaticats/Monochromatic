/**
 Signs one direct HTTPS attempt with `aws4fetch` and calls `fetch` for it.

 @module
 */

import { AwsV4Signer, } from 'aws4fetch';

import type { AwsCredentials, } from './aws-credentials.ts';
import { contentTypeOf, } from './aws-request-endpoint.ts';
import type {
  AwsAnswerProtocol,
  AwsChangeSendState,
  AwsDirectService,
} from './aws-request-types.ts';

//region Request

/**
 Signs one attempt and sends it to Amazon.

 @param body - request body

 @param credentials - credentials the request signs with

 @param method - HTTP method

 @param protocol - answer protocol

 @param region - region asked

 @param sendState - whether this change has called `fetch`, marked before the call

 @param service - Amazon service

 @param signal - signal that ends this attempt

 @param target - `x-amz-target` header of a JSON protocol call

 @param url - URL this attempt goes to

 @returns Amazon's response

 @throws when signing or fetch fails

 @example
 ```ts
 const response = await signedFetch({ body, credentials, method: 'POST', protocol: 'query', region: 'us-east-1', sendState: { sent: false }, service: 'ec2', signal, url: 'https://ec2.us-east-1.amazonaws.com/' });
 ```
 */
export async function signedFetch({
  body,
  credentials,
  method,
  protocol,
  region,
  sendState,
  service,
  signal,
  target,
  url,
}: {
  readonly body: string;
  readonly credentials: AwsCredentials;
  readonly method: 'DELETE' | 'GET' | 'POST';
  readonly protocol: AwsAnswerProtocol;
  readonly region: string;
  readonly sendState: AwsChangeSendState;
  readonly service: AwsDirectService;
  readonly signal: AbortSignal;
  readonly target?: string;
  readonly url: string;
},): Promise<Response> {
  // `aws4fetch` signs with WebCrypto, whose promise this wait is.
  /**
   Headers of the request, carrying a body's type only when it has a body.
   */
  const headers: Record<string, string> = {
    ...((method === 'POST') ? { 'content-type': contentTypeOf(protocol,), } : {}),
    ...((target === undefined) ? {} : { 'x-amz-target': target, }),
  };
  /**
   Signed request ready to send.
   */
  const signed = await new AwsV4Signer({
    accessKeyId: credentials.accessKeyId,
    body,
    headers,
    method,
    region,
    secretAccessKey: credentials.secretAccessKey,
    service,
    sessionToken: credentials.sessionToken,
    url,
  },)
    .sign();
  /**
   Signed body, which must be the string text sent.
   */
  const signedBody = signed.body;
  if ((typeof signedBody) !== 'string') {
    throw new Error('the signed request has no string body',);
  }
  sendState.sent = true;
  return await fetch(
    signed.url,
    {
      ...((method === 'GET') ? {} : { body: signedBody, }),
      headers: signed.headers,
      method: signed.method,
      signal,
    },
  );
}

//endregion Request
