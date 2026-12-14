# Published Linux archives for the project tools

The project made the release choice at 2026-12-13T11:56:32+00:00.
The four releases and their checksums are on GitHub.

## Which artifact to install

Use the GNU archive for glibc 2.39 or newer.
Use the static `musl` archive on Alpine.
Choose the archive that matches the host processor,
x86-64 or ARM64.
The [project lock](../../chromapm.lock.json) selects the artifacts and checksums.
Run `chromapm install --frozen-lockfile` to use its versions.

The release workflows in this older checkout still describe two GNU targets per job.
The following releases came from the main branch.
Codex checked the tags and the four Linux archives per tag on 2026-12-14.

- The [Cargo shadow](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.48) first shipped both static archives in `0.1.5-alpha.48`.
- The [pnpm shadow](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-pnpm-shadow-v0.1.3-alpha.10) first shipped both in `0.1.3-alpha.10`.
- The [search shadow](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.12) first shipped both in `0.2.3-alpha.12`.
- The installer first shipped both in the previous package line at `0.2.7-alpha.47`.
  The [first chromapm release under its current name](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.2) is `0.3.0-alpha.2`.

The original decisions,
build results and native checks are in the full record on `main` at
`doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md`.
