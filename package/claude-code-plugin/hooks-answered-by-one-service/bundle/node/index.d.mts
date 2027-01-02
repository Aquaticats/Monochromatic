import { watch } from "node:fs";
/**
One overridden hook endpoint a test supplies as an ES module URL.
*/
type HookOverride = Readonly<{
  readonly moduleUrl: string;
}>;
/**
File identity fields that tell a replacement from the same file.
*/
type FileStat = Readonly<{
  readonly dev: number;
  readonly ino: number;
  readonly mtimeMs: number;
  readonly ctimeMs: number;
  readonly size: number;
}>;
/**
Stand-in or real stat reader.
*/
type StatFile = (path: string) => Promise<FileStat>;
/**
Stand-in or real folder watcher.
*/
type WatchFolder = typeof watch;
/**
Test or system sources for watching a runner file.
*/
type RunnerWatchSources = Readonly<{
  readonly statFile?: StatFile;
  readonly watchFolder?: WatchFolder;
}>;
/**
The watch returned to the service.
*/
type RunnerReplacementWatch = Readonly<{
  readonly checkBeforeAnswer: () => Promise<boolean>;
  readonly stop: () => void;
}>;
/**
Watches the folder that holds the runner file, or falls back to comparing the file before each answer.

@param path - file path to watch

@param onReplaced - called once when its identity changes

@param sources - optional test stand-ins for stat and folder watch

@returns handle that checks before an answer only in fallback mode and stops the watch

@throws whichever filesystem error the first stat raises

@example
```ts
const watch = await watchRunnerFile({ path: '/repo/bundle/node/index.mjs', onReplaced });
```
*/
declare function watchRunnerFile({ path, onReplaced, sources }: {
  readonly path: string;
  readonly onReplaced: () => void;
  readonly sources?: RunnerWatchSources;
}): Promise<RunnerReplacementWatch>;
/**
Options for starting the service.
*/
type StartHooksServiceOptions = Readonly<{
  readonly port?: number;
  readonly listenFd?: number;
  readonly runnerFile?: string;
  readonly watchRunnerFile?: boolean;
  readonly hookOverrides?: Readonly<Record<string, HookOverride>>;
  readonly runnerWatch?: RunnerWatchSources;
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

@param runnerWatch - test stand-ins for the runner file watcher and stat reader

@param workerCount - number of judgment workers

@returns the running service

@throws Error when neither a socket nor a port is given, or a listener cannot start

@example
```ts
await using service = await startHooksService({ port: 0 });
```
*/
export declare function startHooksService({ port, listenFd, runnerFile, watchRunnerFile: shouldWatchRunnerFile, hookOverrides, runnerWatch, workerCount }?: StartHooksServiceOptions): Promise<RunningHooksService>;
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

Measured at 2027-01-02T04:53:06-05:00 on this Linux host (load average 51.4, 53.5, 50.6 then 50.2, 53.2, 50.5), three turned rounds per count:
memory after 1000 questions median: 1 worker 104.0 MiB, 2 workers 120.6 MiB, 3 workers 138.6 MiB, 4 workers 153.7 MiB;
ten questions at once median: 1 worker 4.83 ms, 2 workers 10.10 ms, 3 workers 9.11 ms, 4 workers 10.33 ms.
Two is the smallest count from two that stays within a few milliseconds of four, and it leaves one worker answering while one judgment hangs.
*/
declare const DEFAULT_WORKER_COUNT = 2;
export { DEFAULT_WORKER_COUNT, type HookOverride, type RunnerReplacementWatch, type RunnerWatchSources, type RunningHooksService, type StartHooksServiceOptions, watchRunnerFile };