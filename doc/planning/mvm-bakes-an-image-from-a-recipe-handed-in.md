# A recipe somebody hands to mvm, and the image mvm bakes from it

Status:
unapproved and non-final.
Written by Claude on 2027-01-01T22:23:19-05:00.
The decision it follows is the owner's of 2027-01-01 at about 21:57 -05:00:
"The recipe is a file of this repository.
mvm gets it with a name,
bakes an image from it,
keeps it for 24 hours as today and can do that for any other repository too.
This account's default names our image,
so `mvm create` gives you the same ready machine as today.
Against:
mvm needs one more command (bake from a recipe) and one setting (which image is the default)."
That quote is acceptance of the shape only;
no owner acceptance of this plan's details is quoted.
Every claim about today's behaviour cites the line it rests on;
every proposed behaviour is a plan;
every claim about another program cites its own page.

[decision]: ../decision/run-commit-is-a-program-of-its-own-and-mvm-knows-no-git.md
[server-decision]: ../decision/mvm-has-one-server-for-each-account-like-bazel.md
[server-plan]: mvm-client-and-server.md
[default-images]: mvm-default-images-carry-the-repositorys-dev-tools.md
[run-commit-plan]: run-commit-as-a-program-of-its-own.md
[packer]: https://developer.hashicorp.com/packer/docs/v1.12.x/templates/hcl_templates/blocks/build/provisioner
[cloud-init]: https://docs.cloud-init.io/en/25.3/explanation/format.html
[nixos]: https://nixos.org/manual/nixos/stable/#sec-image-nixos-rebuild-build-image
[docker]: https://docs.docker.com/build/cache/invalidation/

## What this changes

- `mvm` stops reading this repository's `chromapm.lock.json` and stops asking Git for a branch.
  Today `storedImageRecipeDigestOf` finds the lock and can call `toolchainLockOnMain`
  (`package/mvm/cli/src/backend/stored-cloud-images/stored-image-recipe-choice.ts:155`,
  `package/mvm/cli/src/toolchain-lock-on-main.ts:35`).
- `mvm` gains `mvm bake <NAME> --recipe <PATH>` and one account setting,
  `defaultImage`.
- This repository writes its recipe files from its lock before handing them to `mvm`.
- The account's server keeps the named recipe and its images,
  re-bakes in the background,
  and keeps the default setting's line truthful.
- Old images keep serving until new ones are whole,
  so no day loses the ready machine.

## 1. What is there today, and whose lines each part is

### The recipe and image code today

- `package/mvm/cli/src/dev-tools-recipe.ts:96` builds one shell script and a digest.
  The digest covers the pins,
  package list,
  script,
  cleanup script,
  architecture,
  Ubuntu release and CachyOS container steps (`:144` to `:168`).
  `machineTracesRemovalScript` sits in the same file (`:201`).
- `dev-tools-recipe-shell-lines.ts:82` assembles the shell lines from the pins;
  `dev-tools-recipe-systems.ts:83` and `:174` hold the package names and install commands;
  `dev-tools-recipe-packages.ts:21` and `:98` hold the Ubuntu and CachyOS lists;
  `dev-tools-recipe-pins.ts:266` reads the lock and holds recorded releases (`:49`,
  `:121`,
  `:148`).
- `devToolsRecipeOf` takes `root` or `lockText` from the caller
  (`dev-tools-recipe.ts:96` to `:116`);
  `devToolsPinsOf` reads `chromapm.lock.json` (`dev-tools-recipe-pins.ts:289`).
  `toolchainLockOnMain` asks Git for `refs/heads/main:./chromapm.lock.json`
  (`toolchain-lock-on-main.ts:35`);
  `storedImageRecipeDigestOf` calls both (`stored-image-recipe-choice.ts:155` to `:198`).
  `devToolsLockRoot` finds the nearest lock or `MVM_DEV_TOOLS_LOCK_ROOT`
  (`dev-tools-image.ts:101`).
- Windows follows the same shape:
  `windows-dev-tools-recipe.ts:115` hashes pins,
  base template name and size,
  and the script;
  `windows-dev-tools-recipe.ts:187` reads `chromapm.lock.json` through `windows-dev-tools-pins.ts:237`;
  the PowerShell lines and helpers live in `windows-dev-tools-recipe-lines.ts` and
  `windows-dev-tools-recipe-helpers.ts`.
