/**
 Tests for the cache folder the recorder stages its files under.

 @module
 */

import { win32, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  replacePropertyValue,
  withEnvironmentVariables,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import { recordingCacheBase, } from '../dist/final/node/index.mjs';

await describe({
  name: recordingCacheBase.name,
  concurrency: 1,
  children: [
    it({
      name: 'keeps the Linux staging folder under home .cache monochromatic-dev',
      fn: async () => {
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: '/fixture/home', },
            { name: 'XDG_CACHE_HOME', },
          ],
        },);
        expect(recordingCacheBase(),).toBe('/fixture/home/.cache/monochromatic-dev/terminal-recording',);
      },
    },),
    it({
      name: 'keeps the macOS staging folder under home .cache monochromatic-dev',
      fn: async () => {
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'darwin', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: '/fixture/home', },
            { name: 'XDG_CACHE_HOME', },
          ],
        },);
        expect(recordingCacheBase(),).toBe('/fixture/home/.cache/monochromatic-dev/terminal-recording',);
      },
    },),
    it({
      name: 'uses an absolute XDG_CACHE_HOME under monochromatic-dev',
      fn: async () => {
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: '/fixture/home', },
            { name: 'XDG_CACHE_HOME', value: '/fixture/cache', },
          ],
        },);
        expect(recordingCacheBase(),).toBe('/fixture/cache/monochromatic-dev/terminal-recording',);
      },
    },),
    it({
      name: 'ignores a relative XDG_CACHE_HOME, as the XDG base directory rules say',
      fn: async () => {
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'linux', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: '/fixture/home', },
            { name: 'XDG_CACHE_HOME', value: 'relative-cache', },
          ],
        },);
        expect(recordingCacheBase(),).toBe('/fixture/home/.cache/monochromatic-dev/terminal-recording',);
      },
    },),
    it({
      name: 'puts the Windows staging folder under LOCALAPPDATA monochromatic-dev',
      fn: async () => {
        /**
         Windows home folder the case gives the process.
         */
        const windowsHome = String.raw`C:\Users\example`;
        /**
         Local application data folder Windows names.
         */
        const localAppData = win32.join(windowsHome, 'AppData', 'Local',);
        using _platform = replacePropertyValue({ target: process, name: 'platform', value: 'win32', },);
        using _env = withEnvironmentVariables({
          changes: [
            { name: 'HOME', value: windowsHome, },
            { name: 'LOCALAPPDATA', value: localAppData, },
            { name: 'XDG_CACHE_HOME', },
          ],
        },);
        expect(recordingCacheBase(),).toBe(win32.join(localAppData, 'monochromatic-dev', 'terminal-recording',),);
      },
    },),
  ],
},);
