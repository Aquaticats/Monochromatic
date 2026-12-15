/**
 Built entry for range regression tests, kept separate from the normal Node entry
 so importing the library does not initialize browser visualization dependencies.

 @internal
 */

export { computeSceneBounds, } from './deck-config.ts';
export type { PackageProbe, } from './probe.ts';
export { CHANNEL_KEYS, } from './script/controller-event-constants.ts';
export type { Session, } from './script/controller-event-types.ts';
export { wireDimDropdowns, } from './script/controller-range-events.ts';
export { computeRangeExtent, } from './script/range-extent.ts';
export { syncDomFromState, } from './script/controller-dom.ts';
export {
  defaultState,
  INITIAL_VIEW_FIT_PIXELS,
} from './script/state.ts';
