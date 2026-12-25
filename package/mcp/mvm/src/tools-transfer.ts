/**
 File transfer tool definitions: push and pull.
 @module
 */
import {
  defineTool,
  strictArguments,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';
import {
  pullFromVm,
  pushToVm,
} from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import { requiredString, } from './tool-arguments.ts';
import {
  errorResponse,
  textResponse,
} from './response.ts';
import { requiredStringArgument, } from './required-string-argument.ts';

//region Transfer tools: move files between host and guest VMs

/**
 MCP tool: push a file from the host into a running VM, on the backend
 resolved via {@link backendFromArgs}.
 */
export const pushTool: ToolEntry = defineTool({
  name: 'push_to_vm',
  entry: {
    description:
      String.raw`Pushes a file from the host filesystem into a running VM. libvirt writes via the virtiofs shared mount, or through the guest agent for a guest without one, which every ReactOS guest is, and then the guest path must be the full path in the guest (such as C:\mvm\input.txt); hetzner and gcloud copy to the given absolute remote path over SCP (gcloud through gcloud compute scp), and gcloud writes a path below /root as root by staging it for install or sending it as base64 over SSH.`,
    schema: strictArguments({
      name: requiredString('VM name to push to',),
      hostPath: requiredString('Absolute or relative path on the host to read from',),
      guestPath: requiredString('Absolute path inside the guest to write to',),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handlePushToVm(args,) {
      /**
       Target VM name validated as string so downstream calls receive a stable type regardless of MCP client encoding.
       */
      const name = requiredStringArgument(args.name,);
      /**
       Host source path validated as string for the same reason as `name`.
       */
      const hostPath = requiredStringArgument(args.hostPath,);
      /**
       Guest destination path validated as string for the same reason as `name`.
       */
      const guestPath = requiredStringArgument(args.guestPath,);
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         Transfer result with the requested guest path and the one the backend reports.
         */
        const pushed = await pushToVm({
          backend,
          name,
          hostPath,
          guestPath,
        },);
        /**
         Where the guest finds the file when that is not the requested path,
         as with a shared folder. Without it a script in the guest looks in the wrong place.
         */
        const elsewhere = pushed.guestPath === pushed.requestedGuestPath
          ? ''
          : `. The guest finds it at ${pushed.guestPath}`;
        return textResponse(
          `Pushed ${pushed.hostPath} -> ${pushed.requestedGuestPath} in VM ${pushed.name}${elsewhere}`,
        );
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'push_to_vm',
          err,
        },);
      }
    },
  },
},);

/**
 MCP tool: pull a file from a running VM to the host, on the backend
 resolved via {@link backendFromArgs}.
 */
export const pullTool: ToolEntry = defineTool({
  name: 'pull_from_vm',
  entry: {
    description:
      'Pulls a file from a running VM to the host filesystem. libvirt reads via the virtiofs shared mount, or through the guest agent for a guest without one, which every ReactOS guest is, and then the guest path must be the full path in the guest; hetzner and gcloud copy from the given absolute remote path over SCP (gcloud through gcloud compute scp), and gcloud reads a path below /root as root by copying it for scp or reading base64 over SSH.',
    schema: strictArguments({
      name: requiredString('VM name to pull from',),
      guestPath: requiredString('Absolute path inside the guest to read from',),
      hostPath: requiredString('Absolute or relative path on the host to write to',),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handlePullFromVm(args,) {
      /**
       Source VM name validated as string so downstream calls receive a stable type regardless of MCP client encoding.
       */
      const name = requiredStringArgument(args.name,);
      /**
       Guest source path validated as string for the same reason as `name`.
       */
      const guestPath = requiredStringArgument(args.guestPath,);
      /**
       Host destination path validated as string for the same reason as `name`.
       */
      const hostPath = requiredStringArgument(args.hostPath,);
      try {
        /**
         Backend this call names in its required `backend` argument; there is no default
         to fall back on.
         */
        const backend = await backendFromArgs(args,);
        /**
         Transfer result whose pulled bytes were already written to the host path.
         */
        const pulled = await pullFromVm({
          backend,
          name,
          guestPath,
          hostPath,
        },);
        /**
         Pulled bytes whose length is the reply's byte count.
         */
        const { content, } = pulled;
        return textResponse(
          `Pulled ${pulled.guestPath} -> ${pulled.hostPath} from VM ${pulled.name} (${
            String(content.length,)
          } bytes)`,
        );
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'pull_from_vm',
          err,
        },);
      }
    },
  },
},);

//endregion Transfer tools
