#!/usr/bin/env node
import type { ReadonlyDeep, } from 'type-fest';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { runSync, } from '@optique/run';

import { declareThatThisProgramRunsItsOwnWorkers, } from './backend/background-process.ts';
import { hostAliasForKind, } from './backend/host-backend-kind.ts';
import {
  BACKEND_FLAG,
  resolveBackendKind,
  selectBackendWithStoredCredentials,
} from './backend/registry.ts';
import { AUTO_BACKEND_KIND, } from './backend/types.ts';
import {
  describeSizeRequest,
  isEmptySizeRequest,
  memoryGiBArgument,
  SERVER_TYPE_FLAG,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from './backend/size-request.ts';
import {
  endWithProcessArgOfCreate,
  parser,
  splitGlobalFlags,
} from './index-parsers.ts';
import {
  isCommandAboutWhatABackendKeeps,
  runACommandAboutWhatABackendKeeps,
} from './commands-about-what-a-backend-keeps.ts';
import { forwardBackendResult, } from './forward-backend-result.ts';
import { keepLogLinesOffStandardOutput, } from './keep-log-lines-off-standard-output.ts';
import { printListing, } from './list-command.ts';
import {
  refuseNetworkNoneOnAClone,
  refuseNetworkNoneOnRentedMachine,
} from './network-mode.ts';
import { refuseScreenOnAClone, } from './screen-mode.ts';
import {
  runInternalSweepCommand,
  sweepMachinesOfEndedRuns,
} from './background-sweeps-for-a-command.ts';
import { REFUSAL_EXIT_STATUS, } from './branch-scan-exit-status.ts';
import { reportCliFailure, } from './cli-failure-report.ts';
import { keepCleaningUpThroughSignals, } from './backend/run-commit/keep-cleaning-up-through-signals.ts';
import { noScreenshotOf, } from './where-a-screenshot-can-be-taken.ts';

//region Infra flags: stripped before parsing (logger reads --verbose from raw argv; --backend selects the backend)

/**
 Raw args after the script name.
 */
const rawArgs = process.argv
  .slice(2,);

// The hidden words of every background worker are answered right below, before anything else is read.
declareThatThisProgramRunsItsOwnWorkers();

if (rawArgs[0] === '--internal-iap-tunnel') {
  /**
   Module running the hidden tunnel ProxyCommand.
   */
  const { runIapTunnelProcess, } = await import('./backend/gcloud/iap-tunnel-process.ts');
  process.exit(
    await runIapTunnelProcess(rawArgs.slice(1,),),
  );
}

if (rawArgs[0] === '--internal-gcloud-kept-disk-sweep') {
  /**
   Module running the detached kept-disk sweep worker.
   */
  const { runGcloudKeptDiskSweepWorker, } = await import('./backend/gcloud/run-commit-kept-disk-sweep-worker.ts');
  await runGcloudKeptDiskSweepWorker({ taskJson: rawArgs[1] ?? '', },);
  process.exit(0);
}

if (await runInternalSweepCommand({ rawArgs, },))
  process.exit(0);

/**
 Index of the `--` separator, or end-of-args when absent.
 Infrastructure flags are only stripped before this boundary.
 */
const doubleDashIndex = rawArgs.indexOf('--',);

/**
 Boundary past which tokens belong to the VM command and must not be touched.
 */
const boundary = (doubleDashIndex === (-1)) ? rawArgs.length : doubleDashIndex;

/**
 Keep guest arguments intact when parsing global flags.
 */
const {
  backendValue,
  filteredArgs,
  hostValue,
} = splitGlobalFlags({
  rawArgs,
  boundary,
},);

//endregion Infra flags

//region Dispatch: parse argv, select the backend, and route to the operation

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

/**
 The commands whose standard output is another program's.
 */
const COMMANDS_THAT_HAND_ON_OUTPUT: ReadonlySet<string> = new Set([
  'exec',
  'run',
  'runCommit',
],);

/**
 Selects the backend and runs the parsed subcommand.

 @throws Error when the backend or the operation fails; the caller reports it

 @example
 ```ts
 await dispatch();
 ```
 */
async function dispatch(): Promise<void> {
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
    /**
     Module running the hidden Windows dev-tools bake, loaded only when the command line names it.
     */
    const { runWindowsDevToolsBakeFromEnvironment, } = await import('./windows-dev-tools-template-background-bake.ts');
    await runWindowsDevToolsBakeFromEnvironment();
    return;
  }
  /**
   Selected backend, resolved from `--backend`/`MVM_BACKEND` and guarded against the
   current platform before any work runs. A command that names neither is refused in
   the resolution itself, so no command and no MCP tool can take a default.
   */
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
  if ((kind !== 'libvirt')
    && (kind !== AUTO_BACKEND_KIND)
    && (kind !== 'utm')
    && (kind !== 'hyper-v')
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
    /**
     The floors this create set, empty when it set none.
     */
    const request: SizeRequest = sizeRequest({
      memoryGiB: memoryGiBArgument(args.memoryGiB,),
      vcpus: vcpusArgument(args.vcpus,),
    },);
    /**
     The end-with-process option this create named, checked before anything is made.
     */
    const endWithProcessArg = endWithProcessArgOfCreate(args,);
    if (args.from
      === undefined) {
      /**
       What the create made; a ReactOS create's notes name the build it used.
       */
      const made = await backend.create({
        name: args.name,
        ...(host === '' ? {} : { host, }),
        ...(args.deleteAfter !== undefined ? { deleteAfter: args.deleteAfter, } : {}),
        ...endWithProcessArg,
        ...(args.image !== undefined ? { image: args.image, } : {}),
        ...(args.serverType !== undefined ? { serverType: args.serverType, } : {}),
        ...(args.location !== undefined ? { location: args.location, } : {}),
        ...(args.needs !== undefined ? { needs: args.needs, } : {}),
        ...(args.network !== undefined ? { network: args.network, } : {}),
        ...(args.quotaWaitSeconds !== undefined ? { quotaWaitSeconds: args.quotaWaitSeconds, } : {}),
        ...(args.screen !== undefined ? { screen: args.screen, } : {}),
        ...(isEmptySizeRequest({ request, },) ? {} : request),
        overrideFlag: SERVER_TYPE_FLAG,
      },);
      for (const note of made.notes ?? []) {
        console.error(note,);
      }
    }
    else {
      // A clone boots its source's own size, so a floor cannot be honoured by one.
      if (!isEmptySizeRequest({ request, },)) {
        throw new Error(
          `--from clones an existing machine and keeps its size, so --vcpus and --memory cannot be honoured with it: ${
            describeSizeRequest({ request, },)
          } was asked; drop --from, or drop the size and clone as the source is`,
        );
      }
      // A clone's definition is built here from its source's disk and image, and it
      // takes the network device every guest got before the switch existed, so the
      // switch is refused beside --from rather than dropped.
      refuseNetworkNoneOnAClone({
        ...(args.network === undefined ? {} : { network: args.network, }),
        source: args.from,
      },);
      refuseScreenOnAClone({
        ...(args.screen === undefined ? {} : { screen: args.screen, }),
        source: args.from,
      },);
      // A size named outright is passed on rather than dropped: a cloud backend
      // refuses it and names the one way a clone's size can be named there, and
      // the libvirt backend has no such size to honour, as it has none anywhere.
      await backend.clone({
        destination: args.name,
        source: args.from,
        ...(args.serverType !== undefined ? { serverType: args.serverType, } : {}),
      },);
    }
  }
  else if (args.cmd
    === 'sizes') {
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
  else if (args.cmd
    === 'leftovers') {
    /**
     Folders and kept run-commit templates this backend names, which nothing
     here removes.
     */
    const leftovers = await backend.leftovers(host === '' ? {} : { host, },);
    if (leftovers.length
      === 0)
      console.log('no folder stands under the vms directory without a machine behind it',);
    else {
      /**
       Module naming one leftover, loaded only when a leftover is printed.
       */
      const { leftoverLine, } = await import('./leftover-removal.ts');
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
  else if (args.cmd
    === 'update')
    await backend.update({ onlyWhatChanged: args.onlyWhatChanged, },);
  else if (args.cmd
    === 'destroy') {
    /**
     Module running a destroy, loaded only when the command line names one.
     */
    const { runDestroy, } = await import('./destroy-command.ts');
    await runDestroy({
      args,
      backend,
    },);
  }
  else if (args.cmd
    === 'exec') {
    /**
     Whether this backend streams a Hyper-V machine's output while its command
     runs, so an interrupt ends the command in the machine.
     */
    const streamsOutput = kind === 'hyper-v';
    /**
     Abort signal that ends the command in the machine when this run is interrupted.
     */
    const abort = new AbortController();
    /**
     Listening for the signals that end this run, when the backend streams.
     */
    const watching = streamsOutput
      ? keepCleaningUpThroughSignals({
        onFirst: function stopCommand(): void {
          abort.abort();
        },
        onLater: function sayStopping(): void {
          // One interrupt already asked the machine's command to end.
        },
      },)
      : undefined;
    try {
      /**
       Execution result with stdout, stderr, and exit code.
       */
      const result = await backend.exec({
        name: args.name,
        ...(streamsOutput
          ? {
            onStderr: function writeStderr(chunk: Buffer,): void {
              process.stderr
                .write(chunk,);
            },
            onStdout: function writeStdout(chunk: Buffer,): void {
              process.stdout
                .write(chunk,);
            },
            signal: abort.signal,
          }
          : {}),
        standardInput: args.standardInput ? 'forward' : 'end',
        words: args.words,
      },);
      if (result.streamed === true) {
        if (result.exitCode !== 0)
          process.exitCode = result.exitCode;
      }
      else
        forwardBackendResult(result,);
    }
    finally {
      watching?.[Symbol.dispose]();
    }
  }
  else if (args.cmd
    === 'runCommit') {
    /**
     Module running a commit on a fresh machine, loaded only when the command line names it.
     */
    const { runCommitInAMachine, } = await import('./run-commit-command.ts');
    await runCommitInAMachine({
      args,
      backend,
      ...(host === '' ? {} : { host, }),
    },);
  }
  else if (args.cmd
    === 'push') {
    /**
     Module pushing and pulling files, loaded only when the command line names one.
     */
    const { pushToVm, } = await import('./host-guest-file-transfer.ts');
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
  else if (args.cmd
    === 'pull') {
    /**
     Module pushing and pulling files, loaded only when the command line names one.
     */
    const { pullFromVm, } = await import('./host-guest-file-transfer.ts');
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
  else if (args.cmd
    === 'screenshot') {
    if (backend.screenshot === undefined) {
      throw new Error(noScreenshotOf(args.name,),);
    }
    console.log(`saved the screen of VM ${args.name} to ${await backend.screenshot({
      file: args.file,
      name: args.name,
    },)}`,);
  }
  else {
    /**
     Module running a one-shot machine command, loaded only when the command line names one.
     */
    const { runOneShotInAMachine, } = await import('./run-command.ts');
    await runOneShotInAMachine({
      args,
      backend,
    },);
  }
}

//endregion Dispatch

//region Failure report: print what went wrong, not where in the bundle it was thrown

try {
  await dispatch();
}
catch (error) {
  reportCliFailure({
    args,
    boundary,
    error,
    rawArgs,
  },);
}

//endregion Failure report
