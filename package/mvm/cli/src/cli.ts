#!/usr/bin/env node
import { inspect, } from 'node:util';
import type { ReadonlyDeep, } from 'type-fest';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
// TODO: deprecate Optique
import { message, } from '@optique/core/message';
// TODO: deprecate Optique
import { runSync, } from '@optique/run';

import {
  BACKEND_FLAG,
  resolveBackendKind,
  selectBackendWithStoredCredentials,
} from './backend/registry.ts';
import {
  describeSizeRequest,
  isEmptySizeRequest,
  memoryGiBArgument,
  SERVER_TYPE_FLAG,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from './backend/size-request.ts';
import { runDestroy, } from './destroy-command.ts';
import { parser, } from './index-parsers.ts';
import { leftoverLine, } from './leftover-removal.ts';
import { printListing, } from './list-command.ts';
import {
  refuseNetworkNoneOnAClone,
  refuseNetworkNoneOnRentedMachine,
} from './network-mode.ts';
import { refuseScreenOnAClone, } from './screen-mode.ts';
import { runCommitInAMachine, } from './run-commit-command.ts';
import { runOneShotInAMachine, } from './run-command.ts';
import { REFUSAL_EXIT_STATUS, } from './branch-scan.ts';



//region Infra flags: stripped before parsing (logger reads --verbose from raw argv; --backend selects the backend)

/**
 Valueless flags consumed by infrastructure rather than the argument parser.
 Only stripped from tokens before `--` so that VM commands like
 `mvm exec myvm -- --verbose cmd` preserve `--verbose` for the guest.
 
 @example
 ```ts
 INFRA_FLAGS.has('--verbose'); // true
 ```
 */
const INFRA_FLAGS: ReadonlySet<string> = new Set(['--verbose',],);

/**
 Inline form `--backend=value`.
 */
const BACKEND_FLAG_EQ = `${BACKEND_FLAG}=`;

/**
 How many levels of nested causes a --verbose failure report shows.
 */
const CAUSE_CHAIN_DEPTH = 6;

/**
 Raw args after the script name.
 */
const rawArgs = process.argv
  .slice(2,);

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
 TODO: deprecate Optique
 Captured backend value (`''` when `--backend` is absent) and the args handed
 to the optique parser, after stripping infrastructure flags from the
 mvm-owned prefix. Tokens at or past the `--` boundary are preserved verbatim.
 The scan runs in a named IIFE so its cursor/accumulator `let`s do not leak to
 the module body.
 */
const {
  backendValue,
  filteredArgs,
} = (function extractInfra(): {
  readonly backendValue: string;
  readonly filteredArgs: readonly string[];
} {
  /**
   Backend value captured from `--backend`, empty until found.
   */
  let captured = '';
  /**
   Args surviving the infra strip, handed to the optique parser.
   */
  const kept: string[] = [];
  /**
   Scan cursor; advances by two when consuming `--backend value`.
   */
  let idx = 0;
  while (idx < rawArgs.length) {
    /**
     Current token; guarded for the indexed-access undefined case.
     */
    const arg = rawArgs[idx];
    if (arg === undefined) {
      break;
    }
    if (idx >= boundary) {
      kept.push(arg,);
      idx += 1;
      continue;
    }
    if (INFRA_FLAGS.has(arg,)) {
      idx += 1;
      continue;
    }
    // After the scan command its parser owns --backend, including a missing value.
    if (kept[0] === 'scan-a-branch') {
      kept.push(arg,);
      idx += 1;
      continue;
    }
    if (arg === BACKEND_FLAG) {
      captured = rawArgs[idx + 1] ?? '';
      idx += 2;
      continue;
    }
    if (arg.startsWith(BACKEND_FLAG_EQ,)) {
      captured = arg.slice(BACKEND_FLAG_EQ.length,);
      idx += 1;
      continue;
    }
    kept.push(arg,);
    idx += 1;
  }
  return {
    backendValue: captured,
    filteredArgs: kept,
  };
})();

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
      message`Pass --verbose before the subcommand to enable debug logging. Pass --backend <beam|beam-container|gcloud|gcloud-run|hetzner|libvirt|local-beam-gcloud|ovh|podman> (or set MVM_BACKEND) to name the backend. There is no default. A branch scan with --live-listing needs no backend.`,
  },
);

/**
 Selects the backend and runs the parsed subcommand.

 @throws Error when the backend or the operation fails; the caller reports it

 @example
 ```ts
 await dispatch();
 ```
 */
