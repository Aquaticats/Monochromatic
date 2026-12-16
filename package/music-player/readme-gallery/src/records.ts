/**
 The two capture records the commands write and the AVIF search reads, with the constants those commands share.

 @example
 ```ts
 import { AVIF_WORK_DIRECTORY, } from './records.ts';
 ```

 @packageDocumentation
 */

import type { Measurement, } from './avif-settings.ts';
import type {
  ListedAndroidImage,
  ListedImage,
} from './capture-list.ts';

/**
 Directory the AVIF candidate files are worked in, below the build root.
 */
export const AVIF_WORK_DIRECTORY = 'avif-work';

/**
 Number of characters of the commit the records name.
 */
export const SHORT_COMMIT_LENGTH = 12;

/**
 The record the desktop capture command writes and the AVIF command reads.
 */
export type CapturesRecord = {
  readonly commit: string;
  readonly host: string;
  readonly images: readonly ListedImage[];
};

/**
 The record the Android capture command writes and the AVIF command reads.
 */
export type AndroidCapturesRecord = {
  readonly commit: string;
  readonly host: string;
  readonly images: readonly ListedAndroidImage[];
};

/**
 The record the AVIF command writes: what every capture was measured with and what was kept.
 */
export type AvifRecord = {
  readonly images: readonly {
    readonly chosen: Measurement;
    readonly measurements: readonly Measurement[];
    readonly name: string;
  }[];
};
