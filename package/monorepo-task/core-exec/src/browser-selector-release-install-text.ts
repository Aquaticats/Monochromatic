/**
 The `INSTALL.txt` text of the Browser Selector's Linux release archive, with `@MACHINE@` where the machine name
 (`x86_64` or `aarch64`) goes.

 @module
 */

/**
 The install notes of the archive, one line per entry, ending with a line break.

 @example
 ```ts
 const text = BROWSER_SELECTOR_INSTALL_TEXT.replaceAll('@MACHINE@', () => 'x86_64',);
 ```
 */
export const BROWSER_SELECTOR_INSTALL_TEXT: string = `${
  [
    'Browser Selector for Linux @MACHINE@ (pre-release, built by CI)',
    '',
    'Run it in place:',
    '  ./monochromatic-browser-selector /path/to/page.html',
    'The three programs must stay side by side in one folder.',
    '',
    'Install for your user (programs, menu entry and default browser):',
    '  install --directory --mode=755 "$HOME/.local/bin" "$HOME/.local/share/applications"',
    '  install --mode=755 monochromatic-browser-selector-file-pages-holder "$HOME/.local/bin"',
    '  install --mode=755 monochromatic-browser-selector-server "$HOME/.local/bin"',
    '  install --mode=755 monochromatic-browser-selector "$HOME/.local/bin"',
    '  install --mode=644 monochromatic.browser-selector.desktop "$HOME/.local/share/applications"',
    '  sed --in-place "s|Exec=monochromatic-browser-selector %u|Exec=$HOME/.local/bin/monochromatic-browser-selector %u|" "$HOME/.local/share/applications/monochromatic.browser-selector.desktop"',
    '  update-desktop-database "$HOME/.local/share/applications"',
    '  gio mime x-scheme-handler/http monochromatic.browser-selector.desktop',
    '  gio mime x-scheme-handler/https monochromatic.browser-selector.desktop',
    '  gio mime text/html monochromatic.browser-selector.desktop',
    '  gio mime application/xhtml+xml monochromatic.browser-selector.desktop',
    'The desktop entry names the client by its full path; if that path holds a space, a percent sign, a quote or',
    'another character the desktop entry rules give a meaning, use the shell form of Exec that the install task writes.',
    'Where XDG_DATA_HOME names an absolute folder, use it in place of $HOME/.local/share.',
    'Uninstall removes the three programs and the desktop entry; choose another browser afterwards.',
    '',
    'Needs:',
    '  - Linux on @MACHINE@ with glibc 2.39 or newer (the glibc of Ubuntu 24.04).',
    '  - A Wayland or X11 desktop, and a browser registered with it to choose from.',
    '  - GIO 2.66 or newer (libgio-2.0.so.0, libglib-2.0.so.0, libgobject-2.0.so.0), libsqlite3.so.0 and',
    '    libfontconfig.so.1.',
    '  - gio and update-desktop-database (desktop-file-utils) to register the menu entry and default browser.',
    '',
    'Licenses: LICENSES/ holds the GNU LGPL and GPL texts. README.md describes the programs.',
    'THIRD-PARTY-LICENSES.txt lists the licenses of everything built into the programs, in full.',
    "The programs' own code is LGPL-3.0-or-later; Slint is used under GPL-3.0-only, so the combined program is",
    'distributed under GPL-3.0.',
  ].join('\n',)
}\n`;
