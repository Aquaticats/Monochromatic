/**
 Reading Google Cloud's `compute images list` records into the stored-image
 facts the lifetime rules read, keeping no project id, link, identifier or
 address.

 Only mvm's own labels, the disk size and the architecture are read out of an
 image record; every other field Google Cloud prints is ignored.

 @module
 */

import type { StoredCloudImage, } from '../stored-cloud-images/index.ts';
import {
  isRecord,
  labelsOf,
  NO_NUMBER,
  numberOf,
} from './record-fields.ts';
import {
  CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE,
  CACHYOS_IMAGE_LABEL_VALUE,
} from './cachyos-image-labels.ts';
import {
  MVM_IMAGE_LABEL_KEY,
  STORED_IMAGE_BASE_LABEL,
  STORED_IMAGE_DIGEST_LABEL,
  STORED_IMAGE_MADE_AT_LABEL,
} from './stored-image-labels.ts';

//region Constants

/**
 Status Google Cloud reports for an image that finished building.
 */
const READY_IMAGE_STATUS = 'READY';

//endregion Constants

//region Records

/**
 Reads the image labels' made-at time in milliseconds, or `NaN` when the label
 is absent or not a number.

 @param labels - image labels read from the record

 @returns milliseconds since the Unix epoch, or `NaN`

 @example
 ```ts
 storedImageMadeAtMsOf({ 'mvm-image-made-at': '1767000000000' }); // 1767000000000
 ```
 */
function storedImageMadeAtMsOf(labels: Readonly<Record<string, string>>,): number {
  /**
   Label text, empty when absent.
   */
  const raw = labels[STORED_IMAGE_MADE_AT_LABEL] ?? '';
  if ((raw.length === 0)
    || (raw.split('',)
      .some(function notDigit(c,) { return (c < '0') || (c > '9'); },))) {
    return Number.NaN;
  }
  return Math.trunc(Number(raw,),);
}

/**
 What an image's `mvm` label says it holds.

 @param value - the label, or empty text

 @returns whether mvm made the image, and the system when it is not the Ubuntu dev-tools one

 @example
 ```ts
 mvmImageKindOf('cachyos-plain'); // { guestSystem: 'cachyos-plain', madeByMvm: true }
 ```
 */
function mvmImageKindOf(value: string,): Pick<StoredCloudImage, 'guestSystem' | 'madeByMvm'> {
  if (value === CACHYOS_IMAGE_LABEL_VALUE) {
    return {
      guestSystem: 'cachyos-plain',
      madeByMvm: true,
    };
  }
  if (value === CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE) {
    return {
      guestSystem: 'cachyos-devtools',
      madeByMvm: true,
    };
  }
  return { madeByMvm: value === 'true', };
}

/**
 Reads one Compute Engine image record into the stored-image facts the rules
 and the create use.

 @param value - one record parsed from the command's JSON

 @param what - operation named in the error

 @returns the stored image's facts

 @throws Error when the record is not an object or carries no name

 @example
 ```ts
 const image = storedImageOfRecord({ value: record, what: 'images list' });
 ```
 */
export function storedImageOfRecord({
  value,
  what,
}: {
  readonly value: unknown;
  readonly what: string;
},): StoredCloudImage {
  if (!isRecord(value,)) {
    throw new Error(`the gcloud command for ${what} answered a record that is not an object`,);
  }
  /**
   Name, status and labels as Compute Engine printed them.
   */
  const {
    name,
    status,
  } = value;
  if ((typeof name) !== 'string') {
    throw new Error(`the gcloud command for ${what} answered a record with no name`,);
  }
  /**
   Labels the image carries.
   */
  const labels = labelsOf(value.labels,);
  /**
   Disk size Google Cloud reports, or the sentinel when it printed none.
   */
  const diskSizeGb = numberOf(value.diskSizeGb,);
  /**
   Whether the image finished building.
   */
  const ready = ((typeof status) !== 'string')
    || (status.toUpperCase() === READY_IMAGE_STATUS);
  /**
   Base image family the image was baked from, empty text when its label is absent.
   */
  const base = labels[STORED_IMAGE_BASE_LABEL] ?? '';
  return {
    ...((typeof value.architecture) === 'string' ? { architecture: value.architecture, } : {}),
    ...((base === '') ? {} : { base, }),
    digest: labels[STORED_IMAGE_DIGEST_LABEL] ?? '',
    ...((diskSizeGb === NO_NUMBER) ? {} : { diskSizeGb, }),
    madeAtMs: ready
      ? storedImageMadeAtMsOf(labels,)
      : Number.NaN,
    ...mvmImageKindOf(labels[MVM_IMAGE_LABEL_KEY] ?? '',),
    name,
  };
}

//endregion Records
