/**
 The single owner of the browser resource classes.

 The daemon's new-window override table spreads {@link BROWSER_LAUNCH_COMMANDS}.
 The KWin script runs inside Plasma's JavaScript runtime and cannot import
 TypeScript, so the package build writes the keys of this table into the
 script's `BROWSERS` array. Add a browser resource class here and run
 `pants --no-pantsd export-codegen //package/kwin/key-helper:build` to update both the Meta+N launch
 override and the Ctrl+F4 remap.

 @module
 */

//region Browser table

/**
 Lowercased browser resource classes paired with the command that opens a new
 window in each.

 The key is the focused window's lowercased resource class; the value is the
 executable followed by its arguments.

 @example
 ```ts
 BROWSER_LAUNCH_COMMANDS.firefox // ['firefox', '--new-window']
 ```
 */
export const BROWSER_LAUNCH_COMMANDS: Record<string, readonly [
  string,
  ...string[]
]> = {
  librewolf: [
    'librewolf',
    '--new-window'
  ],
  firefox: [
    'firefox',
    '--new-window'
  ],
  'firefox-esr': [
    'firefox-esr',
    '--new-window'
  ],
  chrome: [
    'google-chrome',
    '--new-window'
  ],
  'google-chrome': [
    'google-chrome',
    '--new-window'
  ],
  chromium: [
    'chromium',
    '--new-window'
  ],
  'chromium-browser': [
    'chromium',
    '--new-window'
  ],
  brave: [
    'brave-browser',
    '--new-window'
  ],
  'brave-browser': [
    'brave-browser',
    '--new-window'
  ],
  edge: [
    'microsoft-edge',
    '--new-window'
  ],
  'microsoft-edge': [
    'microsoft-edge',
    '--new-window'
  ],
  vivaldi: [
    'vivaldi',
    '--new-window'
  ],
  'vivaldi-stable': [
    'vivaldi',
    '--new-window'
  ],
  opera: [
    'opera',
    '--new-window'
  ],
  helium: [
    'helium-browser',
    '--new-window'
  ],
};

//endregion Browser table