- The provider-neutral image rules sit in `package/mvm/cli/src/backend/stored-cloud-images/`:
  24 hours is `STORED_IMAGE_LIFETIME_MS` (`stored-image-lifetime.ts:32`),
  fresh is under 24 hours and expired is at or over 24 hours (`:134`,
  `:162`),
  `storedImagesAt` splits a listing (`:193`),
  `storedImageChoiceOf` chooses the recipe's image or the newest fresh one and says when to bake
  (`stored-image-recipe-choice.ts:85`),
  one bake per backend is `claimStoredImageBake` (`stored-image-bake-lock.ts:261`),
  and what a failed bake removes is `storedImageBakeRemovals`
  (`stored-image-bake-cleanup.ts:49`).
- Each backend has its own bake writer:
  Google Cloud (`backend/gcloud/stored-image-bake.ts:302`),
  Beam (`backend/beam/stored-image-bake.ts:324`),
  local libvirt and Podman templates (`dev-tools-template-bake.ts`,
  `backend/podman/default-image.ts:118`),
  the Windows layer (`windows-dev-tools-template.ts:7`),
  Hyper-V and UTM bases.
  Every one starts a bake through `startImageBakeInItsOwnUnit`
  (`start-an-image-bake-in-its-own-unit.ts:350`),
  which never waits for the bake.
- `package/mvm/run-commit-rust/src/lines_that_install_the_dev_tools/` is the first Rust copy of the same recipe data:
  package lists,
  systems,
  paths,
  pacman lines and the lock pins reader.
  Its top doc names the TypeScript files it replaces (`mod.rs` doc,
  lines 1 to 44).
  `recipe_pins_reading.rs:106` takes lock text as an argument and reads no file or environment.

### Lines that belong to the repository

- Package names,
  installed versions,
  archive addresses and checksums.
- The shell and PowerShell install lines,
  cleanups,
  oracles and manifest content.
- The generator that reads `chromapm.lock.json` and the recorded release constants.
- Today these are `dev-tools-recipe-*.ts`,
  `windows-dev-tools-recipe-*.ts`,
  `windows-dev-tools-pins.ts`,
  `dev-tools-image.ts`'s lock lookup,
  and `package/mvm/run-commit-rust/src/lines_that_install_the_dev_tools/`.
  They move out of `mvm` with the recipe generator.
- The manifest `/opt/mvm-dev-tools/manifest` and `C:\mvm-dev-tools\manifest` and
  the tools under `/opt/mvm-dev-tools` are the recipe's contract with this repository's callers.
  mvm only copies and runs the recipe,
  so it need not parse the manifest.

### Lines that belong to mvm

- Starting the bake machine on a backend,
  waiting for it,
  running the script,
  clearing machine traces before sealing,
  making and storing the image,
  naming and labelling it,
  keeping it for 24 hours and removing expired ones.
- Choosing an image for a create or run,
  starting one bake beside a create,
  one bake lock,
  and removing what a failed or interrupted bake made.
- Holding the caller's name and its image,
  the account's default image setting,
  and printing the output lines named here.
- The machine-traces removal is mvm's,
  though today its text starts in `dev-tools-recipe.ts:201`;
  it belongs to mvm because every image needs it,
  whatever its recipe.
  Its version is part of mvm's bake format digest.

### What judges whether a value is in the right place

A line that any repository's recipe could carry belongs to the recipe.
A line about a machine,
a provider,
an image name,
its age or its stored copy belongs to mvm.
A line about this repository's lock,
tools or manifest belongs to this repository's generator
or to the separate `run-commit` program,
never to mvm
([decision][decision],
[run-commit plan][run-commit-plan]).

## 2. What a recipe is

### Shape

A recipe handed to `mvm bake` is one file or a folder.

- One `.sh` file is a POSIX shell script run as root on Ubuntu or CachyOS.
- One `.ps1` file is a PowerShell script run as Administrator on Windows.
- A folder has `recipe.json` and its scripts and any files the scripts need.
  A small manifest:

```json
// package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools/recipe.json
{
  "ubuntu": { "base": "ubuntu", "script": "linux.sh" },
  "cachyos": { "base": "cachyos", "script": "linux.sh" },
  "windows": { "base": "windows", "script": "windows.ps1" }
}
```

