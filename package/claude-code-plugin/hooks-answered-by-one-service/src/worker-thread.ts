/**
 The worker thread's side of the service: loads hook entries, judges one task at a time and answers without logging event text.
 
 @module
 */

import {
  parentPort,
  type MessagePort,
} from 'node:worker_threads';
import {
  NO_STDOUT,
  type WriterOutput,
} from '@monochromatic-dev/claude-code-plugin-source/runtime';

import {
  type ErasedHookDefinition,
  errorNameOf,
} from './hook-types.ts';
import type {
  WorkerMessage,
  WorkerReady,
  WorkerTask,
} from './worker-protocol.ts';

/**
 Loaded hook entries from test fixture modules, by module URL.
 */
const loadedExternalHooks = new Map<string, Promise<ErasedHookDefinition>>();

/**
 Imports one test fixture module and reads its `hook` export.
 
 @param moduleUrl - module URL a test supplied
 
 @returns that module's erased hook definition
 
 @throws TypeError when the module exports no hook object
 
 @example
 ```ts
 await importHookModule('file:///tmp/stand-in-hook.mjs');
 ```
 */
async function importHookModule(moduleUrl: string,): Promise<ErasedHookDefinition> {
  /**
   Module namespace the import answered.
   */
  const module: unknown = await import(moduleUrl,);
  /**
   Hook object the module exports.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- a test fixture module exports the object this service and the test agree on
  const {hook,} = (module as { readonly hook?: ErasedHookDefinition; });
  if ((hook === undefined) || ((typeof hook) !== 'object')
    || (hook === null))
    throw new TypeError('a hook module exports no hook object',);
  return hook;
}

/**
 Reads the `hook` export of one module the test handed to the service, caching it.
 
 @param moduleUrl - module URL a test supplied
 
 @returns that module's erased hook definition
 
 @throws TypeError when the module exports no hook object
 
 @example
 ```ts
 await externalHookOf('file:///tmp/stand-in-hook.mjs');
 ```
 */
async function externalHookOf(moduleUrl: string,): Promise<ErasedHookDefinition> {
  /**
   Module import already started or finished for this URL.
   */
  const existing = loadedExternalHooks.get(moduleUrl,);
  if (existing !== undefined)
    return await existing;
  /**
   Import started for this URL.
   */
  const loaded = importHookModule(moduleUrl,);
  loadedExternalHooks.set(
    moduleUrl,
    loaded,
  );
  return await loaded;
}

/**
 Finds the definition one task names, from the built-in endpoints or a test module.
 
 @param task - task naming its endpoint and optional external module URL
 
 @returns the hook definition to run
 
 @throws RangeError when a built-in endpoint is unknown
 
 @example
 ```ts
 await hookOfTask({ type: 'task', id: 1, endpoint: '/guardrail', raw: '{}' });
 ```
 */
async function hookOfTask({
  task,
  builtIns,
}: {
  readonly task: WorkerTask;
  readonly builtIns: ReadonlyMap<string, ErasedHookDefinition>;
},): Promise<ErasedHookDefinition> {
  if (task.entryModuleUrl !== undefined)
    return await externalHookOf(task.entryModuleUrl,);
  /**
   Built-in definition the endpoint names.
   */
  const hook = builtIns.get(task.endpoint,);
  if (hook === undefined)
    throw new RangeError(`unknown hook endpoint ${task.endpoint}`,);
  return hook;
}

/**
 Runs one task and serializes its answer, or names the failure without its message.
 
 @param task - task to run
 
 @returns the worker's answer message
 
 @example
 ```ts
 await answerTask({ type: 'task', id: 1, endpoint: '/guardrail', raw: '{}' });
 ```
 */
async function answerTask({
  task,
  builtIns,
}: {
  readonly task: WorkerTask;
  readonly builtIns: ReadonlyMap<string, ErasedHookDefinition>;
},): Promise<WorkerMessage> {
  try {
    /**
     Definition this task runs.
     */
    const hook = await hookOfTask({
      task,
      builtIns,
    },);
    /**
     Event the definition's parser read.
     */
    const event = hook.parser(task.raw,);
    /**
     Handler's answer.
     */
    const output = await hook.handler(
      event,
      task.settings,
    );
    /**
     Writer's serialized answer.
     */
    const written: WriterOutput = hook.writer(output,);
    return {
      type: 'answer',
      id: task.id,
      state: 'done',
      output: written === NO_STDOUT ? '' : written,
    };
  }
  catch (error) {
    return {
      type: 'answer',
      id: task.id,
      state: 'failed',
      errorName: errorNameOf(error,),
    };
  }
}

/**
 Starts the worker loop: announces readiness, then answers each task the service sends.
 
 @param port - the worker's port to its parent thread
 
 @example
 ```ts
 runHookWorker(parentPort);
 ```
 */
export async function runHookWorker(
  port: MessagePort,): Promise<void> {
  process.env
    .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
  /**
   Worker-only hook definitions, loaded here so the main thread never evaluates them.
   */
  const { builtInHookDefinitions, } = await import('./worker-hook-definitions.ts');
  /**
   The built-in endpoint definitions this worker answers.
   */
  const builtIns = builtInHookDefinitions();
  port.on(
    'message',
    function onTask(task: WorkerTask,): void {
      if (task.type !== 'task')
        return;
      void (async function answerOne(): Promise<void> {
        /**
         Answer this task produced.
         */
        const answer = await answerTask({
          task,
          builtIns,
        },);
        port.postMessage(answer,);
      })();
    },
  );
  port.postMessage({ type: 'ready', } satisfies WorkerReady,);
}

/**
 The parent port of a worker thread, checked rather than asserted.
 
 @returns the port
 
 @throws Error when called outside a worker thread
 
 @example
 ```ts
 const port = parentPortOrThrow();
 ```
 */
export function parentPortOrThrow(): MessagePort {
  if (parentPort === null)
    throw new Error('the worker entry runs only inside a worker thread',);
  return parentPort;
}
