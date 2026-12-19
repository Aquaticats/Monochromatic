/**
 Build step that rewrites the generated `BROWSERS` block in the KWin script
 from {@link BROWSER_LAUNCH_COMMANDS}.

 Run by `pants --no-pantsd export-codegen //package/kwin/key-helper:build.generate`, which this package's
 `build` task runs before bundling. The script runs in Plasma's JavaScript
 runtime and cannot import TypeScript, so this makes the one table in
 `src/browsers.ts` reach the script's Ctrl+F4 remap as well as the daemon's
 Meta+N new-window override.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import { BROWSER_LAUNCH_COMMANDS, } from './browsers.ts';

//region Paths and markers

/**
 The KWin script whose browser block this step rewrites.
 */
const KWIN_SCRIPT_URL = new URL(
  '../kwin-script/contents/code/main.js',
  import.meta.url,
);

/**
 First line of the generated block, carried verbatim by the KWin script.
 */
const START_MARKER = '// BEGIN GENERATED BROWSER CLASSES';

/**
 Last line of the generated block, carried verbatim by the KWin script.
 */
const END_MARKER = '// END GENERATED BROWSER CLASSES';

//endregion Paths and markers

//region Rendering

/**
 Render the browser block the KWin script carries.

 @returns Lines of the block, from start marker through end marker

 @example
 ```ts
 renderBrowserBlock(); // ['// BEGIN GENERATED BROWSER CLASSES', 'var BROWSERS = [', ...]
 ```
 */
function renderBrowserBlock(): readonly string[] {
  return [
    START_MARKER,
    'var BROWSERS = [',
    ...Object.keys(BROWSER_LAUNCH_COMMANDS,)
      .map(function browserLiteral(browserClass: string): string {
        return `    ${JSON.stringify(browserClass,)},`;
      },),
    '];',
    END_MARKER,
  ];
}

//endregion Rendering

//region Rewriting the script

/**
 The KWin script as it is checked in.
 */
const scriptSource = await readFile(
  KWIN_SCRIPT_URL,
  'utf8',
);

/**
 The script's lines, split so the markers are matched as whole lines.
 */
const scriptLines = scriptSource.split('\n',);

/**
 Error raised when the KWin script has lost its generated block markers.
 */
const blockMarkerError = new Error(
  `cannot find the generated browser block markers in ${KWIN_SCRIPT_URL.pathname}`,
);

if (!scriptLines.includes(START_MARKER,)) {
  throw blockMarkerError;
}
if (!scriptLines.includes(END_MARKER,)) {
  throw blockMarkerError;
}

/**
 Line index of the generated block's first marker.
 */
const startLine = scriptLines.indexOf(START_MARKER,);

/**
 Line index of the generated block's last marker.
 */
const endLine = scriptLines.indexOf(END_MARKER,);

if (endLine <= startLine) {
  throw blockMarkerError;
}

/**
 The script with its generated block replaced by the rendered one.
 */
const updatedLines = [
  ...scriptLines.slice(
    0,
    startLine,
  ),
  ...renderBrowserBlock(),
  ...scriptLines.slice(endLine + 1,),
];

await writeFile(
  KWIN_SCRIPT_URL,
  updatedLines.join('\n',),
  'utf8',
);

//endregion Rewriting the script
