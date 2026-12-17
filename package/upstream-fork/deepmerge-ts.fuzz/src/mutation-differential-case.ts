/**
 Case categories of the differential check (`./mutation-differential.ts`):
 each draws fresh fixed-seed inputs and calls one deepmerge-ts bundle's
 entry points on them, so two bundles see identical cases.

 @module

/**
 One call: its inputs (labelled before it runs) and the call itself.
 
 @internal
 */
export type {
  Call,
  DifferentialCase,
  Library,
} from './mutation-differential-calls.ts';

/**
 The six categories of the audit's differential check.
 
 @internal
 */
export { CASES, } from './mutation-differential-cases.ts';
