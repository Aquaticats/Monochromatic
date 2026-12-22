/**
 Exercise the built package through Pi's own manifest loader without a
 provider or a session in the caller's home. Both entry points must load
 the exact Pi peer that this verifier uses.
 */

import assert from 'node:assert/strict';
import {
  mkdir,
  mkdtempDisposable,
  realpath,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  createEventBus,
  discoverAndLoadExtensions,
  VERSION,
} from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { requestPokeLauncher, } from '@monochromatic-dev/pi-plugin-bash-poke/ts';

import {
  activeProcessAdapter,
  piIdentity,
} from '../dist/final/node/index.mjs';
import { piIdentity as launcherIdentity, } from '../dist/final/node/session-launcher.mjs';

//region Host resolution

/**
 Compare both actual loaded exports with the host running this check.
 */
const [extensionPeer, launcherPeer, path,] = await Promise.all([
  piIdentity(),
  launcherIdentity(),
  realpath(
    fileURLToPath(import.meta.resolve('@earendil-works/pi-coding-agent',),),
  ),
],);
assert.deepEqual(
  launcherPeer,
  extensionPeer,
);
assert.deepEqual(
  extensionPeer,
  {
    version: VERSION,
    path,
  },
);

//endregion Host resolution

//region Discovery

/**
 A fresh agent directory prevents global configuration and extension leakage.
 */
const root = join(
  homedir(),
  'temp',
  'agent',
);
await mkdir(
  root,
  {
    recursive: true,
    mode: 0o700,
  },
);
/**
 No test state survives this module.
 */
await using agent = await mkdtempDisposable(join(
  root,
  'pi-resource-loader-',
),);
/**
 The real event bus is local to this invocation.
 */
const events = createEventBus();
assert.equal(
  requestPokeLauncher(events,)
    .launcher,
  undefined,
);
/**
 Resolve the package manifest as Pi does during normal startup.
 */
const result = await discoverAndLoadExtensions(
  ['.',],
  process.cwd(),
  agent.path,
  events,
);
assert.deepEqual(
  result.errors,
  [],
);
assert.deepEqual(
  result.extensions
    .map(function toolsOf(entry: ForeignBorrowed<(typeof result.extensions)[number]>,) {
      return [...entry.tools
        .keys(),];
    },),
  [['bash',],],
);
assert.equal(
  typeof requestPokeLauncher(events,)
    .launcher,
  'function',
);
assert.equal(
  activeProcessAdapter(events,),
  false,
);

//endregion Discovery

//region Effective process configuration

/**
 Path where the built resource package owns process execution.
 */
const processShell = fileURLToPath(new URL(
  '../dist/final/node/process-shell.mjs',
  import.meta.url,
),);
/**
 Simulate an in-memory process setting change without changing user files.
 */
const effective = { shellPath: processShell, };
/**
 Narrow the config request passed through the session's event bus.

 @param request - event from the process integration

 @returns whether this event accepts our current shell setting
 */
function acceptsConfig(request: unknown,): request is { readonly reply: (value: unknown,) => void; } {
  if (((typeof request) !== 'object') || (request === null)
    || (!('reply' in request))) return false;
  return (typeof request.reply) === 'function';
}
events.on(
  'processes:request:config',
  function replyToConfig(request,) {
    if (acceptsConfig(request,)) request.reply({ execution: effective, },);
  },
);
assert.equal(
  activeProcessAdapter(events,),
  true,
);
effective.shellPath = '/bin/bash';
assert.equal(
  activeProcessAdapter(events,),
  false,
);

console.log(`Pi ${VERSION} loaded the resource package, Bash-poke obtained its controller, and a process shell override was detected.`,);

//endregion Effective process configuration
