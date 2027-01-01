/**
 Runtime-local observation of live processes managed by `@aliou/pi-processes`.
 
 @module
 */

import type {
  ExtensionAPI,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Process identity constants

/**
 Public tool name registered by `@aliou/pi-processes`.
 
 @example
 ```ts
 console.log(PROCESS_TOOL_NAME);
 ```
 */
const PROCESS_TOOL_NAME = 'process';

/**
 Public custom-message type emitted for process lifecycle updates.
 
 @example
 ```ts
 console.log(PROCESS_UPDATE_CUSTOM_TYPE);
 ```
 */
const PROCESS_UPDATE_CUSTOM_TYPE = 'ad-process:update';

/**
 Process statuses that still represent live operating-system work.
 
 @example
 ```ts
 console.log(LIVE_PROCESS_STATUSES.running);
 ```
 */
const LIVE_PROCESS_STATUSES = {
  running: true,
  terminating: true,
  terminate_timeout: true,
} as const satisfies Readonly<Record<string, true>>;

/**
 Sentinel returned when an external snapshot does not represent live work.
 
 @example
 ```ts
 console.log(typeof PROCESS_SNAPSHOT_NOT_LIVE);
 ```
 */
const PROCESS_SNAPSHOT_NOT_LIVE: unique symbol = Symbol('process snapshot does not represent live work',);

//endregion Process identity constants

//region Monitor contracts

/**
 One live process identity with the name its own tool or lifecycle message reported.
 */
type LiveBackgroundProcess = {
  readonly id: string;
  readonly name: string;
};

/**
 Immutable runtime view of live process identities.
 */
type BackgroundProcessState = {
  readonly liveProcesses: readonly LiveBackgroundProcess[];
  readonly terminalProcessIds: readonly string[];
};

/**
 Goal-owned monitor boundary used by settlement policy.
 */
type BackgroundProcessMonitor = {
  /**
   Report whether observed process state contains live work.
   */
  readonly hasLiveBackgroundProcess: () => boolean;

  /**
   Name every observed live process, falling back to its identity.
   */
  readonly liveBackgroundProcessNames: () => readonly string[];
};

/**
 Minimal message-end event accepted from Pi's extension callback.
 */
type ObservedMessageEndEvent = {
  /**
   Finalized Pi message with extension-specific fields guarded at runtime.
   */
  readonly message: unknown;
};

//endregion Monitor contracts

//region Value guards

/**
 Narrow unknown value to property record.
 
 @param value - candidate structured value
 
 @returns whether named property lookup is safe
 
 @example
 ```ts
 isPropertyRecord({ status: 'running' });
 ```
 */
function isPropertyRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return (value !== null)
    && ((typeof value) === 'object');
}

/**
 Test whether external process status still represents live work.
 
 @param status - untrusted status from process result details
 
 @returns whether status is live
 
 @example
 ```ts
 isLiveProcessStatus('running');
 ```
 */
function isLiveProcessStatus(status: unknown,): boolean {
  if ((typeof status) !== 'string')
    return false;
  return Object.hasOwn(
    LIVE_PROCESS_STATUSES,
    status,
  );
}

//endregion Value guards

//region Snapshot transitions

/**
 Sentinel returned when a process snapshot carries no usable display name.
 */
const NO_REPORTED_NAME: unique symbol = Symbol('process snapshot reports no display name',);

/**
 Read a reported process display name, ignoring an absent or blank one.
 
 @param name - untrusted display name from a process snapshot
 
 @returns trimmed display name or the absence sentinel
 
 @example
 ```ts
 reportedProcessName('build');
 ```
 */
function reportedProcessName(name: unknown,): string | typeof NO_REPORTED_NAME {
  if ((typeof name) !== 'string')
    return NO_REPORTED_NAME;
  return name.trim() === '' ? NO_REPORTED_NAME : name.trim();
}

/**
 Read one live process identity and its reported name from an external snapshot.
 
 @param value - candidate `ProcessInfo` object
 
 @returns live process or domain sentinel for malformed or terminal snapshots
 
 @example
 ```ts
 liveProcess({ id: 'proc_1', name: 'build', status: 'running' });
 ```
 */
