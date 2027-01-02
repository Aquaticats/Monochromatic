/**
 The line a Google Cloud bake's clearing script prints on standard output before
 it clears anything or asks the guest to halt.

 A connection that closes after this line reached the host may have closed
 because the guest began to halt; one that closes before it never ran the
 script, so the bake stops instead of waiting for a halt that cannot come.

 @module
 */

//region Constants

/**
 Text the clearing script prints first.
 */
export const CLEARING_STARTED_MARKER: string = 'mvm dev tools: clearing the bake machine';

//endregion Constants
