# @monochromatic-dev/imitated-storage-core

Imitates slow and network storages inside a throwaway Linux guest,
so that a test can show how a program behaves when its files lie on a hard disk,
a memory card,
a network folder or a mounted cloud drive.
It also reads what `strace` and `ldd` print,
to say what the program did on such a storage.

It knows nothing of the program under test.
The desktop music player's bench is one user
(`package/music-player/desktop-e2e/src/imitated-storage`).

**It formats,
mounts,
slows the loopback and empties the page cache as root.**
Run its mounts only in a guest that is thrown away afterwards.

## What it imitates

### Block storages

A file is served by `block-server.ts` over the kernel's network block device with 4096-byte blocks,
so the file system and the page cache above it are the guest kernel's own.
The server waits as long as the imitated disk would take for each request before it answers.
For a disk head or a card it serves one request at a time,
and it tells a request in order from a jump,
which `dm-delay` cannot.

- `control`:
  the host's SSD,
  unslowed,
  through the same server,
  ext4.
  Compare every other storage with this one of the same run.
- `hard-disk`:
  an external drive with the library on exFAT with 4 MB clusters.
- `only-a-hard-disk`:
  the same drive with ext4 as the computer's only one.
- `sleeping-disk`:
  as `hard-disk`,
  plus a spin up for the first request after it stood idle.
- `usb-card`:
  a memory card with exFAT.
- `consumer-ssd`:
  a consumer SATA drive with ext4.

The program under test keeps its own files
(configuration,
cache,
state)
in the folder `home` of the mounted storage.
On a storage with exFAT that folder lies on the computer's drive,
because nobody has their home folder on exFAT,
and on the others it lies on the imitated disk.

### Network storages

A server on the guest's loopback,
a mount of it,
and a round trip added to the loopback by `tc netem`,
half of it in each direction.

- `nfs-wifi`:
  NFS 4.
- `smb-distant`:
  SMB 3.1.1.