function liveProcess(value: unknown,): LiveBackgroundProcess | typeof PROCESS_SNAPSHOT_NOT_LIVE {
  if (!isPropertyRecord(value,))
    return PROCESS_SNAPSHOT_NOT_LIVE;
  if ((typeof value.id) !== 'string')
    return PROCESS_SNAPSHOT_NOT_LIVE;
  if (!isLiveProcessStatus(value.status,))
    return PROCESS_SNAPSHOT_NOT_LIVE;
  /**
   Display name the snapshot reports, or the absence sentinel when it names none.
   */
  const reportedName = reportedProcessName(value.name,);
  return {
    id: value.id,
    name: (typeof reportedName) === 'symbol' ? value.id : reportedName,
  };
}

/**
 Add or replace one live process without mutating prior state.
 
 @param liveProcesses - current live processes
 
 @param process - live process to retain
 
 @returns process list containing process
 
 @example
 ```ts
 addLiveProcess({ liveProcesses: [], process: { id: 'proc_1', name: 'build' } });
 ```
 */
function addLiveProcess(
  {
    liveProcesses,
    process,
  }: {
    readonly liveProcesses: readonly LiveBackgroundProcess[];
    readonly process: LiveBackgroundProcess;
  },
): readonly LiveBackgroundProcess[] {
  /**
   Matching live process position, or the absence marker.
   */
  const existing = liveProcesses.findIndex(function isSameProcess(entry,) {
    return entry.id === process.id;
  },);
  if (existing === (-1)) {
    return [
      ...liveProcesses,
      process,
    ];
  }
  return liveProcesses.map(function replaceAt(
    entry,
    index,
  ) {
    return index === existing ? process : entry;
  },);
}

/**
 Remove one terminal process without mutating prior state.
 
 @param liveProcesses - current live processes
 
 @param processId - identity no longer live
 
 @returns processes excluding process
 
 @example
 ```ts
 removeLiveProcess({ liveProcesses: [{ id: 'proc_1', name: 'build' }], processId: 'proc_1' });
 ```
 */
function removeLiveProcess(
  {
    liveProcesses,
    processId,
  }: {
    readonly liveProcesses: readonly LiveBackgroundProcess[];
    readonly processId: string;
  },
): readonly LiveBackgroundProcess[] {
  return liveProcesses.filter(function isDifferentProcess(entry,) {
    return entry.id !== processId;
  },);
}

/**
 Add one terminal process identity without mutating prior state.
 
 @param processIds - current unique identities
 
 @param processId - identity to retain
 
 @returns identity list containing process
 
 @example
 ```ts
 addTerminalProcessId({ processIds: [], processId: 'proc_1' });
 ```
 */
function addTerminalProcessId(
  {
    processIds,
    processId,
  }: {
    readonly processIds: readonly string[];
    readonly processId: string;
  },
): readonly string[] {
  return processIds.includes(processId,)
    ? processIds
    : [
      ...processIds,
      processId,
    ];
}

//endregion Snapshot transitions

//region Observers

/**
 Apply finalized `process` tool details to monitor state.
 
 Start results add one live identity.
 List results reconcile every currently live identity.
 Other tools and malformed details leave state unchanged.
 
 @param state - current runtime process state
 
 @param event - finalized Pi tool result
 
 @returns next runtime process state
 
 @example
 ```ts
 observeProcessToolResult({ state, event });
 ```
 */
function observeProcessToolResult(
  {
    state,
    event,
  }: {
    readonly state: BackgroundProcessState;
    readonly event: ForeignBorrowed<ToolResultEvent>;
  },
): BackgroundProcessState {
  if (event.toolName !== PROCESS_TOOL_NAME)
    return state;
  /**
   Process tool details guarded before action-specific observation.
   */
  const { details, } = event;
  if (!isPropertyRecord(details,))
    return state;
  if (details.success !== true)
    return state;
  if (details.action === 'list') {
    if (!Array.isArray(details.processes,))
      return state;
    return {
      liveProcesses: details.processes
        .map(liveProcess,)
        .filter(function isLiveEntry(entry,): entry is LiveBackgroundProcess {
          return (typeof entry) !== 'symbol';
        },),
      terminalProcessIds: state.terminalProcessIds,
    };
  }
  if (details.action !== 'start')
    return state;
  /**
   Live process from successful process start result.
   */
  const process = liveProcess(details.process,);
  if ((typeof process) === 'symbol')
    return state;
  /**
   Current live and terminal identities used by delayed-result guard.
   */
  const {
    liveProcesses,
    terminalProcessIds,
  } = state;
  if (terminalProcessIds.includes(process.id,))
    return state;
  return {
    liveProcesses: addLiveProcess({
      liveProcesses,
      process,
    },),
    terminalProcessIds,
  };
}

