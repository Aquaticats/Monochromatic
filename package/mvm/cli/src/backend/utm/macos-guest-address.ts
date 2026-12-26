/**
 Reading a macOS guest's address from the Mac's own DHCP leases by its hardware
 address, and waiting until a fresh machine's lease appears. No address is
 printed or kept in code: the lease file is read on the Mac and only the result
 is used to reach the guest.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import { runOnHost, } from '../hosts/index.ts';
import { posixQuote, } from './utmctl.ts';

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

//endregion Constants

//region Address from leases

/**
 Finds the address of a guest in macOS's DHCP lease file by its hardware address.
 The file is read on the Mac; nothing here prints an address.
 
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
  const script = `lease=${posixQuote(leasePath,)}
if [ ! -r "$lease" ]; then exit 0; fi
awk -v mac=${posixQuote(shortMac,)} '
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
      posixQuote(script,),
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
