/**
 Resolving the digest-qualified recording image reference written into the
 cast header.
 */

import {
  runPodman,
} from './environment-process.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';

/**
 Hexadecimal digits in a SHA-256 image digest.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Resolves the image's digest-qualified reference for the cast header.

 @param image - image name or reference

 @returns `<image>@sha256:<digest>`

 @throws RecordingEnvironmentError when the image is missing or not inspectable

 @example
 ```ts
 const reference = await resolveImageReference('localhost/monochromatic/terminal-recording:latest');
 ```
 */
export async function resolveImageReference(image: string,): Promise<string> {
  /**
   Result of inspecting the image.
   */
  const result = await runPodman({
    args: [
      'image',
      'inspect',
      '--format',
      '{{.Id}}',
      image,
    ],
  },);
  if (result.code !== 0) {
    /**
     Diagnostic text from the failed image inspection.
     */
    const detail = result.stderr
      .trim()
      || result.stdout
        .trim();
    throw new RecordingEnvironmentError(
      `cannot inspect recording image ${image}: ${detail}. Build it with pants --no-pantsd export-codegen //package/terminal-recording/recorder:image.build`,
    );
  }
  /**
   Raw image id reported by Podman, with or without the sha256 prefix.
   */
  const rawDigest = result.stdout
    .trim();
  /**
   Hexadecimal digest portion of the image id.
   */
  const hexDigest = rawDigest.startsWith('sha256:',)
    ? rawDigest.slice('sha256:'.length,)
    : rawDigest;
  /**
   Whether the digest is exactly one lowercase hexadecimal SHA-256 value.
   */
  const isHexDigest = (hexDigest.length === SHA256_HEX_LENGTH)
    && hexDigest.split('',)
      .every(function isHex(character,): boolean {
        return ((character >= '0') && (character <= '9'))
          || ((character >= 'a') && (character <= 'f'));
      },);
  if (!isHexDigest) {
    throw new RecordingEnvironmentError(
      `recording image ${image} reported an unexpected image id: ${rawDigest}`,
    );
  }
  return `${image}@sha256:${hexDigest}`;
}
