/**
One overridden hook endpoint a test supplies as an ES module URL.
*/
type HookOverride = Readonly<{
  readonly moduleUrl: string;
}>;
/**
Options for starting the service.
*/
type StartHooksServiceOptions = Readonly<{
  readonly port?: number;
  readonly listenFd?: number;
  readonly runnerFile?: string;
  readonly watchRunnerFile?: boolean;
  readonly hookOverrides?: Readonly<Record<string, HookOverride>>;
  readonly workerCount?: number;
}>;
/**
A started service.
*/
type RunningHooksService = AsyncDisposable & {
  readonly port: number;
  readonly retired: Promise<void>;
  readonly close: () => Promise<void>;
};
/**
Starts the HTTP service and its worker pool.

@param port - loopback port to listen on when no socket is inherited

@param listenFd - inherited systemd socket descriptor

@param runnerFile - file whose replacement retires the service

@param watchRunnerFile - whether to watch runnerFile

@param hookOverrides - test hook module URLs replacing built-in entries

@param workerCount - number of judgment workers

@returns the running service

@throws Error when neither a socket nor a port is given, or a listener cannot start

@example
```ts
await using service = await startHooksService({ port: 0 });
```
*/
export declare function startHooksService({ port, listenFd, runnerFile, watchRunnerFile: shouldWatchRunnerFile, hookOverrides, workerCount }?: StartHooksServiceOptions): Promise<RunningHooksService>;
/**
Sentinel for an absent inherited socket descriptor.
*/
declare const NO_LISTEN_FD: unique symbol;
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
export declare function systemdListenFdFromEnvironment({ env, pid }: {
  readonly env: Readonly<NodeJS.ProcessEnv>;
  readonly pid: number;
}): number | typeof NO_LISTEN_FD;
/**
Parses the command line and starts the service on an inherited socket or `--port`.

@param args - command-line words after the executable

@throws Error when the options are invalid or neither socket nor port is available

@example
```ts
await runServiceCli(['--port', '41234']);
```
*/
export declare function runServiceCli(args?: readonly string[]): Promise<void>;
/**
How many judgment workers the service starts.

Measured at 2027-01-01T23:08:59-05:00 on this Linux host (load average 73.4, 62.8, 56.8; 3 processors visible):
100 concurrent harmless guardrail questions took median 51.4 ms with 1 worker,
40.1 ms with 2,
28.2 ms with 4 and 81.5 ms with 8 (rounds 24.5 to 83.0);
50 sequential questions took 21.2 to 22.3 ms with 2, 4 and 8 workers,
against 22.2 ms median with 1.
Four workers had the fastest concurrent median and leave three other workers answering while one judgment hangs.
*/
declare const DEFAULT_WORKER_COUNT = 4;
export { DEFAULT_WORKER_COUNT, type HookOverride, type RunningHooksService, type StartHooksServiceOptions };