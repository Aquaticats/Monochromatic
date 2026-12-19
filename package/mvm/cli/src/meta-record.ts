/**
 The metadata record a VM's `meta.json` holds and the reader that refuses a
 record it cannot use: the fields every reader depends on, and the check that a
 parsed value carries each one as the shape its type says.

 `meta.ts` writes and reads this record.

 @module
 */

import { InvalidVmMetaError, } from './meta-errors.ts';
import type { OsFamily, } from './registry.ts';
import type { ScreenMode, } from './screen-mode.ts';

//region VM metadata type

/**
 Persistent metadata stored alongside each VM in `meta.json`.
 Captures guest OS properties needed by exec and clone without
 re-resolving through the image registry.
 
 @example
 ```ts
 const meta: VmMeta = await readVmMeta('/home/user/.local/share/mvm/vms/dev-01');
 meta.osFamily; // => 'linux'
 ```
 */
export type VmMeta = {
  /**
   Registry image identifier (e.g. `ubuntu`, `windows`, or custom name).
   */
  image: string;
  /**
   OS family discriminant for exec shell and domain XML dispatch.
   */
  osFamily: OsFamily;
  /**
   Shell executable path or name for guest-exec commands.
   */
  shell: string;
  /**
   Default login user for this guest OS.
   */
  defaultUser: string;
  /**
   ISO 8601 timestamp of VM creation.
   */
  createdAt: string;
  /**
   Memory the guest was given, in gibibytes. Absent in metadata written before
   mvm recorded the size, which is why software reading this record must treat
   it as unknown rather than as a default.
   */
  memoryGiB?: number;
  /**
   Virtual CPUs the guest was given. Absent in metadata written before mvm
   recorded the size.
   */
  vcpus?: number;
  /**
   How files move between host and guest: the virtiofs shared directory, or the
   guest agent for a VM defined without the share. Absent in metadata written
   before the guest agent route existed, which means the shared directory.
   */
  fileTransfer?: FileTransferRoute;
  /**
   Whether the guest was given a video card that `mvm screenshot` reads. Absent
   in metadata written before mvm recorded it, which means the screen every guest
   of that family had then (`defaultScreenOf` in `screen-mode.ts`).
   */
  screen?: ScreenMode;
};

/**
 Channel a VM's files travel through.

 @example
 ```ts
 const route: FileTransferRoute = 'guest-agent';
 ```
 */
export type FileTransferRoute = 'guest-agent' | 'virtiofs';

//endregion VM metadata type

//region Record validation

/**
 Reads a field a metadata record must carry as non-empty text.

 The record is rebuilt by its caller from the values this returns, so a wrong
 shape cannot reach exec or file transfer as metadata whose fields are
 `undefined`.

 @param field - field name, named in the refusal

 @param metaPath - metadata file, named in the refusal

 @param parsed - parsed record

 @returns the field's text

 @throws {@link InvalidVmMetaError} when the field is missing, not text, or empty

 @example
 ```ts
 requiredText({ field: 'image', metaPath: '/vm/meta.json', parsed: { image: 'ubuntu' } }); // 'ubuntu'
 ```
 */
function requiredText({
  field,
  metaPath,
  parsed,
}: {
  readonly field: string;
  readonly metaPath: string;
  readonly parsed: object;
},): string {
  /**
   Value the record carries under this field, usable only when it is non-empty text.
   */
  const value: unknown = (field in parsed)
    ? Reflect.get(
      parsed,
      field,
    )
    : undefined;
  if (((typeof value) !== 'string') || (value === '')) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `the field \`${field}\` is missing, not text, or empty`,
    },);
  }
  return value;
}

/**
 Reads a field a metadata record may carry as a whole number of at least one.

 A record written before mvm recorded a guest's size has no such field, which is
 what absence means here; a field that is present but is not a whole number of at
 least one is a broken record, not an absent size.

 @param field - field name, named in the refusal

 @param metaPath - metadata file, named in the refusal

 @param parsed - parsed record

 @returns the field's number in a list of one, or an empty list when the record does not carry it

 @throws {@link InvalidVmMetaError} when the field is present but not a whole number of at least one

 @example
 ```ts
 optionalWholeNumber({ field: 'vcpus', metaPath: '/vm/meta.json', parsed: { vcpus: 4 } }); // 4
 ```
 */
