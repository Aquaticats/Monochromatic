/**
 The resource bounds and podman arguments of the local pnpr registry image and its container.

 Repository rule HXR (`AGENTS.md`) starts a container with CPU, memory, process and disk-weight limits; the shared
 `@monochromatic-dev/container-limit-core` package owns the disk weight and its control-group inspection.
 */
import {
  containerLimitArguments as sharedContainerLimitArguments,
  type ContainerLimits,
  type DiskWeightOptions,
  imageBuildLimitArguments,
} from '../../../container-limit/core/src/index.ts';

/**
 Memory and CPUs of `podman build` for the local registry image.
 */
export const PNPR_IMAGE_BUILD_LIMITS = {
  memory: '2g',
  cpus: 2,
} as const;

/**
 Memory, CPUs and processes of the local registry container.
 */
export const PNPR_CONTAINER_LIMITS: ContainerLimits = {
  memory: '2g',
  cpus: 2,
  pidsLimit: 256,
};

/**
 Arguments of `podman build` for the local registry image.

 @returns the memory and CFS period and quota `podman build` accepts

 @example
 ```ts
 const args = pnprImageBuildArguments();
 ```
 */
export function pnprImageBuildArguments(): readonly string[] {
  return imageBuildLimitArguments(PNPR_IMAGE_BUILD_LIMITS,);
}

/**
 Arguments of `podman run` that bound the local registry container, with the shared disk weight when the machine offers
 `io.weight`.

 @param options - control-group fixture or environment override used by tests

 @returns the memory, CPUs, process limit and disk weight options

 @example
 ```ts
 const args = pnprContainerLimitArguments();
 ```
 */
export function pnprContainerLimitArguments(options: DiskWeightOptions = {},): readonly string[] {
  return sharedContainerLimitArguments({
    ...PNPR_CONTAINER_LIMITS,
    ...options,
  },);
}