The keys are the systems the recipe prepares.
`base` is a registry image name or a plain base template name.
`script` is relative to the folder.
The rest of the folder is copied into the guest under `/root/mvm-recipe` or `C:\mvm-recipe`,
and the script runs with that folder as its working directory.
mvm sets `MVM_SYSTEM`,
`MVM_ARCH` and `MVM_RECIPE_DIR` in the script's environment.

The script ends `0` when every step succeeded and nonzero when one failed.
It prints one line naming any step it starts or fails,
so the output shows the failing step.
It writes no machine identity or secrets;
mvm clears machine traces after it finishes
and before sealing.
A single script file is shorthand for a folder with one target:
`--system` picks the target,
defaulting to `ubuntu` for `.sh` and `windows` for `.ps1`.

### Ours, cut down to a few lines

Our repository hands in a folder with one Linux script for Ubuntu and CachyOS
and one PowerShell script for Windows.
The Linux script chooses `apt-get` or `pacman` from the system it finds:

```sh
# package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools/linux.sh (abridged)
#!/bin/sh
set -eu
node_version='<written from chromapm.lock.json>'
rust_version='<written from chromapm.lock.json>'
packages='<package names from this repository>'
echo 'mvm dev tools: step start node'
if command -v apt-get >/dev/null 2>&1; then
  apt-get --option Acquire::Retries=2 --yes --no-install-recommends install $packages
else
  pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed $packages
fi
# download each pinned archive, check its recorded sha256, unpack it
# write /opt/mvm-dev-tools/manifest naming digest and every release
echo 'mvm dev tools: step done node'
```

```powershell
# package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools/windows.ps1 (abridged)
$ErrorActionPreference = 'Stop'
$nodeVersion = '<written from chromapm.lock.json>'
Write-Output 'mvm dev tools: step start node'
# download, check sha256, unpack Git, PowerShell 7, Rust, Node, pnpm, cargo-nextest
# write C:\mvm-dev-tools\manifest naming digest and every release
Write-Output 'mvm dev tools: step done node'
```

The real file keeps every line the current recipe builders produce,
broken into the same steps so a failure names its step and prints the digest check.

### How a lock value gets into the recipe

The repository's generator reads `chromapm.lock.json` and the recorded release constants
and writes the scripts with every value substituted before it hands the folder to mvm.
The generator is a repository package outside mvm's program,
for example `package/mvm/dev-tools-recipe/`.
A value such as the Node release enters as the quoted word `node_version='...'`
in `linux.sh` and `$nodeVersion = '...'` in `windows.ps1`.
A checksum enters as the checksum line beside its archive URL.
mvm sees only the folder's bytes and reads no lock file.

The digest mvm computes from that folder is the name of the image:

- `sha256` over canonical JSON of `bakeFormatVersion`,
  the target's `base`,
  `system`,
  `architecture`,
  and every file's relative path and content digest,
  keeping the first 32 hexadecimal characters as today (`dev-tools-recipe.ts:144` to `:168`,
  `windows-dev-tools-recipe.ts:139` to `:154`).
- It does not include the caller's name,
  account,
  backend or the time the bake ran.
- A changed lock value changes the script bytes,
  so the digest changes.
- A changed base image or mvm's trace-clearing format changes the image name too.

### How the repository hands it in

The daily update or a person runs the generator,
then hands the folder to mvm:

```sh
# package/mvm/dev-tools-recipe/README.md
node package/mvm/dev-tools-recipe/src/write-recipe.ts
mvm bake monochromatic-dev-tools \
  --recipe package/mvm/dev-tools-recipe/dist/monochromatic-dev-tools
```

Another repository does the same with its own folder and its own name:
`mvm bake other-project --recipe ../other-project/mvm-recipe`.
Nothing in mvm knows where that folder came from.

## 3. The command and the setting

### The command, word for word

```text
mvm [--backend <BACKEND>] bake <NAME> --recipe <PATH> [--system <SYSTEM>]
```

- `NAME` is the account's name for this recipe and its image,
  letters,
  digits and hyphens,
  not one of the registry image names.
- `--recipe <PATH>` is a recipe file or folder as in section 2.
  mvm copies the accepted bytes under `~/.local/share/mvm/recipes/<NAME>/`,
  replacing the copy only when the new bake finishes and its image is whole.
- `--system <SYSTEM>` chooses one target of a folder recipe;
  it defaults to `ubuntu` for a shell script and `windows` for a PowerShell script,
  and is refused when a folder names several systems and none was chosen.