function optionalWholeNumber({
  field,
  metaPath,
  parsed,
}: {
  readonly field: string;
  readonly metaPath: string;
  readonly parsed: object;
},): readonly number[] {
  /**
   Value the record carries under this field, if any.
   */
  const value: unknown = (field in parsed)
    ? Reflect.get(
      parsed,
      field,
    )
    : undefined;
  if (value === undefined) {
    return [];
  }
  if (((typeof value) !== 'number') || (!Number.isInteger(value,))
    || (value < 1)) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `the field \`${field}\` is ${JSON.stringify(value,)}, not a whole number of at least one`,
    },);
  }
  return [value,];
}

/**
 Reads a metadata record into the fields its callers use.

 @param metaPath - metadata file, named in any refusal

 @param parsed - value `JSON.parse` produced from `meta.json`

 @returns the metadata the record holds

 @throws {@link InvalidVmMetaError} when the value is not a metadata record

 @example
 ```ts
 vmMetaRecord({ metaPath: '/vm/meta.json', parsed: JSON.parse('{}') });
 // throws: the field `createdAt` is missing, not text, or empty
 ```
 */
export function vmMetaRecord({
  metaPath,
  parsed,
}: {
  readonly metaPath: string;
  readonly parsed: unknown;
},): VmMeta {
  if (((typeof parsed) !== 'object') || (parsed === null)) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `it holds ${typeof parsed}, not a JSON object`,
    },);
  }

  /**
   Creation timestamp the record carries; reported back to callers only.
   */
  const createdAt = requiredText({
    field: 'createdAt',
    metaPath,
    parsed,
  },);
  /**
   Login user the record carries; decides which account a guest command runs as.
   */
  const defaultUser = requiredText({
    field: 'defaultUser',
    metaPath,
    parsed,
  },);
  /**
   Image identifier the record carries; named when a VM is listed or cloned.
   */
  const image = requiredText({
    field: 'image',
    metaPath,
    parsed,
  },);
  /**
   Shell the record carries; decides the interpreter a guest command runs under.
   */
  const shell = requiredText({
    field: 'shell',
    metaPath,
    parsed,
  },);
  /**
   OS family the record carries, which dispatches exec and domain XML.
   */
  const osFamily = requiredText({
    field: 'osFamily',
    metaPath,
    parsed,
  },);
  if ((osFamily !== 'linux') && (osFamily !== 'reactos')
    && (osFamily !== 'windows')) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `the field \`osFamily\` is ${osFamily} rather than linux, reactos or windows`,
    },);
  }

  /**
   Screen setting the record carries, absent in metadata written before mvm
   recorded one.
   */
  const screen: unknown = ('screen' in parsed)
    ? Reflect.get(
      parsed,
      'screen',
    )
    : undefined;
  if (!((screen === undefined) || (screen === 'on')
    || (screen === 'off'))) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `the field \`screen\` is ${JSON.stringify(screen,)} rather than on or off`,
    },);
  }

  /**
   File-transfer route the record carries, absent in metadata written before
   the guest agent route existed, which means the shared directory.
   */
  const fileTransfer: unknown = ('fileTransfer' in parsed)
    ? Reflect.get(
      parsed,
      'fileTransfer',
    )
    : undefined;
  if (
    !((fileTransfer === undefined)
      || (fileTransfer === 'guest-agent')
      || (fileTransfer === 'virtiofs'))
  ) {
    throw new InvalidVmMetaError({
      metaPath,
      problem: `the field \`fileTransfer\` is ${JSON.stringify(fileTransfer,)} `
        + 'rather than guest-agent or virtiofs',
    },);
  }

  /**
   Memory the record carries, absent in metadata written before mvm recorded a
   guest's size.
   */
  const [memoryGiB,] = optionalWholeNumber({
    field: 'memoryGiB',
    metaPath,
    parsed,
  },);
  /**
   Virtual CPUs the record carries, absent in metadata written before mvm
   recorded a guest's size.
   */
  const [vcpus,] = optionalWholeNumber({
    field: 'vcpus',
    metaPath,
    parsed,
  },);

  return {
    createdAt,
    defaultUser,
    ...(fileTransfer === undefined ? {} : { fileTransfer, }),
    image,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    osFamily,
    ...((screen === undefined) ? {} : { screen, }),
    shell,
    ...((vcpus === undefined) ? {} : { vcpus, }),
  };
}

//endregion Record validation
