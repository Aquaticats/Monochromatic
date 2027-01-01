/**
 The `INSTALL.txt` text the Linux release archive carries.

 @module
 */

/**
 The `INSTALL.txt` text the Linux release archive carries.

 @example
 ```ts
 const text = LINUX_INSTALL_TEXT;
 ```
 */
export const LINUX_INSTALL_TEXT: string = `${[
  "Music Player for Linux (pre-release, built by CI)",
  "",
  "Run it in place:",
  "  ./bin/music-player /path/to/music-folder",
  "",
  "Install for your user (menu entry, icon and background launch):",
  "  mkdir -p ~/.local/bin ~/.local/share/applications ~/.local/share/dbus-1/services ~/.local/share/icons/hicolor/scalable/apps",
  "  cp -f bin/music-player ~/.local/bin/",
  "  cp share/applications/monochromatic.music-player.desktop ~/.local/share/applications/",
  "  sed \"s|^Exec=.*|Exec=$HOME/.local/bin/music-player|\" share/dbus-1/services/monochromatic.music-player.service > ~/.local/share/dbus-1/services/monochromatic.music-player.service",
  "  cp share/icons/hicolor/scalable/apps/music-player.svg ~/.local/share/icons/hicolor/scalable/apps/",
  "",
  "Needs a Wayland or X11 session, PipeWire, and fontconfig.",
  "The binary is linked against glibc of Ubuntu 24.04 or newer.",
  "",
  "Licenses: LICENSE is the program's license. THIRD-PARTY-LICENSES.txt lists the licenses of everything built",
  "into the program (bin/music-player --licenses prints the same text).",
].join('\n',)  }\n`;
