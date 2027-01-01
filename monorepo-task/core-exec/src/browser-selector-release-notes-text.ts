/**
 The text of a Browser Selector release's notes, with a placeholder where each value of the run goes: `@VERSION@`,
 `@SHA@`, `@RUN_URL@`, `@TAG@` and `@REPO@`.

 One paragraph is one line, because a release page shows every line break of its body.

 @module
 */

/**
 The release notes before the values are filled in, ending with a line break.

 @example
 ```ts
 const text = BROWSER_SELECTOR_NOTES_TEXT;
 ```
 */
export const BROWSER_SELECTOR_NOTES_TEXT: string = `${
  [
    'Browser Selector @VERSION@, a **pre-release**, built by CI from commit @SHA@ ([workflow run](@RUN_URL@)). Source: [@TAG@](https://github.com/@REPO@/tree/@TAG@).',
    '',
    'Browser Selector is for Linux computers with more than one browser or browser profile: when you open a link or a local web page, it asks which one should open it. One window opens per request; click a browser or profile to open the target, or use the arrow keys and Enter, or Escape to close.',
    '',
    '## Downloads',
    '',
    '- `browser-selector-@VERSION@-linux-x64.tar.gz`: for Linux on x86_64 (Intel and AMD 64-bit). Holds `monochromatic-browser-selector`, `monochromatic-browser-selector-server`, `monochromatic-browser-selector-file-pages-holder`, `monochromatic.browser-selector.desktop`, `README.md`, `LICENSES/`, `THIRD-PARTY-LICENSES.txt` and `INSTALL.txt`.',
    '- `browser-selector-@VERSION@-linux-arm64.tar.gz`: for Linux on ARM64 (aarch64), with the same contents.',
    '- `browser-selector-@VERSION@-third-party-licenses.txt`: the license notices of everything built into the programs (see "Licenses").',
    '- `SHA256SUMS`: the SHA-256 of every file above.',
    '',
    '## Install',
    '',
    'Pick the archive that matches `uname -m` (x86_64 or aarch64). Extract it and run `./monochromatic-browser-selector /path/to/page.html`; the three programs must stay side by side in one folder. Each program prints its name and the package version for `--version`. `INSTALL.txt` inside lists what the host must provide and shows how to install the programs, menu entry and default browser for your user.',
    '',
    'It needs Linux on x86_64 or aarch64 with glibc 2.39 or newer (the glibc of Ubuntu 24.04), a Wayland or X11 desktop, a browser registered with it to choose from, GIO 2.66 or newer (`libgio-2.0.so.0`, `libglib-2.0.so.0`, `libgobject-2.0.so.0`), `libsqlite3.so.0` and `libfontconfig.so.1`, and `gio` and `update-desktop-database` (desktop-file-utils) to register the menu entry and default browser.',
    '',
    '## Licenses',
    '',
    '`LICENSES/` holds the GNU LGPL and GPL texts, and `README.md` describes the programs. The programs\' own code is LGPL-3.0-or-later; Slint is used under GPL-3.0-only, so the combined program is distributed under GPL-3.0. `THIRD-PARTY-LICENSES.txt` lists the licenses of everything built into the programs, in full; it is the file `browser-selector-@VERSION@-third-party-licenses.txt` here.',
    '',
    '## Verify a download',
    '',
    'Every file is attested with GitHub build provenance. With the [GitHub CLI](https://cli.github.com/):',
    '',
    '```',
    'gh attestation verify <file> --repo @REPO@',
    'sha256sum --check --ignore-missing SHA256SUMS',
    '```',
  ].join('\n',)
}\n`;
