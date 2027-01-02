/**
 Command-line start of the service: inherited systemd socket or `--port`.
 
 @module
 */

import {
  resolve,
} from 'node:path';
import {
  parseArgs,
} from 'node:util';

import { LOOPBACK_HOST, } from './http-request-policy.ts';
import { serviceLogger, } from './service-logger.ts';
import { startHooksService, } from './service.ts';

/**
 File descriptor systemd passes the first socket on.
 */
const SYSTEMD_LISTEN_FD = 3;

/**
 Highest port number a socket address holds.
 */
const HIGHEST_PORT = 65_535;

/**
 Sentinel for an absent inherited socket descriptor.
 */
const NO_LISTEN_FD: unique symbol = Symbol('service-cli/no-inherited-socket',);

/**
 Sentinel for an absent `--port` value.
 */
const NO_PORT: unique symbol = Symbol('service-cli/no-port-option',);

/**
 Reads the systemd socket activation variables and returns the inherited socket descriptor.
 
 @param env - process environment
 
 @param pid - this process's id
 
 @returns descriptor 3 when systemd handed this process a socket, otherwise the absent sentinel
 
 @example
 ```ts
 systemdListenFdFromEnvironment({ env: { LISTEN_FDS: '1', LISTEN_PID: '42' }, pid: 42 }); // 3
 ```
 */
export function systemdListenFdFromEnvironment({
  env,
  pid,
}: {
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly pid: number;
},): number | typeof NO_LISTEN_FD {
  /**
   Raw LISTEN_FDS value.
   */
  const listenFds = env.LISTEN_FDS;
  /**
   Raw LISTEN_PID value.
   */
  const listenPid = env.LISTEN_PID;
  if ((listenFds === undefined) || (listenPid === undefined))
    return NO_LISTEN_FD;
  if (Number(listenPid) !== pid)
    return NO_LISTEN_FD;
  /**
   Number of inherited descriptors systemd announced.
   */
  const count = Number(listenFds,);
  return (Number.isInteger(count,) && (count >= 1)) ? SYSTEMD_LISTEN_FD : NO_LISTEN_FD;
}

/**
 Parses one port option and checks its range.
 
 @param raw - port text given after `--port`
 
 @returns the port number
 
 @throws RangeError when the text is not an integer from 0 to 65535
 
 @example
 ```ts
 parsePortOption('41234'); // 41234
 ```
 */
function parsePortOption(raw: string,): number {
  /**
   Port number the option text spells.
   */
  const port = Number(raw,);
  if ((!Number.isInteger(port,)) || (port < 0)
    || (port > HIGHEST_PORT))
    throw new RangeError(`--port must be an integer from 0 to 65535, got ${raw}`,);
  return port;
}

/**
 Parses the command line and starts the service on an inherited socket or `--port`.
 
 @param args - command-line words after the executable
 
 @throws Error when the options are invalid or neither socket nor port is available
 
 @example
 ```ts
 await runServiceCli(['--port', '41234']);
 ```
 */
export async function runServiceCli(args: readonly string[] = process.argv
  .slice(2,),): Promise<void> {
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   Parsed command line.
   */
  const parsed = parseArgs({
    args: [...args,],
    options: {
      port: { type: 'string', },
    },
    allowPositionals: false,
    strict: true,
  },);
  /**
   Inherited socket descriptor, or the absent sentinel.
   */
  const listenFd = systemdListenFdFromEnvironment({
    env: process.env,
    pid: process.pid,
  },);
  /**
   Raw port option text, absent when not given.
   */
  const portText = parsed.values
    .port;
  /**
   Parsed port number, or the absent sentinel.
   */
  const port = portText === undefined ? NO_PORT : parsePortOption(portText,);
  if ((listenFd === NO_LISTEN_FD) && (port === NO_PORT))
    throw new Error('give --port <port>, or start the service from a systemd socket with LISTEN_FDS and LISTEN_PID');
  /**
   Entry file this process started from, when Node named one.
   */
  const runnerFile = process.argv[1] === undefined ? NO_PORT : resolve(process.argv[1],);
  /**
   Running service handle.
   */
  const service = await startHooksService({
    ...(listenFd === NO_LISTEN_FD ? {} : { listenFd, }),
    ...(port === NO_PORT ? {} : { port, }),
    ...(runnerFile === NO_PORT ? {} : {
      runnerFile,
      watchRunnerFile: true,
    }),
  },);
  serviceLogger.info(`listening on ${LOOPBACK_HOST}:${String(service.port,)}`);
  /**
   Deferred value that names the signal that arrived.
   */
  const signalResult = Promise.withResolvers<string>();
  for (const signal of [
    'SIGINT',
    'SIGTERM',
  ] as const) {
    process.once(
      signal,
      function onSignal(): void {
        signalResult.resolve(signal,);
      },
    );
  }
  /**
   Which reason ended the wait.
   */
  const outcome = await Promise.race([
    service.retired
      .then(function retiredFirst(): string {
        return 'retired';
      },),
    signalResult.promise,
  ],);
  if (outcome !== 'retired')
    await service.close();
}
