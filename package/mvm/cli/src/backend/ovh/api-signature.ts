/**
 OVHcloud request signing: the payload the API digests and the four headers a
 request carries, built the way its Python client builds them.

 `api.ts` signs each request with these.

 @module
 */

import { createHash, } from 'node:crypto';

/**
 Prefix of every signature OVHcloud accepts.
 */
const SIGNATURE_PREFIX = '$1$';

/**
 Separator of the six fields the signature covers.
 */
const SIGNATURE_SEPARATOR = '+';

/**
 Algorithms digesting the signature payload; SHA-1 is OVHcloud's, not a choice here.
 */
const SIGNATURE_ALGORITHM = 'sha1';

//region Signature

/**
 Builds the text OVHcloud digests to check a request.
 
 @param applicationSecret - the `AS`
 
 @param body - request body exactly as it is sent, `''` when there is none
 
 @param consumerKey - the `CK`
 
 @param method - HTTP method, upper-cased before it enters the payload
 
 @param target - complete URL the request goes to
 
 @param timestamp - Unix seconds the request claims
 
 @returns the six fields joined by `+`
 
 @example
 ```ts
 signaturePayload({ applicationSecret: 'as', consumerKey: 'ck', method: 'get', target: 'https://ca.api.ovh.com/v1/cloud/project/p/instance', body: '', timestamp: 1 });
 // => 'as+ck+GET+https://ca.api.ovh.com/v1/cloud/project/p/instance++1'
 ```
 */
export function signaturePayload({
  applicationSecret,
  body,
  consumerKey,
  method,
  target,
  timestamp,
}: {
  readonly applicationSecret: string;
  readonly body: string;
  readonly consumerKey: string;
  readonly method: string;
  readonly target: string;
  readonly timestamp: number;
},): string {
  return [
    applicationSecret,
    consumerKey,
    method.toUpperCase(),
    target,
    body,
    String(timestamp,),
  ].join(SIGNATURE_SEPARATOR,);
}

/**
 Signs one request with OVHcloud's header set.
 
 @param applicationKey - the `AK`, sent as `X-Ovh-Application`
 
 @param applicationSecret - the `AS`, digested and never sent
 
 @param body - request body exactly as it is sent, `''` when there is none
 
 @param consumerKey - the `CK`, sent as `X-Ovh-Consumer` and digested
 
 @param method - HTTP method
 
 @param target - complete URL the request goes to
 
 @param timestamp - Unix seconds the request claims
 
 @returns the four authentication headers, and nothing else
 
 @example
 ```ts
 const headers = signRequest({ applicationKey: 'ak', applicationSecret: 'as', body: '', consumerKey: 'ck', method: 'GET', target: 'https://ca.api.ovh.com/v1/cloud/project/p/instance', timestamp: 1 });
 ```
 */
export function signRequest({
  applicationKey,
  applicationSecret,
  body,
  consumerKey,
  method,
  target,
  timestamp,
}: {
  readonly applicationKey: string;
  readonly applicationSecret: string;
  readonly body: string;
  readonly consumerKey: string;
  readonly method: string;
  readonly target: string;
  readonly timestamp: number;
},): Readonly<Record<string, string>> {
  /**
   Hex SHA-1 of the payload, the part OVHcloud compares against its own digest.
   */
  const digest = createHash(SIGNATURE_ALGORITHM,)
    .update(
    signaturePayload({
      applicationSecret,
      body,
      consumerKey,
      method,
      target,
      timestamp,
    },),
    'utf8',
    )
    .digest('hex',);
  return {
    'X-Ovh-Application': applicationKey,
    'X-Ovh-Consumer': consumerKey,
    'X-Ovh-Signature': `${SIGNATURE_PREFIX}${digest}`,
    'X-Ovh-Timestamp': String(timestamp,),
  };
}

//endregion Signature
