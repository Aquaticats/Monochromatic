/**
 Tests for the shared glibc loader x86-64 level detector.
 Loader text is injected, so no case depends on the host running them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  detectCachyosLevel,
  LoaderUnavailableError,
} from './cachyos-level.ts';

/**
 Loader report lines of a processor supporting v4, v3 and v2, as this host's
 `/lib64/ld-linux-x86-64.so.2 --help` prints them (the full capture is in
 `package/test-harness/core-matrix/src/cachyos-image.unit.test.ts`).
 */
const LOADER_V4 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4 (supported, searched)
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report lines of a processor supporting v3 and v2 but not v4.
 */
const LOADER_V3 = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3 (supported, searched)
  x86-64-v2 (supported, searched)
`;

/**
 Loader report lines of a processor supporting only v2.
 */
const LOADER_V2_ONLY = `Subdirectories of glibc-hwcaps directories, in priority order:
  x86-64-v4
  x86-64-v3
  x86-64-v2 (supported, searched)
`;

await describe({
  name: detectCachyosLevel.name,
  children: [
    it({
      name: 'chooses v4 when the loader reports v4 supported and searched',
      fn: async () => {
        const detection = detectCachyosLevel(LOADER_V4,);
        expect(detection.level,).toBe('v4',);
        expect(detection.reason,).toContain('x86-64-v4',);
      },
    },),
    it({
      name: 'chooses v3 when the loader reports v3 supported and searched and not v4',
      fn: async () => {
        const detection = detectCachyosLevel(LOADER_V3,);
        expect(detection.level,).toBe('v3',);
        expect(detection.reason,).toContain('x86-64-v3',);
      },
    },),
    it({
      name: 'chooses the plain baseline when only v2 is supported and searched',
      fn: async () => {
        const detection = detectCachyosLevel(LOADER_V2_ONLY,);
        expect(detection.level,).toBe('plain',);
        expect(detection.reason,).toContain('neither v4 nor v3',);
      },
    },),
    it({
      name: 'chooses the plain baseline when the loader printed no level lines',
      fn: async () => {
        const detection = detectCachyosLevel('Usage: ld.so [OPTION]... EXECUTABLE-FILE\n',);
        expect(detection.level,).toBe('plain',);
        expect(detection.reason,).toContain('no x86-64 level lines',);
      },
    },),
    it({
      name: 'names the detail when no loader ran',
      fn: async () => {
        const error = new LoaderUnavailableError('no loader at either path',);
        expect(error.message,).toContain('no loader at either path',);
        expect(error.name,).toBe('LoaderUnavailableError',);
      },
    },),
  ],
},);