- `--backend <BACKEND>` resolves as on every other command.
  The command bakes on that one backend.
- A bake runs as a server command.
  Ctrl-C tells the server to end the bake,
  remove its machine,
  disk and partial image,
  and exit nonzero.
  A client that vanishes without Ctrl-C leaves the bake running in the server,
  with its output kept,
  as [the server decision][server-decision] says.
- A bake that fails removes everything it made:
  image if reached,
  then machine,
  then disk
  (`storedImageBakeRemovals`,
  `stored-image-bake-cleanup.ts:49`),
  and keeps the previous named recipe copy and its images untouched.
- Exit status is `0` when the image was made or already stood,
  `1` when a step failed,
  `130` when Ctrl-C ended it.

### What it prints while it bakes

One line at the start,
then one line for each mvm step,
and every line the recipe prints live with `recipe: ` before it:

```text
# terminal output of mvm bake monochromatic-dev-tools --recipe <PATH>
mvm: baking monochromatic-dev-tools for ubuntu on gcloud from recipe digest 0123456789abcdef0123456789abcdef
mvm: monochromatic-dev-tools: starting bake machine mvm-bake-... in us-east1 on spot from the plain ubuntu image
mvm: monochromatic-dev-tools: recipe: mvm dev tools: step start node
mvm: monochromatic-dev-tools: recipe: mvm dev tools: step done node 12.3s
mvm: monochromatic-dev-tools: clearing machine traces and sealing the image
mvm: monochromatic-dev-tools: making the image mvm-monochromatic-dev-tools-20270102t030000z-0123456789ab
```

### On success

```text
# terminal output on success
mvm: baked monochromatic-dev-tools (ubuntu, gcloud) as mvm-monochromatic-dev-tools-20270102t030000z-0123456789ab
```

### On a failing step

mvm prints the recipe's exit status and the last line the recipe printed,
which names the step,
then what it removed:

```text
# terminal output on a failing step
mvm: monochromatic-dev-tools: the recipe failed with exit status 1
mvm: monochromatic-dev-tools: last recipe line: mvm dev tools: step node failed with exit code 1
mvm: monochromatic-dev-tools: removed the bake machine mvm-bake-... and its disk and saved no image; nothing was kept
```

The command ends `1`.
The next create does not start the same failing recipe again until a new digest is handed in
or 24 hours pass,
matching the failed-bake mark today
(`dev-tools-template-bake.ts` failed mark,
`template.ts:221`,
`:252`).

### When two people bake the same at once

- One account has one server.
  A second `mvm bake` of the same name,
  digest,
  system and backend while the first runs does not make a second machine;
  it attaches to the running bake:

```text
# terminal output when a second bake of the same recipe starts
mvm: monochromatic-dev-tools for ubuntu on gcloud is already baking since 2027-01-02T03:00:00Z; showing that bake
```

It prints the running bake's remaining lines and ends with its status.
- A bake of another name or digest on the same backend while the first runs
  waits in the server's queue for the first to finish and says one line:

```text
# terminal output when another digest waits in the server queue
mvm: waiting for the running monochromatic-dev-tools bake before starting the new recipe
```

- Two accounts on one computer have separate servers and separate recipe copies,
  so both can bake the same recipe.
  That costs two bakes and two images;
  whichever finishes first is fresh and available to its account.
  No account reaches the other's server.

### The default image setting

- The setting lies in the account's own `~/.config/mvm/config.jsonc`,
  beside `hosts.jsonc` (`package/mvm/cli/src/backend/hosts/config.ts:292`):

```jsonc
// ~/.config/mvm/config.jsonc
{
  "defaultImage": "monochromatic-dev-tools"
}
```

- Only the account that owns that home folder may change it,
  by editing that file or by a script of that account.
  mvm reads it,
  never writes it,
  and a server refuses a peer of another user
  ([server plan][server-plan] "Two people on one computer do not reach each other's server").
  There is no system-wide setting.
- With no setting,
  `mvm create` uses the built-in `ubuntu` image as today
  (`package/mvm/cli/src/registry.ts:548`).
- `mvm create` prints exactly one line naming the setting and its state:

