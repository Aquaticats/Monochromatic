/**
 Parses the command line, selects the backend, routes to the operation, and
 prints what went wrong when the operation fails.

 @module
 */

import { inspect, } from 'node:util';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { runSync, } from '@optique/run';

import { hostAliasForKind, } from './backend/host-backend-kind.ts';
import {
  BACKEND_FLAG,
  resolveBackendKind,
  selectBackendWithStoredCredentials,
} from './backend/registry.ts';
import { AUTO_BACKEND_KIND, } from './backend/types.ts';
import { SERVER_TYPE_FLAG, } from './backend/size-request.ts';
import { runDestroy, } from './destroy-command.ts';
import {
  parser,
  type MvmArgs,
} from './index-parsers.ts';
import {
  pullFromVm,
  pushToVm,
} from './host-guest-file-transfer.ts';
import {
  isCommandAboutWhatABackendKeeps,
  runACommandAboutWhatABackendKeeps,
} from './commands-about-what-a-backend-keeps.ts';
import { leftoverLine, } from './leftover-removal.ts';
import { printListing, } from './list-command.ts';
import { refuseNetworkNoneOnRentedMachine, } from './network-mode.ts';
import { sweepMachinesOfEndedRuns, } from './background-sweeps-for-a-command.ts';
import { runCommitInAMachine, } from './run-commit-command.ts';
import {
  forwardBackendResult,
  keepLogLinesOffStandardOutput,
  runOneShotInAMachine,
} from './run-command.ts';
import { REFUSAL_EXIT_STATUS, } from './branch-scan.ts';
import { runWindowsDevToolsBakeFromEnvironment, } from './windows-dev-tools-template-background-bake.ts';
import { createOrClone, } from './cli-create-and-clone.ts';

//region Constants

/**
 How many levels of nested causes a --verbose failure report shows.
 */
const CAUSE_CHAIN_DEPTH = 6;

/**
 The commands whose standard output is another program's.
 */
const COMMANDS_THAT_HAND_ON_OUTPUT: ReadonlySet<string> = new Set([
  'exec',
  'run',
  'runCommit',
],);

//endregion Constants

//region Dispatch

/**
 Parses the command line, selects the backend, and runs the parsed subcommand,
 printing what went wrong when it fails.

 @param backendValue - backend word the command line named

 @param boundary - index past which tokens belong to the guest command

 @param filteredArgs - words left after global flags were stripped

 @param hostValue - host alias the command line named

 @param rawArgs - raw arguments after the script name

 @example
 ```ts
 await runCliDispatch({ backendValue, boundary, filteredArgs, hostValue, rawArgs });
 ```
 */
export async function runCliDispatch({
  backendValue,
  boundary,
  filteredArgs,
  hostValue,
  rawArgs,
}: {
  readonly backendValue: string;
  readonly boundary: number;
  readonly filteredArgs: readonly string[];
  readonly hostValue: string;
  readonly rawArgs: readonly string[];
},): Promise<void> {
  /**
   TODO: deprecate Optique
   Parsed CLI result from process.argv
   */
  const args = runSync(
    parser,
    {
      programName: 'mvm',
      ...(filteredArgs[0] === 'scan-a-branch' ? { errorExitCode: REFUSAL_EXIT_STATUS, } : {}),
      args: [...filteredArgs,],
      help: 'option',
      aboveError: 'help',
      brief: message`mvm - ephemeral VM manager`,
      footer:
        message`Pass --verbose before the subcommand to enable debug logging. Pass --backend <auto|aws|beam|beam-container|gcloud|gcloud-run|hetzner|libvirt|ovh|podman> (or set MVM_BACKEND) to name the backend. There is no default. A branch scan with --live-listing needs no backend.`,
    },
  );
  try {
    await dispatch({
      args,
      backendValue,
      hostValue,
    },);
  }
  catch (error) {
    console.error(
      rawArgs
        .slice(
          0,
          boundary,
        )
        .includes('--verbose',)
        ? inspect(
          error,
          { depth: CAUSE_CHAIN_DEPTH, },
        )
        : `mvm: ${caughtValueText(error,)}`,
    );
    process.exitCode = args.cmd === 'scan-a-branch' ? REFUSAL_EXIT_STATUS : 1;
  }
}

/**
 Selects the backend and runs one parsed subcommand.

 @param args - parsed command line

 @param backendValue - backend word the command line named

 @param hostValue - host alias the command line named

 @throws Error when the backend or the operation fails; the caller reports it
 */
