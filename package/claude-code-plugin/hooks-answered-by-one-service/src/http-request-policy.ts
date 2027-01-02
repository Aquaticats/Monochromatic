/**
 The HTTP envelope the service accepts: POST, JSON, a local Host header and no Origin.
 
 @module
 */

import type {
  IncomingMessage,
  ServerResponse,
} from 'node:http';
import {
  hostname as computerHostname,
} from 'node:os';

import { serviceLogger, } from './service-logger.ts';

/**
 Folder the service listens on when systemd passes no socket.
 */
const LOOPBACK_HOST = '127.0.0.1' as const;

/**
 Port a Host header names when it carries no port.
 */
const DEFAULT_HTTP_PORT = 80;

/**
 Names other than the computer's own hostname that name this loopback interface.
 */
const LOOPBACK_HOST_NAMES: readonly string[] = [
  '127.0.0.1',
  'localhost',
  '[::1]',
];

/**
 Sentinel for a Host header that names no port.
 */
const NO_PORT_TEXT: unique symbol = Symbol('http-request-policy/host-header-names-no-port',);

/**
 Says whether a Host header names this computer and the port the service listens on.
 
 @param hostHeader - the request's Host header, absent when the client sent none
 
 @param port - the port the service listens on
 
 @returns true only for a local name and this port
 
 @example
 ```ts
 hostHeaderIsLocal({ hostHeader: '127.0.0.1:3456', port: 3456 }); // true
 ```
 */
function hostHeaderIsLocal({
  hostHeader,
  port,
}: {
  readonly hostHeader?: string;
  readonly port: number;
},): boolean {
  if (hostHeader === undefined)
    return false;
  /**
   Header lowered so host names compare without case.
   */
  const lower = hostHeader.toLowerCase();
  /**
   Host name and optional port text parsed out of the header so far.
   */
  const parsed: {
    host: string;
    portText: string | typeof NO_PORT_TEXT;
  } = {
    host: lower,
    portText: NO_PORT_TEXT,
  };
  if (lower.startsWith('[',)) {
    /**
     Position of the closing bracket of an IPv6 host.
     */
    const closing = lower.indexOf(']',);
    if (closing === (-1))
      return false;
    parsed.host = lower.slice(
      0,
      closing + 1,
    );
    /**
     Text after the closing bracket, empty or a colon and port.
     */
    const rest = lower.slice(closing + 1,);
    if (rest !== '') {
      if (!rest.startsWith(':',))
        return false;
      parsed.portText = rest.slice(1,);
    }
  }
  else {
    /**
     Position of the single colon separating host and port.
     */
    const colon = lower.indexOf(':',);
    if (colon !== (-1)) {
      if (lower.includes(
        ':',
        colon + 1,
      ))
        return false;
      parsed.host = lower.slice(
        0,
        colon,
      );
      parsed.portText = lower.slice(colon + 1,);
    }
  }
  /**
   Every host name this computer answers to on loopback.
   */
  const allowedHosts = new Set([
    ...LOOPBACK_HOST_NAMES,
    computerHostname()
      .toLowerCase(),
  ],);
  if (!allowedHosts.has(parsed.host,))
    return false;
  /**
   Port number the header names, or the HTTP default when it names none.
   */
  const effectivePort = parsed.portText === NO_PORT_TEXT ? DEFAULT_HTTP_PORT : Number(parsed.portText);
  if ((parsed.portText !== NO_PORT_TEXT)
    && ((parsed.portText === '') || (!Number.isInteger(effectivePort,))))
    return false;
  return effectivePort === port;
}

/**
 Says whether a Content-Type header is JSON.
 
 @param contentType - the request's Content-Type header, absent when none was sent
 
 @returns true for `application/json`, with or without parameters
 
 @example
 ```ts
 contentTypeIsJson('application/json; charset=utf-8'); // true
 ```
 */
function contentTypeIsJson(contentType?: string,): boolean {
  if (contentType === undefined)
    return false;
  /**
   Media type part before any parameter.
   */
  const [mediaType] = contentType.split(';',);
  return ((mediaType ?? '').trim()
    .toLowerCase()
    === 'application/json');
}

/**
 Reads a whole request body as UTF-8 text.
 
 @param request - request whose body to read
 
 @returns the body text
 
 @example
 ```ts
 await readRequestBody(request);
 ```
 */
async function readRequestBody(request: IncomingMessage,): Promise<string> {
  /**
   Body chunks as they arrive.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of request) {
    if (((typeof chunk) === 'string'))
      chunks.push(Buffer.from(chunk,),);
    else if ((chunk instanceof Uint8Array))
      chunks.push(Buffer.from(chunk,),);
    else
      throw new TypeError('request body chunk is neither text nor bytes',);
  }
  return Buffer.concat(chunks,)
    .toString('utf8',);
}

/**
 Sends one answer, with `Connection: close` once the service is retiring.
 
 @param response - response to write
 
 @param status - HTTP status
 
 @param body - exact response body text
 
 @param contentType - response Content-Type, when one is sent
 
 @param retiring - whether the service is finishing its open questions
 
 @example
 ```ts
 sendAnswer({ response, status: 200, body: '{}', contentType: 'application/json', retiring: false });
 ```
 */
function sendAnswer({
  response,
  status,
  body,
  contentType,
  retiring,
}: {
  readonly response: ServerResponse;
  readonly status: number;
  readonly body: string;
  readonly contentType?: string;
  readonly retiring: boolean;
},): void {
  if (response.writableEnded)
    return;
  /**
   Response body bytes.
   */
  const bytes = Buffer.from(
    body,
    'utf8',
  );
  response.writeHead(
    status,
    {
      'content-length': String(bytes.length,),
      ...(contentType === undefined ? {} : { 'content-type': contentType, }),
      ...(retiring ? { connection: 'close', } : {}),
    },
  );
  response.end(bytes,);
}

/**
 Refuses one request with a 4xx answer and a short plain reason.
 
 @param response - response to write
 
 @param status - HTTP status
 
 @param reason - short reason logged and returned, naming no event text
 
 @param retiring - whether the service is finishing its open questions
 
 @example
 ```ts
 refuseRequest({ response, status: 403, reason: 'Host is not this computer', retiring: false });
 ```
 */
function refuseRequest({
  response,
  status,
  reason,
  retiring,
}: {
  readonly response: ServerResponse;
  readonly status: number;
  readonly reason: string;
  readonly retiring: boolean;
},): void {
  serviceLogger.warn(`refused a request: ${reason}`,);
  sendAnswer({
    response,
    status,
    body: `${reason}\n`,
    contentType: 'text/plain; charset=utf-8',
    retiring,
  },);
}

export {
  contentTypeIsJson,
  hostHeaderIsLocal,
  LOOPBACK_HOST,
  readRequestBody,
  refuseRequest,
  sendAnswer,
};
