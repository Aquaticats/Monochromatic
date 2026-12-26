/**
 The `INSTALL.txt` text of the system monitor's Linux release archive, with `@MACHINE@` where the machine name
 (`x86_64` or `aarch64`) goes.

 @module
 */

/**
 The install notes of the archive, one line per entry, ending with a line break.

 @example
 ```ts
 const text = SYSTEM_MONITOR_INSTALL_TEXT.replaceAll('@MACHINE@', () => 'x86_64',);
 ```
 */
export const SYSTEM_MONITOR_INSTALL_TEXT: string = `${
  [
    'Monochromatic System Monitor for Linux @MACHINE@ (pre-release, built by CI)',
    '',
    'Run it in place:',
    '  ./bin/monochromatic-system-monitor',
    '',
    'Install for your user (command and menu entry):',
    '  mkdir -p ~/.local/bin ~/.local/share/applications',
    '  cp bin/monochromatic-system-monitor ~/.local/bin/',
    '  cp share/applications/monochromatic.system-monitor.desktop ~/.local/share/applications/',
    '  update-desktop-database ~/.local/share/applications     (optional)',
    'The menu entry starts the bare name monochromatic-system-monitor, so ~/.local/bin must be on PATH.',
    '',
    'Needs:',
    '  - Linux on @MACHINE@ with glibc 2.39 or newer (the glibc of Ubuntu 24.04), and libfontconfig (libfontconfig.so.1).',
    '  - A Wayland or X11 desktop.',
    '  - A Vulkan driver.',
    '',
    'Licenses: LICENSE is the project license (LGPL-3.0-or-later). LICENSES/ holds the license texts of the',
    'application. THIRD-PARTY-LICENSES.txt lists the licenses of everything built into the program, in full;',
    'bin/monochromatic-system-monitor --licenses prints the same text.',
  ].join('\n',)
}\n`;
