/**
 The UTM bundle mvm builds on the Mac: its `config.plist` for an Apple Linux
 machine, the new identity a copy gets (UUID, name, hardware address), and the
 names of the files inside an attempt folder.

 @module
 */

import {
  createHash,
  randomUUID,
} from 'node:crypto';

//region Names

/**
 First three bytes of every machine's hardware address as text: locally
 administered unicast, mvm's own `02:6d:76` prefix, so two copies never share
 an address.
 */
const MVM_HARDWARE_ADDRESS_PREFIX_TEXT = '02:6d:76';

/**
 Byte values of {@link MVM_HARDWARE_ADDRESS_PREFIX_TEXT}.
 */
const MVM_HARDWARE_ADDRESS_PREFIX: readonly number[] = MVM_HARDWARE_ADDRESS_PREFIX_TEXT
  .split(':',)
  .map(function hexByte(part,) {
    return Number.parseInt(
      part,
      16,
    );
  },);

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
   Three bytes of the digest, after the locally administered unicast prefix.
   */
  const bytes = [
    ...MVM_HARDWARE_ADDRESS_PREFIX,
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
 read-only seed drive, shared networking and a PTY serial port, plus one
 display device only when the create asked for a screen (`--screen on`), so
 `mvm screenshot` can read the guest framebuffer.
 The keys are those of the plist the trial of 2026-12-25 on `m1` opened with
 `open -g -a` (the summary kept at
 `/home/user/temp/agent/utm-two-permission-probe-m1-2026-12-25/config.plist`
 and the evidence page): `ImageName` inside each drive, `Nvme`, `IconCustom`,
 a `Serial` array, and `System.Boot` holding `EfiVariableStoragePath`,
 `OperatingSystem`, `SecureBoot` and `UEFIBoot`.

 @param cpus - processors the machine gets

 @param diskPath - disk image path inside the bundle

 @param display - whether the bundle carries one display device; absent, none

 @param efiVariableStorePath - EFI variable store path inside the bundle

 @param macAddress - hardware address of the machine's network device

 @param memoryMiB - memory in mebibytes

 @param name - name UTM's list shows

 @param network - network mode

 @param seedIsoPath - seed ISO path inside the bundle

 @param uuid - identifier of the machine

 @returns XML plist text

 @example
 ```ts
 const plist = utmConfigPlist({ cpus: 2, diskPath: 'disk.raw', name: 'mac-1', ... });
 ```
 */
export function utmConfigPlist({
  cpus,
  diskPath,
  display = false,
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
  readonly display?: boolean;
  readonly efiVariableStorePath: string;
  readonly macAddress: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly network: 'none' | 'shared';
  readonly seedIsoPath: string;
  readonly uuid: string;
},): string {
  /**
   Display entries: one 1920x1200 display when the create asked for a screen,
   otherwise none.
   */
  const displayXml = display
    ? `<array>
    <dict>
      <key>DynamicResolution</key><true/>
      <key>HeightPixels</key><integer>1200</integer>
      <key>PixelsPerInch</key><integer>80</integer>
      <key>WidthPixels</key><integer>1920</integer>
    </dict>
  </array>`
    : '<array/>';
  /**
   Network entries: one shared device, or none at all for `--network none`.
   */
  const networkXml = (network === 'none')
    ? '<array/>'
    : `<array>
    <dict>
      <key>MacAddress</key><string>${xmlEscape(macAddress,)}</string>
      <key>Mode</key><string>Shared</string>
    </dict>
  </array>`;
  return `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Backend</key><string>Apple</string>
  <key>ConfigurationVersion</key><integer>4</integer>
  <key>Display</key>
  ${displayXml}
  <key>Drive</key>
  <array>
    <dict>
      <key>Identifier</key><string>${xmlEscape(newUtmUuid(),)}</string>
      <key>ImageName</key><string>${xmlEscape(diskPath,)}</string>
      <key>Nvme</key><false/>
      <key>ReadOnly</key><false/>
    </dict>
    <dict>
      <key>Identifier</key><string>${xmlEscape(newUtmUuid(),)}</string>
      <key>ImageName</key><string>${xmlEscape(seedIsoPath,)}</string>
      <key>Nvme</key><false/>
      <key>ReadOnly</key><true/>
    </dict>
  </array>
  <key>Information</key>
  <dict>
    <key>IconCustom</key><false/>
    <key>Name</key><string>${xmlEscape(name,)}</string>
    <key>UUID</key><string>${xmlEscape(uuid,)}</string>
  </dict>
  <key>Network</key>
  ${networkXml}
  <key>Serial</key>
  <array>
    <dict>
      <key>Mode</key><string>Ptty</string>
    </dict>
  </array>
  <key>System</key>
  <dict>
    <key>Architecture</key><string>aarch64</string>
    <key>Boot</key>
    <dict>
      <key>EfiVariableStoragePath</key><string>${xmlEscape(efiVariableStorePath,)}</string>
      <key>OperatingSystem</key><string>Linux</string>
      <key>SecureBoot</key><false/>
      <key>UEFIBoot</key><true/>
    </dict>
    <key>CPUCount</key><integer>${String(cpus,)}</integer>
    <key>MemorySize</key><integer>${String(memoryMiB,)}</integer>
  </dict>
  <key>Virtualization</key>
  <dict>
    <key>Audio</key><false/>
    <key>AudioInput</key><false/>
    <key>Balloon</key><true/>
    <key>ClipboardSharing</key><false/>
    <key>Entropy</key><true/>
    <key>Keyboard</key><string>Disabled</string>
    <key>Pointer</key><string>Disabled</string>
  </dict>
</dict>
</plist>
`;
}

//endregion plist
