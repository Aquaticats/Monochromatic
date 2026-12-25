/**
 What one request costs on each imitated disk. The guest's block server asks this for every request it serves.

 Every figure names where it comes from; `README.md` of this package links the sources.

 @packageDocumentation
 */

/**
 One block request as the server sees it.
 */
export type BlockRequest = {
  readonly kind: 'flush' | 'read' | 'write';
  readonly offset: number;
  readonly length: number;
};

/**
 What the disk remembers between requests.
 */
export type DiskState = {
  /**
   Byte after the last one transferred, where the head stands.
   */
  head: number;
  /**
   When the last request ended, in milliseconds.
   */
  lastEndMs: number;
  /**
   Writes since the last stall of a card.
   */
  writes: number;
};

/**
 One imitated disk.
 */
export type DiskModel = {
  /**
   How many requests are served at once; a head or a card serves one.
   */
  readonly queueDepth: number;
  /**
   TEMPORARY: serves the waiting request the head reaches first, as native command queuing does.
   */
  readonly sorts?: true;
  readonly cost: (
    request: BlockRequest,
    state: DiskState,
    nowMs: number,
  ) => number;
};

/**
 Bytes in a mebibyte.
 */
const MIB = 1_048_576;

/**
 Milliseconds in a second.
 */
const MS_PER_SECOND = 1_000;

/**
 Toshiba MG09's maximum sustained transfer, in mebibytes a second.
 */
const HDD_MIB_PER_SECOND = 268;

/**
 Toshiba MG09 product manual: maximum sustained transfer 268 MiB/s, average latency 4.17 ms at 7200 rpm.
 */
const HDD_BYTES_PER_MS = (HDD_MIB_PER_SECOND * MIB) / MS_PER_SECOND;

/**
 Half a turn at 7200 rpm.
 */
const HDD_LATENCY_MS = 4.17;

/**
 Seagate BarraCuda data sheet ds1737; the MG09 manual states no seek time.
 */
const HDD_READ_SEEK_MS = 8.5;

/**
 Same sheet.
 */
const HDD_WRITE_SEEK_MS = 9.5;

/**
 Same sheet: seek to the next track.
 */
const HDD_TRACK_SEEK_MS = 1;

/**
 A jump this short is taken as a seek to a neighbouring track.
 */
const HDD_NEAR_BYTES = 2 * MIB;

/**
 Idle time after which the sleeping disk has stopped. Real drives wait minutes; shortened so a run can show it.
 */
export const SLEEP_AFTER_MS = 20_000;

/**
 Time a stopped disk takes to turn again: an assumption of this package, not a data-sheet figure.
 */
export const SPIN_UP_MS = 8_000;

/**
 SD Association class A1: random reads a second.
 */
const CARD_READS_PER_SECOND = 1_500;

/**
 SD Association class A1: random writes a second.
 */
const CARD_WRITES_PER_SECOND = 500;

/**
 SD Association class A1: time of one random read.
 */
const CARD_READ_MS = MS_PER_SECOND / CARD_READS_PER_SECOND;

/**
 SD Association class A1: 500 random writes a second.
 */
const CARD_WRITE_MS = MS_PER_SECOND / CARD_WRITES_PER_SECOND;

/**
 SD Association class A1: 10 MB/s sustained.
 */
const CARD_BYTES_PER_MS = 10_000;

/**
 SD physical layer specification: a card may stay busy writing for up to 250 ms.
 */
const CARD_STALL_MS = 250;

/**
 How many writes pass between two stalls: an assumption of this package.
 */
const CARD_WRITES_PER_STALL = 32;

/**
 Percona's measurement of a consumer SATA SSD (Samsung MZ7LN512): 6.3 ms for each fsync.
 */
const CONSUMER_FLUSH_MS = 6.3;

/**
 Read and write latency of a consumer SSD: an assumption of this package.
 */
const CONSUMER_ACCESS_MS = 0.1;

/**
 Queue depth of a solid state disk.
 */
const SSD_QUEUE_DEPTH = 32;

