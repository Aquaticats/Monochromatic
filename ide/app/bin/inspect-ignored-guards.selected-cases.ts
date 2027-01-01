// selected cases for inspect-ignored-guards.
import {
  cases,
  type Guard
} from './inspect-ignored-guards.cases.data.ts';

/**
 An optional comma-separated list reruns only the named guards, for example after adding one.
 */
const only = ((process.env
  .usage_only
  === undefined) || (process.env
    .usage_only
    === '')) ? undefined : new Set((process.env
      .usage_only
      ?? '')
      .split(','));
/**
 The selected value.
 */
export const selected: readonly Guard[] = only ? cases.filter(function filterItem(item) {
  return only.has(item.name); 
}) : cases;
if (only && (selected.length !== only.size)) throw new Error(`Unknown guard name in: ${
   process.env
     .usage_only}`);
