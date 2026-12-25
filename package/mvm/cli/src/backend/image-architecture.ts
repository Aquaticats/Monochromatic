/**
 The processor an image needs, read from the word a caller names it by, so every
 cloud backend that rents both kinds leaves out the same machines.

 @module
 */

/**
 The architecture of the image a create boots, read from the image family or
 name: an `arm64` image needs an ARM64 machine type, and every other image,
 including each backend's default, is X86_64.

 @param image - image name or family the caller named, or omitted for the default

 @returns the machine architecture the selected image requires

 @example
 ```ts
 imageArchitectureOf('ubuntu-2404-lts-arm64'); // 'ARM64'
 imageArchitectureOf(); // 'X86_64'
 ```
 */
export function imageArchitectureOf(image?: string,): 'ARM64' | 'X86_64' {
  return ((image ?? '').toLowerCase()
    .includes('arm64',)) ? 'ARM64' : 'X86_64';
}
