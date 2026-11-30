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
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import {
  optionalPositiveInteger,
  optionalString,
  requiredString,
} from './tool-arguments.ts';
import {
  errorResponse,
  formatExecResult,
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
      'Runs a shell command inside a named VM and returns stdout, stderr, and exit code. libvirt uses the QEMU guest agent (bash for Linux, PowerShell for Windows); the cloud backends (hetzner, ovh) run it in the remote login shell over SSH.',
    schema: strictArguments({
      name: requiredString('VM name to execute in',),
      command: requiredString(
        'Shell command to run inside the VM (libvirt: bash/PowerShell via guest agent; hetzner and ovh: remote login shell)',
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
        const result = await backend.exec({
          command,
          name,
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
      'Creates an ephemeral VM, runs a shell command inside it, then destroys the VM. Returns stdout, stderr, and exit code. `vcpus` and `memory` ask for floors on a fresh VM: libvirt gives exactly those, Hetzner takes the smallest server type with at least both, and OVHcloud the cheapest size that fits, or the smallest numbers when no hourly price can be read. A call that writes neither of them is given the default floors of 4 vCPUs and 8 GiB on every backend, and the answer says the floors were the default\'s and what the machine costs. `from` clones an existing VM instead, a clone keeps the source size, so `from` cannot be combined with either floor. Runs on the selected backend.',
    schema: strictArguments({
      command: requiredString(
        'Shell command to run inside the VM (libvirt: bash/PowerShell via guest agent; hetzner and ovh: remote login shell)',
      ),
      from: optionalString(
        'Clone from this existing VM name instead of creating fresh. Use list_vms to see available names (e.g. "win-01", not "windows").',
      ),
      vcpus: optionalPositiveInteger(
        'Fewest virtual CPUs a fresh machine may have; omit both this and memory to be given the default floors of 4 vCPUs and 8 GiB; refused beside `from`, because a clone keeps the source size',
      ),
      memory: optionalPositiveInteger(
        'Least memory a fresh machine may have, in gibibytes; omit both this and vcpus to be given the default floors of 4 vCPUs and 8 GiB; refused beside `from`, because a clone keeps the source size',
      ),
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
          command,
          ...(from !== undefined ? { from, } : {}),
          ...(vcpus !== undefined ? { vcpus, } : {}),
          ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
        },);
        /**
         The command's own output, which every caller reads first.
         */
        const output = formatExecResult(result,);
        return textResponse(
          (created.sizeLine === '') ? output : `${created.sizeLine}\n\n${output}`,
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