/**
 Cost on a hard disk: a jump pays a seek and half a turn, the next request in order only its transfer.

 @param request - request to serve
 
 @param state - where the head stands
 
 @returns milliseconds

 @example
 ```ts
 hardDiskCost({ request: { kind: 'read', offset: 0, length: 4096, }, state: { head: 0, lastEndMs: 0, writes: 0, }, },);
 ```
 */
function hardDiskCost(
  {
    request,
    state,
  }: {
    readonly request: BlockRequest;
    readonly state: Readonly<DiskState>
  },
): number {
  if (request.kind === 'flush')
    return HDD_LATENCY_MS * 2;
  /**
   Time the bytes take under the head.
   */
  const transfer = request.length / HDD_BYTES_PER_MS;
  if (request.offset === state.head)
    return transfer;
  if (Math.abs(request.offset - state.head,) <= HDD_NEAR_BYTES)
    return HDD_TRACK_SEEK_MS + HDD_LATENCY_MS
      + transfer;
  return (request.kind === 'read' ? HDD_READ_SEEK_MS : HDD_WRITE_SEEK_MS) + HDD_LATENCY_MS
    + transfer;
}

/**
 TEMPORARY: one turn at 7200 rpm, in milliseconds.
 */
const TURN_MS = 8.333;

/**
 TEMPORARY: a hard disk whose cost grows with the distance and that waits for the sector to come round.
 Track to track 1 ms, a random jump over the whole device 8.5 ms on average (square root of the distance).

 @param request - request to serve
 @param state - where the head stands
 @param nowMs - time now
 @returns milliseconds
 */
function turningDiskCost(request: BlockRequest, state: Readonly<DiskState>, nowMs: number,): number {
  if (request.kind === 'flush')
    return HDD_LATENCY_MS * 2;
  const transfer = request.length / HDD_BYTES_PER_MS;
  if (request.offset === state.head)
    return transfer;
  const seek = HDD_TRACK_SEEK_MS + 14 * Math.sqrt(Math.abs(request.offset - state.head,) / (16 * 1024 * MIB),);
  const track = HDD_BYTES_PER_MS * TURN_MS;
  const sector = (request.offset % track) / track;
  const under = ((nowMs + seek) % TURN_MS) / TURN_MS;
  return seek + ((sector - under + 1) % 1) * TURN_MS + transfer;
}

/**
 The imitated disks by name.
 */
export const DISK_MODELS: Readonly<Record<'queued-hard-disk' | 'card' | 'consumer-ssd' | 'hard-disk' | 'sleeping-disk' | 'unslowed', DiskModel>> = {
  unslowed: {
    queueDepth: SSD_QUEUE_DEPTH,
    cost: function none(): number {
      return 0;
    },
  },
  'consumer-ssd': {
    queueDepth: SSD_QUEUE_DEPTH,
    cost: function consumerSsd(request,): number {
      return request.kind === 'flush' ? CONSUMER_FLUSH_MS : CONSUMER_ACCESS_MS;
    },
  },
  'hard-disk': {
    queueDepth: 1,
    cost: function hardDisk(
      request,
      state: Readonly<DiskState>,
    ): number {
      return hardDiskCost({
        request,
        state,
      },);
    },
  },
  'queued-hard-disk': {
    queueDepth: 32,
    sorts: true,
    cost: turningDiskCost,
  },
  'sleeping-disk': {
    queueDepth: 1,
    cost: function sleepingDisk(
      request,
      state: Readonly<DiskState>,
      nowMs,
    ): number {
      /**
       Whether the platters had stopped.
       */
      const asleep = (nowMs - state.lastEndMs) > SLEEP_AFTER_MS;
      return hardDiskCost({
        request,
        state,
      },) + (asleep ? SPIN_UP_MS : 0);
    },
  },
  card: {
    queueDepth: 1,
    cost: function card(
      request,
      state,
    ): number {
      if (request.kind === 'flush')
        return CARD_STALL_MS;
      /**
       Time the bytes take on the card's bus.
       */
      const transfer = request.length / CARD_BYTES_PER_MS;
      if (request.kind === 'read')
        return CARD_READ_MS + transfer;
      state.writes += 1;
      return CARD_WRITE_MS + transfer
        + ((state.writes % CARD_WRITES_PER_STALL) === 0 ? CARD_STALL_MS : 0);
    },
  },
};
