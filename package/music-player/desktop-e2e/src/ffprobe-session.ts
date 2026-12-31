/**
 File details reads supported metadata in the player and shows Unknown for damaged files.
 The runner verifies a working ffprobe stand-in on PATH before opening the app.
 Any invocation from startup through Ctrl+Q fails the session.

 @packageDocumentation
 */

import {
  type RunContext,
  startContextSession,
} from './context.ts';
import { checkDetails, } from './ffprobe-session-details.ts';
import { buildDetailsLibrary, } from './ffprobe-session-steps.ts';
import {
  expectOnlyControl,
  installFfprobeStandIn,
} from './ffprobe-stand-in.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import { SESSION_READY_MS, } from './timing.ts';
import type { UiState, } from './ui-state.ts';

/**
 Checks the player has reached its wide track list.

 @param state - latest window state

 @returns whether the app has loaded the folder
 */
function isUnfoldedWithFolder(state: UiState,): boolean {
  return (state.folder !== '') && state.unfolded;
}

/**
 Exercises File details with a runnable ffprobe that the app must leave alone.

 @param context - session configuration and check recorder

 @throws CheckFailureError when the player starts the stand-in or cannot open the library

 @example
 ```ts
 await runFfprobeSession(context,);
 ```
 */
export async function runFfprobeSession(context: RunContext,): Promise<void> {
  /**
   Verify the launch detector before the player can make any calls.
   */
  const [library, record,] = await Promise.all([
    buildDetailsLibrary(context,),
    installFfprobeStandIn(context.base,),
  ],);
  /**
   Keep the existing selector for focused command-line runs.
   */
  const { recorder, } = context;
  recorder.setGroup('ffprobe',);
  /**
   Private library, display and player settings.
   */
  await using session = await startContextSession({
    context,
    options: {
      ...WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library,
      label: 'ffprobe',
    },
  },);
  await session.waitState({
    predicate: isUnfoldedWithFolder,
    what: 'the unfolded player page with the File details library',
    timeoutMs: SESSION_READY_MS,
  },);
  await recorder.check({
    id: 'ffprobe/unreadable-file',
    title: 'File details shows Unknown for a damaged file',
    body: async function damaged(): Promise<string> {
      return await checkDetails({
        session,
        record,
        track: '01 damaged.mka',
        required: ['Unknown',],
      },);
    },
  },);
  await recorder.check({
    id: 'ffprobe/wave',
    title: 'File details shows the WAV bit depth and sample rate',
    body: async function ordinary(): Promise<string> {
      return await checkDetails({
        session,
        record,
        track: '02 ordinary.wav',
        required: [
          'WAV, 16-bit',
          '48,000 Hz',
        ],
      },);
    },
  },);
  await recorder.check({
    id: 'ffprobe/matroska',
    title: 'File details identifies FLAC inside Matroska',
    body: async function archived(): Promise<string> {
      return await checkDetails({
        session,
        record,
        track: '03 archived.mka',
        required: [
          'FLAC in Matroska',
          '44,100 Hz',
          'Invented title',
        ],
      },);
    },
  },);
  await recorder.check({
    id: 'ffprobe/he-aac',
    title: 'File details reports the HE-AAC output rate in MP4',
    body: async function enhanced(): Promise<string> {
      return await checkDetails({
        session,
        record,
        track: '04 enhanced.m4a',
        required: [
          'AAC in MP4',
          '44,100 Hz',
        ],
      },);
    },
  },);
  await quitAndWaitProcessGone(session,);
  await expectOnlyControl(record,);
}