async function dispatch({
  args,
  backendValue,
  hostValue,
}: {
  readonly args: MvmArgs;
  readonly backendValue: string;
  readonly hostValue: string;
},): Promise<void> {
  if (COMMANDS_THAT_HAND_ON_OUTPUT.has(args.cmd,))
    keepLogLinesOffStandardOutput();
  if (args.cmd === 'scan-a-branch') {
    /**
     A supplied listing needs no credentials and must never contact a provider.
     */
    const { runBranchScan, } = await import('./branch-scan-main.ts');
    process.exitCode = await runBranchScan({
      argv: backendValue === '' ? args.argv : [
        `${BACKEND_FLAG}=${backendValue}`,
        ...args.argv,
      ],
    },);
    return;
  }
  if (args.cmd === 'bakeWindowsDevTools') {
    await runWindowsDevToolsBakeFromEnvironment();
    return;
  }
  /**
   The backend kind the command line names.
   */
  const kind = resolveBackendKind(backendValue,);
  /**
   Host alias the command named.
   */
  const host = hostAliasForKind({
    hostValue,
    kind,
  },);
  if ((kind !== 'libvirt') && (kind !== AUTO_BACKEND_KIND)
    && ((args.cmd === 'create') || (args.cmd === 'run'))) {
    refuseNetworkNoneOnRentedMachine({
      backend: kind,
      ...(args.network === undefined ? {} : { network: args.network, }),
    },);
  }
  /**
   Selected backend, loaded after any refusal the command line earns before
   credentials are read.
   */
  const backend = await selectBackendWithStoredCredentials(kind,);
  await sweepMachinesOfEndedRuns({
    cmd: args.cmd,
    kind,
  },);
  if (args.cmd === 'create') {
    await createOrClone({
      args,
      backend,
      host,
    },);
  }
  else if (args.cmd === 'sizes') {
    /**
     What a create with these arguments would take, read through the create's own
     resolution and printed without making anything.
     */
    const answer = await backend.sizes({
      ...(args.image !== undefined ? { image: args.image, } : {}),
      ...(args.serverType !== undefined ? { serverType: args.serverType, } : {}),
      ...(args.location !== undefined ? { location: args.location, } : {}),
      ...(args.needs !== undefined ? { needs: args.needs, } : {}),
      ...(args.vcpus !== undefined ? { vcpus: args.vcpus, } : {}),
      ...(args.memoryGiB !== undefined ? { memoryGiB: args.memoryGiB, } : {}),
      overrideFlag: SERVER_TYPE_FLAG,
    },);
    for (const line of answer.lines) {
      console.log(line,);
    }
  }
  else if (args.cmd === 'shell')
    await backend.shell({ name: args.name, },);
  else if (args.cmd === 'list') {
    await printListing({
      backend,
      ...(host === '' ? {} : { host, }),
      ...((args.prefix === undefined) ? {} : { prefix: args.prefix, }),
    },);
  }
  else if (args.cmd === 'leftovers') {
    /**
     Folders and kept run-commit templates this backend names, which nothing
     here removes.
     */
    const leftovers = await backend.leftovers(host === '' ? {} : { host, },);
    if (leftovers.length === 0)
      console.log('no folder stands under the vms directory without a machine behind it',);
    else {
      for (const leftover of leftovers)
        console.log(leftoverLine(leftover,),);
      console.log('nothing here was removed',);
    }
  }
  else if (isCommandAboutWhatABackendKeeps(args,))
    await runACommandAboutWhatABackendKeeps({
      args,
      backend,
      kind,
    },);
  else if (args.cmd === 'update')
    await backend.update({ onlyWhatChanged: args.onlyWhatChanged, },);
  else if (args.cmd === 'destroy')
    await runDestroy({
      args,
      backend,
    },);
  else if (args.cmd === 'exec') {
    /**
     Execution result with stdout, stderr, and exit code.
     */
    const result = await backend.exec({
      name: args.name,
      standardInput: args.standardInput ? 'forward' : 'end',
      words: args.words,
    },);
    forwardBackendResult(result,);
  }
  else if (args.cmd === 'runCommit')
    await runCommitInAMachine({
      args,
      backend,
    },);
  else if (args.cmd === 'push') {
    /**
     Transfer result whose guest path is the one the backend reports for the file.
     */
    const pushed = await pushToVm({
      backend,
      name: args.name,
      hostPath: args.hostPath,
      guestPath: args.guestPath,
    },);
    console.log(`pushed ${pushed.hostPath} -> ${pushed.guestPath} in VM ${pushed.name}`,);
  }
  else if (args.cmd === 'pull') {
    /**
     Transfer result whose content was already written to the host path.
     */
    const pulled = await pullFromVm({
      backend,
      name: args.name,
      guestPath: args.guestPath,
      hostPath: args.hostPath,
    },);
    console.log(`pulled ${pulled.guestPath} -> ${pulled.hostPath} from VM ${pulled.name}`,);
  }
  else if (args.cmd === 'screenshot') {
    if (backend.screenshot === undefined) {
      throw new Error(
        `screenshots are taken only of guests on this machine (--backend libvirt): a rented machine's screen is not reachable from here, and ${args.name} was named on another backend`,
      );
    }
    console.log(`saved the screen of VM ${args.name} to ${await backend.screenshot({
      file: args.file,
      name: args.name,
    },)}`,);
  }
  else
    await runOneShotInAMachine({
      args,
      backend,
    },);
}

//endregion Dispatch
