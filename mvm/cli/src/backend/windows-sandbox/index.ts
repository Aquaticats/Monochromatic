/**
 The Windows Sandbox backend: one sandbox at a time on a host computer, started
 under an identity `mvm` chose through a temporary scheduled task in the
 signed-in session, every `winapp` call naming that identity.

 @module
 */

import type { Backend, } from '../types.ts';
import {
  hostRootFolder,
} from '../hosts/host-files.ts';
import { hostBackend, } from '../hosts/host-backend.ts';
import { askSandboxStates, } from './end-sandbox.ts';
import { createWindowsSandbox, } from './create-sandbox.ts';
import { execWindowsSandbox, } from './exec-in-sandbox.ts';
import {
  pullFileFromSandbox,
  pushFileToSandbox,
} from './sandbox-file-copy.ts';
import {
  destroyAllWindowsSandboxes,
  destroyWindowsSandbox,
} from './destroy-sandbox.ts';
import { winappPath, } from './power-shell.ts';

//region Backend

/**
 The Windows Sandbox backend with create, exec, both file copies, destroy, list
 and leftovers.

 @example
 ```ts
 const backend = windowsSandboxBackend;
 ```
 */
export const windowsSandboxBackend: Backend = hostBackend({
  backend: 'windows-sandbox',
  operations: {
    create: createWindowsSandbox,
    destroy: destroyWindowsSandbox,
    destroyAll: destroyAllWindowsSandboxes,
    exec: execWindowsSandbox,
    machineStates: async function machineStates({
      alias,
      notes,
    },) {
      /**
       Host operating system.
       */
      const os = 'windows' as const;
      return await askSandboxStates({
        alias,
        notes,
        winapp: winappPath(hostRootFolder(os,),),
      },);
    },
    pullFile: pullFileFromSandbox,
    pushFile: pushFileToSandbox,
  },
},);

//endregion Backend

export {
  parseWindowsSandboxIds,
  endSandbox,
  listOpenSandboxes,
  askSandboxStates,
} from './end-sandbox.ts';
export {
  endMakerScript,
  removeFolderScript,
} from './sandbox-maker-scripts.ts';
export { runHostPowerShell as runSandboxHostPowerShell, } from '../hosts/host-powershell.ts';
export {
  argumentString,
  sandboxTaskScript,
  type SandboxOperation,
  type TaskOutputPaths,
} from './sandbox-operation.ts';
export {
  TASK_STATUS_PREFIX,
  TASK_STDERR_PREFIX,
  TASK_STDOUT_PREFIX,
  taskAnswerScript,
} from './sandbox-task-answer-script.ts';
export {
  runSandboxTask,
  registerAndWaitScript,
  SANDBOX_TASK_WAIT_MS,
  type SandboxTaskResult,
} from './sandbox-task.ts';
export {
  SANDBOX_ID_FILE,
  SANDBOX_TASK_NAME_PREFIX,
  SANDBOX_WORK_AREA,
  sandboxIdPath,
  sandboxTaskName,
  windowsSandboxFolder,
  winappPath,
} from './power-shell.ts';
