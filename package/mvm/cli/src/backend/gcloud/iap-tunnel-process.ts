/**
 The hidden `mvm --internal-iap-tunnel` command OpenSSH's `ProxyCommand` runs
 instead of `gcloud compute start-iap-tunnel --listen-on-stdin`: it copies
 standard input to the tunnel and the tunnel's data to standard output, and
 when the tunnel cannot open one line on standard error says so and the
 `gcloud` tunnel takes its place.

 The project id, account and token never appear in a line from here.

 @module
 */

import {
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { maskGcloudText, } from './masking.ts';
import {
  createGcloudAccessTokenProvider,
  createLocalGcloudAccessTokenProvider,
} from './gcloud-access-token.ts';
import {
  GCLOUD_REMEDY,
  gcloudCommand,
} from './config.ts';
import { createIapTunnel, } from './iap-tunnel.ts';
import type { IapTunnelProcessRequest, } from './iap-tunnel-process-request.ts';
import { isIapLookupFailedError, } from './iap-tunnel-types.ts';

export type { IapTunnelProcessRequest, } from './iap-tunnel-process-request.ts';

//region Constants

/**
 Environment variable naming a local WebSocket tunnel service for tests:
 `ws://127.0.0.1:<port>/v4` or `ws://localhost:<port>/v4`.
 */
export const GCLOUD_IAP_TUNNEL_URL_ENV = 'MVM_GCLOUD_IAP_TUNNEL_URL';

/**
 Words `--internal-iap-tunnel` needs: project, zone, instance and port.
 */
const REQUEST_WORDS = 4;

/**
 Index of the port word.
 */
const PORT_WORD_INDEX = 3;

/**
 Lowest usable TCP port.
 */
const LOWEST_PORT = 1;

/**
 Highest usable TCP port.
 */
const HIGHEST_PORT = 65_535;

/**
 Exit status of a command that could not be started.
 */
const COMMAND_NOT_FOUND = 127;

/**
 Exit status for malformed tunnel arguments.
 */
const USAGE_STATUS = 2;

/**
 Exit status when the tunnel could not open for a reason that is not a fallback.
 */
const TUNNEL_FAILED_STATUS = 1;

/**
 Loopback host names a local test tunnel may use.
 */
const LOOPBACK_HOSTS: ReadonlySet<string> = new Set([
  '127.0.0.1',
  'localhost',
]);

//endregion Constants

//region Arguments

/**
 Whether the local test address is a loopback WebSocket URL.

 @param value - address named through {@link GCLOUD_IAP_TUNNEL_URL_ENV}

 @returns whether it may be used

 @example
 ```ts
 isLocalIapTunnelUrl('ws://127.0.0.1:8080/v4'); // true
 ```
 */
export function isLocalIapTunnelUrl(value: string,): boolean {
  if (!URL.canParse(value,))
    return false;
  /**
   Parsed address.
   */
  const url = new URL(value,);
  return (url.protocol === 'ws:') && LOOPBACK_HOSTS.has(url.hostname,);
}

//endregion Arguments

//region Fallback

/**
 Runs the gcloud tunnel on this process's own standard streams, as before mvm
 had a tunnel of its own.

 @param request - target of the tunnel

 @returns exit status of gcloud

 @example
 ```ts
 await runGcloudTunnel({ instance: 'mvm-dev', port: 22, project: 'p', zone: 'z' });
 ```
 */
async function runGcloudTunnel(request: IapTunnelProcessRequest,): Promise<number> {
  /**
   gcloud executable and leading words.
   */
  const [executable, ...leading] = gcloudCommand();
  /**
   The gcloud tunnel process.
   */
  const child = startProcess(
    executable,
    [
      ...leading,
      'compute',
      'start-iap-tunnel',
      request.instance,
      String(request.port,),
      '--listen-on-stdin',
      `--zone=${request.zone}`,
      `--project=${request.project}`,
      '--verbosity=warning',
    ],
    {
      stdio: [
        'inherit',
        'inherit',
        'inherit',
      ],
    },
  );
  try {
    /**
     Exit event's arguments.
     */
    const exit = await once(
      child,
      'close',
    );
    /**
     Exit status the event carried, when it was a number.
     */
    const code: unknown = exit[0];
    return ((typeof code) === 'number') ? code : 1;
  }
  catch (error: unknown) {
    process.stderr
      .write(`the Google Cloud tunnel could not start (${caughtValueText(error,)}): ${GCLOUD_REMEDY}\n`,);
    return COMMAND_NOT_FOUND;
  }
}

/**
 Writes one masked fallback line to standard error.

 @param reason - why mvm's own tunnel did not open
 */
function sayFallback(reason: string,): void {
  process.stderr
    .write(`mvm's own IAP tunnel could not connect (${reason}), so gcloud makes it\n`,);
}

/**
 Writes one masked line naming why mvm's own tunnel stopped asking again.

 @param reason - why mvm's own tunnel did not open
 */
function sayNotKnownForLong(reason: string,): void {
  process.stderr
    .write(`mvm's own IAP tunnel could not connect (${reason})\n`,);
}

//endregion Fallback

//region Running

/**
 Feeds standard input to the tunnel and ends it when the input ends.

 @param send - receiver of each input chunk

 @returns status once input ended

 @example
 ```ts
 await feedTunnelFromStdin({ send() {}, endInput: async () => {} });
 ```
 */
async function feedTunnelFromStdin(send: (data: Uint8Array,) => void,): Promise<number> {
  for await (const chunk of process.stdin as AsyncIterable<Buffer | string>) {
    /**
     Input bytes of this chunk.
     */
    const bytes = ((typeof chunk) === 'string')
      ? new TextEncoder().encode(chunk,)
      : new Uint8Array(
        chunk.buffer,
        chunk.byteOffset,
        chunk.byteLength,
      );
    send(bytes,);
  }
  return 0;
}

/**
 Runs the tunnel command on this process's standard input and output, falling
 back to gcloud when the tunnel cannot open.

 @param words - words after `--internal-iap-tunnel`

 @returns exit status for the caller to set

 @example
 ```ts
 await runIapTunnelProcess(['project', 'zone', 'mvm-dev', '22']);
 ```
 */
export async function runIapTunnelProcess(words: readonly string[],): Promise<number> {
  /**
   Target of this tunnel or the words refusing it.
   */
  const parsed = parseRequestOrError(words,);
  if ('error' in parsed) {
    process.stderr
      .write(`${caughtValueText(parsed.error,)}\n`,);
    return USAGE_STATUS;
  }
  /**
   Target of this tunnel.
   */
  const { request, } = parsed;
  /**
   Local test tunnel service address, empty when none.
   */
  const localUrl = (process.env[GCLOUD_IAP_TUNNEL_URL_ENV] ?? '').trim();
  if ((localUrl !== '') && (!isLocalIapTunnelUrl(localUrl,))) {
    sayFallback(`${GCLOUD_IAP_TUNNEL_URL_ENV} may name only ws://127.0.0.1:<port>/... or ws://localhost:<port>/...`,);
    return await runGcloudTunnel(request,);
  }
  /**
   Token provider shared by this tunnel's connections.
   */
  const tokens = (localUrl === '')
    ? createGcloudAccessTokenProvider()
    : createLocalGcloudAccessTokenProvider();
  /**
   The tunnel.
   */
  const tunnel = createIapTunnel({
    ...((localUrl === '')
      ? {}
      : { baseUrl: localUrl, }),
    instance: request.instance,
    onData(data,) {
      process.stdout
        .write(data,);
    },
    port: request.port,
    project: request.project,
    tokenOf: async function token() {
      return await tokens.get();
    },
    zone: request.zone,
  },);
  try {
    await tunnel.open();
  }
  catch (error: unknown) {
    /**
     Refusal's words, masked.
     */
    const said = maskGcloudText({
      project: request.project,
      text: caughtValueText(error,),
    },);
    // A lookup failure is waited out inside the tunnel; after its bound gcloud would fail on it at once too.
    if (isIapLookupFailedError(error,)) {
      sayNotKnownForLong(tokens.redact(said,),);
      return TUNNEL_FAILED_STATUS;
    }
    sayFallback(tokens.redact(said,),);
    return await runGcloudTunnel(request,);
  }
  /**
   Promise of the failure watch, ending on the tunnel's failure.
   */
  const failureWatcher = (async function watchFailure(): Promise<number> {
    /**
     Error the tunnel failed with.
     */
    const error = await tunnel.whenFailed();
    /**
     Failure's words, masked.
     */
    const said = maskGcloudText({
      project: request.project,
      text: caughtValueText(error,),
    },);
    process.stderr
      .write(`mvm's own IAP tunnel ended: ${tokens.redact(said,)}\n`,);
    return 1;
  })();
  /**
   Promise of the input feeding, ending on send failure or its end.
   */
  const feeding = (async function feed(): Promise<number> {
    try {
      /**
       Status the feeding gave.
       */
      const status = await feedTunnelFromStdin(function send(data,) {
        tunnel.send(data,);
      },);
      await tunnel.endInput();
      return status;
    }
    catch (error: unknown) {
      process.stderr
        .write(`mvm's own IAP tunnel could not send: ${caughtValueText(error,)}\n`,);
      return 1;
    }
  })();
  return await Promise.race([
    failureWatcher,
    feeding,
  ],);
}

/**
 Reads the tunnel command's arguments or answers why they are refused.

 @param words - words after `--internal-iap-tunnel`

 @returns the target, or the refusal error

 @example
 ```ts
 parseRequestOrError(['p', 'z', 'mvm-dev', '22']);
 ```
 */
function parseRequestOrError(words: readonly string[],): { readonly request: IapTunnelProcessRequest; } | { readonly error: unknown; } {
  try {
    return { request: parseRequest(words,), };
  }
  catch (error: unknown) {
    return { error, };
  }
}

/**
 Reads the tunnel command's arguments.

 @param words - words after `--internal-iap-tunnel`

 @returns project, zone, instance and port

 @throws Error when a word is missing or the port is not a whole number
 */
function parseRequest(words: readonly string[],): IapTunnelProcessRequest {
  if (words.length < REQUEST_WORDS)
    throw new Error(`expected --internal-iap-tunnel <project> <zone> <instance> <port>, got ${String(words.length,)} words`,);
  /**
   Port number.
   */
  const port = Number(words[PORT_WORD_INDEX],);
  if ((!Number.isInteger(port,)) || (port < LOWEST_PORT)
    || (port > HIGHEST_PORT))
    throw new Error('the IAP tunnel port must be a whole number from 1 to 65535',);
  return {
    instance: words[2] ?? '',
    port,
    project: words[0] ?? '',
    zone: words[1] ?? '',
  };
}

//endregion Running
