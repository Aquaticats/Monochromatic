/**
 The `INSTALL.txt` text of the IDE's Linux release archive, with `@MACHINE@` where the machine name (`x86_64` or
 `aarch64`) goes.

 @module
 */

/**
 The install notes of the archive, one line per entry, ending with a line break.

 @example
 ```ts
 const text = IDE_INSTALL_TEXT.replaceAll('@MACHINE@', () => 'x86_64',);
 ```
 */
export const IDE_INSTALL_TEXT: string = `${
  [
    "Monochromatic IDE for Linux @MACHINE@ (pre-release, built by CI)",
    "",
    "Run it in place:",
    "  ./bin/monochromatic-ide /path/to/project",
    "  ./bin/monochromatic-ide             (opens your home folder)",
    "",
    "Install for your user (command and menu entry):",
    "  mkdir -p ~/.local/bin ~/.local/share/applications",
    "  cp bin/monochromatic-ide ~/.local/bin/",
    "  cp share/applications/monochromatic.ide.desktop ~/.local/share/applications/",
    "  update-desktop-database ~/.local/share/applications     (optional: lists it under \"Open with\" for folders)",
    "The menu entry starts the bare name monochromatic-ide, so ~/.local/bin must be on PATH.",
    "",
    "The program is one executable. It carries its syntax grammars, queries and license texts, and it unpacks the",
    "parsers it needs into $XDG_CACHE_HOME/monochromatic-ide (default ~/.cache/monochromatic-ide).",
    "",
    "Needs:",
    "  - Linux on @MACHINE@ with glibc 2.39 or newer (the glibc of Ubuntu 24.04), and libfontconfig (libfontconfig.so.1).",
    "  - A Wayland session. X11 was not checked. The program opens libwayland-client, libwayland-egl, libxkbcommon",
    "    and libEGL when it starts.",
    "  - A Vulkan driver for a hardware GPU (discrete or integrated). The program has no software renderer: a host",
    "    with only a CPU Vulkan driver such as lavapipe cannot start it.",
    "  - rg (ripgrep) on PATH for search.",
    "  - For language features: /usr/bin/bwrap with unprivileged user namespaces, and each language's server on PATH,",
    "    such as rust-analyzer. Without them the reader still works and a language action explains what is missing.",
    "  - A writable cache directory on a file system that allows running code (a noexec mount refuses the parsers;",
    "    set XDG_CACHE_HOME to another directory then).",
    "",
    "Licenses: LICENSE is the project license (LGPL-3.0-or-later). LICENSES/ holds the license texts of the",
    "application. THIRD-PARTY-LICENSES.txt lists the licenses of everything built into the program, in full;",
    "bin/monochromatic-ide --licenses prints the same text.",
  ].join('\n',)
}\n`;
