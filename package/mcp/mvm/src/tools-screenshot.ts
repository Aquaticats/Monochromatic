/**
 MCP tool: save and return a picture of a libvirt guest's screen.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  defineTool,
  type ImageContent,
  strictArguments,
  type TextContent,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio/ts';
import { machineFolder, } from '@monochromatic-dev/mvm-cli/ts';

import {
  BACKEND_ARGUMENT,
  backendFromArgs,
} from './backend.ts';
import {
  errorResponse,
  textResponse,
} from './response.ts';
import { requiredStringArgument, } from './required-string-argument.ts';
import {
  optionalString,
  requiredString,
} from './tool-arguments.ts';

/**
 The eight bytes every PNG file starts with: 0x89, the letters PNG, CR LF, Ctrl+Z
 and LF, as the PNG specification writes them.
 */
const PNG_SIGNATURE = Buffer.from(
  '\u0089PNG\r\n\u001A\n',
  'latin1',
);

/**
 MCP tool: save a picture of a libvirt guest's screen and hand it back.
 */
export const screenshotTool: ToolEntry = defineTool({
  name: 'screenshot_vm',
  entry: {
    description:
      'Saves a picture of a running libvirt guest\'s screen as a file on this machine and returns the picture. Works for a guest made with a screen: windows and reactos guests have one unless created with screen off, and Linux guests only when created with screen on. Refused on hetzner, ovh, beam and gcloud, whose machines\' screens are not reachable from here.',
    schema: strictArguments({
      name: requiredString('VM name whose screen is saved',),
      file: optionalString(
        'Where the picture is saved on this machine; omitted, screenshot.png in the guest\'s own folder, replaced by each call and removed with the guest',
      ),
      backend: BACKEND_ARGUMENT,
    },),
    handler: async function handleScreenshotVm(args,) {
      /**
       The guest whose screen is saved.
       */
      const name = requiredStringArgument(args.name,);
      /**
       Where the picture goes.
       */
      const file = ((typeof args.file) === 'string')
        ? args.file
        : join(
          machineFolder({ name, },),
          'screenshot.png',
        );
      try {
        /**
         The backend the call names.
         */
        const backend = await backendFromArgs(args,);
        if (backend.screenshot === undefined) {
          return textResponse(
            'Error: screenshots are taken only of guests on this machine (backend libvirt): a rented machine\'s screen is not reachable from here',
          );
        }
        /**
         Where the picture was saved.
         */
        const saved = await backend.screenshot({
          file,
          name,
        },);
        /**
         The picture's bytes.
         */
        const bytes = await readFile(saved,);
        /**
         The sentence naming the file.
         */
        const said: TextContent = {
          text: `saved the screen of VM ${name} to ${saved}`,
          type: 'text',
        };
        if (!bytes.subarray(
          0,
          PNG_SIGNATURE.length,
        )
          .equals(PNG_SIGNATURE,))
          return { content: [said,], };
        /**
         The picture, inline.
         */
        const picture: ImageContent = {
          data: bytes.toString('base64',),
          mimeType: 'image/png',
          type: 'image',
        };
        return { content: [
          picture,
          said,
        ], };
      }
      catch (err: unknown) {
        return errorResponse({
          tag: 'screenshot_vm',
          err,
        },);
      }
    },
  },
},);
