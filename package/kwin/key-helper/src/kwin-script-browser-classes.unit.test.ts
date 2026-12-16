/**
 Guards that the KWin script's Ctrl+F4 browser classes are the same set the
 daemon treats as browsers for Meta+N, and that both match the lowercased window
 class exactly.

 The KWin script runs in Plasma's JavaScript runtime and cannot import the
 TypeScript table, so the build writes its `BROWSERS` list from that table. This
 suite compares the checked-in script with the daemon's override table and
 drives the registered shortcut callback, so a stale list or a substring match
 fails here.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { NEW_WINDOW_OVERRIDES, } from '../dist/final/node/testing.mjs';

//region Fixtures
// Where the script lives, the shortcut and D-Bus names it uses, and the window
// classes the cases drive it with.

/**
 The KWin script this package ships and the build rewrites the browser list in.
 */
const KWIN_SCRIPT_PATH = join(
  import.meta.dirname,
  '..',
  'kwin-script',
  'contents',
  'code',
  'main.js',
);

/**
 Shortcut id the script registers for the Ctrl+F4 browser remap.
 */
const CLOSE_TAB_SHORTCUT = 'BrowserCloseTab';

/**
 Launch argument every browser entry in the override table carries.
 */
const BROWSER_LAUNCH_ARGUMENT = '--new-window';

/**
 D-Bus method that injects a key combo.
 */
const CLOSE_TAB_METHOD = 'SendKeys';

/**
 Combo the browser remap injects.
 */
const CLOSE_TAB_COMBO = 'ctrl+w';

/**
 D-Bus method that sends Neovim keys.
 */
const NVIM_KEYS_METHOD = 'SendNvimKeys';

/**
 Neovim key the script sends when Neovide is focused.
 */
const NEOVIDE_CLOSE_KEYS = '<F16>';

/**
 Window class whose Ctrl+F4 goes to Neovide.
 */
const NEOVIDE_CLASS = 'neovide';

/**
 Non-browser class that contains a browser name as a substring only.
 */
const SUBSTRING_ONLY_CLASS = 'not-a-firefox-window';

/**
 Non-browser class that names no browser at all.
 */
const NON_BROWSER_CLASS = 'someapp';

//endregion Fixtures

//region Reading the script
// Load the shipped script in a stub KWin environment and return both its
// browser list and the calls its Ctrl+F4 callback makes.

/**
 One D-Bus call the script made through its stub `callDBus`.
 */
type DbusCall = {
  /**
   Method the script called.
   */
  readonly method: string;
  /**
   Single argument the close-tab methods carry.
   */
  readonly argument: string;
};

/**
 The script's browser list and a way to run its Ctrl+F4 callback.
 */
type LoadedKwinScript = {
  /**
   Classes the script's `BROWSERS` array lists.
   */
  readonly browserClasses: readonly string[];
  /**
   Run the Ctrl+F4 callback for one focused window class.
   */
  readonly closeTab: (resourceClass: string) => readonly DbusCall[];
};

/**
 Load the KWin script in a fresh VM context with stand-ins for the KWin globals.

 @param source - The script's whole source text

 @returns The script's browser classes and its Ctrl+F4 callback driver

 @example
 ```ts
 const script = loadKwinScript({ source });
 script.closeTab('firefox');
 ```
 */
function loadKwinScript({ source }: {
  readonly source: string;
}): LoadedKwinScript {
  /**
   Shortcut callbacks the script registers, by shortcut id.
   */
  const shortcuts: Record<string, () => void> = {};
  /**
   D-Bus calls collected during one shortcut invocation.
   */
  const calls: DbusCall[] = [];
  /**
   Stub `workspace` the script registers its handlers on.
   */
  const workspace = {
    activeWindow: {
      resourceClass: '',
      desktopFileName: '',
    },
    windowActivated: {
      connect: function connectActivated(_handler: () => void): void {
        // The cases drive the shortcut directly, not focus changes.
      },
    },
    windowAdded: {
      connect: function connectAdded(_handler: () => void): void {
        // The cases drive the shortcut directly, not window additions.
      },
    },
  };
  /**
   Globals the Plasma runtime gives the script.
   */
  const sandbox = {
    workspace,
    registerShortcut: function registerShortcut(
      id: string,
      _title: string,
      _key: string,
      handler: () => void,
    ): void {
      shortcuts[id] = handler;
    },
    callDBus: function callDBus(
      _service: string,
      _path: string,
      _iface: string,
      method: string,
      argument: string,
    ): void {
      calls.push({
        method,
        argument,
      });
    },
  };
  /**
   The script's `BROWSERS` array, read as the script's completion value.
   */
  const scriptedClasses = runInNewContext(
    `${source}\n;BROWSERS;`,
    sandbox,
  ) as readonly unknown[];
  /**
   Browser classes as host strings.
   */
  const browserClasses = structuredClone(scriptedClasses,) as readonly string[];
  return {
    browserClasses,
    closeTab: function closeTab(resourceClass: string): readonly DbusCall[] {
      calls.length = 0;
      workspace.activeWindow = {
        resourceClass,
        desktopFileName: '',
      };
      /**
       Callback the script registered for Ctrl+F4.
       */
      const handler = shortcuts[CLOSE_TAB_SHORTCUT];
      if (handler === undefined) {
        throw new Error(`the script registered no ${CLOSE_TAB_SHORTCUT} shortcut`,);
      }
      handler();
      return [...calls,];
    },
  };
}

