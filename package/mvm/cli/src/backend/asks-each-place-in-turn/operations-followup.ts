/**
 The virtual provider's operations beyond create: listing every provider,
 destroying and sweeping every provider, leftover folders, follow-up routing for
 exec, transfer and shell, cloning, sizing, update and ephemeral runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import { ephemeralRun, } from '../ephemeral-run.ts';
import type { ProviderName, } from '../provider-records.ts';
import type {
  Backend,
  BackendKind,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import {
  attemptMayStandSentence,
  discardFailedAttempt,
  listAllProviders,
  listingFailuresSentence,
  localOnlyReason,
  markReady,
  matchesOfName,
  newRecord,
  providerLabel,
  routeFollowUp,
  validateNameAcrossChain,
  withGcloudPlacement,
  type ProviderListing,
  type VirtualContext,
} from './chain.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Follow-up operations

/**
 Runs a command in a machine reached through its record, or through one
provider's listing when no record exists yet.

 @param ctx - virtual context

 @param args - exec arguments

 @returns the guest command's answer

 @example
 ```ts
 const result = await execOverChain({ args: { name: 'dev-01', words: ['uname'] }, ctx });
 ```
 */
export async function execOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<Backend['exec']>[0];
  readonly ctx: VirtualContext;
},): ReturnType<Backend['exec']> {
  /**
   Provider and record that reach the machine.
   */
  const routed = await routeFollowUp({
    ctx,
    name: args.name,
    operation: 'exec',
  },);
  return await withGcloudPlacement({
    operation: async function runExec(): ReturnType<Backend['exec']> {
      /**
       Host alias the record names.
       */
      const { host, } = routed.record;
      return await routed.provider
        .exec({
          ...args,
          ...(host === undefined ? {} : { host, }),
        },);
    },
    record: routed.record,
  },);
}

/**
 Pushes one file to a machine reached through its record.

 @param ctx - virtual context

 @param args - push arguments

 @returns the guest path the file landed at

 @example
 ```ts
 await pushOverChain({ args: { guestPath: '/tmp/a', hostPath: '/a', name: 'dev-01' }, ctx });
 ```
 */
export async function pushOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<Backend['pushFile']>[0];
  readonly ctx: VirtualContext;
},): ReturnType<Backend['pushFile']> {
  /**
   Provider and record that reach the machine.
   */
  const routed = await routeFollowUp({
    ctx,
    name: args.name,
    operation: 'push',
  },);
  return await withGcloudPlacement({
    operation: async function runPush(): ReturnType<Backend['pushFile']> {
      /**
       Host alias the record names.
       */
      const { host, } = routed.record;
      return await routed.provider
        .pushFile({
          ...args,
          ...(host === undefined ? {} : { host, }),
        },);
    },
    record: routed.record,
  },);
}

/**
 Pulls one file from a machine reached through its record.

 @param ctx - virtual context

 @param args - pull arguments

 @returns the file's bytes

 @example
 ```ts
 const bytes = await pullOverChain({ args: { guestPath: '/tmp/a', name: 'dev-01' }, ctx });
 ```
 */
export async function pullOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<Backend['pullFile']>[0];
  readonly ctx: VirtualContext;
},): ReturnType<Backend['pullFile']> {
  /**
   Provider and record that reach the machine.
   */
  const routed = await routeFollowUp({
    ctx,
    name: args.name,
    operation: 'pull',
  },);
  return await withGcloudPlacement({
    operation: async function runPull(): ReturnType<Backend['pullFile']> {
      /**
       Host alias the record names.
       */
      const { host, } = routed.record;
      return await routed.provider
        .pullFile({
          ...args,
          ...(host === undefined ? {} : { host, }),
        },);
    },
    record: routed.record,
  },);
}

/**
 Saves a picture of a machine's screen reached through its record, naming the
 host alias the record carries when the machine stands on a host computer.

 @param ctx - virtual context

 @param args - screenshot arguments

 @returns the picture's local absolute path

 @throws Error when the provider that holds the machine takes no screenshot

 @example
 ```ts
 await screenshotOverChain({ args: { file: 'screen.png', name: 'dev-01' }, ctx });
 ```
 */
export async function screenshotOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<NonNullable<Backend['screenshot']>>[0];
  readonly ctx: VirtualContext;
},): Promise<string> {
  /**
   Provider and record that reach the machine.
   */
  const routed = await routeFollowUp({
    ctx,
    name: args.name,
    operation: 'screenshot',
  },);
  return await withGcloudPlacement({
    operation: async function runScreenshot(): Promise<string> {
      /**
       Host alias the record names.
       */
      const { host, } = routed.record;
      if (routed.provider
        .screenshot
        === undefined) {
        throw new Error(`screenshots are taken only of guests on this machine (--backend libvirt) and machines under Hyper-V (--backend hyper-v): a rented machine's screen is not reachable from here, and ${args.name} was named on another backend`,);
      }
      return await routed.provider
        .screenshot({
          ...args,
          ...(host === undefined ? {} : { host, }),
        },);
    },
    record: routed.record,
  },);
}

/**
 Opens a shell on a machine reached through its record.

 @param ctx - virtual context

 @param args - shell arguments

 @example
 ```ts
 await shellOverChain({ args: { name: 'dev-01' }, ctx });
 ```
 */
export async function shellOverChain({
  args,
  ctx,
}: {
  readonly args: Parameters<Backend['shell']>[0];
  readonly ctx: VirtualContext;
},): Promise<void> {
  /**
   Provider and record that reach the machine.
   */
  const routed = await routeFollowUp({
    ctx,
    name: args.name,
    operation: 'shell',
  },);
  await withGcloudPlacement({
    operation: async function runShell(): Promise<void> {
      await routed.provider
        .shell(args,);
    },
    record: routed.record,
  },);
}

//endregion Follow-up operations
