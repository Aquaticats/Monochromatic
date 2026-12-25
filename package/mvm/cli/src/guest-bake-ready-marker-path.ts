/**
 Path of the marker file a Linux template bake's commands write last, kept in
 a module that imports nothing so a stand-in child process reads it without
 loading the built package.

 @module
 */

/**
 Path the bake's commands touch last, inside the guest, to say the setup
 finished.
 */
export const GUEST_BAKE_READY_MARKER_PATH = '/run/mvm-bake-ready';
