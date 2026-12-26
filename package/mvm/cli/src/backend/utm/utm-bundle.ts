/**
 The UTM bundle mvm builds on the Mac: its `config.plist` for an Apple Linux
 machine, the new identity a copy gets (UUID, name, hardware address), and the
 names of the files inside an attempt folder.

 @module
 */

import { createHash, randomUUID, } from 'node:crypto';

//region Names

/**
 UUID of one UTM machine, upper-case as UTM prints it.

 @returns a fresh UUID

 @example
 ```ts
 const uuid = newUtmUuid();
 ```
 */
export function newUtmUuid(): string {
  return randomUUID()
    .toUpperCase();
}

/**
 Hardware address of one machine, derived from its UUID so two copies never
 share one and the same machine always gets the same address.

 @param uuid - machine's UUID

 @returns colon-separated hardware address with the locally administered bit set

 @example
 ```ts
 macAddressFor('A4677F4C-4705-4B34-ABF3-E8FBE2F5377B');
 ```
 */
export function macAddressFor(uuid: string,): string {
  /**
   Digest of the UUID.
   */
  const digest = createHash('sha256',)
    .update(uuid,)
    .digest();
  /**
   Three bytes of the digest, with the locally administered unicast prefix.
   */
  const bytes = [
    2,
    0x6d,
    0x76,
    digest[0] ?? 0,
    digest[1] ?? 0,
    digest[2] ?? 0,
  ];
  return bytes.map(function hex(byte,) {
    return byte.toString(16,)
      .padStart(
        2,
        '0',
      );
  },)
    .join(':',);
}

/**
 Name of the bundle inside an attempt folder.

 @param name - machine name without mvm's prefix

 @returns bundle file name

 @example
 ```ts
 bundleName('mac-1'); // 'mac-1.utm'
 ```
 */
export function bundleName(name: string,): string {
  return `${name}.utm`;
}

/**
 Machine name UTM's list shows for one machine.

 @param name - machine name without mvm's prefix

 @returns name with mvm's prefix

 @example
 ```ts
 utmDisplayName('mac-1'); // 'mvm-mac-1'
 ```
 */
export function utmDisplayName(name: string,): string {
  return `mvm-${name}`;
}

//endregion Names

//region plist

/**
 Quotes text as XML text content.

 @param text - text to escape

 @returns escaped text
 */
function xmlEscape(text: string,): string {
  return text.replaceAll(
    '&',
    '&amp;',
  )
    .replaceAll(
      '<',
      '&lt;',
    )
    .replaceAll(
      '>',
      '&gt;',
    );
}

/**
 Builds the `config.plist` of an Apple Linux machine with one raw drive, a
 read-only seed drive, shared networking, a PTY serial port and no display.
 The keys follow the bundle the trial of 2026-12-25 on `m1` opened with
 `open -g -a`, which UTM registered as a stopped machine and started without a
 window.

 @param args - machine identity, paths inside its bundle and size

 @returns XML plist text

 @example
 ```ts
 const plist = utmConfigPlist({ cpus: 2, diskPath: 'disk.raw', name: 'mac-1', ... });
 ```
 */
export function utmConfigPlist({
  cpus,
  diskPath,
  efiVariableStorePath,
  macAddress,
  memoryMiB,
  name,
  network,
  seedIsoPath,
  uuid,
}: {
  readonly cpus: number;
  readonly diskPath: string;
  readonly efiVariableStorePath: string;
  readonly macAddress: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly network: 'none' | 'shared';
  readonly seedIsoPath: string;
  readonly uuid: string;
},): string {
  /**
   Network entries: one shared device, or none at all for `--network none`.
   */
  const networkXml = (network === 'none')
    ? '<array/>'
    : `<array>
    <dict>
      <key>MacAddress</key>
      <string>${xmlEscape(macAddress,)}</string>
      <key>Mode</key>
      <string>Shared</string>
    </dict>
  </array>`;
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Backend</key>
  <string>Apple</string>
  <key>ConfigurationVersion</key>
  <integer>4</integer>
  <key>Display</key>
  <array/>
  <key>Drive</key>
  <array>
    <dict>
      <key>Identifier</key>
      <string>${xmlEscape(newUtmUuid(),)}</string>
      <key>ImagePath</key>
      <string>${xmlEscape(diskPath,)}</string>
      <key>ReadOnly</key>
      <false/>
    </dict>
    <dict>
      <key>Identifier</key>
      <string>${xmlEscape(newUtmUuid(),)}</string>
      <key>ImagePath</key>
      <string>${xmlEscape(seedIsoPath,)}</string>
      <key>ReadOnly</key>
      <true/>
    </dict>
  </array>
  <key>Information</key>
  <dict>
    <key>Name</key>
    <string>${xmlEscape(name,)}</string>
    <key>UUID</key>
    <string>${xmlEscape(uuid,)}</string>
  </dict>
  <key>Network</key>
  ${networkXml}
  <key>Serial</key>
  <dict>
    <key>Mode</key>
    <string>Ptty</string>
  </dict>
  <key>System</key>
  <dict>
    <key>Architecture</key>
    <string>aarch64</string>
    <key>CPUCount</key>
    <integer>${String(cpus,)}</integer>
    <key>EFIVariableStore</key>
    <string>${xmlEscape(efiVariableStorePath,)}</string>
    <key>MemorySize</key>
    <integer>${String(memoryMiB,)}</integer>
    <key>OS</key>
    <string>Linux</string>
    <key>UEFIBoot</key>
    <true/>
  </dict>
  <key>Virtualization</key>
  <dict>
    <key>AudioDevice</key>
    <false/>
  </dict>
</dict>
</plist>
`;
}

//endregion plist
