/**
 The text of a system monitor release's notes, with a placeholder where each value of the run goes: `@VERSION@`,
 `@SHA@`, `@RUN_URL@`, `@TAG@` and `@REPO@`.

 One paragraph is one line, because a release page shows every line break of its body.

 @module
 */

/**
 The release notes before the values are filled in, ending with a line break.

 @example
 ```ts
 const text = SYSTEM_MONITOR_NOTES_TEXT;
 ```
 */
export const SYSTEM_MONITOR_NOTES_TEXT: string = `${
  [
    'Monochromatic System Monitor @VERSION@, a **pre-release**. The project is under active development.',
    '',
    'Built by CI from commit @SHA@ ([workflow run](@RUN_URL@)). Source: [@TAG@](https://github.com/@REPO@/tree/@TAG@).',
    '',
    '[![#MadeWithSlint](https://raw.githubusercontent.com/slint-ui/slint/7577a165d15b7a097789cb7c417691ed3f8c1bcf/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)',
    '',
    '## Downloads',
    '',
    '- `system-monitor-@VERSION@-linux-x64.tar.gz`: for Linux on x86_64 (Intel and AMD 64-bit). Holds `bin/monochromatic-system-monitor`, `share/applications/monochromatic.system-monitor.desktop`, `LICENSE`, `LICENSES/`, `THIRD-PARTY-LICENSES.txt` and `INSTALL.txt`.',
    '- `system-monitor-@VERSION@-linux-arm64.tar.gz`: for Linux on ARM64 (aarch64), with the same contents.',
    '- `system-monitor-@VERSION@-third-party-licenses.txt`: the license notices of everything built into the program (see "Licenses"). Both executables carry the same notices.',
    '- `SHA256SUMS`: the SHA-256 of every file above.',
    '',
    'Nobody has started the ARM64 build on real hardware. [What is not tested](https://github.com/@REPO@/blob/@TAG@/package/system-monitor/app/README.md#what-is-not-tested) records what is untested in this version.',
    '',
    '## Install',
    '',
    'Pick the archive that matches `uname -m` (x86_64 or aarch64). Extract it and run `bin/monochromatic-system-monitor`. `INSTALL.txt` inside lists what the host must provide, including glibc 2.39 or newer, `libfontconfig.so.1`, a Wayland or X11 desktop and a Vulkan driver.',
    '',
    '## Licenses',
    '',
    "The program's own code is licensed under LGPL-3.0-or-later ([GNU Lesser General Public License, version 3 or later](https://github.com/@REPO@/blob/@TAG@/LICENSE)).",
    'Slint is used under the [Slint Royalty-free Desktop, Mobile, and Web Applications License, version 2.0](https://slint.dev/terms-and-conditions#royalty-free); the `#MadeWithSlint` badge at the top of this page is the attribution that license asks for.',
    'The complete source code of this release is the tree at [@TAG@](https://github.com/@REPO@/tree/@TAG@); every Rust crate from another project is published on crates.io under the name and version its notices give.',
    '',
    'The program carries the license notices of everything built into it. `monochromatic-system-monitor --licenses` prints them; the archive holds them as `THIRD-PARTY-LICENSES.txt`, and they are the file `system-monitor-@VERSION@-third-party-licenses.txt` here.',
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
