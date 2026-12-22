/**
 The Podman container name for one recording.

 Every recording gets a fresh staging folder from `mkdtemp`, so deriving the
 container name from that folder's base name gives each replay its own named
 container with no shared name and no account-wide listing to search.
 */

import {
  basename,
} from 'node:path';

/**
 Prefix of every recording container name.
 */
const CONTAINER_NAME_PREFIX = 'terminal-recording-';

/**
 Characters Podman accepts in a container name besides letters and digits.
 */
const SAFE_NAME_PUNCTUATION = new Set([
  '.',
  '_',
  '-',
],);

/**
 Whether a character may appear in a Podman container name.

 @param character - one character of the candidate name

 @returns whether Podman accepts the character inside a name

 @example
 ```ts
 isContainerNameCharacter('a'); // true
 isContainerNameCharacter('/'); // false
 ```
 */
function isContainerNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || SAFE_NAME_PUNCTUATION.has(character,);
}

/**
 Builds the unique container name of one recording from its staging folder.

 The staging folder comes from `mkdtemp`, so its base name differs for every
 recording and so does the returned name. Characters Podman refuses become
 hyphens; the fixed prefix keeps the name valid even for an empty base name.

 @param stagingDirectory - host folder staging this recording's inputs and cast

 @returns Podman container name for this recording

 @example
 ```ts
 const name = recordingContainerName('/cache/monochromatic-dev/terminal-recording/staging-abc123');
 // terminal-recording-staging-abc123
 ```
 */
export function recordingContainerName(stagingDirectory: string,): string {
  /**
   Base name of the staging folder.
   */
  const baseName = basename(stagingDirectory,);
  /**
   Sanitized base name fragments.
   */
  const sanitized: string[] = [];
  for (const character of baseName) {
    sanitized.push(isContainerNameCharacter(character,) ? character : '-',);
  }
  return `${CONTAINER_NAME_PREFIX}${sanitized.join('',)}`;
}