```text
# terminal output of mvm create with the default setting
mvm: default image monochromatic-dev-tools (config.jsonc); using stored image ... (2 hours old)
mvm: default image monochromatic-dev-tools (config.jsonc); no fresh image; booting plain ubuntu while a bake runs
mvm: default image monochromatic-dev-tools (config.jsonc); booting the old-recipe image while a bake runs
mvm: no default image is set; using the built-in ubuntu image
```

Each is one line;
the first matching state is printed.
`mvm --image another-name` names an image explicitly and prints the built-in line without consulting the setting.

## 4. What makes an image out of date, who bakes again, and what a run does meanwhile

### Out of date

An image baked from a named recipe is out of date when either holds:

- its digest differs from the named recipe's current digest;
- it is 24 hours old or older (`stored-image-lifetime.ts:32`,
  `:134`,
  `:162`).

The digest and age rule covers every backend that stores a named recipe image.
Images not made from a named recipe keep today's rules for their plain templates.

### Who bakes again and when

- `mvm bake` bakes now,
  by hand or from this repository's daily update after locks move.
- The server bakes by itself when a create or run meets an image that is missing,
  expired,
  or of another digest,
  and no bake of that recipe is already running.
  It starts one bake in the background and never makes the create wait for it.
- Nothing bakes on a day nobody makes a machine,
  as today ([default images][default-images]).
- The server removes expired images it meets on a listing and removes leftover resources of failed bakes;
  a failed bake is not retried by the next create until the recipe digest changes or 24 hours pass.

### What a run does meanwhile

- No fresh image of the named recipe stands:
  the create or run boots the plain base image and starts a bake beside it.
- A fresh image of another recipe stands:
  the create or run boots that image and starts a bake of the current recipe beside it.
- A fresh image of the current recipe stands:
  the create or run boots it and starts no bake.

### Measured from today's code: the first run of the day

No today path waits for a bake on the first run after an image ages out:

- Stored cloud image at 24 hours or older:
  `storedImagesAt` keeps only under-24-hour images in `fresh` and puts the rest in `expired`
  (`stored-image-lifetime.ts:162`,
  `:193` to `:233`);
  `gcloudBootImageOf` finds no chosen image and boots the plain Ubuntu family while starting a bake
  (`backend/gcloud/dev-tools-image-choice.ts:337` to `:359`).
  The bake starts after the machine is made and the create never waits
  (`backend/gcloud/create.ts:410` to `:413`,
  `start-an-image-bake-in-its-own-unit.ts:316` note and `:350`).
  So the first run uses neither the expired image nor a wait;
  it uses the plain image.
- Local libvirt dev-tools template:
  a standing template of another digest is chosen and booted,
  and a background bake starts beside it without waiting
  (`template.ts:185` to `:240`,
  `dev-tools-template-bake-start.ts:193` to `:195`).
  So the first run uses the old template and does not wait.
- Podman dev-tools image:
  the newest existing image is used whatever digest it carries,
  and a bake starts only when none stands (`backend/podman/default-image.ts:154` to `:170`).
  The first run uses the old image and starts no bake until an update runs.
- Windows libvirt layer:
  a create takes the newest layer whatever its digest and starts a bake only when none stands
  (`windows-dev-tools-template.ts:7` to `:13`).
  The first run uses the old layer and does not wait.
- Hyper-V base:
  a create uses a standing whole base at once and starts a bake beside it
  (`backend/hyper-v/windows-base.ts:7` to `:9`).
- UTM base:
  a base older than a day is used while a fresh one is made beside it;
  only a missing,
  damaged or other-recipe base makes a call wait
  (`backend/utm/utm-base.ts:2` to `:6`).

## 5. What the account's server does by itself

The server is the one [the server decision][server-decision] and [plan][server-plan] describe:
one per account,
started by the client,
no service manager needed and one used where it is there.

- It holds the named recipes and their digests,
  the default setting's image state,
  one bake per backend or name,
  and the output of a bake whose client left.
- It starts and follows bakes as runs;
  a bake goes on when the window that started it is gone,
  and the next client attaches and reads the kept output.
- It coalesces two calls for the same bake into one machine and one image,
  and queues a different bake behind a running one.
- It sweeps expired images it meets,
  removes failed or interrupted bake resources,
  and starts a replacement bake when a create needs one.
- It keeps the listing and provider sign-ins across commands,
  so a create checks for a fresh image without a new sign-in and without knowing any repository path or lock.
