/**
 Notes explaining why a container job's named image or location left Beam's
 container sandbox out, and which flag to drop to bring it back.

 @module
 */

import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Notes

/**
 Names each flag on a container request that excludes Beam's container sandbox,
 because its CLI takes no image reference and no location.

 @param args - container create arguments

 @returns one note per excluding flag, in flag order

 @example
 ```ts
 const notes = beamContainerExclusionNotes({ name: 'dev-01', image: 'alpine' });
 ```
 */
export function beamContainerExclusionNotes(
  args: VirtualCreateRequest,
): readonly string[] {
  /**
   Notes collected for the flags this request names.
   */
  const notes: string[] = [];
  /**
   Whether the request names an image other than the default.
   */
  const hasImage = ((args.image ?? '') !== '')
    && (args.image !== 'default');
  if (hasImage) {
    notes.push(
      'Beam was left out because the call names an image: Beam\'s container sandbox cannot start from a named image, and leaving --image out brings Beam back',
    );
  }
  if ((args.location ?? '') !== '') {
    notes.push(
      'Beam was left out because the call names a location: Beam\'s container sandbox cannot start in a named location, and leaving --location out brings Beam back',
    );
  }
  return notes;
}

//endregion Notes