/**
 Sort class names so the comparison does not depend on table order.

 @param classes - Resource classes to sort

 @returns A sorted copy

 @example
 ```ts
 sortedClasses({ classes: ['z', 'a'] }); // ['a', 'z']
 ```
 */
function sortedClasses({ classes }: {
  readonly classes: readonly string[];
}): readonly string[] {
  return classes.toSorted(function byName(left: string, right: string): number {
    return left.localeCompare(right,);
  },);
}

/**
 Browser classes the daemon's new-window override table carries.

 @returns The override keys whose launch command asks for a new window

 @example
 ```ts
 browserOverrideClasses().includes('firefox');
 ```
 */
function browserOverrideClasses(): readonly string[] {
  return sortedClasses({
    classes: Object.entries(NEW_WINDOW_OVERRIDES,)
      .filter(function isBrowserOverride(
        entry: readonly [string, readonly string[]],
      ): boolean {
        return entry[1].includes(BROWSER_LAUNCH_ARGUMENT,);
      },)
      .map(function overrideClass(entry: readonly [string, readonly string[]]): string {
        return entry[0];
      },),
  },);
}

/**
 Read the checked-in KWin script and load it in the stub environment.

 @returns The loaded script

 @example
 ```ts
 const script = await readKwinScript();
 ```
 */
async function readKwinScript(): Promise<LoadedKwinScript> {
  return loadKwinScript({
    source: await readFile(
      KWIN_SCRIPT_PATH,
      'utf8',
    ),
  },);
}

//endregion Reading the script

//region Cases
// One list comparison and the callback's exact-match behavior.

await describe({
  name: 'the KWin script browser classes',
  children: [
    it({
      name: 'are the classes the daemon overrides for a new browser window',
      fn: async () => {
        /**
         The shipped script loaded with stubbed KWin globals.
         */
        const script = await readKwinScript();
        expect(sortedClasses({ classes: script.browserClasses, }),).toEqual(
          browserOverrideClasses(),
        );
      },
    },),
    it({
      name: 'remap every listed browser class to Ctrl+W, ignoring case',
      fn: async () => {
        /**
         The shipped script loaded with stubbed KWin globals.
         */
        const script = await readKwinScript();
        for (const browserClass of script.browserClasses) {
          /**
           Uppercased class, to prove the lookup lowercases before matching.
           */
          const remappedClass = browserClass.toUpperCase();
          /**
           D-Bus calls the shortcut callback made for this class.
           */
          const calls = script.closeTab(remappedClass,);
          expect(calls,).toEqual([
            {
              method: CLOSE_TAB_METHOD,
              argument: CLOSE_TAB_COMBO,
            },
          ],);
        }
      },
    },),
    it({
      name: 'do not remap a class that only contains a browser name',
      fn: async () => {
        /**
         The shipped script loaded with stubbed KWin globals.
         */
        const script = await readKwinScript();
        expect(script.closeTab(SUBSTRING_ONLY_CLASS,),).toEqual([],);
      },
    },),
    it({
      name: 'do not remap an unrelated non-browser class',
      fn: async () => {
        /**
         The shipped script loaded with stubbed KWin globals.
         */
        const script = await readKwinScript();
        expect(script.closeTab(NON_BROWSER_CLASS,),).toEqual([],);
      },
    },),
    it({
      name: 'keep Neovide mapped to the Neovim close key',
      fn: async () => {
        /**
         The shipped script loaded with stubbed KWin globals.
         */
        const script = await readKwinScript();
        expect(script.closeTab(NEOVIDE_CLASS,),).toEqual([
          {
            method: NVIM_KEYS_METHOD,
            argument: NEOVIDE_CLOSE_KEYS,
          },
        ],);
      },
    },),
  ],
},);

//endregion Cases
