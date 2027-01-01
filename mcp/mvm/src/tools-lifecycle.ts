/**
 VM lifecycle tool definitions: list and update.
 @module
 */
import {
  defineTool,
  strictArguments,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';

import {
  IncompleteListingError,
  type VmInfo,
} from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import { optionalString, } from './tool-arguments.ts';
import {
  errorResponse,
  textResponse,
} from './response.ts';

//region Lifecycle tools: VM listing and template updates

/**
 Format one response without interpreting an empty subset as proof of absence.

 @param vms - verified machines for display

 @returns name and state line per machine
 */
function machineLines(vms: readonly VmInfo[],): string {
  return vms
    .map(function formatVmLine(vm,) {
      return `${vm.name}: ${vm.state}`;
    },)
    .join('\n',);
}

/**
 Reads the optional host alias from tool arguments.

 @param args - raw tool arguments

 @returns an object naming the host, or an empty object

 @example
 ```ts
 hostArgsOf({ host: 'a-host' }); // { host: 'a-host' }
 ```
 */
function hostArgsOf(args: Readonly<Record<string, unknown>>,): { readonly host?: string; } {
  /**
   Host value the call gave.
   */
  const { host, } = args;
  if ((typeof host) !== 'string')
    return {};
  if (host === '')
    return {};
  return { host, };
}

/**
 MCP tool: list all managed VMs and their state, on the backend resolved
 via {@link backendFromArgs}.
 */
export const listTool: ToolEntry = defineTool({
  name: 'list_vms',
  entry: {
    description:
      'Lists all managed VMs on the selected backend with their current state (running, shut off, etc.).',
    schema: strictArguments({
      backend: BACKEND_ARGUMENT,
      host: optionalString('Host alias to ask for a host backend; omit where one host offers the backend or to ask all of them',),
    },),
    handler: async function handleListVms(args,) {
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         All managed VMs queried from the selected backend.
         */
        const vms = await backend.list(hostArgsOf(args,),);
        if (vms.length
          === 0)
          return textResponse('No VMs found.',);
        return textResponse(machineLines(vms,),);
      }
      catch (err: unknown) {
        if (err instanceof IncompleteListingError) {
          /**
           Record the missing scope without sending machine names to the logger.
           */
          const refused = errorResponse({
            tag: 'list_vms',
            err: err.summary,
          },);
          /**
           The rows available to the caller even if another provider did not answer.
           */
          const { machines, } = err;
          if (machines.length === 0)
            return refused;
          /**
           The MCP error line and the readable rows belong in one text result.
           */
          const [notice,] = refused.content;
          return {
            ...textResponse(`${notice.text}\n${machineLines(machines,)}`,),
            isError: true,
          };
        }
        return errorResponse({
          tag: 'list_vms',
          err,
        },);
      }
    },
  },
},);

/**
 MCP tool: refresh provider-managed images or templates, on the backend
 resolved via {@link backendFromArgs}.
 */
export const updateTool: ToolEntry = defineTool({
  name: 'update_templates',
  entry: {
    description:
      'Refreshes provider-managed images. libvirt re-downloads base images and rebuilds all templates (Windows rebuild takes 15-30 minutes), then renews the ReactOS template from the newest nightly build, only when a ReactOS template is already installed; hetzner, ovh and gcloud validate their credentials and report what the provider offers (nothing is built locally); gcloud also reports the current default image and the Google Cloud price list\'s read date or named fallback; Beam and gcloud refresh their dated price copies when stale.',
    schema: strictArguments({ backend: BACKEND_ARGUMENT, },),
    handler: async function handleUpdateTemplates(args,) {
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        await backend.update();
        return textResponse('Templates updated successfully.',);
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'update_templates',
          err,
        },);
      }
    },
  },
},);

/**
 MCP tool: list leftovers on the selected backend, naming a host for a host
 backend and removing nothing.
 */
export const leftoversTool: ToolEntry = defineTool({
  name: 'leftovers_vms',
  entry: {
    description:
      'Names the folders, templates or stored images a backend left behind, each with the command that removes it, and removes nothing; a host backend may be asked with its host alias.',
    schema: strictArguments({
      backend: BACKEND_ARGUMENT,
      host: optionalString('Host alias to ask for a host backend; omit where one host offers the backend or to ask all of them',),
    },),
    handler: async function handleLeftoversVms(args,) {
      try {
        /**
         Backend this call names in its required `backend` argument.
         */
        const backend = await backendFromArgs(args,);
        /**
         Leftover entries of the backend, optionally for one host.
         */
        const leftovers = await backend.leftovers(hostArgsOf(args,),);
        if (leftovers.length === 0)
          return textResponse('No leftovers found.',);
        return textResponse(
          leftovers
            .map(function line(entry,) {
              return entry.display;
            },)
            .join('\n',),
        );
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'leftovers_vms',
          err,
        },);
      }
    },
  },
},);

//endregion Lifecycle tools