- It never reads a lock file,
  runs Git,
  or decides what a recipe installs.
  It only runs the bytes handed to it and records their digest.

## 6. Getting there without a day nobody has a ready machine

### Two ways beside each other

### Way A: keep the built-in recipe until the setting flips

`mvm` lands `bake`,
the named recipe copy and the default setting while the built-in `ubuntu`
dev-tools path keeps answering `mvm create` and `mvm update`.
The repository generator produces the new folder and the daily update runs `mvm bake`.
Creates with no `--image` keep the old path until the owner writes `defaultImage` in the account's config file;
then the new image answers,
and the built-in recipe code is deleted in the last piece.
Pros:
every caller keeps its ready machine through every step;
flipping back is deleting one line from `config.jsonc`;
the new image can be compared with the old one on the same jobs.
Cons:
two recipe paths live for some days;
mvm still reads the lock until the removal piece,
so that part of the decision waits for the last step.

### Way B: one cutover with the new images baked first

The recipe folder,
`mvm bake` and all backends land with the built-in recipe deleted in the same change;
the repository's daily update must have baked fresh named images for every system and backend
and the account's default setting must name the new recipe before the change lands.
Pros:
mvm stops reading lock and Git at once,
with one code path and least end state.
Cons:
any missing fresh image,
any expiry inside the landing window or any rollback puts callers on a plain machine or needs a code revert;
a stale cloud image expires after 24 hours,
so the window between pre-bake and landing is tight;
the ZFS suite,
`native.rented.try` and both GitHub jobs all lose their ready machine at once
if one backend's image was not kept.

Ranking:
A > B.
A beats B because it keeps every caller's ready machine and gives an instant way back by removing one setting;
its extra code is temporary and its last piece deletes it.
B is second because its end state is smallest,
but it makes all four callers depend on one pre-bake window that a 24-hour expiry can close.

### Callers and what they need

- ZFS guest tests:
  the rented archive runs `mvm run-commit`
  (`package/zfs/request-to-openzfs-kernel-device/e2e/building-the-add-tests-on-a-rented-machine.ts:230`);
  each guest runs `mvm create` with no image
  (`package/zfs/request-to-openzfs-kernel-device/e2e/create-the-machine-step.ts:345` to `:356`),
  and the guest preparation reads `/opt/mvm-dev-tools/manifest`
  (`package/zfs/request-to-openzfs-kernel-device/e2e/dev-tools-marker-for-the-guest.ts:12` to `:19`).
  The new recipe must keep that manifest and those tools;
  its cloud image is the gcloud default,
  and the local libvirt create uses the local default.
- `native.rented.try`:
  it asks `beam` then `gcloud` for `run-commit` with no image and no commit established elsewhere
  (`package/git-policy/cli.container-tests/src/remote_try_providers.rs:35`,
  `:106`),
  and reads the same `/opt/mvm-dev-tools` paths
  (`remote_prepare_dev_tools.rs:16`,
  `:27`).
  It gets the new image when the default setting names it.
- GitHub's rented jobs:
  `rust-checks-on-rented-machines.yml:80` runs `ci-rented-check.ts`,
  whose `mvm` call is `gcloud run-commit` with no image (`package/monorepo-task/core-exec/src/ci-rented-check.ts:176`);
  the ZFS workflow runs `ci-zfs-suite-on-rented-machines.ts`
  (`.github/workflows/git-wrapper-zfs-worktree-tests-on-rented-machines.yml:107`),
  reaching the same `run-commit`.
  The step that destroys a cancelled job's machines stays as it is
  (`rust-checks-on-rented-machines.yml:86`).
- `run-commit`:
  while it is still a command of mvm it uses the same default image.
  As its own program it asks mvm for the default image and keeps its own machine preparation
  for the releases the image lacks (`backend/run-commit/run-commit-toolchain.ts:110`).

### Landing order without a lost day

1.  Land the recipe format,
    generator,
    `mvm bake` and default setting with the setting absent.
2.  Bake the new named recipe on every backend and system the callers use,
   while old images stay whole;
    test with explicit `--image monochromatic-dev-tools`.
3.  Once a fresh new image stands,
    write `defaultImage` in the owner's account.
   Old images stay until a new one is whole and no machine uses them;
   unsetting the line restores the old path.
4.  Move `run-commit` to its own program and to the default image,
    then delete mvm's lock and Git reading.
5.  Delete the built-in recipe files and their tests.

