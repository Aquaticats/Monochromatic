/**
 Normalization of the image tag and digest in a cast's `RECORDING_IMAGE` header.
 */

/**
 Marker prefix of a digest-qualified recording image reference.
 */
const IMAGE_DIGEST_MARKER = '@sha256:';

/**
 Fixed marker that replaces the image tag.
 */
const IMAGE_TAG_MARKER = '<image-tag>';

/**
 Fixed marker that replaces the image digest.
 */
const IMAGE_DIGEST_MARKER_VALUE = '<image-digest>';

/**
 Hexadecimal characters in the SHA-256 image digest.
 */
const IMAGE_DIGEST_HEX_LENGTH = 64;

/**
 Whether a text is one lowercase hexadecimal SHA-256 digest.

 @param text - candidate digest

 @returns whether the text has 64 lowercase hex digits

 @example
 ```ts
 isLowercaseHexDigest('a'.repeat(64)); // true
 ```
 */
function isLowercaseHexDigest(text: string,): boolean {
  if (text.length !== IMAGE_DIGEST_HEX_LENGTH)
    return false;
  for (const character of text) {
    /**
     Whether this character belongs to a lowercase SHA-256 hex digest.
     */
    const isHex = ((character >= '0') && (character <= '9'))
      || ((character >= 'a') && (character <= 'f'));
    if (!isHex)
      return false;
  }
  return true;
}

/**
 Separates an image reference from a valid digest suffix.

 @param image - `RECORDING_IMAGE` header value

 @returns prefix before the digest and normalized digest suffix

 @example
 ```ts
 const parts = imagePartsOf('repo:tag@sha256:0000');
 ```
 */
function imagePartsOf(image: string,): {
  readonly prefix: string;
  readonly suffix: string;
} {
  /**
   Position of the digest marker at the end of the image reference.
   */
  const markerAt = image.lastIndexOf(IMAGE_DIGEST_MARKER,);
  if (markerAt !== (-1)) {
    /**
     Digest text following the marker.
     */
    const digest = image.slice(markerAt + IMAGE_DIGEST_MARKER.length,);
    if (isLowercaseHexDigest(digest,)) {
      return {
        prefix: image.slice(
          0,
          markerAt,
        ),
        suffix: `${IMAGE_DIGEST_MARKER}${IMAGE_DIGEST_MARKER_VALUE}`,
      };
    }
  }
  return {
    prefix: image,
    suffix: '',
  };
}

/**
 Replaces the image tag and digest in a recording environment value while keeping
 the image repository.

 A weekly replay on a fresh machine and a recording made after rebuilding the
 image carry a different content-derived tag and image digest, so both differ
 even when the recorded session is unchanged. The repository still decides
 whether a changed image name is reported.

 @param image - `RECORDING_IMAGE` header value

 @returns the value with its tag and digest replaced by fixed markers

 @example
 ```ts
 comparableRecordingImage('localhost/x:latest@sha256:0000');
 ```
 */
export function comparableRecordingImage(image: string,): string {
  /**
   Image reference before its digest suffix and the normalized suffix.
   */
  const {
    prefix,
    suffix,
  } = imagePartsOf(image,);
  /**
   Position of the last path separator, after which a tag colon belongs to the tag.
   */
  const lastSlash = prefix.lastIndexOf('/',);
  /**
   Position of the last colon before the digest suffix.
   */
  const lastColon = prefix.lastIndexOf(':',);
  /**
   Repository part before the tag colon, or the whole prefix without a tag.
   */
  const repository = lastColon > lastSlash
    ? prefix.slice(
      0,
      lastColon,
    )
    : prefix;
  return `${repository}:${IMAGE_TAG_MARKER}${suffix}`;
}
