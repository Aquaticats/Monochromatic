/**
 The note explaining why a container job's named location left Beam's container
 sandbox out, and which flag to drop to bring it back.

 A named image is the backend's own answer (`image-exclusions.ts`).

 @module
 */

import type { VirtualCreateRequest, } from './create-attempt.ts';

//region Notes

/**
 Names a location on a container request, which Beam's container CLI does not
 take.

 @param args - container create arguments

 @returns the note, or nothing when no location was named

 @example
 ```ts
 const notes = beamContainerLocationNotes({ name: 'dev-01', location: 'us-central1' });
 ```
 */
export function beamContainerLocationNotes(
  args: VirtualCreateRequest,
): readonly string[] {
  if ((args.location ?? '') === '')
    return [];
  return [
    'Beam was left out because the call names a location: Beam\'s container sandbox cannot start in a named location, and leaving --location out brings Beam back',
  ];
}

//endregion Notes
