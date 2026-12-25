/**
 Guest path of the ready marker the stand-in guest agent answers for.

 Kept in a module that imports nothing: the stand-in runs as a child process and
 may not import package source, so it reads the literal here. One case in
 `fixture.fake-guest-files.unit.test.ts` compares this value with the built
 package's `GUEST_BAKE_READY_MARKER_PATH`, so the two cannot drift apart.

 @module
 */

/**
 Guest path of the marker file a template bake writes once every bake step has
 finished, as the stand-in guest agent knows it.
 */
export const FAKE_GUEST_BAKE_READY_MARKER_PATH = '/run/mvm-bake-ready';
