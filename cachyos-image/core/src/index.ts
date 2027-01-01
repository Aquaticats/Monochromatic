/**
 CachyOS base image selection by host CPU level.

 The package owns the repository's one choice of CachyOS image for the x86-64
 level a host processor runs, and its Alpine fallback for hosts that are not
 x86-64, so every container maker (image builds, the `cachyos-image` command
 and mvm's `cachyos-plain` container) reads the same choice instead of keeping
 a copy. The loader reading lives in {@link ./cachyos-image.ts}.
 */

export {
  ALPINE_IMAGE,
  CACHYOS_IMAGE_BUILD_ARGUMENT_NAME,
  CACHYOS_IMAGE_BY_LEVEL,
  cachyosBuildArguments,
  detectCachyosLevel,
  LoaderUnavailableError,
  NoAlpineVariantError,
  readLoaderOutput,
  resolveBaseImage,
} from './cachyos-image.ts';
export type {
  BaseImageKind,
  BaseImageResolution,
  CachyosLevel,
  ResolveBaseImageOptions,
} from './cachyos-image.ts';
