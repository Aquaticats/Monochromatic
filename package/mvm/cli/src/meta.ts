import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  InvalidVmMetaError,
  UnreadableLegacyImageError,
  UnreadableVmMetaError,
} from './meta-errors.ts';
import {
  type FileTransferRoute,
  vmMetaRecord,
  type VmMeta,
} from './meta-record.ts';
import { isAbsentPathError, } from './path-exists.ts';
import {
  CUSTOM_GUEST_DEFAULTS,
  DEFAULT_IMAGE,
  type GuestConfig,
  resolveImage,
} from './registry.ts';
import type { ScreenMode, } from './screen-mode.ts';

export type {
  FileTransferRoute,
  VmMeta,
} from './meta-record.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Write

/**
 Writes VM metadata to `meta.json` in the VM directory.
 Also writes the legacy `image` text file for backwards compatibility.
 
 @param fileTransfer - How files move between host and guest; defaults to the virtiofs shared directory
 
 @param guest - Guest config for OS family, shell, and default user
 
 @param image - Registry image identifier

 @param memoryGiB - Memory the guest was given, in gibibytes, when the create asked for a size

 @param screen - whether the guest has a video card, recorded so `mvm screenshot` and a clone read it rather than guess it from the family

 @param vcpus - Virtual CPUs the guest was given, when the create asked for a size

 @param vmDir - VM directory to write metadata into
 
 @example
 ```ts
 await writeVmMeta({
 
   vmDir: '/home/user/.local/share/mvm/vms/dev-01',
 
   image: 'ubuntu',
 
   guest: IMAGES['ubuntu'],
 });
 ```
 */
export async function writeVmMeta({
  fileTransfer = 'virtiofs',
  guest,
  image,
  memoryGiB,
  screen,
  vmDir,
  vcpus,
}: {
  readonly fileTransfer?: FileTransferRoute;
  readonly guest: GuestConfig;
  readonly image: string;
  readonly memoryGiB?: number;
  readonly screen?: ScreenMode;
  readonly vmDir: string;
  readonly vcpus?: number;
},): Promise<void> {
  /**
   Logger scoped to this writer so legacy-file fallbacks log with context.
   */
  const rl = tagged({
    tag: writeVmMeta.name,
    l,
  },);
  /**
   Metadata record persisted to `meta.json`; captures the guest config snapshot at creation time.
   */
  const meta: VmMeta = {
    createdAt: new Date().toISOString(),
    defaultUser: guest.defaultUser,
    fileTransfer,
    image,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    osFamily: guest.osFamily,
    ...((screen === undefined) ? {} : { screen, }),
    shell: guest.shell,
    ...((vcpus === undefined) ? {} : { vcpus, }),
  };

  /**
   Path of the metadata file inside the VM directory; chosen once and reused in the debug log.
   */
  const metaPath = join(
    vmDir,
    'meta.json',
  );
  await writeFile(
    metaPath,
    JSON.stringify(
      meta,
      null,
      2,
    ),
  );
  rl.debug(`wrote VM metadata to ${metaPath}`,);

  // Legacy compatibility: also write the image text file
  await writeFile(
    join(
      vmDir,
      'image',
    ),
    image,
  );
}

//endregion Write

//region Read

/**
 Answer for a `meta.json` that is not there, so absence travels as a distinct
 symbol rather than a nullish union.
 */
const META_FILE_ABSENT: unique symbol = Symbol('no meta.json in the VM directory',);

/**
 Path of a VM's metadata file, named once so every message and probe agrees.
 
 @param vmDir - Absolute path to the VM directory
 
 @returns Absolute path of `meta.json`
 
 @example
 ```ts
 vmMetaPath('/home/user/.local/share/mvm/vms/dev-01'); // '.../dev-01/meta.json'
 ```
 */
function vmMetaPath(vmDir: string,): string {
  return join(
    vmDir,
    'meta.json',
  );
}

/**
 Reads the VM's `meta.json`, answering absence only for a file that is not there.
 
 @param metaPath - Absolute path of the metadata file
 
 @returns The file's text, or {@link META_FILE_ABSENT} when no file stands there
 
 @throws {@link UnreadableVmMetaError} When the file is there and cannot be read
 */
