/**
 Tests of where one tool keeps its files, for each system and for variables that name nothing usable.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { toolFolders, } from './index.ts';

/**
 Home folder of the cases on Linux and macOS.
 */
const UNIX_HOME = '/fixture/home';

/**
 What Linux and macOS give when no variable names a folder.
 */
const UNIX_DEFAULTS = {
  config: '/fixture/home/.config/monochromatic-dev/example',
  state: '/fixture/home/.local/state/monochromatic-dev/example',
  data: '/fixture/home/.local/share/monochromatic-dev/example',
  cache: '/fixture/home/.cache/monochromatic-dev/example',
};

/**
 Home folder of the cases on Windows.
 */
const WINDOWS_HOME = String.raw`C:\Users\example`;

/**
 What Windows gives when no variable names a folder.
 */
const WINDOWS_DEFAULTS = {
  config: String.raw`C:\Users\example\AppData\Roaming\monochromatic-dev\example`,
  state: String.raw`C:\Users\example\AppData\Local\monochromatic-dev\example`,
  data: String.raw`C:\Users\example\AppData\Local\monochromatic-dev\example`,
  cache: String.raw`C:\Users\example\AppData\Local\monochromatic-dev\example`,
};

/**
 Sets all four XDG variables to one value.

 @param value - text of each variable

 @returns the four variables

 @example
 ```ts
 everyXdgVariable('/xdg'); // { XDG_CONFIG_HOME: '/xdg', … }
 ```
 */
function everyXdgVariable(value: string,): Readonly<Record<string, string>> {
  return {
    XDG_CONFIG_HOME: value,
    XDG_STATE_HOME: value,
    XDG_DATA_HOME: value,
    XDG_CACHE_HOME: value,
  };
}

/**
 Values of an XDG variable that name no folder on Windows: nothing, a relative path, a path relative to the current folder
 of a drive, and paths without a drive.
 */
const NO_FOLDER_ON_WINDOWS: readonly string[] = [
  '',
  'relative',
  'C:relative',
  '/c/caches',
  String.raw`\caches`,
];

await describe({
  name: toolFolders.name,
  children: [
    ...(['linux', 'darwin',] as const).map(function onUnix(platform,) {
      return it({
        name: `gives the folders below home on ${platform}, and takes only absolute XDG variables`,
        fn: async function givesUnixFolders() {
          for (const environment of [{}, everyXdgVariable('',), everyXdgVariable('relative',),]) {
            expect(toolFolders({
              tool: 'example',
              platform,
              environment,
              home: UNIX_HOME,
            },),).toStrictEqual(UNIX_DEFAULTS,);
          }
          expect(toolFolders({
            tool: 'example',
            platform,
            environment: {
              XDG_CONFIG_HOME: '/xdg/config',
              XDG_STATE_HOME: '/xdg/state/',
              XDG_DATA_HOME: '/xdg/data',
              XDG_CACHE_HOME: '/xdg/cache',
              APPDATA: '/not/read',
              LOCALAPPDATA: '/not/read',
            },
            home: UNIX_HOME,
          },),).toStrictEqual({
            config: '/xdg/config/monochromatic-dev/example',
            state: '/xdg/state/monochromatic-dev/example',
            data: '/xdg/data/monochromatic-dev/example',
            cache: '/xdg/cache/monochromatic-dev/example',
          },);
        },
      },);
    },),
    it({
      name: 'takes the folders Windows names, wherever they lie',
      fn: async function takesWindowsVariables() {
        expect(toolFolders({
          tool: 'example',
          platform: 'win32',
          environment: {
            APPDATA: String.raw`\\server\profiles\example\Roaming`,
            LOCALAPPDATA: 'D:\\Local\\',
          },
          home: WINDOWS_HOME,
        },),).toStrictEqual({
          config: String.raw`\\server\profiles\example\Roaming\monochromatic-dev\example`,
          state: String.raw`D:\Local\monochromatic-dev\example`,
          data: String.raw`D:\Local\monochromatic-dev\example`,
          cache: String.raw`D:\Local\monochromatic-dev\example`,
        },);
      },
    },),
    it({
      name: 'gives the usual Windows folders below home when Windows names none',
      fn: async function givesWindowsDefaults() {
        for (const value of NO_FOLDER_ON_WINDOWS) {
          expect(toolFolders({
            tool: 'example',
            platform: 'win32',
            environment: {
              ...everyXdgVariable(value,),
              APPDATA: '',
            },
            home: WINDOWS_HOME,
          },),).toStrictEqual(WINDOWS_DEFAULTS,);
        }
      },
    },),
    it({
      name: 'lets an absolute XDG variable win on Windows',
      fn: async function letsXdgWin() {
        expect(toolFolders({
          tool: 'example',
          platform: 'win32',
          environment: {
            APPDATA: String.raw`C:\Users\example\AppData\Roaming`,
            LOCALAPPDATA: String.raw`C:\Users\example\AppData\Local`,
            XDG_CONFIG_HOME: String.raw`E:\config`,
            XDG_CACHE_HOME: 'E:/cache',
          },
          home: WINDOWS_HOME,
        },),).toStrictEqual({
          ...WINDOWS_DEFAULTS,
          config: String.raw`E:\config\monochromatic-dev\example`,
          cache: String.raw`E:\cache\monochromatic-dev\example`,
        },);
      },
    },),
  ],
},);
