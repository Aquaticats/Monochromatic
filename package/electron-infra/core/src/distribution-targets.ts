/**
 Supported Electron Packager distribution target matrix.
 
 @example
 ```ts
 console.log(DISTRIBUTION_TARGETS.map((target) => targetKey({ target })));
 ```
 */

/**
 Electron Packager platforms this repo distributes.
 
 @example
 ```ts
 const platform: DistributionPlatform = 'linux';
 ```
 */
export type DistributionPlatform = 'darwin' | 'linux' | 'win32';

/**
 Electron Packager architectures this repo distributes.
 
 @example
 ```ts
 const arch: DistributionArch = 'x64';
 ```
 */
export type DistributionArch = 'arm64' | 'x64';

/**
 One platform and architecture bundle target.
 
 macOS pairs with arm64 alone: this repository does not support Intel Macs
 (`doc/decision/no-intel-mac.md`).
 
 @example
 ```ts
 const target: DistributionTarget = { platform: 'linux', arch: 'x64' };
 ```
 */
export type DistributionTarget = {
  readonly arch: DistributionArch;
  readonly platform: Exclude<DistributionPlatform, 'darwin'>;
} | {
  readonly arch: 'arm64';
  readonly platform: 'darwin';
};

/**
 Default distribution targets: Linux and Windows on x64 and arm64, macOS on arm64.
 
 @example
 ```ts
 console.log(DISTRIBUTION_TARGETS.length);
 ```
 */
export const DISTRIBUTION_TARGETS: readonly DistributionTarget[] = [
  {
    arch: 'x64',
    platform: 'linux',
  },
  {
    arch: 'arm64',
    platform: 'linux',
  },
  {
    arch: 'x64',
    platform: 'win32',
  },
  {
    arch: 'arm64',
    platform: 'win32',
  },
  {
    arch: 'arm64',
    platform: 'darwin',
  },
];

/**
 Stable target key used by CLI filters and manifests.
 
 @param target - Distribution target to format.
 
 @returns Platform-architecture key.
 
 @example
 ```ts
 targetKey({ target: { platform: 'linux', arch: 'x64' } });
 ```
 */
export function targetKey({ target, }: { readonly target: DistributionTarget; },): string {
  return `${target.platform}-${target.arch}`;
}