async function readMetaFile(
  metaPath: string,
): Promise<string | typeof META_FILE_ABSENT> {
  try {
    return await readFile(
      metaPath,
      'utf8',
    );
  }
  catch (error) {
    if (isAbsentPathError(error,))
      return META_FILE_ABSENT;
    throw new UnreadableVmMetaError({
      cause: error,
      metaPath,
    },);
  }
}

/**
 Parses the text of a VM's `meta.json`, refusing text that is not JSON.
 
 @param content - text read from the metadata file
 
 @param metaPath - Absolute path of the metadata file, named in the refusal
 
 @returns The value the text parses to, which the caller still has to check
 
 @throws {@link InvalidVmMetaError} When the text is not JSON
 */
function parseJsonText({
  content,
  metaPath,
}: {
  readonly content: string;
  readonly metaPath: string;
},): unknown {
  try {
    return JSON.parse(content,);
  }
  catch (error) {
    throw new InvalidVmMetaError({
      cause: error,
      metaPath,
      problem: `its text is not JSON (${caughtValueText(error,)})`,
    },);
  }
}

/**
 Reads VM metadata from `meta.json` in the VM directory.
 Falls back to the legacy `image` text file and derives metadata
 from the registry for VMs created before meta.json was introduced.
 Only an absent `meta.json` falls back: a file that is there but cannot be read
 or parsed stops the caller with the file named, because the guest it records
 cannot be recovered from anywhere else.
 
 @param vmDir - Absolute path to the VM directory
 
 @returns Resolved VM metadata
 
 @throws {@link UnreadableVmMetaError} When `meta.json` exists and cannot be read
 
 @throws {@link InvalidVmMetaError} When `meta.json` exists and does not hold usable metadata
 
 @example
 ```ts
 const meta = await readVmMeta('/home/user/.local/share/mvm/vms/dev-01');
 if (meta.osFamily === 'windows') {
 
   // use PowerShell for exec
 }
 ```
 */
export async function readVmMeta(vmDir: string,): Promise<VmMeta> {
  /**
   Logger scoped to this reader so legacy-fallback messages are namespaced.
   */
  const rl = tagged({
    tag: readVmMeta.name,
    l,
  },);
  /**
   Absolute path of the metadata file, named in every failure this reader raises.
   */
  const metaPath = vmMetaPath(vmDir,);
  /**
   Text of `meta.json`, or {@link META_FILE_ABSENT} when the file is not there.
   */
  const metaText = await readMetaFile(metaPath,);
  if ((typeof metaText) === 'string') {
    /**
     Metadata the file holds, refused here when the text is not usable metadata.
     */
    const meta = vmMetaRecord({
      metaPath,
      parsed: parseJsonText({
        content: metaText,
        metaPath,
      },),
    },);
    rl.debug(`read VM metadata from ${metaPath}`,);
    return meta;
  }
  rl.debug(`${metaPath} is not there, falling back to legacy image file`,);

  // Fall back to legacy image text file
  /**
   Absolute path of the legacy image file, named in the failure it can raise.
   */
  const legacyImagePath = join(
    vmDir,
    'image',
  );
  /**
   Image identifier resolved from the legacy `image` text file, or {@link DEFAULT_IMAGE} when missing.
   */
  const image = await (async function readLegacyImage(): Promise<string> {
    try {
      /**
       Raw legacy file contents; trimmed because old writers added a trailing newline.
       */
      const legacyContent = await readFile(
        legacyImagePath,
        'utf8',
      );
      return legacyContent.trim();
    }
    catch (error) {
      if (!isAbsentPathError(error,)) {
        throw new UnreadableLegacyImageError({
          cause: error,
          legacyImagePath,
        },);
      }

      rl.debug(`${legacyImagePath} is not there, assuming ${DEFAULT_IMAGE}`,);
      return DEFAULT_IMAGE;
    }
  })();

  /**
   Image record resolved from the legacy identifier; registry or custom.
   */
  const resolved = await resolveImage(image,);
  /**
   Guest config used to fill the synthetic {@link VmMeta}; defaults for custom images.
   */
  const guest = resolved.kind
    === 'registry'
    ? resolved.spec
    : CUSTOM_GUEST_DEFAULTS;

  return {
    createdAt: '',
    defaultUser: guest.defaultUser,
    image,
    osFamily: guest.osFamily,
    shell: guest.shell,
  };
}

//endregion Read
