/**
 Tests for the folders one tool keeps its configuration, state, data and cache in on Linux, macOS and Windows, including
 empty variables, relative XDG variables and missing Windows folder variables.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type ToolFolders,
  toolFolders,
} from './index.ts';

//region Constants

/**
 Tool name used by every fixture.
 */
const TOOL_NAME = 'example-tool';

/**
 Fixture home folder on Linux and macOS.
 */
const UNIX_HOME = '/fixture/home';

/**
 Fixture Windows home folder, unused by the rule but given as an input everywhere.
 */
const WINDOWS_HOME = String.raw`C:\Users\example`;

/**
 Fixture Windows roaming folder.
 */
const WINDOWS_ROAMING = String.raw`C:\Users\example\AppData\Roaming`;

/**
 Fixture Windows local folder.
 */
const WINDOWS_LOCAL = String.raw`C:\Users\example\AppData\Local`;

//endregion Constants

await describe({
  name: '',
  children: [
    describe({
      name: toolFolders.name,
      children: [
        //region Linux and macOS

        ...([
          {
            platform: 'linux',
            label: 'Linux',
          },
          {
            platform: 'darwin',
            label: 'macOS',
          },
        ] as const).map(function mapUnixPlatform(testCase,) {
          return it({
            name: `uses the XDG folders below home on ${testCase.label}`,
            fn: async () => {
              /**
               Folders resolved with no XDG overrides.
               */
              const folders = toolFolders({
                tool: TOOL_NAME,
                platform: testCase.platform,
                environment: {},
                home: UNIX_HOME,
              },);
              expect(folders,).toEqual({
                config: `/fixture/home/.config/monochromatic-dev/${TOOL_NAME}`,
                state: `/fixture/home/.local/state/monochromatic-dev/${TOOL_NAME}`,
                data: `/fixture/home/.local/share/monochromatic-dev/${TOOL_NAME}`,
                cache: `/fixture/home/.cache/monochromatic-dev/${TOOL_NAME}`,
              },);
            },
          },);
        },),
        ...([
          {
            kind: 'config',
            variable: 'XDG_CONFIG_HOME',
            value: '/fixture/xdg-config',
            expected: '/fixture/xdg-config/monochromatic-dev/example-tool',
          },
          {
            kind: 'state',
            variable: 'XDG_STATE_HOME',
            value: '/fixture/xdg-state',
            expected: '/fixture/xdg-state/monochromatic-dev/example-tool',
          },
          {
            kind: 'data',
            variable: 'XDG_DATA_HOME',
            value: '/fixture/xdg-data',
            expected: '/fixture/xdg-data/monochromatic-dev/example-tool',
          },
          {
            kind: 'cache',
            variable: 'XDG_CACHE_HOME',
            value: '/fixture/xdg-cache',
            expected: '/fixture/xdg-cache/monochromatic-dev/example-tool',
          },
        ] as const).map(function mapXdgOverride(testCase,) {
          return it({
            name: `uses an absolute ${testCase.variable} on Linux and macOS`,
            fn: async () => {
              /**
               Folders resolved with one XDG override.
               */
              const folders = toolFolders({
                tool: TOOL_NAME,
                platform: 'linux',
                environment: { [testCase.variable]: testCase.value, },
                home: UNIX_HOME,
              },);
              expect(folders[testCase.kind],).toBe(testCase.expected,);
            },
          },);
        },),
        it({
          name: 'keeps a relative XDG variable on Linux and macOS',
          fn: async () => {
            /**
             Folders resolved with relative XDG overrides.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'linux',
              environment: {
                XDG_CONFIG_HOME: 'relative/config',
                XDG_STATE_HOME: 'relative/state',
                XDG_DATA_HOME: 'relative/data',
                XDG_CACHE_HOME: 'relative/cache',
              },
              home: UNIX_HOME,
            },);
            expect(folders,).toEqual({
              config: `relative/config/monochromatic-dev/${TOOL_NAME}`,
              state: `relative/state/monochromatic-dev/${TOOL_NAME}`,
              data: `relative/data/monochromatic-dev/${TOOL_NAME}`,
              cache: `relative/cache/monochromatic-dev/${TOOL_NAME}`,
            },);
          },
        },),
        it({
          name: 'falls back to the home folders when an XDG variable is empty or unset',
          fn: async () => {
            /**
             Folders resolved with empty overrides.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'linux',
              environment: {
                XDG_CONFIG_HOME: '',
                XDG_STATE_HOME: '',
                XDG_DATA_HOME: '',
                XDG_CACHE_HOME: '',
              },
              home: UNIX_HOME,
            },);
            expect(folders.config,).toBe(`/fixture/home/.config/monochromatic-dev/${TOOL_NAME}`,);
            expect(folders.state,).toBe(`/fixture/home/.local/state/monochromatic-dev/${TOOL_NAME}`,);
            expect(folders.data,).toBe(`/fixture/home/.local/share/monochromatic-dev/${TOOL_NAME}`,);
            expect(folders.cache,).toBe(`/fixture/home/.cache/monochromatic-dev/${TOOL_NAME}`,);
          },
        },),
        it({
          name: 'has no home fallback folder when the home folder is empty and no XDG variable is set',
          fn: async () => {
            /**
             Folders with an empty home and no XDG overrides.
             */
            const emptyHome = toolFolders({
              tool: TOOL_NAME,
              platform: 'linux',
              environment: {},
              home: '',
            },);
            expect(emptyHome,).toEqual({},);
          },
        },),
        it({
          name: 'keeps an XDG folder when the home folder is empty or absent',
          fn: async () => {
            /**
             Folders resolved with only an XDG configuration override.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'linux',
              environment: { XDG_CONFIG_HOME: '/fixture/xdg-config', },
              home: '',
            },);
            expect(folders.config,).toBe('/fixture/xdg-config/monochromatic-dev/example-tool',);
          },
        },),

        //endregion Linux and macOS

        //region Windows

        it({
          name: 'uses the Windows folders by default',
          fn: async () => {
            /**
             Folders resolved with the Windows folder variables.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'win32',
              environment: {
                APPDATA: WINDOWS_ROAMING,
                LOCALAPPDATA: WINDOWS_LOCAL,
              },
              home: WINDOWS_HOME,
            },);
            expect(folders,).toEqual({
              config: `C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\${TOOL_NAME}`,
              state: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
              data: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
              cache: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
            },);
          },
        },),
        ...([
          {
            kind: 'config',
            variable: 'XDG_CONFIG_HOME',
            value: String.raw`D:\shared\config`,
            expected: String.raw`D:\shared\config\monochromatic-dev\example-tool`,
          },
          {
            kind: 'state',
            variable: 'XDG_STATE_HOME',
            value: String.raw`D:\shared\state`,
            expected: String.raw`D:\shared\state\monochromatic-dev\example-tool`,
          },
          {
            kind: 'data',
            variable: 'XDG_DATA_HOME',
            value: String.raw`D:\shared\data`,
            expected: String.raw`D:\shared\data\monochromatic-dev\example-tool`,
          },
          {
            kind: 'cache',
            variable: 'XDG_CACHE_HOME',
            value: String.raw`D:\shared\cache`,
            expected: String.raw`D:\shared\cache\monochromatic-dev\example-tool`,
          },
        ] as const).map(function mapWindowsXdg(testCase,) {
          return it({
            name: `uses an absolute ${testCase.variable} on Windows`,
            fn: async () => {
              /**
               Folders resolved with one absolute Windows XDG override.
               */
              const folders = toolFolders({
                tool: TOOL_NAME,
                platform: 'win32',
                environment: {
                  APPDATA: WINDOWS_ROAMING,
                  LOCALAPPDATA: WINDOWS_LOCAL,
                  [testCase.variable]: testCase.value,
                },
                home: WINDOWS_HOME,
              },);
              expect(folders[testCase.kind],).toBe(testCase.expected,);
            },
          },);
        },),
        it({
          name: 'falls back to the Windows folders when an XDG variable is relative, drive-relative or empty',
          fn: async () => {
            /**
             Folders resolved with unusable XDG overrides.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'win32',
              environment: {
                APPDATA: WINDOWS_ROAMING,
                LOCALAPPDATA: WINDOWS_LOCAL,
                XDG_CONFIG_HOME: String.raw`relative\config`,
                XDG_STATE_HOME: 'C:shared',
                XDG_DATA_HOME: '',
                XDG_CACHE_HOME: 'relative/cache',
              },
              home: WINDOWS_HOME,
            },);
            expect(folders,).toEqual({
              config: `C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\${TOOL_NAME}`,
              state: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
              data: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
              cache: `C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,
            },);
          },
        },),
        it({
          name: 'joins a Windows folder with a trailing separator once',
          fn: async () => {
            /**
             Folders resolved with trailing separators on both Windows variables.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'win32',
              environment: {
                APPDATA: 'C:\\Users\\example\\AppData\\Roaming\\',
                LOCALAPPDATA: String.raw`C:\Users\example\AppData\Local/`,
              },
              home: WINDOWS_HOME,
            },);
            expect(folders.config,).toBe(`C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\${TOOL_NAME}`,);
            expect(folders.state,).toBe(`C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\${TOOL_NAME}`,);
          },
        },),
        it({
          name: 'has no folder on Windows without APPDATA or LOCALAPPDATA and no absolute XDG variable',
          fn: async () => {
            /**
             Folders resolved with no usable Windows folder variable.
             */
            const folders: ToolFolders = toolFolders({
              tool: TOOL_NAME,
              platform: 'win32',
              environment: {
                XDG_CONFIG_HOME: String.raw`relative\config`,
                XDG_STATE_HOME: String.raw`relative\state`,
                XDG_DATA_HOME: String.raw`relative\data`,
                XDG_CACHE_HOME: String.raw`relative\cache`,
              },
              home: WINDOWS_HOME,
            },);
            expect(folders,).toEqual({},);
          },
        },),
        it({
          name: 'does not use the home XDG folders on Windows when APPDATA and LOCALAPPDATA are absent',
          fn: async () => {
            /**
             Folders resolved with a Windows home and no folder variables.
             */
            const folders = toolFolders({
              tool: TOOL_NAME,
              platform: 'win32',
              environment: {},
              home: WINDOWS_HOME,
            },);
            expect(folders.config,).toBeUndefined();
            expect(folders.state,).toBeUndefined();
          },
        },),

        //endregion Windows
      ],
    },),
  ],
},);
