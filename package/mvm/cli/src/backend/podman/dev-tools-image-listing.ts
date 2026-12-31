/**
 Listing one system's locally built dev-tools Podman images out of a `podman
 images --format json` answer.

 @module
 */

import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';

import type { DevToolsSystem, } from '../../dev-tools-recipe-systems.ts';
import { isRecord, } from '../plain-record.ts';
import { podmanDevToolsImageNameOf, } from './dev-tools-image.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

//region Constants

/**
 Milliseconds one `podman images` or `podman ps` listing may take.
 */
export const LIST_TIMEOUT_MS = 60_000;

//endregion Constants

//region Listing

/**
 One local dev-tools image Podman lists.
 */
export type PodmanDevToolsImageEntry = {
  /**
   Seconds since the epoch the image was created, or zero when the row has none.
   */
  readonly created: number;
  /**
   Full repository:tag reference.
   */
  readonly reference: string;
};

/**
 Reads one listed image's creation time.

 @param image - image entry to read

 @returns seconds since the epoch it was created
 */
function imageCreatedAt(image: PodmanDevToolsImageEntry,): number {
  return image.created;
}

/**
 Reads one listed image's reference.

 @param image - image entry to read

 @returns its full repository:tag reference
 */
function imageReference(image: PodmanDevToolsImageEntry,): string {
  return image.reference;
}

/**
 Reads one system's dev-tools image references out of a `podman images --format
 json` answer, newest first.

 @param stdout - JSON text Podman printed

 @param system - system whose image name the rows must carry, Ubuntu when omitted

 @returns dev-tools image rows, newest first

 @example
 ```ts
 podmanDevToolsImagesOf({ stdout: '[{"RepoTags":["localhost/mvm-dev-tools:abc"],"Created":10}]' });
 ```
 */
export function podmanDevToolsImagesOf({
  stdout,
  system = 'ubuntu',
}: {
  readonly stdout: string;
  readonly system?: DevToolsSystem;
},): readonly PodmanDevToolsImageEntry[] {
  /**
   Image name prefix selected rows carry before their digest tag.
   */
  const imageName = podmanDevToolsImageNameOf(system,);
  /**
   Trimmed answer text.
   */
  const text = stdout.trim();
  if (text === '')
    return [];
  /**
   Parsed JSON value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!Array.isArray(parsed,))
    return [];
  /**
   Rows collected from the listing.
   */
  const rows = new Map<string, PodmanDevToolsImageEntry>();
  for (const row of parsed) {
    if (!isRecord(row,))
      continue;
    /**
     Tags a row carries under either field Podman versions use.
     */
    const collected = row.RepoTags ?? row.Names;
    if (!Array.isArray(collected,))
      continue;
    /**
     Creation time of the row as a number of seconds.
     */
    const rawCreated = row.Created;
    /**
     Creation time converted to a number, zero when the row has none.
     */
    const created = ((typeof rawCreated) === 'number')
      ? rawCreated
      : (((typeof rawCreated) === 'string') ? (Number(rawCreated) || 0) : 0);
    for (const tag of collected) {
      if (((typeof tag) === 'string')
        && tag.startsWith(`${imageName}:`,)
        && (!rows.has(tag,)))
        rows.set(
          tag,
          {
            created,
            reference: tag,
          },
        );
    }
  }
  return [...rows.values()].toSorted(compareBy<PodmanDevToolsImageEntry>({
    keys: [
      {
        select: imageCreatedAt,
        direction: 'descending',
      },
      {
        select: imageReference,
        direction: 'descending',
        strings: 'locale',
      },
    ],
    label: 'newestFirst',
  },),);
}

/**
 Lists one system's local dev-tools images Podman holds.

 @param system - system whose images to list, Ubuntu when omitted

 @returns dev-tools image rows, newest first

 @throws Error when `podman images` fails or prints unreadable JSON

 @example
 ```ts
 const images = await listPodmanDevToolsImages('cachyos');
 ```
 */
export async function listPodmanDevToolsImages(
  system: DevToolsSystem = 'ubuntu',
): Promise<readonly PodmanDevToolsImageEntry[]> {
  /**
   What `podman images` answered.
   */
  const answer = await runPodman({
    args: [
      'images',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    throw new Error(
      `podman images failed with status ${String(answer.status ?? 'none',)}: ${
        podmanOutputExcerpt(answer,)
      }`,
    );
  }
  return podmanDevToolsImagesOf({
    stdout: answer.stdout,
    system,
  },);
}

//endregion Listing
