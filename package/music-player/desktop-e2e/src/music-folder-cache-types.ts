/**
 Types of the hidden folder's cache files and their decoded records.

 @packageDocumentation
 */

/**
 What a cache file's header announces.
 */
export type CacheHeader = 'current' | 'newer' | 'unrecognized';

/**
 Parsed exact cache file name.
 */
export type CacheFileName = {
  readonly fileNumber: string;
  readonly installation: string;
  readonly kind: 'facts' | 'listening';
};

/**
 One measured level stored in a fact record.
 */
export type CachedLevel = {
  readonly decisionKind: number;
  readonly gain: number;
  readonly measuredByIdentity: string;
  readonly measuredPeak: number;
};

/**
 One track fact record.
 */
export type CachedFact = {
  readonly contentId?: string;
  readonly decisionKind?: number;
  readonly durationSecs?: number;
  readonly gain?: number;
  readonly goneSinceDay?: number;
  readonly measuredByIdentity?: string;
  readonly measuredPeak?: number;
  readonly path: string;
  readonly size: bigint;
  readonly timeNanos: bigint;
};

/**
 One listening-state record.
 */
export type CachedListening = {
  readonly path: string;
  readonly positionSecs: number;
  readonly writtenAtNanos: bigint;
};

/**
 One decoded record of either kind.
 */
export type CachedRecord =
  | {
    readonly fact: CachedFact;
    readonly kind: 'fact'
  }
    | {
      readonly kind: 'listening';
      readonly state: CachedListening
    };

/**
 One cache file read from the hidden folder.
 */
export type CachedCacheFile = {
  readonly bytes: Buffer;
  readonly header: CacheHeader;
  readonly mtimeNs: string;
  readonly name: CacheFileName;
  readonly records: readonly CachedRecord[];
};

/**
 Cursor over one decoded record payload.
 */
export type PayloadCursor = {
  readonly bytes: Buffer;
  offset: number;
};
