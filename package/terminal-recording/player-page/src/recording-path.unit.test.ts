/**
 Unit coverage for the recording query path check and the raw URL it builds.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isAcceptedRecordingPath,
  parseRecordingRequest,
  RECORDING_RAW_BASE_URL,
  recordingRawUrl,
} from '../dist/final/node/index.mjs';

/**
 Accepted repository recording paths covering nested package folders and names
 with dots, hyphens and underscores.
 */
const ACCEPTED_PATHS = [
  'package/watch-restart/cli/asset/readme/watch-restart.cast',
  'package/music-player/asset/readme/desktop_demo-1.cast',
  'package/terminal-recording/player-page/asset/readme/player.v3.cast',
] as const;

/**
 Paths and malformed inputs a recording link must never accept, including
 traversal, schemes, encoded separators, wrong folders and bad file names.
 */
const REFUSED_PATHS = [
  '',
  'watch-restart.cast',
  '/package/watch-restart/cli/asset/readme/watch.cast',
  'package/../etc/passwd.cast',
  'package/watch-restart/cli/asset/readme/../../watch.cast',
  'package/watch-restart/cli/asset/readme/watch.cast/../other.cast',
  'package/watch-restart/cli/asset/readme/watch.cast/',
  'package//watch-restart/cli/asset/readme/watch.cast',
  'package/watch-restart/cli/asset/readme//watch.cast',
  String.raw`package\watch-restart\cli\asset\readme\watch.cast`,
  'https://evil.example/package/watch-restart/cli/asset/readme/watch.cast',
  'http://evil.example/watch.cast',
  'package/watch-restart/cli/asset/readme/watch.cast?download=1',
  'package/watch-restart/cli/asset/readme/watch.cast#fragment',
  'package%2Fwatch-restart%2Fcli%2Fasset%2Freadme%2Fwatch.cast',
  'package/watch-restart/cli/asset/readme/watch%2ecast',
  'package/watch-restart/cli/asset/readme/watch%5Ccast',
  'package/asset/readme/watch.cast',
  'package/watch-restart/cli/other/readme/watch.cast',
  'package/watch-restart/cli/asset/other/watch.cast',
  'package/watch-restart/cli/asset/readme/sub/watch.cast',
  'package/watch-restart/cli/asset/readme/watch.txt',
  'package/watch-restart/cli/asset/readme/watch.cast.txt',
  'package/watch-restart/cli/asset/readme/.cast',
  'package/watch-restart/cli/asset/readme/Watch.cast',
  'package/Watch-Restart/cli/asset/readme/watch.cast',
  'package/watch-restart/cli/asset/readme/a..b.cast',
  'package/watch-restart/cli/asset/readme/watch:stream.cast',
  'package/watch-restart/cli/asset/readme/ watch.cast',
  'package/watch-restart/cli/asset/readme/watch.cast\n',
] as const;

/**
 Query strings the page must refuse, with the reason they are refused.
 */
const REFUSED_QUERIES = [
  `?recording=${encodeURIComponent('package/watch-restart/cli/asset/readme/watch.cast')}`,
  '?recording=package/watch-restart/cli/asset/readme/watch%2ecast',
  '?recording=package/watch-restart/cli/asset/readme/watch%5Ccast',
  '?recording=https%3A%2F%2Fevil.example%2Fwatch.cast',
  '?recording=https://evil.example/watch.cast',
  '?recording=package/watch-restart/cli/asset/readme/watch.cast&recording=package/other/cli/asset/readme/other.cast',
  '?recording=package/../etc/passwd.cast',
] as const;

await describe({
  name: '',
  children: [
    describe({
      name: isAcceptedRecordingPath.name,
      children: [
        ...ACCEPTED_PATHS.map(function acceptsPath(path,) {
          return it({
            name: `accepts ${path}`,
            fn: async () => {
              expect(isAcceptedRecordingPath(path,),).toBe(true,);
            },
          },);
        },),
        ...REFUSED_PATHS.map(function refusesPath(path,) {
          return it({
            name: `refuses ${JSON.stringify(path,)}`,
            fn: async () => {
              expect(isAcceptedRecordingPath(path,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: parseRecordingRequest.name,
      children: [
        ...['', '?', '?other=1', '?recording=', '?recording'].map(function missing(search,) {
          return it({
            name: `reports a missing recording for ${JSON.stringify(search,)}`,
            fn: async () => {
              expect(parseRecordingRequest(search,),).toStrictEqual({ kind: 'missing', },);
            },
          },);
        },),
        it({
          name: 'accepts a valid recording path and ignores other query parameters',
          fn: async () => {
            expect(
              parseRecordingRequest(`?theme=x&recording=${ACCEPTED_PATHS[0]}&extra=1`,),
            ).toStrictEqual({ kind: 'accepted', path: ACCEPTED_PATHS[0], },);
          },
        },),
        ...REFUSED_QUERIES.map(function refusesQuery(query,) {
          return it({
            name: `refuses query ${query}`,
            fn: async () => {
              const parsed = parseRecordingRequest(query,);
              expect(parsed.kind,).toBe('refused',);
              if (parsed.kind === 'refused') {
                expect(parsed.reason.length,).toBeGreaterThan(0,);
                expect(parsed.raw.length,).toBeGreaterThan(0,);
              }
            },
          },);
        },),
      ],
    },),
    describe({
      name: recordingRawUrl.name,
      children: [
        it({
          name: 'builds a raw URL on the fixed repository main branch',
          fn: async () => {
            const url = recordingRawUrl(ACCEPTED_PATHS[0],);
            expect(url,).toBe(`${RECORDING_RAW_BASE_URL}${ACCEPTED_PATHS[0]}`,);
            expect(url,).not.toContain('asciinema.org',);
          },
        },),
        it({
          name: 'refuses to build a URL for a refused path',
          fn: async () => {
            expect(() => recordingRawUrl(REFUSED_PATHS[3],),).toThrow(
              'is not accepted',
            );
          },
        },),
      ],
    },),
  ],
},);
