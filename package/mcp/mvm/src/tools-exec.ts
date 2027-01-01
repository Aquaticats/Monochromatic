/**
 Command execution tool definitions: exec and run.
 @module
 */
import {
  defineTool,
  strictArguments,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';

import {
  isNetworkMode,
  isScreenMode,
  isVirtualMachineNeed,
  NETWORK_MODES,
  networkNoneOnACloneMessage,
  type NetworkMode,
  SCREEN_MODES,
  screenOnACloneMessage,
  type ScreenMode,
  VIRTUAL_MACHINE_NEEDS,
  wordsInRunCommitMachineOf,
} from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import {
  optionalChoice,
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './tool-arguments.ts';
import {
  errorResponse,
  formatExecResult,
  invalidArgumentsResponse,
  textResponse,
} from './response.ts';
import { requiredStringArgument, } from './required-string-argument.ts';

//region Execution tools: run commands inside VMs

/**
 MCP tool: execute a command inside a named running VM, resolved via
 {@link backendFromArgs}.
 */
export const execTool: ToolEntry = defineTool({
  name: 'exec_in_vm',
  entry: {
    description:
      'Runs a shell command inside a named VM and returns stdout, stderr, and exit code. libvirt uses the QEMU guest agent (bash for Linux, PowerShell for Windows, and for ReactOS a cmd.exe command file, so % follows command-file rules); the cloud backends (hetzner, ovh, gcloud) run it in the remote login shell over SSH, and gcloud tunnels through IAP on the default route.',
    schema: strictArguments({
      name: requiredString('VM name to execute in',),
      command: requiredString(
        'Shell command to run inside the VM (libvirt: bash, PowerShell or a ReactOS cmd.exe command file via guest agent; hetzner, ovh and gcloud: remote login shell)',
      ),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handleExecInVm(args,) {
      /**
       Target VM name validated as string so the backend receives a stable type regardless of MCP client encoding.
       */
      const name = requiredStringArgument(args.name,);
      /**
       Shell command validated as string for the same reason as `name`.
       */
      const command = requiredStringArgument(args.command,);
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         Execution result holding stdout, stderr, and exit code; formatted into the response below.
         */
        /**
         Words this call sends the backend, wrapped for a machine `run-commit` made.
         */
        const words = await wordsInRunCommitMachineOf({
          name,
          words: [command,],
        },);
        const result = await backend.exec({
          name,
          words,
        },);
        return textResponse(formatExecResult(result,),);
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'exec_in_vm',
          err,
        },);
      }
    },
  },
},);

/**
 MCP tool: create an ephemeral VM, run a command, then destroy it, on the
 backend resolved via {@link backendFromArgs}.
 */
export const runTool: ToolEntry = defineTool({
  name: 'run_in_vm',
  entry: {
    description:
      'Creates an ephemeral machine, runs a shell command inside it, then destroys it: a container on a host that offers one unless `needs_vm` declares a need only a virtual machine meets, in which case a virtual machine is made, and under auto a job without a need goes to the cheapest offer, container or machine, and to a container where both cost the same. Returns stdout, stderr, and exit code. `vcpus` and `memory` ask for floors on a fresh machine: libvirt gives exactly those, Hetzner takes the smallest server type with at least both, OVHcloud the cheapest size that fits, or the smallest numbers when no hourly price can be read, and auto tries this workstation first when its room allows, then the fitting offers named above cheapest first, then this workstation again if only its load sent the job away. A call that writes neither of them is given the default floors of 4 vCPUs and 8 GiB on every backend, and the answer says the floors were the default\'s and what the machine costs. `from` clones an existing VM instead, a clone keeps the source size, so `from` cannot be combined with either floor. `network` says what the ephemeral guest\'s network is: `user` (the default) gives it QEMU user-mode networking (SLIRP) for outbound internet access, and `none` gives it no network device at all, so the command inside it cannot reach a network; `none` is libvirt only, and refused beside `from`; gcloud machines also refuse it. `image` picks the fresh VM\'s image, as create_vm takes it, reactos included on libvirt; `screen` gives it a video card. Both are refused beside `from`. Runs on the selected backend.',
    schema: strictArguments({
      command: requiredString(
        'Shell command to run inside the VM (libvirt: bash, PowerShell or a ReactOS cmd.exe command file via guest agent; hetzner, ovh and gcloud: remote login shell)',
      ),
      image: optionalString(
        'Image the fresh VM is made from, as create_vm takes it (e.g. ubuntu, the default, or reactos on libvirt); refused beside `from`, because a clone is a copy of its source',
      ),
      screen: optionalChoice({
        description: 'Whether a fresh libvirt VM gets a video card: on (the default for windows and reactos) or off (the default for Linux); refused beside `from` and, when on, on the rented backends',
        words: SCREEN_MODES,
      }),
      from: optionalString(
        'Clone from this existing VM name instead of creating fresh. Use list_vms to see available names (e.g. "win-01", not "windows").',
      ),
      vcpus: optionalPositiveInteger(
        'Fewest virtual CPUs a fresh machine may have; omit both this and memory to be given the default floors of 4 vCPUs and 8 GiB; refused beside `from`, because a clone keeps the source size',
      ),
      memory: optionalPositiveInteger(
        'Least memory a fresh machine may have, in gibibytes; omit both this and vcpus to be given the default floors of 4 vCPUs and 8 GiB, or 3 GiB for a libvirt reactos guest, whose network works only at 3 GiB or less; refused beside `from`, because a clone keeps the source size',
      ),
      network: optionalChoice({
        description: 'Network the guest gets: user (the default) is QEMU user-mode networking (SLIRP) for outbound internet access, and none leaves the network device out of the definition, so the command cannot reach a network at all; refused beside `from`, whose clone is defined with the user-mode interface, and on hetzner, ovh and gcloud, whose machines are instances the provider starts with a network interface',
        words: NETWORK_MODES,
      }),
      needs_vm: optionalChoice({
        description: 'A need only a virtual machine meets, keeping the job on virtual machines instead of a container: own-kernel, kernel-modules, kvm, nested-podman or container-kernel-missing-system-call; kvm gives a machine whose guest has a working /dev/kvm on libvirt and gcloud and is refused on beam, which has none; omit it to run on the cheapest offer, container or machine',
        words: VIRTUAL_MACHINE_NEEDS,
      }),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handleRunInVm(args,) {
      /**
       Shell command validated as string so the ephemeral VM receives a stable type regardless of MCP client encoding.
       */
      const command = requiredStringArgument(args.command,);
      /**
       Optional source VM to clone from; absence selects the create-fresh path inside the backend run.
       */
      const from = ((typeof args.from) === 'string') ? args.from : undefined;
      /**
       Optional floor on virtual CPUs, or `undefined` when none was asked.
       */
      const vcpus = ((typeof args.vcpus) === 'number') ? args.vcpus : undefined;
      /**
       Optional floor on memory, in gibibytes.
       */
      const memoryGiB = ((typeof args.memory) === 'number') ? args.memory : undefined;
      /**
       The network mode this call names, as the one property the backend reads, or
       an empty record when it named none: absence travels as absence, so the
       ephemeral guest gets the device every guest got before this argument existed.
       */
      const network: { readonly network?: NetworkMode; } = isNetworkMode(args.network,)
        ? { network: args.network, }
        : {};
      /**
       The image the call asked for, when it asked for one.
       */
      const image = ((typeof args.image) === 'string') ? args.image : undefined;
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
      if ((from !== undefined) && (screen.screen !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'run_in_vm',
          text: `\`from\` clones the existing VM "${from}", and ${screenOnACloneMessage({ source: from, },)}`,
        },);
      }
      if ((from !== undefined) && (image !== undefined)) {
        return invalidArgumentsResponse({
          tag: 'run_in_vm',
          text: `\`from\` clones the existing VM "${from}", a copy of its own disk, so \`image\` cannot be honoured with it: "${image}" was named. Drop \`from\` to run in a fresh machine of that image, or drop \`image\` and clone as the source is.`,
        },);
      }
      // A clone's definition is built from its source's disk and image with the
      // user-mode interface every guest got before this argument existed, so `none`
      // cannot be honoured beside `from`. Dropped, it would run the command in a guest
      // that reaches the network while the caller asked for one that cannot.
      if ((from !== undefined) && (network.network === 'none')) {
        return invalidArgumentsResponse({
          tag: 'run_in_vm',
          text: `\`from\` clones the existing VM "${from}", and ${networkNoneOnACloneMessage({ source: from, },)}`,
        },);
      }
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         The ephemeral machine's answer: the command's output, and the line naming
         the size of the machine it ran in.
         */
        const {
          created,
          result,
        } = await backend.run({
          ...(from !== undefined ? { from, } : {}),
          ...((image === undefined) ? {} : { image, }),
          ...network,
          ...screen,
          ...((needs.length === 0) ? {} : { needs, }),
          ...(vcpus !== undefined ? { vcpus, } : {}),
          ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
          // One string from this tool is one word, the whole shell line the
          // guest's shell reads.
          words: [command,],
        },);
        /**
         The command's own output, which every caller reads first.
         */
        const output = formatExecResult(result,);
        /**
         What the caller should know of the machine: its size, and the notes a
         create_vm answer carries too, such as commands that are not root there.
         */
        const machineLines = [
          created.sizeLine,
          ...(created.notes ?? []),
        ].filter(function notEmpty(line,) {
          return line !== '';
        },);
        return textResponse(
          (machineLines.length === 0) ? output : `${machineLines.join('\n',)}\n\n${output}`,
        );
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'run_in_vm',
          err,
        },);
      }
    },
  },
},);

//endregion Execution tools
