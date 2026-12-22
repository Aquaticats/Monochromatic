/**
 Unit coverage for each reader-facing error message.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  loadFailedMessage,
  malformedRecordingMessage,
  missingFileMessage,
  missingRecordingMessage,
  playerFailedMessage,
  refusedPathMessage,
  tooLargeRecordingMessage,
} from '../dist/final/node/index.mjs';

/**
 Recording path used in message cases.
 */
const RECORDING_PATH = 'package/watch-restart/cli/asset/readme/watch.cast';

await describe({
  name: 'player page error messages',
  children: [
    it({
      name: 'asks for a recording query value when none was named',
      fn: async () => {
        const message = missingRecordingMessage();
        expect(message,).toContain('?recording=',);
        expect(message,).toContain('No recording was named',);
      },
    },),
    it({
      name: 'names the refused value and the reason',
      fn: async () => {
        const message = refusedPathMessage({
          raw: 'https://evil.example/x.cast',
          reason: 'only a repository path is accepted',
        },);
        expect(message,).toContain('https://evil.example/x.cast',);
        expect(message,).toContain('only a repository path is accepted',);
        expect(message,).toContain('cannot be loaded',);
      },
    },),
    it({
      name: 'names a missing file on the main branch',
      fn: async () => {
        const message = missingFileMessage({ path: RECORDING_PATH, },);
        expect(message,).toContain(RECORDING_PATH,);
        expect(message,).toContain('missing',);
        expect(message,).toContain('main branch',);
      },
    },),
    it({
      name: 'names the service failure detail',
      fn: async () => {
        const message = loadFailedMessage({ path: RECORDING_PATH, detail: 'HTTP 503', },);
        expect(message,).toContain(RECORDING_PATH,);
        expect(message,).toContain('could not be loaded',);
        expect(message,).toContain('HTTP 503',);
      },
    },),
    it({
      name: 'names the malformed detail and says the player did not receive it',
      fn: async () => {
        const message = malformedRecordingMessage({
          path: RECORDING_PATH,
          detail: 'line 2 is not valid JSON',
        },);
        expect(message,).toContain(RECORDING_PATH,);
        expect(message,).toContain('malformed',);
        expect(message,).toContain('line 2 is not valid JSON',);
        expect(message,).toContain('not passed to the player',);
      },
    },),
    it({
      name: 'names the measured limit and says the player did not receive it',
      fn: async () => {
        const message = tooLargeRecordingMessage({
          path: RECORDING_PATH,
          detail: 'the file is 900000 bytes, over the 524288-byte limit',
        },);
        expect(message,).toContain(RECORDING_PATH,);
        expect(message,).toContain('too large',);
        expect(message,).toContain('524288-byte limit',);
        expect(message,).toContain('not passed to the player',);
      },
    },),
    it({
      name: 'names a player failure',
      fn: async () => {
        const message = playerFailedMessage({
          path: RECORDING_PATH,
          detail: 'the player library did not load',
        },);
        expect(message,).toContain(RECORDING_PATH,);
        expect(message,).toContain('could not display',);
        expect(message,).toContain('the player library did not load',);
      },
    },),
  ],
},);