## 7. Questions only the owner can answer

1.  Which systems does the default image name cover?
   Choices:
   - Every system and backend:
     one `defaultImage` name has Ubuntu,
     CachyOS and Windows targets
     and answers `mvm create`,
     `mvm --backend podman create` and `mvm --image windows`.
     At the keyboard,
     one line says the default image for every create,
     and one setting changes all.
   - Only Linux VM creates with no `--image`:
     Windows and Podman keep their built-in image names.
     At the keyboard,
     Windows and Podman creates print the built-in line;
     only plain VM creates print the default image line.
   The decision says this account's default names our image and `mvm create` gives the same ready machine;
   it does not say whether Windows and Podman count as the same default.
2.  Do local named images also expire after 24 hours,
    or stay until the next update?
   Choices:
   - All named images expire at 24 hours,
     as cloud images do today.
     At the keyboard,
     the first local create after a day may use the plain template or old fresh one
     while a bake runs,
     and disk use stays bounded.
   - Only cloud images expire at 24 hours;
     local templates and Podman images stay until an update bakes a new digest,
     as today (`template.ts:185` to `:240`,
     `backend/podman/default-image.ts:154`).
     At the keyboard,
     the first local create after a day is still fast on old tools,
     but stale tools can stay if the daily update stops.
3.  When two accounts bake the same recipe into one shared cloud project,
    should they share one bake?
   Choices:
   - Separate:
     each account's server bakes its own machine and image;
     at the keyboard,
     each person sees its own bake finish,
     and the project pays for two.
   - Shared:
     one account uses a fresh image another account baked,
     or waits for its bake;
     at the keyboard,
     the second person sees "using image baked by another account" or "another account's bake is running",
     and the project pays once but accounts see each other's images.
   The server decision puts one server per account and refuses a peer of another user;
   it does not decide whether provider-shared images should coordinate.

## 8. What others do

- Packer:
  a build goes from a source to an image through provisioners,
  and "Provisioners use builtin and third-party software to install and configure the machine image
  after booting" ([provisioner block][packer]).
  It also has an `error-cleanup-provisioner` that "will not run unless the normal provisioning run fails"
  and runs "before the instance is shut down" ([provisioner block][packer]).
  Take:
  our recipe is the provisioner script,
  while cleanup of a failed bake stays in mvm as the error cleanup step,
  so no recipe has to know how to remove its own machine.
- cloud-init:
  "A user-data script is a single script to be executed once per instance",
  run "relatively late in the boot process,
  during cloud-init's final stage" ([user-data formats][cloud-init]).
  Its modules declare whether they run once per instance,
  every boot or once ever
  ([user-data formats][cloud-init]).
  Take:
  the bake machine may pass the recipe through cloud-init once,
  and mvm must clear the cloud-init instance state before sealing,
  as it already does in the machine-trace script.
- Nix images:
  `nixos-rebuild build-image --image-variant amazon` builds a disk image from a declarative NixOS configuration,
  and the result appears as `/nix/store/<hash>-nixos-image-amazon-...`
  ([NixOS manual][nixos]).
  Take:
  the image's name should carry a hash of every input that made it,
  as our digest does;
  unlike Nix's declarative store paths,
  this repository's tools need imperative shell and PowerShell steps across two package managers and Windows,
  so the recipe stays scripts and the digest covers all their pinned values.
- Docker build:
  the builder compares each instruction against cached layers,
  and "if no cached layer matches the instruction exactly,
  the cache is invalidated" ([build cache invalidation][docker]).
  For `RUN` instructions,
  "the cache for `RUN` instructions isn't invalidated automatically between builds"
  ([build cache invalidation][docker]).
  Take:
  a recipe digest catches edited instructions but would not refresh what a script downloads
  from a mutable package mirror;
  the 24-hour expiry is what bounds that staleness,
  which is why both rules stand together.

## Pieces, one hour each

Each piece is one commit and one checkable result.
Pieces after a backend's recipe path can run in parallel once the recipe format is landed.

1.  Recipe format and digest.
   Add the folder and single-file loader,
    `base` and `script` checks,
    file copying and canonical digest.
   Check:
    unit tests for a folder,
    a single script,
    a changed value changing the digest,
    a missing file refused.
   Run `lint.types`,
    `lint.oxlint`,
    unit test and `monochromatic-lint` on changed files.