- `cloud-off`,
  `cloud-writes`,
  `cloud-full`:
  `rclone mount` of a local WebDAV server with that `--vfs-cache-mode`,
  other [mount options](https://rclone.dev/commands/rclone_mount/) at their defaults,
  and `--tpslimit 10`.
  No account is used.

`hang` drops every packet of the loopback for the time asked,
which is a network folder that stops answering.

## How true to life each model is

A model is a few published figures,
not a measured drive.
Use it to find what a program does on a slow storage
(what blocks,
what is read twice,
what is forced to the disk),
and to compare two builds of the program in the same guest.
Do not quote its times as those of a real device.

### Where the figures come from

- `hard-disk`:
  average latency 4.17 ms and 268 MiB/s from the
  [Toshiba MG09 product manual](https://toshiba.semicon-storage.com/content/dam/toshiba-ss-v3/master/en/storage/product/data-center-enterprise/MG09_Product_Manual_rev.1.pdf).
  That manual states no seek time;
  8.5 ms read,
  9.5 ms write and 1 ms track to track are from the
  [Seagate BarraCuda data sheet](https://www.seagate.com/files/staticfiles/docs/pdf/ko-KR/datasheet/disc/barracuda-ds1737-1-1111kr.pdf).
  So the figures are of two different drives.
  A jump of up to 2 MiB counts as a track to track seek,
  which is an assumption.
- `sleeping-disk`:
  8 s of spin up after 20 s idle.
  Both are this package's assumptions;
  real drives wait minutes before they stop.
- `usb-card`:
  1500 random reads and 500 random writes a second and 10 MB/s,
  the floor of the
  [SD Association's class A1](https://www.sdcard.org/cms/wp-content/uploads/2020/11/SD_Association_Introduces_App_Performance_Class.pdf);
  a flush and every 32nd write stall 250 ms,
  the write timeout of the
  [SD physical layer specification](https://www.sdcard.org/downloads/pls/),
  which is the longest a card may take and not the usual time.
  The interval of 32 is an assumption.
- `consumer-ssd`:
  6.3 ms for a flush,
  from
  [Percona's fsync measurements](https://www.percona.com/blog/fsync-performance-storage-devices/);
  0.1 ms for a read or write is an assumption.
- `nfs-wifi`:
  a 12 ms round trip,
  the Wi-Fi median of
  [a London Metropolitan University measurement](https://repository.londonmet.ac.uk/11791/7/1-s2.0-S1389128626007346-main.pdf).
- `smb-distant` and the cloud storages:
  a 90 ms round trip,
  [Verizon's transatlantic bound](https://www98.verizon.com/business/terms/latency/).
  The pace of 10 requests a second is that of
  [rclone's Google Drive backend](https://rclone.dev/drive/).

## Use it in a test

The guest needs Node that runs TypeScript,
root,
systemd,
and for the storages these Ubuntu packages:
`nbd-client`,
`exfatprogs`,
`nfs-kernel-server`,
`nfs-common`,
`samba`,
`cifs-utils`,
`iproute2`,
`strace` for the traces,
and `rclone` for the cloud folders.
Load the modules `nbd`,
`exfat`,
`sch_netem` and `nfsd` before the first mount.
`package/music-player/desktop-e2e/src/imitated-storage/guest-setup.ts` is a whole setup script.

On the host,
make the guest with `mvm`,
put your sources into one folder,
add this package to it,
and push that folder.
The guest then needs no package manager:

```ts
// host.ts
import {
  mvm,
  placeInGuestFolder,
} from '@monochromatic-dev/imitated-storage-core/ts';

await placeInGuestFolder({ folder: stagedSources, },);
await mvm(['create', '--image', 'ubuntu', guest,],);
```

The staged folder needs a `package.json` with `"type": "module"` of its own.
This package imports only Node's own modules.

In the guest,
mount a storage,
run the program on it,
read the trace,
and take the storage away:

```ts
// guest.ts
import {
  forcedFiles,
  mountStorage,
  STORAGES,
  storageCalls,
} from '@monochromatic-dev/imitated-storage-core/ts';

const mounted = await mountStorage({
  storage: STORAGES['hard-disk']!,
  library: '/var/tmp/library',
  programs: { node: '/usr/bin/node', rclone: '/usr/bin/rclone', },
},);
mounted.dropCaches();
// Run the program on mounted.library, with its own files in mounted.home,
// under `strace -f -tt -T -y -Y -o /var/tmp/trace`.
const calls = storageCalls({ trace, roots: [mounted.library, mounted.home,], },);
console.log(forcedFiles(calls,),);
await mounted.unmount();
```

One storage can be mounted at a time:
the device `/dev/nbd0`,
the mount points `/mnt/d` and `/mnt/n` and the folders under `/var/tmp` are fixed.
While a block storage is mounted,
`BLOCK_COUNTS_FILE` holds the server's counts of reads,
writes and flushes.
Change the library in `mounted.elsewhere` to imitate somebody else changing a network folder.

## What it cannot imitate

- Waits shorter than a millisecond:
  Node's timers wait at least about one millisecond
  (measured with Node 26:
  a wait of 0.015 ms or of 0.67 ms both took 1.08 ms),
  so a request in order on the hard disk,
  a read of the card and a read or write of the consumer SSD take longer than their models say.
- A queue inside the drive:
  a disk or card serves requests in the order they arrive,
  and the consumer SSD serves any number at once.
- A drive's write cache:
  writes on the hard disk pay their seek.
- A forced write (FUA):
  the server says it takes them and charges them as ordinary writes.
- Wear,
  errors,
  bad sectors,
  a device that is pulled out,
  and power loss.
- A network's bandwidth,
  jitter and occasional loss:
  only the round trip and a complete silence.
  The added round trip is on the whole loopback of the guest.
- A real cloud service:
  its limits,
  errors and accounts.
- Any other system than Linux:
  macOS and Windows mount and cache differently.

The times depend on the host,
which is not slowed or held still.

## Checks

```sh
pants --no-pantsd export-codegen //package/imitated-storage/core:test.unit
pants --no-pantsd export-codegen //package/imitated-storage/core:lint
```

The unit tests read traces and `ldd` output and ask the disk models.
Mounting is tried only by a run in a guest,
such as `//package/music-player/desktop-e2e:run.imitated-storage`.
