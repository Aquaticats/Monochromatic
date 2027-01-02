/**
 Reading a Hyper-V guest's address on the host by the machine's hardware address.
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runHostPowerShell, } from './operations.ts';

/**
 PowerShell that asks whether one machine still stands and, when it does, reads
 the address its own hardware address holds in the Default Switch neighbour
 table, writing it into the attempt folder's guest-ip.txt once known.

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @param machineMac - machine's hardware address

 @returns PowerShell statements

 @example
 ```ts
 const script = guestAddressLookupScript({
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   machineMac: '00155D0A1B2C',
 });
 ```
 */
export function guestAddressLookupScript({
  folder,
  machineId,
  machineMac,
}: {
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
},): string {
  return [
    '$ErrorActionPreference = \'SilentlyContinue\'',
    '# mvm-guest-address',
    `$mvmVm = Get-VM -Id ${powerShellQuote(machineId,)} -ErrorAction SilentlyContinue`,
    'if ($null -eq $mvmVm) {',
    `  if (Test-Path -LiteralPath ${powerShellQuote(folder,)}) { Write-Output 'WAITING'; exit 0 }`,
    '  Write-Output \'MACHINE_GONE\'; exit 0',
    '}',
    `$mvmRawMac = (${powerShellQuote(machineMac,)} -replace '[^0-9A-Fa-f]', '')`,
    '$mvmParts = @()',
    'for ($mvmIndex = 0; $mvmIndex -lt $mvmRawMac.Length; $mvmIndex += 2) {',
    '  if ($mvmIndex + 1 -lt $mvmRawMac.Length) { $mvmParts += $mvmRawMac.Substring($mvmIndex, 2) }',
    '}',
    '$mvmMac = ($mvmParts -join \'-\').ToUpper()',
    "$mvmNeighbor = Get-NetNeighbor -InterfaceAlias 'vEthernet (Default Switch)' -AddressFamily IPv4 | Where-Object { $_.LinkLayerAddress -eq $mvmMac -and $_.State -ne 'Unreachable' } | Select-Object -First 1",
    'if ($null -ne $mvmNeighbor) {',
    '  $mvmIp = [string]$mvmNeighbor.IPAddress',
    `  $mvmDir = ${powerShellQuote(folder,)}`,
    String.raw`  if (Test-Path -LiteralPath $mvmDir) { [System.IO.File]::WriteAllText(($mvmDir + '\guest-ip.txt'), $mvmIp) }`,
    '  Write-Output ("ADDRESS " + $mvmIp)',
    '} else {',
    '  Write-Output \'WAITING\'',
    '}',
  ]
    .join('\n',);
}

/**
 What one address lookup answered.
 */
export type GuestAddressLookup =
  | { readonly state: 'gone'; }
    | { readonly state: 'waiting'; }
    | {
      readonly state: 'address';
      readonly address: string
    };

/**
 Parses what {@link guestAddressLookupScript} printed.

 @param stdout - script output

 @returns gone, waiting, or the address

 @example
 ```ts
 parseGuestAddressLookup('ADDRESS 172.24.16.42\n');
 // { address: '172.24.16.42', state: 'address' }
 ```
 */
export function parseGuestAddressLookup(stdout: string,): GuestAddressLookup {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed === 'MACHINE_GONE')
      return { state: 'gone', };
    if (trimmed === 'WAITING')
      return { state: 'waiting', };
    if (trimmed.startsWith('ADDRESS ',)) {
      /**
       Address after the marker.
       */
      const address = trimmed.slice('ADDRESS '.length,)
        .trim();
      if (address !== '')
        return {
          address,
          state: 'address',
        };
    }
  }
  return { state: 'waiting', };
}

/**
 Asks the host for one machine's status and address.

 @param alias - SSH alias of the host

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @param machineMac - machine's hardware address

 @returns gone, waiting, or the address

 @throws Error when the host lookup failed

 @example
 ```ts
 const lookup = await findGuestAddress({
   alias: 'x13-win',
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   machineMac: '00155D0A1B2C',
 });
 ```
 */
export async function findGuestAddress({
  alias,
  folder,
  machineId,
  machineMac,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly machineId: string;
  readonly machineMac: string;
},): Promise<GuestAddressLookup> {
  /**
   What the lookup script answered.
   */
  const answer = await runHostPowerShell({
    alias,
    script: guestAddressLookupScript({
      folder,
      machineId,
      machineMac,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`looking up the guest address on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  return parseGuestAddressLookup(answer.stdout,);
}
