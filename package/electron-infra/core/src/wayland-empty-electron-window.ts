/**
 The empty Electron window that is the control of an Electron window's speed test: one sandboxed window on Wayland
 whose page is one line of HTML. Its source is written into the test's folder, so it names nothing outside its own
 parameters.

 @module
 */

import type {
  app,
  BrowserWindow,
} from 'electron';

//region The empty window

/**
 Opens the empty Electron window. Its source is written into a test's folder and started there by Electron.

 @param electron - the `electron` module of the app's main process

 @example
 ```ts
 await openTheEmptyElectronWindow(require('electron'));
 ```
 */
export async function openTheEmptyElectronWindow(electron: {
  readonly app: typeof app;
  readonly BrowserWindow: typeof BrowserWindow;
},): Promise<void> {
  /**
   Electron's app object.
   */
  const { app: electronApp, } = electron;
  /**
   Its command line switches.
   */
  const { commandLine, } = electronApp;
  commandLine.appendSwitch(
    'ozone-platform',
    'wayland',
  );
  electronApp.enableSandbox();
  await electronApp.whenReady();
  /**
   The window, sandboxed as the apps' windows are.
   */
  const shown = new electron.BrowserWindow({
    width: 800,
    height: 600,
    webPreferences: { sandbox: true, },
  },);
  await shown.loadURL('data:text/html,<p>empty window</p>',);
}

/**
 Main-process source of the empty Electron window, for writing into a test's folder and starting with Electron.

 @returns source the main process runs

 @example
 ```ts
 await writeFile(path, emptyElectronWindowSource());
 ```
 */
export function emptyElectronWindowSource(): string {
  return `(${openTheEmptyElectronWindow.toString()})(require('electron'));\n`;
}

//endregion The empty window
