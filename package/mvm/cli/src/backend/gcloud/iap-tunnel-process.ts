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

//region Constants

/**
 Environment variable naming a local WebSocket tunnel service for tests:
 `ws://127.0.0.1:<port>/v4` or `ws://localhost:<port>/v4`.
 */
export const GCLOUD_IAP_TUNNEL_URL_ENV = 'MVM_GCLOUD_IAP_TUNNEL_URL';

//endregion Constants

//region Arguments

/**
 What the tunnel command was asked for.
 */
export type IapTunnelProcessRequest = {
  readonly instance: string;
  readonly port: number;
  readonly project: string;
  readonly zone: string;
};

/**
 Reads the tunnel command's arguments.

 @param words - words after `--internal-iap-tunnel`

 @returns project, zone, instance and port

 @throws Error when a word is missing or the port is not a whole number
 */
export function parseIapTunnelProcessRequest(words: readonly string[],): IapTunnelProcessRequest {
  if (words.length < 4)
    throw new Error(`expected --internal-iap-tunnel <project> <zone> <instance> <port>, got ${String(words.length,)} words`,);
  /**
   Port number.
   */
  const port = Number(words[3],);
  if ((!Number.isInteger(port,)) || (port < 1)
    || (port > 65_535))
    throw new Error('the IAP tunnel port must be a whole number from 1 to 65535',);
  return {
    instance: words[2] ?? '',
    port,
    project: words[0] ?? '',
    zone: words[1] ?? '',
  };
}

/**
 Whether the local test address is a loopback WebSocket URL.

 @param value - address named through {@link GCLOUD_IAP_TUNNEL_URL_ENV}

 @returns whether it may be used
 */
export function isLocalIapTunnelUrl(value: string,): boolean {
  return /^ws:\/\/(127\.0\.0\.1|localhost):\d+(\/.*)?$/u.test(value,);
}

//endregion Arguments

//region Fallback

/**
 Runs the gcloud tunnel on this process's own standard streams, as before mvm
 had a tunnel of its own.

 @param request - target of the tunnel

 @returns exit status of gcloud
 */
async function runGcloudTunnel(request: IapTunnelProcessRequest,): Promise<number> {
  /**
   gcloud executable and leading words.
   */
  const [executable, ...leading] = gcloudCommand();
  return await new Promise(function runChild(resolve,) {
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
    child.once(
      'error',
      function failed(error: unknown,) {
        process.stderr
          .write(`the Google Cloud tunnel could not start (${caughtValueText(error,)}): ${GCLOUD_REMEDY}\n`,);
        resolve(127,);
      },
    );
    child.once(
      'close',
      function closed(code: number | null,) {
        resolve(code ?? 1,);
      },
    );
  },);
}

/**
 Writes one masked fallback line to standard error.

 @param reason - why mvm's own tunnel did not open
 */
function sayFallback(reason: string,): void {
  process.stderr
    .write(`mvm's own IAP tunnel could not connect (${reason}), so gcloud makes it\n`,);
}

//endregion Fallback

//region Running

/**
 Runs the tunnel command on this process's standard input and output, falling
 back to gcloud when the tunnel cannot open.

 @param words - words after `--internal-iap-tunnel`

 @returns exit status for the caller to set
 */
export async function runIapTunnelProcess(words: readonly string[],): Promise<number> {
  /**
   Target of this tunnel.
   */
  let request: IapTunnelProcessRequest;
  try {
    request = parseIapTunnelProcessRequest(words,);
  }
  catch (error: unknown) {
    process.stderr
      .write(`${caughtValueText(error,)}\n`,);
    return 2;
  }
  /**
   Local test tunnel service address, empty when none.
   */
  const localUrl = (process.env[GCLOUD_IAP_TUNNEL_URL_ENV] ?? '')
    .trim();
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
    ...((localUrl === '') ? {} : { baseUrl: localUrl, }),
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
    sayFallback(tokens.redact(said,),);
    return await runGcloudTunnel(request,);
  }
  /**
   Promise settled when the tunnel fails after opening or standard input ends.
   */
  const ended = Promise.withResolvers<number>();
  tunnel.onFailure(function tunnelFailed(error: unknown,) {
    /**
     Failure's words, masked.
     */
    const said = maskGcloudText({
      project: request.project,
      text: caughtValueText(error,),
    },);
    process.stderr
      .write(`mvm's own IAP tunnel ended: ${tokens.redact(said,)}\n`,);
    ended.resolve(1,);
  },);
  process.stdin
    .on(
    'data',
    function fromStdin(chunk: Buffer,) {
      try {
        tunnel.send(new Uint8Array(
          chunk.buffer,
          chunk.byteOffset,
          chunk.byteLength,
        ),);
      }
      catch (error: unknown) {
        process.stderr
          .write(`mvm's own IAP tunnel could not send: ${caughtValueText(error,)}\n`,);
        ended.resolve(1,);
      }
    },
    );
  process.stdin
    .on(
    'end',
    function stdinEnded(): void {
      void tunnel.endInput()
        .then(function closed() {
          ended.resolve(0,);
        },);
    },
    );
  process.stdin
    .resume();
  return await ended.promise;
}

//endregion Running