2.  This repository's recipe generator.
   Move the TypeScript recipe builders and pins into `package/mvm/dev-tools-recipe/`,
   with `write-recipe.ts` reading `chromapm.lock.json` and writing `recipe.json`,
    `linux.sh`,
    `windows.ps1`.
   Check:
    generated folder contains lock versions and checksums,
    and no file of `package/mvm/cli/src` is imported.
3.  The `bake` command and named recipe store.
   Add the parser word for word,
    server command,
    recipe copy under `~/.local/share/mvm/recipes/<NAME>/`,
   output lines,
    failure cleanup and exit statuses against a stand-in backend.
   Check:
    success,
    failing script,
    two callers at once and a killed client tests.
4.  Local libvirt template from a handed-in recipe.
   Make `template-linux.ts` and `dev-tools-template-bake*.ts` take the recipe instead of a lock root,
   keep start-beside-create and the failed-bake mark.
   Check:
    template name carries the recipe digest;
    a create with no template boots plain and starts one bake.
5.  Podman image from a handed-in recipe.
   Make `backend/podman/default-image.ts` build the image from the recipe bytes,
   tag it with the digest and keep the one-bake lock.
   Check:
    create uses the standing image and starts no bake;
    update bakes a changed digest.
6.  Windows libvirt layer from a handed-in recipe.
   Make `windows-dev-tools-*` recipe and template files take the PowerShell recipe and base,
   keep the plain templates untouched.
   Check:
    layer name carries the digest;
    a create with no layer boots plain and starts one bake.
7.  Google Cloud stored image from a handed-in recipe.
   Make `backend/gcloud/stored-image-bake*.ts` and `dev-tools-image-choice.ts` take the recipe,
   keeping 24-hour expiry,
    labels,
    one bake per backend and start-beside-create.
   Check:
    expired image is not chosen and one bake starts;
    recipe digest labels the image.
8.  Beam and AWS stored images from a handed-in recipe.
   Make `backend/beam/stored-image-*.ts` and `backend/aws/stored-image-*.ts` take the recipe with the same rules.
   Check:
    Beam template and AWS image are labelled with digest and made-at,
    and a refusal falls back to plain.
9.  Hyper-V and UTM bases from a handed-in recipe.
   Replace their lock-root digest reads with the named recipe digest;
    keep waiting rules as asked in question 2.
   Check:
    a standing old base is used without wait while a bake runs,
    and a missing base still bakes.
10. The default setting and `mvm create` line.
    Read `defaultImage` from `~/.config/mvm/config.jsonc`,
    apply it where question 1 decides,
    and print the one line for fresh,
    baking,
    other-recipe and absent states.
    Check:
    each of the four lines,
    and explicit `--image` bypasses the setting.
11. Server-owned bakes.
    Move bake start,
    attach,
    coalescing,
    queued second bake,
    kept output and expired-image sweep into the server.
    Check:
    two clients at once show one machine;
    a killed client's bake finishes and is attachable.
12. Repository daily update hands the recipe and flips the setting.
    Run the generator,
    `mvm bake` on each backend and system,
    then set `defaultImage` only after a fresh image stands.
    Check:
    a fixture home gets the setting after a successful bake and keeps no setting after a failed one.
13. Remove mvm's lock and Git reading for images.
    Delete `dev-tools-recipe-*`,
    `windows-dev-tools-recipe-*`,
    `windows-dev-tools-pins.ts`,
    `toolchain-lock-on-main.ts` and the lock branch of `storedImageRecipeDigestOf`;
    move any surviving constant to the recipe generator or `run-commit` program.
    Check:
    `rg 'chromapm\.lock|toolchainLockOnMain|devToolsLockRoot' package/mvm/cli/src` finds no bake or image choice code,
    and the tests moved with the files pass.
14. Try the new image with each caller.
    One piece per caller:
    ZFS guest tests,
    `native.rented.try`,
    `rust-checks-on-rented-machines`,
    and `run-commit`.
    Each runs on a rented machine with the default set in a disposable home.
    Check:
    the job reaches its first check and the log's first line names `default image monochromatic-dev-tools`.
15. Delete the built-in recipe and its tests.
    Remove the old default recipe path and any lock parameter left in image choice.
    Check:
    `mvm create` without a setting uses plain `ubuntu`;
    with `defaultImage` it uses the named recipe;
    the repository linter is clean.
