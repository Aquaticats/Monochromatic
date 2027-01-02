/**
 Reading a macOS guest's address from the Mac's own DHCP leases by its hardware
 address, and the loopback port on which a Windows for Arm guest's QEMU
 forwards its SSH, both derived per machine. No guest address is printed or kept
 in code: the lease file is read on the Mac and only the result is used to
 reach the guest.

 @module
 */

import { createHash, } from 'node:crypto';

import { setTimeout as delay, } from 'node:timers/promises';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runOnHost, } from '../hosts/index.ts';

//region Constants

/**
 Environment variable naming the lease file read on the Mac, for stand-ins.
 */
export const MACOS_LEASES_PATH_ENV = 'MVM_UTM_MACOS_LEASES_PATH';

/**
 Where macOS writes its DHCP leases on the Mac.
 */
const DEFAULT_MACOS_LEASES_PATH = '/var/db/dhcpd_leases';

/**
 Pause between two lease reads while a fresh guest boots, in milliseconds.
 */
const LEASE_POLL_PAUSE_MS = 1_000;

/**
 Lowest loopback port a Windows for Arm guest's QEMU forwards.
 */
const WINDOWS_FORWARD_PORT_MIN = 20_000;

/**
 Number of loopback ports a Windows for Arm guest's hash chooses from, below
 the ephemeral port range.
 */
const WINDOWS_FORWARD_PORT_SPAN = 10_000;

/**
 Multiplier turning the first digest byte into the high byte of the port
 choice.
 */
const WINDOWS_PORT_DIGEST_STRIDE = 256;

/**
 Loopback address of the Mac on which QEMU forwards a Windows guest's SSH.
 */
const WINDOWS_GUEST_LOOPBACK = '127.0.0.1';

//endregion Constants

//region Address from leases

/**
 Finds the address of a macOS guest in macOS's DHCP lease file by its hardware
 address. The file is read on the Mac; nothing here prints an address.

 @param alias - SSH alias of the Mac

 @param macAddress - hardware address the machine's bundle carries

 @returns the address, or empty text when the lease has not been written yet

 @example
 ```ts
 const result = await macosGuestAddressFromLease();
 ```
 */
export async function macosGuestAddressFromLease({
  alias,
  macAddress,
}: {
  readonly alias: string;
  readonly macAddress: string;
},): Promise<string> {
  /**
   Hardware address as macOS's lease file writes it: the leading zero of each
   octet dropped.
   */
  const shortMac = macAddress.split(':',)
    .map(function trim(octet,) {
      /**
       Octet without its leading zero.
       */
      return Number.parseInt(
        octet,
        16,
      )
        .toString(16,);
    },)
    .join(':',);
  /**
   Lease file path on the Mac, overridden in tests.
   */
  const leasePath = (process.env[MACOS_LEASES_PATH_ENV] ?? '').trim() || DEFAULT_MACOS_LEASES_PATH;
  /**
   Script reading the lease file and printing the address of the entry whose
   hardware address matches, or nothing.
   */
  const script = `lease=${shellQuote(leasePath,)}
if [ ! -r "$lease" ]; then exit 0; fi
awk -v mac=${shellQuote(shortMac,)} '
  /^\\{$/ { found="" }
  /ip_address=/ { sub(/^.*ip_address=/, ""); ip=$0 }
  /hw_address=/ {
    sub(/^.*hw_address=/, "");
    if (index($0, ",") > 0) {
      sub(/^[^,]*,/, "");
      if (tolower($0) == tolower(mac)) found=ip
    }
  }
  /^\\}$/ { if (found != "") { print found; exit } }
' "$lease" | head -1`;
  /**
   Answer of the read.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  if (answer.status !== 0)
    return '';
  return answer.stdout
    .trim();
}

/**
 Waits until the Mac's lease file names an address for this machine's hardware
 address, bounded.

 @param alias - SSH alias of the Mac

 @param macAddress - hardware address of the machine

 @param deadlineMs - longest the wait may last

 @param name - machine name for the refusal

 @returns the address

 @throws Error when no address appears before the deadline

 @example
 ```ts
 const result = await waitForMacosGuestAddress();
 ```
 */
export async function waitForMacosGuestAddress({
  alias,
  deadlineMs,
  macAddress,
  name,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly macAddress: string;
  readonly name: string;
},): Promise<string> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    /**
     Address the lease file names.
     */
    // oxlint-disable-next-line no-await-in-loop -- one lease read at a time, ending at the deadline
    const address = await macosGuestAddressFromLease({
      alias,
      macAddress,
    },);
    if (address !== '')
      return address;
    // oxlint-disable-next-line no-await-in-loop -- wait between lease reads
    await delay(LEASE_POLL_PAUSE_MS,);
  }
  throw new Error(`macOS machine ${name} on host ${alias} took no address in the Mac's DHCP leases within ${String(deadlineMs,)} ms`,);
}

//endregion Address from leases

//region Windows loopback forward

/**
 Loopback port on the Mac on which one Windows for Arm guest's QEMU forwards
 its SSH, derived from the machine's UUID so every machine gets its own and a
 note's address can be found again without another file.

 @param uuid - machine UTM identifier

 @returns TCP port on the Mac's loopback

 @example
 ```ts
 const port = windowsGuestPortFor('A4677F4C-4705-4B34-ABF3-E8FBE2F5377B');
 ```
 */
export function windowsGuestPortFor(uuid: string,): number {
  /**
   Digest of the UUID.
   */
  const digest = createHash('sha256',)
    .update(uuid,)
    .digest();
  /**
   High digest byte.
   */
  const high = digest[0] ?? 0;
  /**
   Low digest byte.
   */
  const low = digest[1] ?? 0;
  /**
   Two digest bytes as a number.
   */
  const choice = (high * WINDOWS_PORT_DIGEST_STRIDE) + low;
  return WINDOWS_FORWARD_PORT_MIN + (choice % WINDOWS_FORWARD_PORT_SPAN);
}

/**
 Loopback address of the Mac on which a Windows for Arm guest's SSH is
 reached through its forwarded port.

 @returns loopback address

 @example
 ```ts
 windowsGuestLoopback(); // '127.0.0.1'
 ```
 */
export function windowsGuestLoopback(): string {
  return WINDOWS_GUEST_LOOPBACK;
}

//endregion Windows loopback forward
