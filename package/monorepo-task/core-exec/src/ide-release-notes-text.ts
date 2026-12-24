/**
 The text of an IDE release's notes, with a placeholder where each value of the run goes: `@VERSION@`, `@SHA@`,
 `@RUN_URL@`, `@TAG@`, `@REPO@` and `@RUSTC@`.

 One paragraph is one line, because a release page shows every line break of its body.

 @module
 */

/**
 The release notes before the values are filled in, ending with a line break.

 @example
 ```ts
 const text = IDE_NOTES_TEXT;
 ```
 */
export const IDE_NOTES_TEXT: string = `${
  [
    "Monochromatic IDE @VERSION@, a **pre-release**. The project is under active development.",
    "",
    "Built by CI from commit @SHA@ ([workflow run](@RUN_URL@)) with @RUSTC@. Source: [@TAG@](https://github.com/@REPO@/tree/@TAG@).",
    "",
    "## Downloads",
    "",
    "- `ide-@VERSION@-linux-x64.tar.gz`: for Linux on x86_64 (Intel and AMD 64-bit). The program `bin/monochromatic-ide` (one executable that carries its syntax grammars, queries and license texts), its launcher entry `share/applications/monochromatic.ide.desktop`, the license texts, and `INSTALL.txt`.",
    "- `ide-@VERSION@-linux-arm64.tar.gz`: for Linux on ARM64 (aarch64), with the same contents.",
    "- `ide-@VERSION@-third-party-licenses.txt`: the license notices of everything built into the program (see \"Licenses\"). Both executables carry the same notices.",
    "- `SHA256SUMS`: the SHA-256 of every file above.",
    "",
    "There are no Windows, macOS or musl builds, and no Linux builds for other architectures. The program needs a Wayland session and a Vulkan driver for a hardware GPU.",
    "",
    "## What has been tested",
    "",
    "The maintainers have run the program on Linux x86_64 under Wayland only. The ARM64 archive is built and checked on a native ARM64 machine, but nobody has opened its window on ARM64 hardware.",
    "CI runs on machines with no display and no GPU, so it never opens a window. On each architecture it checks that the program prints its version, that the single executable embeds its runtime files and license texts byte for byte, that every linked Rust crate has a license text, that no software renderer is linked, that the executable needs only the shared libraries and the glibc version `INSTALL.txt` names, and that the archive unpacks to a program that prints the same notices.",
    "Expect problems and report them as issues.",
    "",
    "## Install",
    "",
    "Pick the archive that matches `uname -m` (x86_64 or aarch64). Extract it and run `bin/monochromatic-ide [PROJECT]`. `INSTALL.txt` inside lists what the host must provide and shows how to add a menu entry. It needs glibc 2.39 or newer (the glibc of Ubuntu 24.04), fontconfig, a Wayland session and a Vulkan hardware GPU driver.",
    "",
    "## Licenses",
    "",
    "The application is licensed under the [GNU Lesser General Public License, version 3 or later](https://github.com/@REPO@/blob/@TAG@/LICENSE).",
    "The program is built with the [Slint](https://slint.dev) toolkit, which this project uses under the GNU General Public License, version 3 only; the license texts are in `LICENSES/` of the archive.",
    "The complete source code of this release is the tree at [@TAG@](https://github.com/@REPO@/tree/@TAG@); every Rust crate it uses is published on crates.io under the name and version its notices give.",
    "",
    "The program carries the license notices of everything built into it: its own license texts, the font notices, Helix's license, a notice for every bundled grammar, and the license text of every Rust crate it is built from. `monochromatic-ide --licenses` prints them; the archive holds them as `THIRD-PARTY-LICENSES.txt`, and they are the file `ide-@VERSION@-third-party-licenses.txt` here.",
    "",
    "## Verify a download",
    "",
    "Every file is attested with GitHub build provenance. With the [GitHub CLI](https://cli.github.com/):",
    "",
    "```",
    "gh attestation verify <file> --repo @REPO@",
    "sha256sum --check --ignore-missing SHA256SUMS",
    "```",
  ].join('\n',)
}\n`;
