/**
 The virtual provider's record wrapper for one `run-commit` machine: the
 provider that created the ephemeral machine is written to the provider record,
 follow-up calls reach it through that record's project and zone, and the record
 is removed only once the destroy confirmed the machine gone.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import type {
  ProviderName,
  ProviderRecord,
} from '../provider-records.ts';
import type { RunCommitPort, } from '../run-commit/port.ts';
import {
  markReady,
  newRecord,
  withGcloudPlacement,
} from './chain.ts';
import {
  providerLabel,
  type VirtualContext,
} from './chain-types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Port

/**
 Wraps one provider port so a run-commit machine is recorded, follows the
 record's Google Cloud placement, and removes the record after its destroy.

 @param ctx - virtual context

 @param port - underlying provider port

 @param provider - provider the port reaches

 @returns the wrapped port

 @example
 ```ts
 const port = recordedRunCommitPort({ ctx, port: gcloudPort, provider: 'gcloud' });
 ```
 */
export function recordedRunCommitPort({
  ctx,
  port,
  provider,
}: {
  readonly ctx: VirtualContext;
  readonly port: RunCommitPort;
  readonly provider: ProviderName;
},): RunCommitPort {
  /**
   Record of this run's machine, once its create succeeded.
   */
  const state: { record?: ProviderRecord; } = {};
  /**
   Logger scoped to this port's record writes.
   */
  const rl = tagged({
    tag: 'recordedRunCommitPort',
    l,
  },);
  /**
   Runs one operation under this machine's recorded Google Cloud placement.
   
   @param operation - call to run
   
   @returns the operation's answer
   */
  async function placed<Answer>(operation: () => Promise<Answer>,): Promise<Answer> {
    if (state.record === undefined)
      return await operation();
    return await withGcloudPlacement({
      operation,
      record: state.record,
    },);
  }
  /**
   Port's push operation, when this provider can receive files.
   */
  const { pushFile, } = port;
  return {
    ...port,
    recordsOwnMachine: true,
    async createMachine(request,): Promise<CreatedMachine> {
      /**
       Creating record written before the provider is asked.
       */
      const creating = await newRecord({
        ctx,
        name: request.name,
        owner: 'run',
        provider,
        ...(request.rental === undefined ? {} : { rental: request.rental, }),
        state: 'creating',
      },);
      await ctx.records
        .writeReplacing(creating,);
      // A failed create may have left a machine behind, so the record stays for
      // the sweep of a later command of this provider.
      /**
       What the provider create answered.
       */
      const created = await placed(async function createPlaced(): Promise<CreatedMachine> {
        return await port.createMachine(request,);
      },);
      /**
       The record marked ready with what the provider reported.
       */
      const ready = await markReady({
        ctx,
        creating,
        ...(created.project === undefined ? {} : { project: created.project, }),
        ...(created.providerName === undefined
          ? { providerName: `${VM_PREFIX}${request.name}`, }
          : { providerName: created.providerName, }),
        ...((created.rental ?? request.rental) === undefined ? {} : { rental: created.rental ?? request.rental, }),
        ...(created.zone === undefined ? {} : { zone: created.zone, }),
      },);
      state.record = ready;
      return created;
    },
    async createTemplate(input,): Promise<void> {
      await placed(async function createTemplatePlaced(): Promise<void> {
        await port.createTemplate(input,);
      },);
    },
    async destroyMachine(input,): Promise<void> {
      await placed(async function destroyPlaced(): Promise<void> {
        await port.destroyMachine(input,);
      },);
      await ctx.records
        .remove(input.name,);
    },
    async listTemplates(): Promise<readonly string[]> {
      return await port.listTemplates();
    },
    mayStillStandSentence(name: string,): string {
      return `mvm: the destroy of ${VM_PREFIX}${name} on the ${providerLabel(provider,)} provider did not confirm it gone, so the machine may still stand and bill; run \`mvm --backend auto list\` to see every provider, and \`mvm --backend auto destroy ${name}\` to sweep every provider, or \`mvm --backend ${provider} destroy ${name}\` for that provider alone`;
    },
    async pullFile(input,): Promise<Buffer> {
      return await placed(async function pullPlaced(): Promise<Buffer> {
        return await port.pullFile(input,);
      },);
    },
    ...(pushFile === undefined ? {} : {
      async pushFile(input,): Promise<string> {
        return await placed(async function pushPlaced(): Promise<string> {
          return await pushFile(input,);
        },);
      },
    }),
    async removeTemplate(input,): Promise<void> {
      await placed(async function removeTemplatePlaced(): Promise<void> {
        await port.removeTemplate(input,);
      },);
    },
    async streamCommand(input,): Promise<number> {
      return await placed(async function streamPlaced(): Promise<number> {
        return await port.streamCommand(input,);
      },);
    },
  };
}

//endregion Port
