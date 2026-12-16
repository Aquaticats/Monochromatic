/**
 Type surface of the cost-dismissal bundle.
 The implementation is plain JavaScript with JSDoc;
 this declaration exists so TypeScript consumers and the test resolve it.
 */
import type { z, } from 'zod';

/**
 One detection inside one assistant prose block: a hash and sentence index,
 never the block text.
 */
export type DismissalHit = {
  readonly pattern: string;
  readonly blockHash: string;
  readonly sentenceIndex: number;
};

/**
 Folded projection state: assistant prose block count (reasoning and visible text
 alike) and the hits found so far.
 */
export type DismissalState = {
  readonly textBlocks: number;
  readonly hits: readonly DismissalHit[];
};

/** Cordis plugin name. */
export declare const name: string;

/** Cordis inject list; the projection registry is required. */
export declare const inject: readonly string[];

/**
 One committed session event,
 seen structurally as its kind and payload.
 */
export type DismissalEvent = {
  readonly type: string;
  readonly [key: string]: unknown;
};

/**
 Finds size-dismissal sentences in one text block.

 @param block - text of one block

 @returns Hits in sentence order, empty when the block dismisses nothing
 */
export declare function findSizeDismissal(
  block: string,
): readonly DismissalHit[];

/**
 The `costDismissal` projection unit registered on `ctx.sessionProjections`.
 */
export declare const costDismissalProjection: {
  readonly key: string;
  readonly stateVersion: number;
  readonly stateSchema: z.ZodType<DismissalState>;
  readonly init: () => DismissalState;
  readonly apply: (
    state: DismissalState,
    event: DismissalEvent,
  ) => DismissalState;
};

/**
 Registers the projection unit and the three recording points.

 @param ctx - registrant context carrying the projection registry
 */
export declare function apply(
  ctx: unknown,
): void;

/**
 Bytes of the shared log's tail the seen set is seeded from.
 */
export declare const SEEN_LOG_BYTES: number;

/**
 Reads the shared log's last `SEEN_LOG_BYTES` bytes, dropping a partial
 leading record.

 @param logPath - shadow log to read

 @returns the window's records, oldest first
 */
export declare function readShadowLogTail(
  logPath: string,
): Promise<readonly string[]>;
