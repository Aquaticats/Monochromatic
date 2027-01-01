/**
 The size-listing tool: what a create with the same arguments would take, without
 creating anything.

 The CLI has `mvm sizes`, and every other MCP tool here mirrors one CLI command,
 so this one mirrors that: same floors, same named type, same location series,
 answered with the lines the command prints.
 
 @module
 */
import {
  defineTool,
  strictArguments,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';

import {
  isVirtualMachineNeed,
  VIRTUAL_MACHINE_NEEDS,
} from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import {
  optionalChoice,
  optionalPositiveInteger,
  optionalString,
} from './tool-arguments.ts';
import {
  errorResponse,
  textResponse,
} from './response.ts';

//region Sizes tool: what a create would take

/**
 MCP tool: list the sizes a create could take, with what each holds and what it
 costs, and mark the one a create would take, on the backend resolved via
 {@link backendFromArgs}.
 */
export const sizesTool: ToolEntry = defineTool({
  name: 'list_sizes',
  entry: {
    description:
      'Prints what a create with the same arguments would take, and what it costs, without creating anything: on aws the offered instance types ordered cheapest first by the hour, spot and on-demand alike, on libvirt the exact numbers a guest is allocated, on Hetzner the server types that fit ordered by their own hourly price with the smallest marked, on OVHcloud the sizes that fit ordered cheapest first by the whole hour OVHcloud bills with the one a create would take marked, on gcloud the offered machine types that fit ordered cheapest first by the spot rate read from the Google Cloud price list at the choice, and on auto the priced Beam and Google Cloud offers ordered cheapest first with each price, region and read date named. Reads through the same resolution a create runs, so the marked size is the size a create takes.',
    schema: strictArguments({
      image: optionalString(
        'Image the create would boot (backend-specific): the disk on libvirt, and which sizes can boot it on OVHcloud; ignored by Hetzner',
      ),
      server_type: optionalString(
        'Size named outright, made exactly as typed; it cannot be combined with vcpus or memory',
      ),
      location: optionalString(
        'Location or comma-separated fallback series (e.g. fsn1,nbg1 or bhs5); ignored by the libvirt backend',
      ),
      vcpus: optionalPositiveInteger(
        'Fewest virtual CPUs a create may take; omit both this and memory to see the size the default floors of 4 vCPUs and 8 GiB select',
      ),
      memory: optionalPositiveInteger(
        'Least memory a create may take, in gibibytes; omit both this and vcpus to see the size the default floors of 4 vCPUs and 8 GiB select',
      ),
      disk_gib: optionalPositiveInteger(
        'Least disk a create may take, in gibibytes; libvirt, Google Cloud and Amazon accept it and every other backend refuses it',
      ),
      needs_vm: optionalChoice({
        description: 'The need the create would declare: own-kernel, kernel-modules, kvm, nested-podman or container-kernel-missing-system-call; it leaves out containers, and kvm also leaves out the machines whose guest has no /dev/kvm; omit it to see what a job that a container can run would take',
        words: VIRTUAL_MACHINE_NEEDS,
      }),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handleListSizes(args,) {
      /**
       The virtual-machine need the call declared, when it declared one.
       */
      const needs = ((typeof args.needs_vm) === 'string') && isVirtualMachineNeed(args.needs_vm,)
        ? [args.needs_vm,]
        : [];
      /**
       Optional floor on virtual CPUs, or `undefined` when none was asked.
       */
      const vcpus = ((typeof args.vcpus) === 'number') ? args.vcpus : undefined;
      /**
       Optional floor on memory, in gibibytes.
       */
      const memoryGiB = ((typeof args.memory) === 'number') ? args.memory : undefined;
      /**
       Optional floor on disk, in gibibytes.
       */
      const diskGiB = ((typeof args.disk_gib) === 'number') ? args.disk_gib : undefined;
      /**
       Optional size named outright, which a floor cannot accompany.
       */
      const serverType = ((typeof args.server_type) === 'string') ? args.server_type : undefined;
      /**
       Optional location or fallback series.
       */
      const location = ((typeof args.location) === 'string') ? args.location : undefined;
      /**
       Optional image the create would boot.
       */
      const image = ((typeof args.image) === 'string') ? args.image : undefined;
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         The listing, built by the backend from the resolution a create runs.
         */
        const answer = await backend.sizes({
          ...((diskGiB === undefined) ? {} : { diskGiB, }),
          ...((image === undefined) ? {} : { image, }),
          ...((location === undefined) ? {} : { location, }),
          ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
          ...((needs.length === 0) ? {} : { needs, }),
          ...((serverType === undefined) ? {} : { serverType, }),
          ...((vcpus === undefined) ? {} : { vcpus, }),
          overrideFlag: '`server_type`',
        },);
        /**
         The listing as one text answer, one row per line.
         */
        const listing = answer.lines
          .join('\n',);
        return textResponse(listing,);
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'list_sizes',
          err,
        },);
      }
    },
  },
},);

//endregion Sizes tool
