/**
 Creates or clones a machine from one parsed command line.

 @module
 */

import {
  describeSizeRequest,
  isEmptySizeRequest,
  memoryGiBArgument,
  SERVER_TYPE_FLAG,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from './backend/size-request.ts';
import type { Backend, } from './backend/types.ts';
import type { MvmArgs, } from './index-parsers.ts';
import { refuseNetworkNoneOnAClone, } from './network-mode.ts';
import { refuseScreenOnAClone, } from './screen-mode.ts';

//region Create and clone

/**
 Runs a create or a clone from one parsed command line.

 @param args - parsed create command

 @param backend - selected backend

 @param host - host alias the command named, empty text when none

 @throws Error when the arguments a clone cannot honour are set

 @example
 ```ts
 await createOrClone({
   args: { cmd: 'create', name: 'web-1' },
   backend,
   host: 'x13-win',
 });
 ```
 */
export async function createOrClone({
  args,
  backend,
  host,
}: {
  readonly args: MvmArgs;
  readonly backend: Backend;
  readonly host: string;
},): Promise<void> {
  if (args.cmd !== 'create')
    return;
  /**
   The floors this create set, empty when it set none.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(args.memoryGiB,),
    vcpus: vcpusArgument(args.vcpus,),
  },);
  if (args.from === undefined) {
    /**
     What the create made; a ReactOS create's notes name the build it used.
     */
    const made = await backend.create({
      name: args.name,
      ...(host === '' ? {} : { host, }),
      ...(args.deleteAfter !== undefined ? { deleteAfter: args.deleteAfter, } : {}),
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
    return;
  }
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

//endregion Create and clone
