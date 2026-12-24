/**
 The imitated storages by name, and what about each is imitated.

 @packageDocumentation
 */

/**
 A storage on the block server: which disk, which file system.
 */
export type BlockStorage = {
  readonly family: 'block';
  readonly model: string;
  readonly mkfs: readonly [
    string,
    ...string[]
  ];
};

/**
 A network folder on the loopback: the round trip netem adds, and the protocol.
 */
export type NetworkStorage = {
  readonly family: 'network';
  readonly protocol: 'nfs' | 'smb' | 'rclone-off' | 'rclone-writes' | 'rclone-full';
  readonly roundTripMs: number;
};

/**
 One imitated storage.
 */
export type Storage = BlockStorage | NetworkStorage;

/**
 Round trip over home Wi-Fi: median 11.97 ms (London Metropolitan University measurement).
 */
const WIFI_ROUND_TRIP_MS = 12;

/**
 Round trip to a distant server: Verizon's transatlantic bound of 90 ms.
 */
const DISTANT_ROUND_TRIP_MS = 90;

/**
 Bytes in a kibibyte.
 */
const KIB = 1_024;

/**
 Size of each block device in gibibytes.
 */
const DEVICE_GIB = 16;

/**
 Size of each block device.
 */
export const DEVICE_BYTES: number = DEVICE_GIB * KIB
  * KIB
  * KIB;

/**
 File system of a large drive as the owner names it: exFAT with 4 MB clusters.
 */
const BIG_EXFAT: readonly [
  string,
  ...string[]
] = [
  'mkfs.exfat',
  '-c',
  '4M',
];

/**
 Every storage a run knows, the control first.
 */
export const STORAGES: Readonly<Record<string, Storage>> = {
  control: {
    family: 'block',
    model: 'unslowed',
    mkfs: [
      'mkfs.ext4',
      '-q',
      '-F',
    ],
  },
  'hard-disk': {
    family: 'block',
    model: 'hard-disk',
    mkfs: BIG_EXFAT,
  },
  'only-a-hard-disk': {
    family: 'block',
    model: 'hard-disk',
    mkfs: [
      'mkfs.ext4',
      '-q',
      '-F',
    ],
  },
  'cloud-off': {
    family: 'network',
    protocol: 'rclone-off',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'cloud-writes': {
    family: 'network',
    protocol: 'rclone-writes',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'cloud-full': {
    family: 'network',
    protocol: 'rclone-full',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'nfs-wifi': {
    family: 'network',
    protocol: 'nfs',
    roundTripMs: WIFI_ROUND_TRIP_MS,
  },
  'smb-distant': {
    family: 'network',
    protocol: 'smb',
    roundTripMs: DISTANT_ROUND_TRIP_MS,
  },
  'usb-card': {
    family: 'block',
    model: 'card',
    mkfs: ['mkfs.exfat',],
  },
  'sleeping-disk': {
    family: 'block',
    model: 'sleeping-disk',
    mkfs: BIG_EXFAT,
  },
  'consumer-ssd': {
    family: 'block',
    model: 'consumer-ssd',
    mkfs: [
      'mkfs.ext4',
      '-q',
      '-F',
    ],
  },
};
