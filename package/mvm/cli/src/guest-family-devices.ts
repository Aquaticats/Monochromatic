/**
 The disk bus and file route a local guest of each family gets.

 A ReactOS guest's disk is on SATA: ReactOS has no VirtIO disk driver, and with
 mvm's default 8 GiB its IDE driver crashed while SATA started every time,
 measured on 2026-12-18, because ReactOS hands the 32-bit IDE controller buffers
 that lie above 4 GiB
 (`doc/troubleshooting/reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md`). Its files move through the guest agent: the virtiofs
 share needs WinFsp and the VirtIO file system service, which need newer Windows
 than ReactOS reports (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 @module
 */

import type { DiskBus, } from './domain-xml.ts';
import { chooseFileTransferRoute, } from './file-transfer-route.ts';
import type { FileTransferRoute, } from './meta.ts';
import type { OsFamily, } from './registry.ts';

/**
 The bus a guest's disk is on.

 @param osFamily - the guest's family

 @returns `sata` for ReactOS, `virtio` for the others

 @example
 ```ts
 diskBusOf('reactos'); // => 'sata'
 ```
 */
export function diskBusOf(osFamily: OsFamily,): DiskBus {
  return DISK_BUS_OF_FAMILY[osFamily];
}

/**
 The bus each family's disk is on.
 */
const DISK_BUS_OF_FAMILY: Readonly<Record<OsFamily, DiskBus>> = {
  linux: 'virtio',
  reactos: 'sata',
  windows: 'virtio',
};

/**
 How a guest's files move: through the guest agent for ReactOS, and for the
 others the virtiofs share when libvirt can serve it here.

 @param osFamily - the guest's family

 @param vmDir - the guest's folder, where a route that is chosen is noted

 @returns the route

 @example
 ```ts
 const route = await fileTransferRouteFor({ osFamily: 'reactos', vmDir });
 ```
 */
export async function fileTransferRouteFor({
  osFamily,
  vmDir,
}: {
  readonly osFamily: OsFamily;
  readonly vmDir: string;
},): Promise<FileTransferRoute> {
  if (osFamily === 'reactos')
    return 'guest-agent';
  return await chooseFileTransferRoute(vmDir,);
}
