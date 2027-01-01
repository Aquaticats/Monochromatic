/**
 Whether a guest is working, read from outside it: the bytes libvirt says it has
 written to its disks. A guest that writes fewer than
 {@link GUEST_PROGRESS_BYTES} in {@link GUEST_STALL_MS} is hanging. The waits for
 a Linux bake's setup and for a guest's shutdown share this rule.

 @module
 */

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import { virsh, } from './virsh.ts';

//region Limits

/**
 Minutes of {@link GUEST_STALL_MS}.
 */
const STALL_MINUTES = 20;

/**
 Mebibytes of {@link GUEST_PROGRESS_BYTES}.
 */
const PROGRESS_MEBIBYTES = 16;

/**
 Bytes in one kibibyte, and kibibytes in one mebibyte.
 */
const BYTES_PER_KIBIBYTE = 1_024;

/**
 Longest a guest may go without writing {@link GUEST_PROGRESS_BYTES} before it
 counts as hanging. Twenty minutes: measured on 2026-12-23 on this computer, idle
 guests booted from the Ubuntu and Fedora templates wrote 1.1 MiB and 3.8 MiB in
 eight minutes, so an idle guest writes about 10 MiB in this window, less than the
 bytes that count as progress.
 */
export const GUEST_STALL_MS: number = STALL_MINUTES * MS_PER_MINUTE;

/**
 Bytes a guest must write within {@link GUEST_STALL_MS} to count as working:
 16 MiB, above what the measured idle guests write in that time. A download
 slower than this asks for, about 14 KB each second for twenty minutes on end
 with nothing else written, is read as a hang.
 */
export const GUEST_PROGRESS_BYTES: number = PROGRESS_MEBIBYTES
  * BYTES_PER_KIBIBYTE
  * BYTES_PER_KIBIBYTE;

//endregion Limits

//region Judging

/**
 The last look that showed the guest working: when it was, and the bytes
 written by then.
 */
export type GuestDiskProgress = {
  readonly at: number;
  readonly bytes: number;
};

/**
 Sentinel for a guest that has written too little for too long.
 */
export const GUEST_HANGING: unique symbol = Symbol('a virtual machine wrote almost nothing for the whole stall window, so it hangs',);

/**
 Judges one look at what the guest has written. Enough bytes since the last
 sign of work are a new sign of work, from which the stall window starts again.

 @param bytes - bytes written by now

 @param limits - what counts as working, and how long may pass without it

 @param now - time of this look, in epoch milliseconds

 @param progress - the last look that showed the guest working

 @returns the last sign of work after this look, or {@link GUEST_HANGING}

 @example
 ```ts
 guestDiskProgressAfter({ bytes: 0, limits: { progressBytes: GUEST_PROGRESS_BYTES, stallMs: GUEST_STALL_MS }, now: 0, progress: { at: 0, bytes: 0 } });
 ```
 */
export function guestDiskProgressAfter({
  bytes,
  limits,
  now,
  progress,
}: {
  readonly bytes: number;
  readonly limits: {
    readonly progressBytes: number;
    readonly stallMs: number;
  };
  readonly now: number;
  readonly progress: GuestDiskProgress;
},): GuestDiskProgress | typeof GUEST_HANGING {
  if ((bytes - progress.bytes) >= limits.progressBytes) {
    return {
      at: now,
      bytes,
    };
  }
  return ((now - progress.at) >= limits.stallMs) ? GUEST_HANGING : progress;
}

//endregion Judging

/**
 Bytes the machine has written to all its disks since it started, as
 `virsh domstats --block` prints them: lines such as `  block.0.wr.bytes=4096`.

 @param domain - prefixed libvirt domain name

 @returns the sum over every disk

 @example
 ```ts
 const bytes = await guestWrittenBytes('mvm-dev');
 ```
 */
export async function guestWrittenBytes(domain: string,): Promise<number> {
  /**
   What libvirt printed.
   */
  const stats = await virsh({ args: [
    'domstats',
    '--block',
    domain,
  ], },);
  /**
   One statistic a line.
   */
  const lines = stats.split('\n',);
  return lines.reduce(
    function addWrittenBytes(
      total,
      line,
    ) {
      /**
       Name and value of one statistic.
       */
      const [name = '', value = '',] = line.trim()
        .split('=',);
      return (name.startsWith('block.',) && name.endsWith('.wr.bytes',))
        ? total + Number(value,)
        : total;
    },
    0,
  );
}
