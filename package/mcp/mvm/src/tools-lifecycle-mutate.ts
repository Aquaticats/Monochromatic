/**
 VM mutation tool definitions: create and destroy.
 @module
 */
import {
  defineTool,
  strictArguments,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';

import {
  destroyListedMachines,
  IncompleteListingError,
  isNetworkMode,
  isScreenMode,
  isVirtualMachineNeed,
  machinesOfRound,
  NETWORK_MODES,
  networkNoneOnACloneMessage,
  type NetworkMode,
  SCREEN_MODES,
  screenOnACloneMessage,
  type ScreenMode,
  VIRTUAL_MACHINE_NEEDS,
  type VmInfo,
} from '@monochromatic-dev/mvm-cli/ts';
import * as v from 'valibot';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import {
  optionalBoolean,
  optionalChoice,
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './tool-arguments.ts';
import {
  errorResponse,
  invalidArgumentsResponse,
  textResponse,
} from './response.ts';
import { requiredStringArgument, } from './required-string-argument.ts';

//region Mutation tools: VM creation and destruction

/**
 MCP tool: create a new VM, optionally cloned from an existing one, on the
 backend resolved via {@link backendFromArgs}.
 */
export const createTool: ToolEntry = defineTool({
  name: 'create_vm',
  entry: {
    description:
      'Creates and starts a new machine on the selected backend: a container on a host that offers one unless `needs_vm` declares a need only a virtual machine meets, in which case a virtual machine is made. Under auto a job without a need goes to the cheapest offer, container or machine, and to a container where both cost the same, and a job with one to the cheapest machine that meets it; beam-container, gcloud-run and podman are the container routes, while beam, gcloud, libvirt, hetzner and ovh are virtual-machine routes. libvirt supports ubuntu (default), fedora, alpine, windows, reactos, or a custom template name; reactos is the newest 64-bit nightly build of ReactOS\'s master branch, installed the first time a create finds it (about three minutes plus the download), and its commands are cmd.exe command lines; hetzner supports ubuntu/debian/fedora/rocky/centos/alma or a literal Hetzner image slug; ovh takes an image shorthand or a catalogue name; gcloud uses the default ubuntu-2404-lts-amd64 family, another image name or a full image path, and takes a named `server_type` or the cheapest fitting type by the Google Cloud price list read at the choice (spot and standard rates from the Cloud Billing Catalog or its dated copy, naming price, region and read date). Windows libvirt VMs take 15-30 minutes on first creation. `vcpus` and `memory` ask for floors: libvirt gives exactly those, Hetzner takes the smallest server type with at least both, OVHcloud the cheapest size that fits, or the smallest numbers when no hourly price can be read, and gcloud the cheapest fitting priced spot or standard type from its price list or a custom E2 type when no predefined type fits; under auto the virtual provider tries this workstation first when its room allows, then every fitting offer in price order as above, then this workstation again if only its load sent the job away. A call that writes neither of them is given the default floors of 4 vCPUs and 8 GiB on every backend, and the answer says the floors were the default\'s and what the machine costs. A clone keeps the source size, so `from` cannot be combined with either floor and refuses `server_type` too; on a cloud backend a clone\'s size is named by MVM_OVH_FLAVOR, MVM_HCLOUD_SERVER_TYPE or MVM_GCLOUD_MACHINE_TYPE. A clone boots the source\'s own disk and carries no location of its own, so `from` refuses `image` and `location` too. `server_type` names a size outright, so it cannot be combined with either floor. `network` says what the guest\'s network is: `user` (the default) gives it QEMU user-mode networking (SLIRP) for outbound internet access, and `none` gives it no network device at all, so nothing inside it can reach a network while the exec channel, the serial console and the file share keep working; `none` is libvirt only, because a rented machine, including a gcloud machine, always has an interface the provider starts it with. `screen` says whether a libvirt guest gets a video card that screenshot_vm reads: on by default for windows and reactos, off for Linux; a clone keeps its source\'s setting.',
    schema: strictArguments({
      name: requiredString(
        'VM name (alphanumeric, hyphens, underscores; hetzner additionally forbids underscores), in words that say what the machine is for, such as fix-lint or build-app',
      ),
      from: optionalString('Clone from this existing VM instead of creating fresh',),
      image: optionalString(
        'Image to use (backend-specific): e.g. ubuntu (default), fedora, alpine, windows, reactos (libvirt only), or a custom/literal image name',
      ),
      server_type: optionalString(
        'Size named outright: a Hetzner server type (e.g. cx23) or an OVHcloud flavor name or id (e.g. b3-8), made exactly as typed. Cannot be combined with vcpus or memory, and refused beside from, because a clone keeps the source size; a clone\'s size is named by MVM_OVH_FLAVOR, MVM_HCLOUD_SERVER_TYPE or MVM_GCLOUD_MACHINE_TYPE. Ignored by the libvirt backend',
      ),
      location: optionalString(
        'Hetzner location or comma-separated fallback series (e.g. fsn1,nbg1), or OVHcloud regions (e.g. bhs5); ignored by the libvirt backend',
      ),
      vcpus: optionalPositiveInteger(
        'Fewest virtual CPUs the machine may have. libvirt gives exactly this many; Hetzner takes the smallest server type with at least this many; OVHcloud the cheapest size that fits, or the smallest numbers when no hourly price can be read. Omit both this and memory to be given the default floors of 4 vCPUs and 8 GiB; writing this alone leaves the memory floor unset',
      ),
      memory: optionalPositiveInteger(
        'Least memory the machine may have, in gibibytes. libvirt gives exactly this much; Hetzner takes the smallest server type with at least this much; OVHcloud the cheapest size that fits, or the smallest numbers when no hourly price can be read. Omit both this and vcpus to be given the default floors of 4 vCPUs and 8 GiB, or 3 GiB for a libvirt reactos guest, whose network works only at 3 GiB or less; writing this alone leaves the vCPU floor unset',
      ),
      disk_gib: optionalPositiveInteger(
        'Least disk the machine may have, in gibibytes; machines on this computer, the Windows computer and the Mac, at Google Cloud and at Amazon get at least this much, and every other backend refuses it because it cannot choose a disk size',
      ),
      network: optionalChoice({
        description: 'Network the guest gets: user (the default) is QEMU user-mode networking (SLIRP) for outbound internet access, and none leaves the network device out of the definition, so nothing inside the guest can reach a network while the exec channel, the serial console and the file share keep working; none is refused on hetzner, ovh and gcloud, whose machines are instances the provider starts with a network interface',
        words: NETWORK_MODES,
      }),
      screen: optionalChoice({
        description: 'Whether a libvirt guest gets a video card that screenshot_vm reads: on (the default for windows and reactos) or off (the default for Linux); on is refused on hetzner, ovh and beam, whose machines\' screens are not reachable from here, off is refused for reactos, whose agent never answered without one, and either is refused beside from, because a clone keeps its source\'s setting',
        words: SCREEN_MODES,
      }),
      needs_vm: optionalChoice({
        description: 'A need only a virtual machine meets, keeping the job on virtual machines instead of a container: own-kernel, kernel-modules, kvm, nested-podman or container-kernel-missing-system-call; kvm gives a machine whose guest has a working /dev/kvm on libvirt and gcloud and is refused on beam, which has none; omit it to run on the cheapest offer, container or machine',
        words: VIRTUAL_MACHINE_NEEDS,
      }),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handleCreateVm(args,) {
      /**
       New VM name validated as string so the backend receives a stable type regardless of MCP client encoding.
       */
      const name = requiredStringArgument(args.name,);      /**
       Optional source VM to clone from; `undefined` selects the create-fresh path below.
       */
      const from = ((typeof args.from) === 'string') ? args.from : undefined;
      /**
       Optional image template; absence falls back to the backend default.
       */
      const image = ((typeof args.image) === 'string') ? args.image : undefined;
      /**
       Optional Hetzner server type; ignored by the libvirt backend.
       */
      const serverType = ((typeof args.server_type) === 'string') ? args.server_type : undefined;
      /**
       Optional Hetzner location series; ignored by the libvirt backend.
       */
      const location = ((typeof args.location) === 'string') ? args.location : undefined;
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
       The network mode this call names, as the one property the backend reads, or
       an empty record when it named none: absence travels as absence, so every
       backend gives the guest the device it gave one before this argument existed.
       */
      const network: { readonly network?: NetworkMode; } = isNetworkMode(args.network,)
        ? { network: args.network, }
        : {};
      /**
       The screen setting the call asked for, when it asked for one.
       */
      const screen: { readonly screen?: ScreenMode; } = isScreenMode(args.screen,)
        ? { screen: args.screen, }
        : {};
      /**
       The virtual-machine need the call declared, when it declared one.
       */
      const needs = ((typeof args.needs_vm) === 'string') && isVirtualMachineNeed(args.needs_vm,)
        ? [args.needs_vm,]
        : [];
      /**
       Floor clauses as a person reads them, one per number asked.
       */
      const asked: string[] = [];
      if (vcpus !== undefined) {
        asked.push(`at least ${String(vcpus,)} vCPUs`,);
      }
      if (memoryGiB !== undefined) {
        asked.push(`at least ${String(memoryGiB,)} GiB of memory`,);
      }
      if (diskGiB !== undefined) {
        asked.push(`at least ${String(diskGiB,)} GiB of disk`,);
      }
      // A clone boots its source's own size, so a floor cannot be honoured by one.
      // Dropping it would hand back a machine smaller than the caller asked for, which
      // is what `mvm create --from` refuses; this tool refuses it too, before any
      // backend is resolved.
      if ((from !== undefined) && (asked.length > 0)) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text:
            `\`from\` clones the existing VM "${from}" and a clone keeps the source size, so `
              + `\`vcpus\`, \`memory\` and \`disk_gib\` cannot be honoured with it: ${asked.join(' and ',)} was asked. `
              + 'Drop `from` to create a sized machine, or drop the floors and clone as the source is.',
        },);
      }
      // A clone's definition is built from its source's disk and image with the
      // user-mode interface every guest got before this argument existed, so `none`
      // cannot be honoured beside `from`. Dropped, it would hand back a machine that
      // reaches the network while the caller asked for one that cannot.
      if ((from !== undefined) && (network.network === 'none')) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text: `\`from\` clones the existing VM "${from}", and ${networkNoneOnACloneMessage({ source: from, },)}`,
        },);
      }
      // A clone boots its source's own disk and keeps its size, so a size named for
      // it cannot be honoured. Refused before a backend is resolved, naming the two
      // variables a clone's size can be named by, because this tool's own caller may
      // select either cloud backend.
      if ((from !== undefined) && (screen.screen !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text: `\`from\` clones the existing VM "${from}", and ${screenOnACloneMessage({ source: from, },)}`,
        },);
      }
      if ((from !== undefined) && (serverType !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text:
            `\`from\` clones the existing VM "${from}" and a clone keeps the source size, so `
              + `\`server_type\` cannot be honoured with it: "${serverType}" was named. `
              + 'A clone\'s size is named by MVM_OVH_FLAVOR on OVHcloud or MVM_HCLOUD_SERVER_TYPE on Hetzner, '
              + 'so name it there, or drop `server_type` and clone as the source is.',
        },);
      }
      // A clone boots its source machine's own disk, so an image named for it
      // cannot be honoured. Refused before a backend is resolved, rather than
      // silently dropped and leaving the caller believing the clone took it.
      if ((from !== undefined) && (image !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text:
            `\`from\` clones the existing VM "${from}" and a clone boots that machine's own disk, so `
              + `\`image\` cannot be honoured with it: "${image}" was named. `
              + 'Drop `from` to create a machine from an image, or drop `image` and clone as the source is.',
        },);
      }
      // A clone carries no location of its own: OVHcloud makes it in its
      // source's region and Hetzner resolves locations from its environment or
      // defaults, so a location named for it cannot be honoured.
      if ((from !== undefined) && (location !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'create_vm',
          text:
            `\`from\` clones the existing VM "${from}" and a clone carries no location of its own, so `
              + `\`location\` cannot be honoured with it: "${location}" was named. `
              + 'On OVHcloud a clone is made in its source\'s region, and on Hetzner MVM_HCLOUD_LOCATIONS names the locations, '
              + 'so name it there, or drop `location` and clone where the backend places it.',
        },);
      }
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         The line naming the size the machine was made with, which is the line the
         CLI prints for the same create. A clone keeps its source's size and made no
         size choice of its own, so it names none.
         */
        const {
          notes = [],
          sizeLine,
        } = (from === undefined)
          ? await backend.create({
            name,
            ...(image !== undefined ? { image, } : {}),
            ...(serverType !== undefined ? { serverType, } : {}),
            ...(location !== undefined ? { location, } : {}),
            ...network,
            ...screen,
            ...((needs.length === 0) ? {} : { needs, }),
            ...(vcpus !== undefined ? { vcpus, } : {}),
            ...(memoryGiB !== undefined ? { memoryGiB, } : {}),
            ...(diskGiB !== undefined ? { diskGiB, } : {}),
            overrideFlag: '`server_type`',
          },)
          : { sizeLine: '', };
        if (from !== undefined) {
          await backend.clone({
            destination: name,
            source: from,
          },);
        }
        /**
         Trailing fragment appended to the success message to disclose clone provenance when applicable.
         */
        const suffix = from !== undefined ? ` (cloned from ${from})` : '';
        return textResponse(
          `VM ${name} created${suffix} and started.${
            (sizeLine === '') ? ' ' : `\n${sizeLine}\n`
          }${notes.map(function noteLine(note,) {
            return `${note}\n`;
          },)
            .join('',)}Use exec_in_vm to run commands inside it.`,
        );
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'create_vm',
          err,
        },);
      }
    },
  },
},);

