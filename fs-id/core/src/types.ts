/**
 What a caller gets back about a filesystem.
 
 @module
 */

/**
 Colon-free filesystem identity suitable for trust-key grammars.
 
 @example
 ```ts
 const id = 'fs-uuid_1234' as FsId;
 ```
 */
export type FsId = string & { readonly __brand: 'FsId'; };

/**
 Every mechanism that can supply an identity, by the name the Rust library gives it.
 */
export const FS_ID_SOURCES = [
  'fs-uuid',
  'volume-uuid',
  'volume-serial',
  'zfs-fsid',
  'f-fsid',
  'device-number',
] as const;

/**
 Mechanism that supplied an identity payload.
 
 @example
 ```ts
 const source: FsIdSource = 'volume-serial';
 ```
 */
export type FsIdSource = typeof FS_ID_SOURCES[number];

/**
 Successful filesystem identity resolution with stability metadata.
 
 @example
 ```ts
 const result: FsIdResolution = {
   value: 'fs-uuid_1234' as FsId,
   stable: true,
   source: 'fs-uuid',
 };
 ```
 */
export type FsIdResolution = {
  readonly value: FsId;
  readonly stable: boolean;
  readonly source: FsIdSource;
  readonly reason?: string;
};
