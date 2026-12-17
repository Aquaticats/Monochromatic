import assert from 'node:assert/strict';

import { deleteLinkVerified, } from '../dist/final/node/tunnel-teardown.mjs';
import {
  endWithMissingPrograms,
  missingPrograms,
} from './fixture.required-programs.ts';

/**
 Program the link delete runs and verifies with.
 */
const NEEDED_PROGRAM = 'ip';

/**
 Program absent from this computer's search path.
 */
const missing = await missingPrograms({ names: [NEEDED_PROGRAM,], },);
if (missing.length > 0)
  endWithMissingPrograms({
    what: 'link delete',
    needed: [NEEDED_PROGRAM,],
    missing,
  },);

/**
 Builds a configuration for one interface name.

 @param interfaceName - Interface name the delete names.

 @returns Configuration the delete step takes.
 */
function configWith({ interfaceName, }: { readonly interfaceName: string; },) {
  return {
    interfaceName,
    addresses: [],
    dns: [],
    dnsSearch: [],
    table: 'auto',
    endpointPorts: [],
    allowedFromFiles: [],
    preUp: [],
    postUp: [],
    preDown: [],
    postDown: [],
    wgConfig: '',
  };
}

await deleteLinkVerified({ config: configWith({ interfaceName: 'wgtest-no-such-link', },), },);
/**
 What the delete of the loopback led to.
 */
let refusal: unknown;
try {
  await deleteLinkVerified({ config: configWith({ interfaceName: 'lo', },), },);
}
catch (error) {
  refusal = error;
}
assert.ok(
  String(refusal,).includes('the interface lo still exists after `ip link delete`',),
  `expected the loopback refusal, got: ${String(refusal,)}`,
);

console.log('wg-quicker link delete integration passed',);