/**
 MCP tool: destroy VMs by name or all at once, on the backend resolved via
 {@link backendFromArgs}.

 A name is the backend's own reading of it: on OVHcloud it ends every machine the
 project's listing holds under that name, because OVHcloud lets two machines carry
 one, and on libvirt and Hetzner it ends the one machine of that name.
 */
export const destroyTool: ToolEntry = defineTool({
  name: 'destroy_vm',
  entry: {
    description:
      'Force-stops and deletes a VM by name, or the machines of one round when `all` is true and `prefix` names that round. Provide exactly one of `name` or `all`. A bare `all: true` ends nothing and names the machines that stand; `no_enforce_one_round: true` ends every managed VM on purpose. What one name ends is the selected backend\'s own reading of it: on OVHcloud every instance the project lists under that name ends, so a name two machines hold ends both, and on libvirt and Hetzner the one machine of that name ends. Operates on the selected backend only.',
    // Exactly-one-target is expressed here rather than left to the handler, so a client can
    // reject an ambiguous call before it reaches this server. Each branch is strict, which is
    // what makes the union exclusive: `{ name, all: true }` carries a property neither branch
    // admits and so matches neither. The message is the one a caller sees on refusal, so it
    // states the rule rather than reporting a union mismatch.
    schema: v.union(
      [
        strictArguments({
          name: requiredString('VM name to destroy (mutually exclusive with all)',),
          backend: BACKEND_ARGUMENT,
        },),
        strictArguments({
          all: v.pipe(
            v.literal(true,),
            v.description('Destroy the machines of one round named by prefix, or every managed VM with no_enforce_one_round, not bare (mutually exclusive with name)',),
          ),
          prefix: optionalString(
            'End with all only the machines whose name begins this round\'s own prefix, as yd-, with or without mvm- in front',
          ),
          no_enforce_one_round: optionalBoolean(
            'End with all every managed VM even though no prefix names one round',
          ),
          backend: BACKEND_ARGUMENT,
        },),
      ],
      'Provide either `name` or `all: true`, not both, and not neither.',
    ),
    handler: async function handleDestroyVm(args,) {
      /**
       Optional single-VM target; mutually exclusive with `all` and validated below.
       */
      const name = ((typeof args.name) === 'string') ? args.name : undefined;
      /**
       Optional destroy-everything flag; mutually exclusive with `name` and validated below.
       */
      const all = ((typeof args.all) === 'boolean') ? args.all : undefined;
      /**
       Optional round prefix for an `all` sweep.
       */
      const prefix = ((typeof args.prefix) === 'string') ? args.prefix : undefined;
      /**
       Whether an `all` sweep ends every managed VM on purpose.
       */
      const noEnforceOneRound = args.no_enforce_one_round === true;

      // Refuse ambiguous targets before resolving a backend, so a rejected call never
      // reaches one. Answering `all: true` first would destroy every VM for a caller who
      // named the single VM they meant, which is the opposite of what they asked for and
      // is not recoverable once the backend has run.
      if ((name !== undefined) && (all === true)) {
        return invalidArgumentsResponse({
          tag: 'destroy_vm',
          text:
            `Provide either \`name\` or \`all: true\`, not both. Received name "${name}" `
              + `alongside all: true, and destroying every VM is not what naming one asks for. `
              + `Send only \`name\` to destroy that VM, or only \`all: true\` to destroy every VM.`,
        },);
      }
      if ((name === undefined) && (all !== true)) {
        return invalidArgumentsResponse({
          tag: 'destroy_vm',
          text: 'Provide either `name` to destroy one VM, or `all: true` to destroy every VM.',
        },);
      }

      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        if (all === true) {
          if (noEnforceOneRound && (prefix !== undefined)) {
            return invalidArgumentsResponse({
              tag: 'destroy_vm',
              text: '`prefix` names one round and `no_enforce_one_round` ends every machine, so the two cannot stand together: send one of them with `all: true`.',
            },);
          }
          if (noEnforceOneRound) {
            await backend.destroyAll();
            return textResponse('All VMs destroyed.',);
          }
          if (prefix !== undefined) {
            let machines: readonly VmInfo[];
            let listingFailure: string | undefined;
            try {
              machines = await backend.list();
            }
            catch (error: unknown) {
              if (!(error instanceof IncompleteListingError))
                throw error;
              machines = error.machines;
              listingFailure = error.summary;
            }
            const { shown, } = machinesOfRound({
              machines,
              prefix,
            },);
            if ((shown.length === 0) && (listingFailure === undefined))
              return textResponse('No VM begins this round\'s prefix.',);
            await destroyListedMachines({
              backend,
              machines: shown,
              ...(listingFailure === undefined ? {} : { listingFailure, }),
            },);
            return textResponse('The round\'s VMs destroyed.',);
          }
          const machines = await backend.list();
          if (machines.length === 0)
            return textResponse('No VMs found.',);
          const listing = machines.map(function row(vm,) {
            return `${vm.name}  ${vm.state}`;
          },)
            .join('\n',);
          return invalidArgumentsResponse({
            tag: 'destroy_vm',
            text: `Destroy all ends no machine without a prefix. The machines that stand:\n${listing}\nName a round's prefix with \`prefix\`, or end every managed VM with \`no_enforce_one_round: true\`.`,
          },);
        }
        if (name === undefined)
          throw new Error('destroy_vm reached backend dispatch without a target',);
        await backend.destroy({ word: name, },);
        return textResponse(`VM ${name} destroyed.`,);
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'destroy_vm',
          err,
        },);
      }
    },
  },
},);

//endregion Mutation tools
