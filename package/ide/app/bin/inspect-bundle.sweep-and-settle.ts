// sweep and settle for inspect-bundle.
import { sweepSessionLeftovers } from './nested-compositor.ts';
import {
  NO_SPAN_COUNT,
  preparedSyntaxSpanCount
} from './prepared-syntax-record.ts';
/**
 The sweep function.

 @returns The sweep result.

 @internal
 */
export async function sweep({
  compositorProcess,
  application,
  project
}: {
  readonly compositorProcess?: number;
  readonly application: string;
  readonly project: string
}): Promise<string[]> { return await sweepSessionLeftovers({
  ...(compositorProcess === undefined ? {} : { compositorProcess }),
  application,
  project
}); }
/**
 The unavailable value.
 */
export const unavailable = 'highlighting unavailable; retaining readable source';
/**
 The settledOnSyntax function.

 @param text - The text argument.

 @returns The settledOnSyntax result.

 @internal
 */
export function settledOnSyntax(text: string): boolean {
  return (preparedSyntaxSpanCount(text) !== NO_SPAN_COUNT) || text.includes(unavailable); 
}
/**
 `cache` and `config` may be shared between sessions; each session gets its own project and data folders.
 */
export type SessionResult = {
  readonly output: string;
  readonly frame: string;
  readonly settledAfter: number;
  readonly ending?: string
};
