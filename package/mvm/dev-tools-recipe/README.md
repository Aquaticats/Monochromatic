# @monochromatic-dev/mvm-dev-tools-recipe

The recipe of this repository's ready-made dev-tools images,
written as a folder mvm can bake without knowing Git or `chromapm.lock.json`.

The generator reads `chromapm.lock.json` and the recorded release constants,
then writes `recipe.json`,
`linux.sh` and `windows.ps1` with every release,
address and checksum already substituted as text:

```sh
node package/mvm/dev-tools-recipe/src/write-recipe.ts \
  --windows-base <plain-windows-template>
mvm bake monochromatic-dev-tools \
  --recipe package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools
```

`--root` defaults to the repository root and `--out` to `package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools`.
`--system` (`ubuntu` by default,
or `cachyos`) and `--architecture` (`x64` by default,
or `arm64`) select the Linux script's packages and archives.
`--windows-base` names the plain Windows template whose file name and byte
length the PowerShell script's digest covers.

The Linux script installs the common dev tools on Ubuntu or CachyOS.
The PowerShell script installs them on Windows.
Both verify every archive's recorded sha256 and write a manifest naming the digest and every release.

Needs only some runs ask for stay out of the baked image:

- `desktop`,
  `pinned-tools`,
  `qml` and `windows-target` are not installed.
- `java` (the JDK) is not installed.

A run gets them afterwards through `mvm run-commit`:
its preparation reruns this recipe with the needs its command words or `--needs desktop`,
`--needs pinned-tools`,
`--needs qml` or `--needs windows-target` ask for.
`--needs desktop` also builds Orca 51.2 from GNOME's release under `/usr/local` when the
`orca` on `PATH` is older,
checked against the digest `src/orca-release.json` pins;
`src/dev-tools-recipe-orca-lines.ts` says how.
`--needs pinned-tools` runs the repository's `chromapm` from the checkout,
installs every tool of `chromapm.lock.json` into `/opt/mvm-dev-tools/pinned-tools`,
and links each program into `/usr/local/bin` where that name has no link yet.
`--needs java` installs only the JDK into the run's home under `~/.mvm/prepared-java`,
outside the image.