/**
 Apply process lifecycle custom message to monitor state.
 
 @param state - current runtime process state
 
 @param event - finalized Pi message event
 
 @returns next runtime process state
 
 @example
 ```ts
 observeProcessLifecycleMessage({ state, event });
 ```
 */
function observeProcessLifecycleMessage(
  {
    state,
    event,
  }: {
    readonly state: BackgroundProcessState;
    readonly event: ForeignBorrowed<ObservedMessageEndEvent>;
  },
): BackgroundProcessState {
  if (!isPropertyRecord(event.message,))
    return state;
  /**
   Finalized message record inspected for process lifecycle provenance.
   */
  const { message, } = event;
  /**
   Provenance and lifecycle payload from finalized custom message.
   */
  const {
    customType,
    details,
    role,
  } = message;
  if (role !== 'custom')
    return state;
  if (customType !== PROCESS_UPDATE_CUSTOM_TYPE)
    return state;
  if (!isPropertyRecord(details,))
    return state;
  /**
   Process lifecycle details guarded before state update.
   */
  if ((details.kind !== 'lifecycle')
    || ((details.status !== 'exited') && (details.status !== 'killed'))
    || ((typeof details.processId) !== 'string')) {
    return state;
  }
  return {
    liveProcesses: removeLiveProcess({
      liveProcesses: state.liveProcesses,
      processId: details.processId,
    },),
    terminalProcessIds: addTerminalProcessId({
      processIds: state.terminalProcessIds,
      processId: details.processId,
    },),
  };
}

//endregion Observers

//region Registration

/**
 Register process observations and expose current liveness to goal settlement.
 
 @param pi - Pi extension API receiving passive result and message observers
 
 @returns runtime-local liveness monitor
 
 @mutates pi - registers `tool_result` and `message_end` handlers
 
 @example
 ```ts
 const monitor = registerBackgroundProcessMonitor(pi);
 ```
 */
function registerBackgroundProcessMonitor(
  pi: ForeignBorrowed<ExtensionAPI>,
): BackgroundProcessMonitor {
  /* oxlint-disable no-restricted-syntax/no-function-root-let -- Pi result and message handlers jointly maintain one runtime-local immutable process snapshot. */
  /**
   Runtime-local immutable process-state cursor shared by passive observers.
   */
  let state: BackgroundProcessState = {
    liveProcesses: [],
    terminalProcessIds: [],
  };
  /* oxlint-enable no-restricted-syntax/no-function-root-let */

  pi.on(
    'tool_result',
    function trackProcessToolResult(event: ForeignBorrowed<ToolResultEvent>,) {
      state = observeProcessToolResult({
        state,
        event,
      },);
    },
  );
  pi.on(
    'message_end',
    function trackProcessLifecycleMessage(event: ForeignBorrowed<ObservedMessageEndEvent>,) {
      state = observeProcessLifecycleMessage({
        state,
        event,
      },);
    },
  );

  return {
    hasLiveBackgroundProcess: function hasLiveBackgroundProcess(): boolean {
      return state.liveProcesses
        .length
        > 0;
    },
    liveBackgroundProcessNames: function liveBackgroundProcessNames(): readonly string[] {
      return state.liveProcesses
        .map(function namedProcess(process,) {
          return process.name === process.id
            ? process.id
            : `${process.name} (${process.id})`;
        },);
    },
  };
}

//endregion Registration

export { registerBackgroundProcessMonitor, };
export type { BackgroundProcessMonitor, };
