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
What one question to the service answered.
*/
type ServiceAnswer = {
  /**
	The HTTP status the service answered with.
	*/
  readonly status: number;
  /**
	The answer's body as text.
	*/
  readonly body: string;
};
/**
A question the service did not answer within the bound, or one the connection refused.
*/
export declare class ServiceDidNotAnswerError extends Error {
  /**
	The name printed with the message.
	*/
  override readonly name = "ServiceDidNotAnswerError";
}
/**
Asks the service one harmless guardrail question over the loopback address.

@param port - the port the socket listens on

@param timeoutMilliseconds - how long the whole question may take

@returns the status and body the service answered

@throws ServiceDidNotAnswerError when the connection fails or the bound passes without an answer

@example
```ts
const answer = await askTheHooksService({ port: 27411, },);
```
*/
export declare function askTheHooksService({ port, timeoutMilliseconds }: {
  readonly port: number;
  readonly timeoutMilliseconds?: number;
}): Promise<ServiceAnswer>;
/**
What one command printed and how it ended.
*/
type CommandOutput = {
  /**
	The status the command exited with, or minus one when it never ran to an exit.
	*/
  readonly status: number;
  /**
	What it printed.
	*/
  readonly stdout: string;
  /**
	What it complained about.
	*/
  readonly stderr: string;
};
/**
Asks the machine one question.

The caller's runner decides how a child is bounded and how its streams are read; this shape names only the program, its words and the
bound the caller asks for.
*/
type RunCommand = (request: {
  readonly command: string;
  readonly words: readonly string[];
  /**
	The folder the command runs in, which is this process's own when it names none.
	*/
  readonly folder?: string;
  /**
	How long the command may take, when the caller wants a bound other than one it ships.
	*/
  readonly timeoutMilliseconds?: number;
}) => Promise<CommandOutput>;
/**
The name of the interpreter the service runs the program with, as the installing `PATH` names it, never resolved through a link: a
toolchain launcher keeps its name across a toolchain update, where the versioned program behind it does not.
*/
export declare const INTERPRETER_NAME = "node";
/**
Where one step's report lines go, which a test collects.
*/
type UnitReport = (line: string) => void;
/**
What an install is given.
*/
type InstallStep = {
  /**
	The folder the account's units are written into.
	*/
  readonly unitDirectory: string;
  /**
	The checkout the units name.
	*/
  readonly repository: string;
  /**
	The text of each unit to write, by its file name.
	*/
  readonly units: ReadonlyMap<string, string>;
  /**
	How a command is run.
	*/
  readonly run: RunCommand;
  /**
	Where the step's lines go.
	*/
  readonly report: UnitReport;
};
/**
What a removal is given.
*/
type RemovalStep = {
  /**
	The folder the account's units are removed from.
	*/
  readonly unitDirectory: string;
  /**
	The names of the units to remove.
	*/
  readonly unitNames: readonly string[];
  /**
	How a command is run.
	*/
  readonly run: RunCommand;
  /**
	Where the step's lines go.
	*/
  readonly report: UnitReport;
};
/**
How one check asks the service one question, which a test replaces with an answer of its own.
*/
type AskTheService = (request: {
  readonly port: number;
  readonly timeoutMilliseconds?: number;
}) => Promise<ServiceAnswer>;
/**
What a check is given.
*/
type CheckStep = InstallStep & {
  /**
	How the service is asked one question.
	*/
  readonly ask?: AskTheService;
};
/**
Says whether what is installed is what the checkout would install, and whether the service answers a question, without changing
anything.

@param unitDirectory - the folder the account's units are read from

@param repository - the checkout the units name

@param units - the text of each unit, by its file name

@param run - how a command is run

@param report - where the step's lines go

@param ask - how the service is asked one question

@returns zero when each unit file matches the rendered text, the programs are there, the socket is enabled and active, and the
service answered a question with status 200; one otherwise, after the report named each part that does not stand

@throws Error when a unit file cannot be read

@example
```ts
process.exitCode = await checkTheUnits({ unitDirectory, repository, units, run, report, },);
```
*/
export declare function checkTheUnits({ unitDirectory, repository, units, run, report, ask }: CheckStep): Promise<number>;
/**
Writes the three units where they differ, verifies them, makes the manager let go of an older copy, and enables and starts the
socket.

Nothing here reloads the manager: a manager that holds nothing of these units reads the files as they were written, and one that
holds an older copy is asked to let go of it. A manager that will not let go is one where another loaded unit references the
copy it holds; the socket is then started again on the words the manager holds, and the report says what runs and when the
written files are read.

@param unitDirectory - the folder the account's units are written into

@param repository - the checkout the units name

@param units - the text of each unit, by its file name

@param run - how a command is run

@param report - where the step's lines go

@returns zero when the socket was enabled and started on the files this command wrote, and one when a step failed or the
manager still runs an older copy, after the report said what runs and when the files are read

@throws Error when a unit file cannot be written

@example
```ts
process.exitCode = await installTheUnits({ unitDirectory, repository, units, run, report, },);
```
*/
export declare function installTheUnits({ unitDirectory, repository, units, run, report }: InstallStep): Promise<number>;
/**
Stops the socket and the service and removes the three unit files, and says what stands when it is done.

A service run that is going is stopped too, because the socket alone does not end the service it started. The files are removed
even when the manager refuses to stop or disable a unit, because a unit that refused to stop is no reason to leave its file
behind.

@param unitDirectory - the folder the account's units are removed from

@param unitNames - the names of the units to remove

@param run - how a command is run

@param report - where the step's lines go

@returns zero when the files are gone and the manager let go of the units, and one when a step failed or it still holds one of
them, after the report said so

@example
```ts
process.exitCode = await uninstallTheUnits({ unitDirectory, unitNames, run, report, },);
```
*/
export declare function uninstallTheUnits({ unitDirectory, unitNames, run, report }: RemovalStep): Promise<number>;
/**
Runs the three steps from a command line.

@param argv - the words after the program's name

@param run - how commands are run, which a test scripts its own of

@param report - where every line goes, which a test collects

@param homeOf - the account's home when none is named, which a test gives a folder of its own

@param codeFolderOf - the folder this command's own code lies in, which the main checkout is found from when none is named

@param ask - how the service is asked one question, which a test replaces

@returns the process exit code

@throws Error when the words name no step or more than one, when no folder holding this command's code is a checkout and none was
named, or when the checkout is a linked worktree

@example
```ts
process.exitCode = await main({ argv: ['--check',], },);
```
*/
declare function main({ argv, run, report, homeOf, codeFolderOf, ask }: {
  readonly argv: readonly string[];
  readonly run?: RunCommand;
  readonly report?: UnitReport;
  readonly homeOf?: () => string;
  readonly codeFolderOf?: () => string;
  readonly ask?: AskTheService;
}): Promise<number>;
/**
The folder of this package's unit sources, below the checkout the units describe.
*/
export declare const UNIT_SOURCE_FOLDER_PARTS: readonly string[];
/**
The socket unit systemd starts on the first question after login.
*/
export declare const SOCKET_UNIT_NAME: string;
/**
The service unit the socket starts.
*/
export declare const SERVICE_UNIT_NAME: string;
/**
The template unit both of the others name in OnFailure=.
*/
export declare const ALERT_UNIT_NAME: string;
/**
The command a person types to install the units, which every report that names a step names.
*/
export declare const INSTALL_COMMAND: string;
/**
The program the service runs, below the checkout: the committed bundle of the main checkout.
*/
export declare const SERVICE_BUNDLE_PARTS: readonly string[];
/**
The program the failure alert runs to post a desktop notification, below the checkout.
*/
export declare const POST_NOTIFICATION_PROGRAM_PARTS: readonly string[];
/**
The loopback port of the socket, below the range Linux gives out by itself.

Measured on 2027-01-02T00:35:17-05:00: `/proc/sys/net/ipv4/ip_local_port_range` held 32768 60999, `/etc/services` had no
entry for 27411, no configuration of this repository named it, and `ss --listening --tcp --numeric` listed nothing on it.
*/
export declare const SERVICE_PORT: number;
/**
The address the service answers on, as Claude Code's HTTP hook settings name it.
*/
export declare const SERVICE_BASE_URL: string;
/**
Seconds Claude Code waits for one HTTP hook question before it stops waiting and runs the command unchecked.

The install program prints this as `timeout` in the handler settings, and the owner's settings hold ten seconds.
*/
export declare const CLAUDE_CODE_HOOK_TIMEOUT_SECONDS: number;
/**
Milliseconds from a question's arrival until the service answers it, waiting in the queue included.

Two seconds below Claude Code's ten-second timeout so the answer reaches the caller before it stops waiting; an entry
whose own bound is shorter keeps that shorter bound.
*/
export declare const QUESTION_ANSWER_BOUND_MS: number;
/**
The resource caps of the service, sized from a measurement of the real bundle on 2027-01-02 and explained beside each value in
`systemd/claude-code-hooks.service`.

Measured at 2027-01-02T07:04:17-05:00 with the bundle in a throwaway home on a port of its own and `UV_THREADPOOL_SIZE=9`:
with all eight workers busy it held VmHWM 203868 kB (about 199.1 MiB) and 23 threads; after a start and 1000 guardrail
questions it held VmHWM 159584 kB (about 155.8 MiB) and 19 threads.

- `MEMORY_MAX`: 640M is a little over three times the larger peak of 203868 kB.
- `MEMORY_SWAP_MAX`: the same value, so the whole allowance is twice the larger peak and a runaway service cannot page the
machine out.
- `TASKS_MAX`: 128 is over five times the peak of 23 threads.
- `NOFILE_LIMIT`: well above the file descriptors the service can hold open, so a full table cannot close a client without a
word and let its command run unchecked.
*/
export declare const SERVICE_LIMITS: Readonly<Record<string, string>>;
/**
The lines a person puts in ~/.claude/settings.json, with this service's address, which the install prints.
*/
export declare const CLAUDE_CODE_SETTINGS_LINES: string;
/**
What the unit templates are rendered with: the checkout the units name, the interpreter and the program the service runs, and the
address, caps and notification program of the units.

@param repository - the main checkout

@param node - the interpreter's path, as the installing `PATH` names it

@returns the value of every placeholder of the three templates

@example
```ts
const values = valuesOf({ repository: '/r', node: '/usr/bin/node', },);
```
*/
export declare function valuesOf({ repository, node }: {
  readonly repository: string;
  readonly node: string;
}): Readonly<Record<string, string>>;
/**
The text of the three units, rendered for one account and one checkout.

@param repository - the main checkout the units describe

@param values - what every placeholder is replaced with

@returns each unit's name and the text to write

@throws Error when a template cannot be read or rendered

@example
```ts
const units = await renderedUnitsOf({ repository: '/repo', values, },);
```
*/
export declare function renderedUnitsOf({ repository, values }: {
  readonly repository: string;
  readonly values: Readonly<Record<string, string>>;
}): Promise<ReadonlyMap<string, string>>;
/**
The path of the service bundle below a checkout, which has to exist for the service to start.

@param repository - the main checkout

@returns the bundle's path

@example
```ts
serviceBundleOf({ repository: '/repo', }); // '/repo/package/.../bundle/node/index.mjs'
```
*/
export declare function serviceBundleOf({ repository }: {
  readonly repository: string;
}): string;
/**
The path of the notification program below a checkout, which the failure alert runs.

@param repository - the main checkout

@returns the program's path

@example
```ts
notificationProgramOf({ repository: '/repo', });
```
*/
export declare function notificationProgramOf({ repository }: {
  readonly repository: string;
}): string;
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
How many judgment workers the service keeps.

