#!/usr/bin/env node
/**
 Evidence from a real computer that the Rust library opens there and names its filesystems.
 
 CI runs this on Linux, macOS and Windows. It fails when the checkout's volume has no
 stable identity, because every hosted runner's volume has one.
 
 @module
 */

import { resolveFsId, } from './index.ts';

/**
 Identity of the volume that holds the checkout.
 */
const resolution = await resolveFsId({ path: process.cwd(), },);
if (!resolution.stable)
  throw new Error(`the checkout's volume has no stable identity: ${resolution.reason ?? 'no reason given'}`,);
console.log(JSON.stringify({
  platform: process.platform,
  architecture: process.arch,
  source: resolution.source,
  stable: resolution.stable,
},),);
