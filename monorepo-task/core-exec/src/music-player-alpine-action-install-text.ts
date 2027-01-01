/**
 The `INSTALL.txt` text the Alpine release archive carries, before its `@ALPINE_BRANCH@` placeholder is filled.

 @module
 */

/**
 The `INSTALL.txt` text the Alpine release archive carries, before its `@ALPINE_BRANCH@` placeholder is filled.

 @example
 ```ts
 const text = ALPINE_INSTALL_TEXT;
 ```
 */
export const ALPINE_INSTALL_TEXT: string = `${[
  "Music Player for Alpine Linux (pre-release, built by CI)",
  "",
  "Install the runtime packages, as root:",
  "  apk add fontconfig font-dejavu pipewire-libs libgcc wayland-libs-client wayland-libs-egl libxkbcommon \\",
  "    mesa-egl mesa-gles mesa-dri-gallium alsa-lib",
  "",
  "Run it in place (a plain Alpine install creates no runtime directory, which Wayland needs):",
  [
    "  export XDG_RUNTIME_DIR=\"$",
    "{XDG_RUNTIME_DIR:-/tmp/runtime-$(id -u)}\"",
  ].join("",),
  "  mkdir -p \"$XDG_RUNTIME_DIR\" && chmod 700 \"$XDG_RUNTIME_DIR\"",
  "  ./bin/music-player /path/to/music-folder",
  "",
  "Install for your user (menu entry, icon and background launch):",
  "  mkdir -p ~/.local/bin ~/.local/share/applications ~/.local/share/dbus-1/services ~/.local/share/icons/hicolor/scalable/apps",
  "  cp -f bin/music-player ~/.local/bin/",
  "  cp share/applications/monochromatic.music-player.desktop ~/.local/share/applications/",
  "  sed \"s|^Exec=.*|Exec=$HOME/.local/bin/music-player|\" share/dbus-1/services/monochromatic.music-player.service > ~/.local/share/dbus-1/services/monochromatic.music-player.service",
  "  cp share/icons/hicolor/scalable/apps/music-player.svg ~/.local/share/icons/hicolor/scalable/apps/",
  "",
  "Needs Alpine @ALPINE_BRANCH@ or newer (musl libc) on x86_64 or aarch64, and a Wayland compositor.",
  "The X11 path is untested.",
  "Sound uses PipeWire when a daemon runs (apk add pipewire wireplumber) and the default ALSA device otherwise.",
  "The folder chooser needs a desktop portal or zenity; without either, pass the folder on the command line.",
  "",
  "Licenses: LICENSE is the program's license. THIRD-PARTY-LICENSES.txt lists the licenses of everything built",
  "into the program (bin/music-player --licenses prints the same text).",
].join('\n',)  }\n`;
