#!/usr/bin/env node
/**
 MCP server entry point for mvm; exposes VM operations as MCP tools.
 @module
 */
import {
  createMcpServer,
  serve,
} from '@monochromatic-dev/mcp-stdio/ts';

import packageManifest from '../package.json' with { type: 'json', };

import {
  BACKEND_KIND_LIST,
  loadEveryBackend,
} from './backend.ts';
import {
  execTool,
  runTool,
} from './tools-exec.ts';
import {
  createTool,
  destroyTool,
} from './tools-lifecycle-mutate.ts';
import {
  leftoversTool,
  listTool,
  updateTool,
} from './tools-lifecycle.ts';
import {
  pullTool,
  pushTool,
} from './tools-transfer.ts';
import { screenshotTool, } from './tools-screenshot.ts';
import { sizesTool, } from './tools-sizes.ts';



//region Server setup: create and serve the MCP server

/**
 MCP server instance exposing mvm operations as tools, built via
 {@link createMcpServer}.
 */
const server = createMcpServer({
  config: {
    name: 'mvm',
    version: packageManifest.version,
    title: 'mvm VM manager',
    instructions:
      'Manages throwaway virtual machines for running commands that could crash or exhaust the host. '
        + `Every call must name its \`backend\` argument, one of ${BACKEND_KIND_LIST}: there is no default, `
        + 'and a call that names none is refused rather than resolved to a backend the caller never chose. '
        + 'Under auto the provider record routes each follow-up to the machine create landed on, and callers still name auto on every call; a concrete backend keeps no record, so every follow-up call must repeat the same `backend` argument used at create time, and `list_vms` shows only the named backend. '
        + 'Prefer `run_in_vm` for one-shot commands: it creates, runs, and destroys in a single call, '
        + 'leaving no VM to track. Creating or updating Windows images on the libvirt backend takes '
        + '15 to 30 minutes. The reactos image on libvirt is the newest 64-bit nightly build of ReactOS master, '
        + 'installed the first time a create finds it, and its commands are cmd.exe command lines. '
        + '`screenshot_vm` returns a picture of a libvirt guest\'s screen.',
  },
  tools: [
    listTool,
    leftoversTool,
    createTool,
    destroyTool,
    execTool,
    runTool,
    updateTool,
    pushTool,
    pullTool,
    screenshotTool,
    sizesTool,
  ],
},);

// The source can change while this server runs, so everything a later call needs is loaded now.
await loadEveryBackend();

await serve({ server, },);

//endregion Server setup