async function dispatch(): Promise<void> {
  if (args.cmd === 'scan-a-branch') {
    // A supplied listing needs no credentials and must never contact a provider.
    const { runBranchScan, } = await import('./branch-scan-main.ts');
    process.exitCode = await runBranchScan({
      argv: backendValue === '' ? args.argv : [
        `${BACKEND_FLAG_EQ}${backendValue}`,
        ...args.argv,
      ],
    },);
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
  if ((kind !== 'libvirt') && (kind !== 'local-beam-gcloud')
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

  if (args.cmd
    === 'create') {
    /**
     The floors this create set, empty when it set none.
     */
    const request: SizeRequest = sizeRequest({
      memoryGiB: memoryGiBArgument(args.memoryGiB,),
      vcpus: vcpusArgument(args.vcpus,),
    },);
    if (args.from
      === undefined) {
      /**
       What the create made; a ReactOS create's notes name the build it used.
       */
      const made = await backend.create({
        name: args.name,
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
  else if (args.cmd
    === 'shell')
    await backend.shell({ name: args.name, },);
  else if (args.cmd
    === 'list') {
    await printListing({
      backend,
      ...((args.prefix === undefined) ? {} : { prefix: args.prefix, }),
    },);
  }
  else if (args.cmd
    === 'leftovers') {
    /**
     Folders and kept run-commit templates this backend names, which nothing
     here removes.
     */
    const leftovers = await backend.leftovers();
    if (leftovers.length
      === 0)
      console.log('no folder stands under the vms directory without a machine behind it',);
    else {
      for (const leftover of leftovers)
        console.log(leftoverLine(leftover,),);
      console.log('nothing here was removed',);
    }
  }
  else if (args.cmd === 'removeTemplate') {
    if (backend.removeTemplate === undefined) {
      throw new Error(
        `the ${kind} backend keeps no run-commit template of its own, so there is nothing to remove; a kept template lives on gcloud, libvirt or beam, which each leftovers line names`,
      );
    }
    await backend.removeTemplate({ name: args.name, },);
  }
  else if (args.cmd === 'removeNetwork') {
    if (backend.removeNetwork === undefined) {
      throw new Error(
        `the ${kind} backend keeps no Cloud Router and Cloud NAT pair of its own, so there is nothing to remove; a kept pair lives on gcloud, which each leftovers line names`,
      );
    }
    await backend.removeNetwork({ name: args.name, },);
  }
  else if (args.cmd
    === 'update')
    await backend.update();
  else if (args.cmd
    === 'destroy')
    await runDestroy({
      args,
      backend,
    },);
  else if (args.cmd
    === 'exec') {
    /**
     Execution result with stdout, stderr, and exit code.
     */
    const result = await backend.exec({
      name: args.name,
      standardInput: args.standardInput ? 'forward' : 'end',
      words: args.words,
    },);
    if (result.stdout
      .length
      > 0)
      process.stdout
        .write(result.stdout,);
    if (result.stderr
      .length
      > 0)
      process.stderr
        .write(result.stderr,);
    if (result.exitCode
      !== 0)
      process.exitCode = result.exitCode;
  }
  else if (args.cmd
    === 'runCommit')
    await runCommitInAMachine({
      args,
      backend,
    },);
  else if (args.cmd
    === 'push') {
    /**
     Guest path where the file is accessible inside the VM.
     */
    const guestFilePath = await backend.pushFile({
      name: args.name,
      hostPath: args.hostPath,
      guestPath: args.guestPath,
    },);
    console.log(`pushed ${args.hostPath} -> ${guestFilePath} in VM ${args.name}`,);
  }
  else if (args.cmd
    === 'pull') {
    /**
     File content retrieved from the guest.
     */
    const content = await backend.pullFile({
      name: args.name,
      guestPath: args.guestPath,
    },);
    /**
     Dynamic import keeps the pull-only branch off the cold-start dependency graph.
     */
    const { writeFile, } = await import('node:fs/promises');
    await writeFile(
      args.hostPath,
      content,
    );
    console.log(`pulled ${args.guestPath} -> ${args.hostPath} from VM ${args.name}`,);
  }
  else if (args.cmd
    === 'screenshot') {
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

//region Failure report: print what went wrong, not where in the bundle it was thrown

try {
  await dispatch();
}
catch (error) {
  // Exact terminal output. An error left uncaught is printed by Node with a line of the minified bundle and a stack through it,
  // which buries the message; the message is the diagnostic. --verbose keeps the stack and the chain of causes.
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
  // Caught here, so the failure exit status has to be set by hand.
  process.exitCode = args.cmd === 'scan-a-branch' ? REFUSAL_EXIT_STATUS : 1;
}

//endregion Failure report