Measured at 2027-01-02T04:53:06-05:00 on this Linux host (load average 51.4, 53.5, 50.6 then 50.2, 53.2, 50.5), three turned rounds per count:
memory after 1000 questions median: 1 worker 104.0 MiB, 2 workers 120.6 MiB, 3 workers 138.6 MiB, 4 workers 153.7 MiB;
ten questions at once median: 1 worker 4.83 ms, 2 workers 10.10 ms, 3 workers 9.11 ms, 4 workers 10.33 ms.
Four costs 33.1 MiB more than two after 1000 questions for the same ten-question time, and lets four judgments hang without starting another worker.
*/
declare const DEFAULT_WORKER_COUNT = 4;
/**
Most judgment workers the pool starts when questions keep waiting.

Four kept workers answer the usual load; four more let eight questions wait at once before a later one waits for the first to finish.
Each worker beyond the first costs about 16 MiB from the table beside `DEFAULT_WORKER_COUNT`, and the unit's memory and task caps
are sized from a measured peak with all eight running.
*/
declare const MAX_WORKER_COUNT: number;
/**
How long a question waits for a busy pool before the pool starts one more worker.

A fast judgment takes a few milliseconds, so a burst of fast questions drains before this and starts no worker.
*/
declare const QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS: number;
/**
The libuv file thread count: every worker may have one file read waiting and one more thread still reads.
*/
declare const WORKER_THREADPOOL_SIZE: number;
export { type AskTheService, type CheckStep, DEFAULT_WORKER_COUNT, type HookOverride, type InstallStep, MAX_WORKER_COUNT, QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS, type RemovalStep, type RunnerReplacementWatch, type RunnerWatchSources, type RunningHooksService, type ServiceAnswer, type StartHooksServiceOptions, type UnitReport, WORKER_THREADPOOL_SIZE, main as mainOfInstallTheHooksService, watchRunnerFile };