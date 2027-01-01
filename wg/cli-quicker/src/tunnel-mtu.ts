/**
 Discovers the tunnel MTU from the current default-route path MTU.

 The MTU of the device carrying the default route, which is the endpoint path,
 minus the WireGuard per-packet overhead, as wg-quick's own `set_mtu` decides it.

 @module
 */

import { runAllowingFailure, } from './runner.ts';
import {
  deviceChar,
  digitChar,
  tokenAfter,
} from './text.ts';

/**
 WireGuard per-packet overhead subtracted from the base MTU, matching wg-quick.
 */
const WG_OVERHEAD = 80;

/**
 Fallback base MTU when the config does not specify one, matching wg-quick.
 */
const DEFAULT_BASE_MTU = 1_500;

/**
 Discovers the tunnel MTU from the current default-route path MTU.
 
 Mirrors wg-quick's `set_mtu`: the MTU of the device carrying the default
 route (the endpoint path) minus the WireGuard per-packet overhead. Falls back
 to the standard base MTU when no default route is present.
 
 @returns Tunnel MTU to apply.
 
 @example
 ```ts
 await discoverMtu();
 ```
 */
export async function discoverMtu(): Promise<number> {
  /**
   Default-route listing used to find the egress device.
   */
  const route = await runAllowingFailure({
    command: 'ip',
    args: [
      '-4',
      'route',
      'show',
      'default',
    ],
  },);
  /**
   Egress device named after `dev` in the default route, when present.
   */
  const dev = tokenAfter({
    value: route.stdout,
    keyword: 'dev',
    isChar: deviceChar,
  },);
  if (!dev.found)
    return DEFAULT_BASE_MTU - WG_OVERHEAD;
  /**
   Link-detail output carrying the device MTU.
   */
  const link = await runAllowingFailure({
    command: 'ip',
    args: [
      'link',
      'show',
      'dev',
      dev.token,
    ],
  },);
  /**
   Parsed MTU digits from the link output, when present.
   */
  const base = tokenAfter({
    value: link.stdout,
    keyword: 'mtu',
    isChar: digitChar,
  },);
  if (!base.found)
    return DEFAULT_BASE_MTU - WG_OVERHEAD;
  /**
   Numeric path MTU before subtracting overhead.
   */
  const path = Math.trunc(Number(base.token,),);
  if ((!Number.isSafeInteger(path,)) || (path <= WG_OVERHEAD))
    return DEFAULT_BASE_MTU - WG_OVERHEAD;
  return path - WG_OVERHEAD;
}
