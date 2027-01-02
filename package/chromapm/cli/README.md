# chromapm

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Installs the tools a toolchain plan locks,
links the programs their rows declare,
starts them through a launcher that checks the tree's lock,
and cleans the stores it fills.
It owns this repository's plan,
`chromapm.plan.jsonc`,
and the lock it writes from it,
`chromapm.lock.json`.
A checkout's store is `<data home>/monochromatic-dev/toolchain`,
and the machine-wide one is `<data home>/monochromatic-dev/toolchain-global`.

The command names follow pnpm.
The [command guide](#command-names-follow-pnpm) explains how they apply to development tools.

- `install` (alias `i`) and `add` bring the lock's tools to this machine:
  `add` is the spelling that requires at least one request on its command line,
  and `install` given tools does the same work.
  `install --frozen-lockfile --background` does only local work and starts one worker for the missing locked tools
  and the pnpm relink of a copied folder,
  and `fetch status [--folder <folder>]` reports that worker's work (see "Background downloads and fetch status").
  `install --folder <folder>` works on that checkout instead of the one the command was started in.
  `install --failed-tools-keep-their-rows-of <old lock file> --write-failed-tools <json file>`
  puts back in the lock the row each tool that could not be installed has in `<old lock file>`
  (a tool the old lock does not name loses its row) while every other row stays new,
  always writes the failed tools and their reasons to `<json file>` as JSON,
  and ends 0 when every failed tool was held back this way.
- `update` (aliases `up` and `upgrade`),
  `outdated`,
  `list` (alias `ls`) and `bin` move,
  compare and print the versions and the directory the executables are linked into.
- `use` switches one program of a tool of the lock to a program built from the checkout,
  or switches it back to the released program
  (`chromapm use <tool> --program <file>` and `chromapm use <tool> --released`).
- `store status` checks a downloaded archive against the lock,
  `store prune` deletes what a store keeps no more,
  and `cache delete` cleans cargo's registry cache.
- `cache-folders` prints the cache,
  store and build folders of `uv`,
  `cargo` and `pnpm`
  for its environment.
- `allow` shows the folders a checkout's list adds to `PATH`,
  asks,
  and records that this computer allows the list,
  or with `--same-allowance-as <folder>` records that this folder may do what that folder may,
  while `forbid` takes those allowances back and writes its no-borrow marker.
- `forget` drops a folder from the record of folders chromapm installed for,
  and removes the private allowance of a folder that is gone.
- `init` puts the hook that follows a checkout's folders on `PATH` into the shells' start files,
  or prints it for one shell,
  and `doctor` reports a shell without that line,
  a line whose `chromapm` a new terminal cannot find,
  or a start-file block that loads an old `.cache/path` file.
- `setup` writes the two user units that start one store's cleanup pass.
- `catalog-specifiers --folder <folder> --which [--unfinished] [--all-tracked <file>]` names the paths whose
  snapshot bytes the check wants,
  and `catalog-specifiers --folder <folder>` judges those framed bytes against the workspace catalog and
  prints one JSON object per finding.
- `leaves-out` prints the NUL-terminated relative paths of package and build state a copy may leave out,
  with no network and no Git command.
- `package-links --folder <destination> --from <source> [--leave-out <relative>]...`
  copies the package links of `<source>` into `<destination>`,
  rewriting links whose targets lie in the source and keeping outside targets,
  with no program started,
  no connection opened and no account record written.

Every command that reads a plan,
a lock or a store takes `--global` to act on the machine-wide pair instead of a checkout's,
and every prune takes `--lockfile <file>` for a lock a checkout `git` does not list.

## What it does

The recordings use an invented plan for a tool named `trimly`,
which does not exist.
A stand-in HTTPS server in the invented home serves the lock's download URL,
and the lock's SHA-256 is the hash of the stand-in file.
In the install recording,
the invented home's `.bashrc` creates a certificate for the stand-in server,
starts it on loopback with `openssl s_server`,
trusts that certificate and adds the exposure folder to `PATH`.

Install the tools a lock names,
link their programs and run one:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/install-a-locked-tool-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/install-a-locked-tool-in-zsh-still-light.svg">
<img src="asset/readme/install-a-locked-tool-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: chromapm shows an invented plan and lock, installs the locked tool from a local stand-in server, runs trimly, and chromapm list reports it in sync.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/install-a-locked-tool-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/install-a-locked-tool-in-bash-still-light.svg">
<img src="asset/readme/install-a-locked-tool-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: chromapm shows an invented plan and lock, installs the locked tool from a local stand-in server, runs trimly, and chromapm list reports it in sync.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/install-a-locked-tool-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/install-a-locked-tool-in-fish-still-light.svg">
<img src="asset/readme/install-a-locked-tool-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: chromapm shows an invented plan and lock, installs the locked tool from a local stand-in server, runs trimly, and chromapm list reports it in sync.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/install-a-locked-tool-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/install-a-locked-tool-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/install-a-locked-tool-in-pwsh-still-light.svg">
<img src="asset/readme/install-a-locked-tool-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: chromapm shows an invented plan and lock, installs the locked tool from a local stand-in server, runs trimly, and chromapm list reports it in sync.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Keep a plan and its lock in agreement and update declaration fields without the network:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/check-and-update-the-lock-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-and-update-the-lock-in-zsh-still-light.svg">
<img src="asset/readme/check-and-update-the-lock-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: chromapm refuses a plan whose bins changed and names the offline command, rewrites the lock offline, and then verifies the digest.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/check-and-update-the-lock-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-and-update-the-lock-in-bash-still-light.svg">
<img src="asset/readme/check-and-update-the-lock-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: chromapm refuses a plan whose bins changed and names the offline command, rewrites the lock offline, and then verifies the digest.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/check-and-update-the-lock-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-and-update-the-lock-in-fish-still-light.svg">
<img src="asset/readme/check-and-update-the-lock-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: chromapm refuses a plan whose bins changed and names the offline command, rewrites the lock offline, and then verifies the digest.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/check-and-update-the-lock-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-and-update-the-lock-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-and-update-the-lock-in-pwsh-still-light.svg">
<img src="asset/readme/check-and-update-the-lock-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: chromapm refuses a plan whose bins changed and names the offline command, rewrites the lock offline, and then verifies the digest.">
</picture>
</a>

</details>

A plan whose `bins` changed fails the frozen check,
which names `chromapm install --lockfile-only --offline`;
that command rewrites the lock and keeps every resolved version.

Check a downloaded file against the lock before running it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/verify-a-downloaded-archive-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/verify-a-downloaded-archive-in-zsh-still-light.svg">
<img src="asset/readme/verify-a-downloaded-archive-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: chromapm store status hashes a downloaded stand-in file and reports that its SHA-256 matches the lock for trimly 1.4.0 on linux-x64.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/verify-a-downloaded-archive-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/verify-a-downloaded-archive-in-bash-still-light.svg">
<img src="asset/readme/verify-a-downloaded-archive-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: chromapm store status hashes a downloaded stand-in file and reports that its SHA-256 matches the lock for trimly 1.4.0 on linux-x64.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/verify-a-downloaded-archive-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/verify-a-downloaded-archive-in-fish-still-light.svg">
<img src="asset/readme/verify-a-downloaded-archive-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: chromapm store status hashes a downloaded stand-in file and reports that its SHA-256 matches the lock for trimly 1.4.0 on linux-x64.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/chromapm/cli/asset/readme/verify-a-downloaded-archive-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/verify-a-downloaded-archive-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/verify-a-downloaded-archive-in-pwsh-still-light.svg">
<img src="asset/readme/verify-a-downloaded-archive-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: chromapm store status hashes a downloaded stand-in file and reports that its SHA-256 matches the lock for trimly 1.4.0 on linux-x64.">
</picture>
</a>

</details>

## Project and account configuration

Keep `chromapm.plan.jsonc` and `chromapm.lock.json` together.
Account-wide files live in `$XDG_CONFIG_HOME/monochromatic-dev/toolchain`,
or `~/.config/monochromatic-dev/toolchain` when the variable is unset.
The plan,
lock and installation records use the same manager names,
`pnpm` and `uv`.
The repository bootstraps the single `chromapm` binary from a verified archive tagged `monochromatic-chromapm-v<version>`.
Each store keeps its own install marker and service.

For a new plan without a lock,
`chromapm update` resolves the tools.
Add `-g` for the account.
This can change floating versions.
Use `chromapm install --frozen-lockfile` to check an already migrated pair and install its tools.
Run `chromapm setup` for each scope that used automatic cleanup.
A manual `chromapm store prune --dry-run` previews store cleanup.
Use `chromapm prune --dry-run` to preview removals by package managers.

## Using installed Linux packages

On a writable Linux system,
`chromapm install` uses a tool you already have in `/usr/bin`
without putting an exposure link for it in the scope's exposure folder.
Commands call it by name,
which reaches the distribution program on `PATH`,
and links stay only for tools `chromapm` installs itself.
An install also removes an exposure link an earlier release made for a distribution-supplied tool.
It reads the local package records on Arch and CachyOS,
Debian and Ubuntu,
and Alpine.

For example,
if the lock pins ripgrep 16.0.0 and Arch lists `ripgrep 16.0.0-2` as the owner of `/usr/bin/rg`,
`chromapm install` downloads nothing and leaves no `.cache/chromapm-bin/rg` link,
and `rg` runs the distribution's `/usr/bin/rg`.
The distribution revision can differ.
Every primary command of a tool must belong to the same matching package.
If one of `uv` and `uvx` is missing,
both use the managed installation.
This choice leaves the plan and lock portable.

A row may declare `"options": { "systemPackage": "nodejs" }`.
On a mutable Linux that row is satisfied by the named distribution package at any version,
not only the version the lock records.
Every primary command of the row must still belong to that one package.
When the system has none of its commands,
`chromapm install` installs that package:
through the package manager directly when chromapm was launched with `sudo`,
else through password-free `sudo --non-interactive`,
else through the desktop authorization prompt such as `pkexec`,
else it prints the exact command to copy.
The failed row stays unavailable and the install reports failure after checking independent tools.
If a launch through `sudo` cannot return to the caller's account,
the install stops before another row can write under the wrong identity.
The desktop prompt is skipped inside an agent run or without a desktop session.
Every command is named in the output before it runs.
A missing system command never falls back to the locked archive on a mutable Linux.
The install removes the managed copies of a row the distribution supplies
and every link that resolved to one of those copies.
A managed copy a running process of this account still executes or maps is kept instead,
with one warning line naming the copy and how many processes hold it,
and a later install removes it once no process executes or maps it.
A process whose record this run cannot read is skipped and named in one warning line.
The repository's `node` row declares `systemPackage: "nodejs"`
and lists `node` alone because this repository installs package tools with `pnpm`.

`chromapm list` reports matching packages and checks the links:
a distribution-supplied tool has no link,
and an existing link for one of its commands,
or a missing link for a tool `chromapm` manages,
is drift.
After a system upgrade,
run `chromapm install --frozen-lockfile` to repair drift.
For account tools,
use `chromapm list -g` and `chromapm install -g --frozen-lockfile`.
If a pnpm or uv command earlier on `PATH` still wins,
the warning names the existing command and the preferred path.
You can run that path directly or put its directory earlier on `PATH`.
The install leaves your shell configuration and the other manager's command alone.

Read-only and OSTree installations,
unsupported or incomplete package records,
and a tool with another upstream version keep the normal managed installation,
except a `options.systemPackage` row on a mutable Linux as described above.
The same applies to macOS,
project releases,
SDKs and tools with environment or setup requirements.
See the [selection rules](../../../doc/decision/chromapm-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500).

## Folders a checkout adds to PATH

`chromapm install` writes one list of folders for a checkout,
`<checkout>/.chromapm/environment.list`.
It is plain text:
one folder to a line,
relative to the checkout,
in `PATH` order.
A shell reads it line by line without `jq`,
without a regular expression and without starting a program,
and the lines hold no comments and no blank lines.
The writer replaces the file in one step,
through a temporary beside it and a rename,
only when its bytes change.
It never writes a folder outside the checkout,
a folder holding a line break,
or one holding a colon.
A shell hook finds the checkout from the current folder upwards,
looking for the nearest folder that holds `.chromapm/environment.list`.

A checkout's plan names folders that are not chromapm's own in `environment.folders`,
a list of checkout-relative paths.
One whole `/`-separated segment may be `*`,
which stands for the existing folders at that position,
sorted by name.
`package/*/*/node_modules/.bin` names this repository's package command folders.

```jsonc
// chromapm.plan.jsonc
{
  "schemaVersion": 1,
  "tools": {},
  "environment": {
    "folders": ["scripts", "package/*/*/node_modules/.bin"],
  },
}
```

A project without tools may hold only the `environment` part,
and may leave `tools` out.
When the plan declares at least one tool,
chromapm's own command folder,
`.cache/chromapm-bin`,
stands first in the list without the plan naming it.
A plan that names it among its `folders` says itself where it stands,
for a checkout with commands that must win over the locked programs.
A folder named literally is left out while it does not exist;
a `*` matches only existing folders.

What this computer allows is kept in the person's state folder,
`${XDG_STATE_HOME:-$HOME/.local/state}/monochromatic-dev/allowed-lists`.
For a checkout whose physical path is `/home/me/project`,
its allowed copy is the file `.../allowed-lists/home/me/project/list`.
The physical path of the checkout is laid out as folders below `allowed-lists`,
with its leading `/` left out,
and the file inside that folder is named `list`.
The file holds a copy of the exact bytes of `.chromapm/environment.list` that a person allowed.
A shell hook compares the two files byte for byte,
so a list counts only when the two files are the same.
The hook needs no hash,
no program and no search in a common record file.
The folders from `monochromatic-dev` down to the copy are mode `0700`,
the `list` file,
the `same-allowance-as` record and the `forbidden` marker are mode `0600`,
and each is written in one step,
through a temporary beside it and a rename.
Two installs at the same time in different checkouts write different files,
so each copy stays and no lock is needed.
A path laid out this way has no name length limit of its own,
and a tab or any other character a folder name may hold is no problem.
`chromapm install` copies the list it just wrote to the checkout's allowed copy,
so running `install` in a checkout allows that checkout's list.
A list that came with a downloaded project and was not written by `install` here has no allowed copy,
so its folders do not follow `cd` until a person allows it.
`chromapm allow` finds the checkout from the current folder upwards,
by the nearest folder that holds `.chromapm/environment.list`,
so it works in a downloaded project that has only that file and no `chromapm.plan.jsonc`.
It shows every folder in the list in plain words,
asks for a yes or no answer,
and copies the list bytes to the checkout's allowed path on a yes;
`chromapm allow --yes` answers for a script without asking.
`chromapm allow --same-allowance-as <folder>` records that this folder may do what `<folder>` may.
The record is the file `same-allowance-as` beside this folder's allowed copy,
holding the donor folder's physical path.
The command writes it only when the donor's own folders list has a matching allowed copy,
so a donor that only borrows lends nothing,
and `chromapm install --same-allowance-as <folder>` writes the same record after an install.
A downloaded folder cannot write that record because it stands in the person's private state folder;
neither a `.git` file nor a record inside the folder grants anything.
`chromapm forbid` finds the checkout the same way,
removes its allowed `list` file and any `same-allowance-as` record,
and writes a `forbidden` marker beside them.
The marker stops borrowing there until `chromapm allow` or `chromapm install` clears it.
Worktrees that exist before this record have their own allowed copy from the `chromapm install` the old wrapper ran there,
so their own list keeps their tools;
a folder with no allowed copy of its own borrows with one `chromapm allow --same-allowance-as <main folder>`.
`chromapm install` and `chromapm allow` record each folder installed for in
`<data home>/monochromatic-dev/chromapm/installed-folders`,
one file per folder holding its physical path,
its parent folder's device number and inode,
and the tool rows its lock named.
`chromapm forget <folder>` drops that folder's entry.
When the folder is not there,
it also removes that folder's `list` and `same-allowance-as` files,
and then each folder above them that is empty up to `allowed-lists`,
while a `forbidden` marker stays;
when the folder still stands it keeps the allowance as before.
A file it cannot remove is named in one line and the command goes on.
A missing folder whose parent folder exists,
is readable,
and has the recorded device number and inode is taken as deleted and its entry goes;
an entry that names a missing folder and records parent device 0,
parent inode 0 and no tools is taken as deleted too;
a missing folder whose parent is missing or on another file system keeps the tool versions its entry recorded.
The first `install`,
`allow` or `store prune` also takes over the folders on this computer's allowed list,
once,
and leaves out the ones that were deleted:
in a run that writes it takes over only folders that stand,
writes no entry for any missing folder whatever its parent looks like,
removes the `list` and `same-allowance-as` files of each deleted folder,
and the empty folders above them up to `allowed-lists`,
keeps each `forbidden` marker,
and keeps the allowance of a folder whose parent is missing;
a folder below a deleted one is judged on its own.
A missing folder on an unmounted disk is unknown then,
so its next install fetches its versions again.
A folder that is on no list and had no install since is not known then:
a tool version only it names can go,
and its next `chromapm install` fetches it again.
pnpm has no verb for allowing or forbidding a folder list,
so these two names stand outside the pnpm-named verbs.
This does not protect against a program that already runs as the person,
which can change the list or the allowed copy itself.

## Hooks in fish, bash, zsh and PowerShell

`chromapm init` shows the shells of this computer in a list,
and the shells you tick get one comment and one line in the file they read at start.
`chromapm init --every-shell` does that for all of them without a question,
and `chromapm init --no-shell` takes every line out again.
A line that you wrote by hand,
such as `eval "$(chromapm init bash)"`,
counts as there,
and a line with the old `chromapm hook` command is replaced by the new line.
`chromapm init bash`,
`chromapm init zsh`,
`chromapm init fish` and `chromapm init pwsh` print the shell text that
puts a checkout's folders on `PATH` while the shell is inside that checkout.
PowerShell means version 7 or newer.
When no shell has the line yet,
`chromapm doctor` offers the list once to a person at a terminal,
and an agent or script gets one sentence with `chromapm init --every-shell` in it.
Other commands stay quiet,
including `chromapm allow`,
`chromapm forbid` and `chromapm install`.

Every form of `chromapm init` that adds a line also links `~/.local/bin/chromapm` to the newest installed copy,
`<data home>/monochromatic-dev/toolchain/chromapm/current/chromapm`,
when no `chromapm` is found among the folders a new terminal begins with.
Folders of a checkout do not count there,
even when the process that runs `init` already has them.
A `chromapm` that stands at `~/.local/bin/chromapm` and can be started,
such as the account-wide one of `chromapm install --global`,
stays and is used.
Any other file there is never replaced;
it is named instead.
Running it a second time changes nothing.
When `~/.local/bin` is not among the folders a new terminal begins with either,
the start-file line puts it at the end of `PATH`,
so no program in it takes the place of one you have already,
and the answer names the start files that add it.
Where the folder is on `PATH`,
the line stays without that part.
`chromapm init --no-shell` leaves the link in place,
because the program may be used without the hook,
and says so when the link is there.
On Windows this link is not built yet;
the code names that place.

`chromapm doctor` also reports a shell whose start file has `chromapm`'s line
while `chromapm` is not found on the `PATH` that shell begins with,
and says what to type.

`chromapm doctor` also names a start-file line that loads `.cache/path.bash`
or `.cache/path.fish`,
the files `file-enforcer` no longer writes,
and says that the line can be taken out,
naming the file and the lines of its block.
It names `chromapm init` only for a shell that has no line of `chromapm` yet.
It also says whose folders are on `PATH` where you stand,
and why.

The hook walks up from the current folder to the nearest folder that holds `.chromapm/environment.list`
or `.git`.
It reads no `.git` file to borrow;
what counts in a folder is:

- When the folder's own folders list is allowed on its own path,
  the hook uses the folder's own folders.
- Otherwise,
  when no `forbidden` marker stands there and its private `same-allowance-as` record names a donor whose own list is allowed,
  and the folder's own list has the same bytes as the donor's allowed copy,
  the hook uses the folder's own folders.
- Otherwise,
  when that record names an allowed donor,
  the hook uses the donor's allowed folders.
  If the folder has a list of its own that differs,
  a person's shell gets the `chromapm allow` hint once on entering,
  and an agent's shell gets no hint for this case.
- Otherwise nothing is added and the hint behaves as before;
  a plain Git worktree with no record and no list gets the `chromapm allow` hint once on entering.

`chromapm forbid` writes a `forbidden` marker beside the folder's allowed copy,
so neither its own list nor a borrowed record counts there;
`chromapm allow` or `chromapm install` there clears the marker again.

The hook compares the checkout's list with the allowed copy byte for byte,
using the shell's own builtins and no hash,
no regular expression,
no `jq` and no other program.
An allowed list's folders come behind the person's own folders.
A folder the person adds or removes meanwhile stays as they left it,
and a folder that was already on `PATH` before the hook came is never duplicated or taken away.
Leaving a checkout takes away exactly the folders the hook added.
The hook keeps the folders it added in the exported variable `CHROMAPM_FOLDERS_ON_PATH`,
colon-joined in `PATH` order,
and unsets it when it added none.
A shell started from inside a checkout inherits that record with `PATH`,
adopts the recorded folders that are still on `PATH`,
takes them away,
and adds what its own folder needs;
a recorded folder no longer on `PATH` is ignored,
and nothing outside the record is taken away.
`cd project && command`,
`pushd` and `popd` work in all four shells,
and the next command after `chromapm allow`,
`chromapm forbid` or `chromapm install` sees the change without another `cd`.
The hook works with `set -e`,
`set -u` and `pipefail` in bash,
keeps a person's own `PROMPT_COMMAND`,
`fish_prompt` and PowerShell prompt function,
keeps the person's own `cd`,
`pushd` and `popd` functions in bash,
keeps PowerShell's own location handlers and key bindings,
and leaves the exit status of the last command unchanged.

A list that is not allowed adds no folder of its own,
and when no donor's allowed folders count there either,
the hook says what to type each time you enter the project,
and again when its list changed,
but not at every prompt and not while you move around inside of it:
`chromapm allow`.

The hook recognizes an agent shell by the same variables `.cache/path.bash` names:
`CLAUDECODE`,
`CLAUDE_CODE_ENTRYPOINT`,
`MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`,
`PI_CODING_AGENT`
and `CODEX_THREAD_ID`.
In an agent shell the folders `.cache/search-shadow-bin`,
`.cache/pnpm-shadow-bin` and `.cache/cargo-shadow-bin` of an allowed checkout stand first on `PATH`,
in that order,
instead of behind the person's folders.
That holds in a borrowed folder too,
with the folders that count there.
The hook counts in shells without a prompt too.
fish reads `~/.config/fish/config.fish` in a shell that is not interactive.
A bash that is not interactive,
such as an agent's `bash -c 'cd project && command'`,
reads the start file only when `BASH_ENV` names it or a program reads it itself.
Many systems begin `~/.bashrc` with a line that ends it for a shell without a prompt
(`[[ $- != *i* ]] && return` or a `case $- in` block);
the hook's line stands below that and does not count there,
unless you move it above.
Such a shell keeps the `PATH` it was started with.
A zsh that is not interactive reads `~/.zshrc` only when it is sourced.
A PowerShell that is not interactive loads no profile;
a script that needs the hook runs the text with `. (chromapm init pwsh | Out-String)`.

The hook runs no program on an ordinary prompt or `cd`,
and the package's speed tests compare a shell with the hook against one without it in alternating turns,
and a launcher start and an in-sync install against their controls (`test.speed`).

## The C library the Linux archive needs

The two GNU Linux archives of this tool (`linux-x64` and `linux-arm64`)
are built on the Ubuntu 24.04 runners of its release job,
so they are linked against glibc 2.39 and start on a host with glibc 2.39 or newer
(`doc/decision/container-base-distro.md`,
section "Shipped release binaries keep their glibc floor",
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing glibc 2.39).

On Alpine and other musl systems,
use the static `musl` archives for `linux-x64-musl` and `linux-arm64-musl`.
The first release with both static archives is `0.3.0-alpha.2` under the `monochromatic-chromapm` name.
The previous package line gained both static archives in `0.2.7-alpha.47`.
Older versions ship GNU archives only.
If your lock selects one of those versions,
run `chromapm update chromapm` before installing.
See [the published versions and checks](../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md).

On an Apple silicon Mac,
use the `macos-arm64` archive,
named `monochromatic-chromapm-<version>-aarch64-apple-darwin.tar.gz` and built on the arm64 Mac `nscloud-macos-sequoia-arm64-6x14` of Namespace.
No Intel Mac archive is built or recorded
(`AGENTS.md` rule `IMB`,
[No Intel Macs](../../../doc/decision/no-intel-mac.md)).

## Design rule: pnpm answers first

Where pnpm's behaviour answers a toolchain question
(the plan,
the lock,
`update`,
`install`,
or what happens in CI and when frozen),
chromapm follows it,
and the change is recorded,
even when it overrides an earlier decision line.
Only what pnpm leaves open goes to the owner.
The user's words:
"Please go with pnpm style instead of blocking questions that can be resolved by it on me."
The decisions themselves are in `doc/decision/file-enforcer-rust-rewrite.md`,
section "Toolchain (chromapm)".

## Command names follow pnpm

The commands are pnpm's,
with the meaning pnpm gives them,
checked against the pages on <https://pnpm.io> on 2026-10-31
and against pnpm 12.16.1 in disposable directories.
The old names (`sync`,
`lock`,
`lock --check`,
`update --check`,
`status`,
`bin-paths`,
`--frozen-lock`
and `--no-frozen-lock`) no longer exist and have no aliases,
because pnpm has none.
The names an earlier grammar of this program carried have no aliases either:
`verify-archive` is now `store status`,
`service-install` is `setup`,
`prune --toolchain` is `store prune`,
`prune --managers` is `prune`,
and the registry cleanup plain `prune` did is `cache delete`.

- `install`:
  <https://pnpm.io/cli/install>,
  "Aliases:
  `i`",
  `--frozen-lockfile`,
  `--no-frozen-lockfile`,
  `--lockfile-only` ("only updates `pnpm-lock.yaml`...
  Nothing gets written to the `node_modules` directory") and `--offline`.
  It replaces `sync`.
  It also takes tools,
  as `pnpm i -g <package>` does
  (read with pnpm 12.18.0 on 2026-11-13:
  `pnpm i -g is-odd` printed `+ is-odd 3.0.1`),
  which is one of the two ways a new tool is declared by these verbs,
  `add` being the other
  (see "Adding a tool with install").
- `install --lockfile-only --offline`:
  replaces `lock`.
  pnpm's `--offline` resolves from its metadata cache;
  chromapm has no such cache,
  so an offline run rewrites only the declaration fields of rows the lock already holds
  and refuses an entry that needs resolving.
- `install --lockfile-only --frozen-lockfile`:
  replaces `lock --check`.
  The pnpm page says nothing about this combination;
  measured with pnpm 12.16.1,
  it exits 0 when the lockfile matches the manifest and 1 (`ERR_PNPM_OUTDATED_LOCKFILE`) when it does not,
  and writes nothing,
  which is the check this command did.
- `outdated`:
  <https://pnpm.io/cli/outdated>,
  "exits with code 1 when any dependency is outdated",
  and takes patterns the way `update` does.
  It replaces `update --check` and exits 1 when any selected tool would move or a lookup fails.
  pnpm's `--json`,
  `--format`
  and `--long` are not offered:
  the report is the same text `update` prints.
- `list`:
  <https://pnpm.io/cli/list>,
  "Aliases:
  `ls`".
  It replaces `status`.
  The pnpm page leaves exit codes open,
  so `list` keeps exiting 1 on drift.
  pnpm's `--json`,
  `--parseable`
  and `--depth` are not offered.
- `bin`:
  <https://pnpm.io/cli/bin>,
  "Prints the directory into which the executables of dependencies are linked",
  with `--global`.
  Plain `bin` prints the exposure directory.
  The page has no `--json`;
  `bin --json` prints the document the IDE launcher reads (`exposureDir`,
  `pathDirs`
  and `bins`),
  following the `--json` that pnpm's `list` and `outdated` pages document.
  It replaces `bin-paths`.
- `--global` also has pnpm's short form `-g`.
- `update`:
  <https://pnpm.io/cli/update>,
  "Aliases:
  up,
  upgrade" (read 2026-11-03),
  so `up` and `upgrade` are `update`.
- No pnpm counterpart:
  `store status`,
  which checks a downloaded archive against the lock's row,
  `store prune`,
  which deletes what a store keeps no more,
  `cache delete`,
  which cleans cargo's registry cache,
  `setup`,
  which writes the two user units that start a store's cleanup pass and enables the one that watches the marker,
  and `use`,
  which switches a tool's program link to a program built from the checkout or back to the released program
  (see "Commands").
  `prune` keeps pnpm's verb and its meaning:
  it removes what a package manager installed for a row no known lock asks for any more.

## Toolchain plan and lock

People edit `chromapm.plan.jsonc` (JSONC:
comments and trailing commas are allowed).
Two commands write it,
and each keeps every comment and the file's layout:
`install <tool>`,
which appends the entry a request describes and writes nothing else in the file
(see "Adding a tool with install"),
and `update <tool id>@<version>`,
which rewrites that one entry's `request`
(see "Updating named tools").
chromapm is the only writer and the only checker of `chromapm.lock.json`,
which stays strict JSON because `jq` readers in CI and Dockerfiles select `.tools.<id>.version`,
`.tools.<id>.artifacts.<platform>.{url,sha256}`
and `.tools.<id>.options.androidPackages`.

The machine-global toolchain has the same two files in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain`;
every command takes `--global` to act on them.
The repository scope is found from the working directory by the nearest `chromapm.plan.jsonc`,
or from `MONOCHROMATIC_WORKTREE_ROOT`.
`install --folder <folder>` uses that folder instead;
a folder that is missing or holds no plan is refused in one line.

A row taken out of the plan leaves on the next full `install`:
the exposure link it declared,
the postinstall link it asked for,
and the install it made through a package manager
(see "What a manager installed and the lock no longer declares").
Nothing this tool did not record as its own install is removed.
That is narrower than "nothing a person installed is touched":
a person who installs the same package at the same version as the record names,
after the record was written,
makes an install this tool cannot tell from its own,
so the row leaving takes it;
a person's install at another version,
or one made before the record named it,
is left and named.
The record holds a name and a version and no receipt,
which is what an install identity would need (see "What was installed before this record existed").

### The plan

Every entry has a stable id (an alias,
like a `package.json` key) and a `request`,
like a `package.json` value:
`<origin>@<range>`.
The origin says where versions come from,
the range says which are wanted
(`latest`,
an exact version or tag,
a channel such as `nightly`,
or a Java major line such as `21`).

```jsonc
// chromapm.plan.jsonc
{
  "schemaVersion": 1,
  "tools": {
    // Why this pin exists belongs here, beside it.
    "bin": { "request": "github:marcosnils/bin@0.29.4", "route": "archive", "bins": ["bin"] },
    "age": { "request": "github:FiloSottile/age@latest", "route": "archive", "bins": ["age", "age-keygen"] },
    "zig": { "request": "zig@0.15.2", "route": "archive", "bins": ["zig"] },
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "bins": ["fd"] },
    // `{version}` stands for the resolved version in `packageId` and in `env` values.
    "rust": {
      "request": "rust@nightly", "route": "rustup-toolchain", "packageId": "{version}",
      "bins": ["rustc"], "env": { "RUSTUP_TOOLCHAIN": "{version}" }
    }
  }
}
```

- A tool is `request`,
  `route`,
  optional `manager`,
  `packageId`
  and `os`,
  `bins`,
  `env`
  and `options`.
  An `os` list must name at least one of `linux`,
  `macos` or `windows`;
  an empty list is refused,
  because it would apply to no platform at all.
- The origins are `github:<owner>/<repo>` (a generic release resolver),
  `npm:`,
  `cargo:`,
  `pipx:`,
  `conda:`,
  `go:<module>`,
  `git:<url>` (the range is the revision),
  and the named resolvers `node`,
  `go`,
  `zig`,
  `rustup`,
  `aws`,
  `rust`,
  `android-sdk`
  and `java:temurin`.
- The `@` that separates the range is the last one not preceded by `:` or `/`,
  so `npm:@actions/languageserver@0.3.61` reads as expected.
- The routes are `bin-sourced`,
  `archive`,
  `cargo-binstall`,
  `cargo-git`,
  `pnpm`,
  `uv`,
  `go-install`,
  `rustup-toolchain`,
  `rustup-components`,
  `android-sdk`
  and `deb`.
  The route is how a tool installs;
  the request is where its versions come from.
- A `deb` row installs one named program out of a Debian package.
  Its `options.debProgram` names the file inside the package's `data.tar`,
  and `bins` must name that file's last segment.
  The installer downloads the locked package,
  checks its SHA-256,
  reads the package's `ar` headers and its one `data.tar` (gzip
  or xz;
  a zstd member is refused by name) itself,
  and writes only that program into the tool's version directory.
  Nothing is installed into the system,
  no `dpkg` is run and no package script is run.
  A member whose path is absolute or holds `..`,
  a link that leaves the archive,
  a device or special file,
  a setuid or setgid mode,
  a truncated member and a package with more than one `data.tar` are refused.
  The `session-manager-plugin@latest` request reads Amazon's
  `latest/VERSION` file and hashes the `ubuntu_64bit` and `ubuntu_arm64` packages the plugin documentation names.
- A `cargo-binstall` row's `options` settle how its crate is built when no prebuilt archive fits
  and the run was given `--compile-on-this-computer`.
  `cargoFeatures` names the features to activate,
  as `"cargoFeatures": ["unix"]` does for `cargo:coreutils`,
  and `"cargoNoDefaultFeatures": true` switches the crate's default features off.
  Both reach the compiler only through the `cargo install` that `cargo-binstall` falls back to;
  its own help says so of `--features` and `--no-default-features`,
  side by side
  (`cargo-binstall binstall --help`,
  1.29.0).
  A prebuilt archive is built with the features its publisher chose,
  and neither option changes it.
  A crate whose default features link a library the machine lacks therefore takes `"cargoNoDefaultFeatures": true`;
  `cargo:ssimulacra2_rs` does,
  because its default `video` feature links VapourSynth API symbols,
  and this machine's R81 exports none of them.
  No prebuilt program of it was found on `linux-x64`
  (a `cargo-binstall --dry-run` with 1.31.0 on 2026-12-25,
  at version 0.5.2),
  so a machine that holds no version of it gets it only with `--compile-on-this-computer`.
  The lock records both options beside the row,
  and `.github/actions/repo-tools-setup` passes the recorded switch to the installer it runs.
- A row's `"options": { "systemPackage": "<package>" }` declares the distribution package
  that supplies it on a mutable Linux at any version.
  The package name is plain data,
  the lock records it beside the row,
  and the row's commands must all belong to that package.
  A missing package is installed as described under "Using installed Linux packages".
  The repository's `node` row declares `systemPackage: "nodejs"` and `bins: ["node"]`.
- A machine-global `rustup-toolchain` row's `"options": { "rustupDefault": true }`
  asks that its toolchain be the account's default toolchain.
  `install --global` asks `rustup default` which toolchain is the default
  and runs `rustup default <channel>` only when another one is,
  after the toolchain and its declared components and targets are complete.
  A refused `rustup default` is reported as that row's failure and leaves the toolchain installed.
  `list --global` reads a different default as drift of that row,
  and an answer of `rustup default` that is not understood is an error carrying rustup's own text,
  never `ok`.
  The lock records the option beside the row's other options,
  and a plan and a lock that differ in it are named `options.rustupDefault`,
  as `options.rustComponents` is.
  A checkout refuses the option with a sentence saying why,
  because a checkout must not change a setting of the whole account.
  Without the option nothing changes a default a person chose,
  and taking the row out of the plan or taking the option out leaves the default as it is.
- A `rustup-toolchain` row's `bins` are the programs the toolchain the row's channel names holds:
  the `bin` directory of the toolchain `rustup which --toolchain <channel> rustc` prints a path in,
  and never another installed toolchain's.
  Which installed toolchain a channel is belongs to `rustup`:
  its host triple is the kernel's own answer plus its build's C library,
  or the `default_host_tuple` of its settings,
  and a custom linked toolchain's directory is the link's own name,
  so `chromapm` asks rather than reading the directory names.
  The names in `~/.rustup/toolchains` sorted like anything else are not read at all
  (a second toolchain beside the pin answered for the farm's `rustc`,
  `cargo` and `rustfmt` before issue 6634,
  a neighbour whose name extends the channel answered for the programs the channel's own toolchain lacked,
  and so did a custom link whose name extends the pin and the same channel installed for a second host triple).
  The row also searches rustup's own proxies in the cargo bin directory where `rustup` itself was installed there.
  `rustup` is never one of them:
  it is the manager,
  which `rustup-init` or the distribution's package installs before the first `chromapm` run,
  and `chromapm` never does (see "Bootstrap"),
  so the farm links `rustup` only where a `rustup` proxy of that name already sits in the cargo bin directory,
  and a row that declared it names an unresolved bin wherever none does.
  On 2026-11-17 this machine's `rustup` became the distribution's package,
  and the proxies in the cargo home went with the `rustup-init` installation it replaced,
  so no `rustup` proxy sat there any more,
  and the row that declared it named it an unresolved bin.
  A program a component provides is in the toolchain only while that component is installed,
  so such a program resolves through the farm once `rustComponents` declares it or
  `rustup component add` has put it there.
  An install adds a declared component the toolchain lacks,
  which `0.2.7-alpha.17` showed against a real `rustup` in its second pass:
  on a pinned toolchain at the `minimal` profile holding no `rustfmt` it asked
  `rustup component add rustfmt --toolchain nightly-2026-11-16`,
  the two programs were in the toolchain's `bin` afterwards and ran,
  and the report named no unresolved bin,
  where `0.2.7-alpha.16` in the same state asked nothing and named three unresolved bins.
  The controls around this answer every `rustup` call from a stand-in runner.
  `list` reads the same declarations:
  it asks `rustup` which toolchain the row's channel is,
  then `rustup component list --installed` for what that toolchain holds,
  and a declared component or target whose line is missing is drift,
  named in the `drift` line,
  which is what the next `install` would add.
  A target is a `rust-std-<triple>` line of that same listing,
  which is the listing `rustup target list --installed` filters for
  (`list_targets` in rustup 1.29.3's `src/cli/rustup_mode.rs`),
  so the two questions are one.
  When that listing fails or is ended at its deadline,
  the row is drift too and its `drift` line carries the listing's own words
  (`its components and targets could not be read: ...`),
  which is not what the next `install` would add:
  nothing is known about the parts until a listing answers.
  An ended `rustup which` is not that state:
  no part of the toolchain was read at all,
  so the whole command fails with that question's own sentence and prints no report,
  and each verb's bullet under "Commands" says what it does then.
  Every program a row lists that no component it declares and no profile installs is not in the toolchain at all,
  so such a program is named as an unresolved bin on a machine whose rustup keeps no proxy of
  that name in the cargo bin directory;
  `src/toolchain/the_rust_rows_own_toolchain_holds_every_bin_it_declares_tests.rs`
  is the control of that against a toolchain holding exactly what this repository's row declares.
- The example's `rust` row above shortens that list to one bin:
  this repository's own row lists the programs the toolchain holds
  (`cargo`,
  `cargo-clippy`,
  `cargo-fmt`,
  `clippy-driver`,
  `rust-analyzer`,
  `rust-gdb`,
  `rust-gdbgui`,
  `rust-lldb`,
  `rustc`,
  `rustdoc`
  and `rustfmt`),
  and none of them is `rustup`.
  Which component puts each of them there follows from the same names the plan uses:
  `cargo` comes from the `cargo` component,
  `rustc`,
  `rustdoc`,
  `rust-gdb`,
  `rust-gdbgui` and `rust-lldb` from `rustc`,
  `cargo-clippy` and `clippy-driver` from `clippy`,
  `cargo-fmt` and `rustfmt` from `rustfmt`,
  and `rust-analyzer`,
  which the IDE starts for Rust files,
  from `rust-analyzer`.
  The `cargo` and `rustc` components are not in `rustComponents`:
  they are what rustup's profile installs before any declared component,
  which on a machine set to the `minimal` profile
  (the setting this repository's measurements were taken under) is `rustc`,
  `cargo` and `rust-std`,
  so only those of the `cargo` and `rustc` components arrive that way
  and no formatter does;
  this repository's own tasks run both
  (`cargo fmt`,
  and `format.processors` in `package/linter/monochromatic-lint/BUILD` runs a bare `rustfmt`),
  which is why the row declares `rustfmt` (issue 6630).
  The row's `rust-src`,
  `llvm-tools` and `rustc-dev` components put no program in the toolchain's `bin` directory.
- A `rustup-components` row installs nothing of its own.
  It names a channel and the components and targets to add to that channel's toolchain,
  with `rustup component add <name> --toolchain <channel>`,
  and with `rustup target add <triple> --toolchain <channel>`:
  the toolchain itself belongs to a `rustup-toolchain` row,
  or to a person.
  Nothing is written under `<toolchain root>` for such a row,
  because the parts live in rustup's own toolchain folder,
  so `rustup` is the record that `list` reads it from,
  and one `rustup component list --installed --toolchain <channel>` answers for every part the row asks for:
  a target is the `rust-std-<triple>` line of that same listing
  (`list_targets` in rustup 1.29.3's `src/cli/rustup_mode.rs` keeps exactly those components).
  Every part that answer names makes the row read `ok`,
  and a component or target the answer misses is drift,
  named in the `drift` line as the next `install` would add it.
  When rustup names no toolchain for the channel,
  the row is drift whose line says the parts could not be read,
  and names `rustup toolchain install <channel>`.
  When the question cannot be answered at all,
  `list` fails with a sentence naming the question it asked,
  and the command to run,
  rather than reporting a state nobody read.
  That question ends at the same 8 s deadline as the other read-only `rustup` question,
  and it runs with `RUSTUP_AUTO_INSTALL=0`,
  so asking about a channel that is not installed never installs it.
  `install` asks the same listing,
  adds only the parts it misses,
  one sentence in its report for each part it adds,
  so a complete machine adds nothing and says `unchanged` for the row.
  The parts a row added stay when the row leaves the plan,
  and "Cleanup" says what `store prune` leaves.
- An unknown field or origin is an error naming its path.
  `version` and `artifacts` are not plan fields:
  only `update` writes them.
- Tools install in the order written,
  except that `bin`,
  `uv`,
  `rustup`,
  `rust`,
  `cargo-binstall`,
  `go`,
  `node`
  and `pnpm` come first.

#### The `github:` resolver

- It takes the newest release (or the release of the range as a tag,
  with and without a leading `v`),
  and for each recorded platform
  (`linux-x64`,
  `linux-x64-musl`,
  `linux-arm64`,
  `linux-arm64-musl`,
  `macos-arm64`) the asset whose name says that platform's operating system and CPU.
  A Linux asset says Linux (or `ubuntu`) and `x86_64`,
  `amd64`,
  `x64`,
  `aarch64`,
  `arm64` or `armv8`.
  A macOS arm64 asset says macOS
  (`darwin`,
  `macos`,
  `apple`,
  `osx` or `mac` as a word) and `aarch64`,
  `arm64`,
  `armv8` or `universal`.
  An Intel Mac name (`x86_64`,
  `amd64`,
  `x64` or `intel`) is never selected for `macos-arm64`
  (`AGENTS.md` rule `IMB`),
  a macOS asset whose name says no CPU is left out rather than guessed,
  and an exact arm64 build is preferred over a universal one.
- It skips checksums,
  signatures,
  installer packages,
  scripts,
  other operating systems and CPUs,
  baseline,
  debug,
  source,
  `.full.`
  and GPU (`vulkan`,
  `rocm`,
  `cuda`) builds;
  an `options.asset` glob that matches a GPU build's name lets that build through,
  and is the only way to ask for one.
- A `musl` platform takes only an asset whose name says `musl`,
  so a release that names none leaves that platform with no row.
  The rule rests on the loader a dynamically linked build against glibc asks for,
  which a `musl` machine does not have:
  measured on 2026-12-08 on `cmake` 4.5.1's `linux-x64` archive,
  whose binary exits 1 in `docker.io/library/alpine:latest` (Alpine 3.25.0)
  with the kernel's `No such file or directory` for the `/lib64/ld-linux-x86-64.so.2` it asks for
  (`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
  "What three archives were measured to do").
  No name says which library the program inside an archive was built against:
  a Go program built without cgo is statically linked and starts there,
  and both shapes are named the same way,
  so the chooser refuses the platform rather than guess.
  Which of the other archives this plan names are linked against glibc is what no run measured.
- A `gnu` platform prefers an asset whose name says no `musl`,
  and takes a static `musl` build when the release names nothing else.
- Both then prefer `.tar.gz`,
  `.tar.xz`,
  `.zip`,
  `.gz`,
  and a bare file.
- Linux GNU archives can declare a minimum glibc version in the file name,
  as in `cargo-binstall-aarch64-unknown-linux-gnu-glibc2.36.tgz`.
  A minimum higher than the [repository baseline](../../../doc/decision/container-base-distro.md)
  of 2.39 rules a file out even on a newer host.
  Among otherwise identical names the highest compatible version wins,
  with the plain archive as a fallback.
  An explicit `options.asset` filter still narrows the candidates first.
- Two equally good assets are an error that names both.
  `options.asset` (a glob with `*`) settles it,
  for example `"asset": "harper-cli-*"` for a release that ships two programs.
- A release with files whose names match no recorded platform fails the lookup.
  A release with no files can be waiting for its upload
  (`doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`).
  A pinned request fails in either case.
  Only a floating request for an empty release can fall back.
  See "A tool whose lookup fails is held" for the effect of a failed lookup.
- A request that names no version (`@latest`) whose newest release carries no asset at all
  (`"assets": []`,
  which is what a publisher that creates its GitHub release before its binaries leaves)
  is answered by the newest older release that carries an asset for a platform this resolver records.
  The resolver reads up to ten pages of 100 releases,
  stopping at a short page or when an unprefixed lookup finds an answer.
  It ignores drafts and prereleases.
  Without a `tagPrefix` it looks for the tag returned by `releases/latest`,
  then takes the first suitable release after it in GitHub's list.
  If that tag is missing it reports that it could not establish the order.
  With a `tagPrefix` it takes the highest matching version strictly below the selected version,
  even when that backport appears first in the list.
  A release that appears between requests cannot lift that version limit.
  The warning on standard error names each older candidate skipped for lack of a matching asset,
  the empty release and the version used.
  A lookup of `watchexec` produced this warning.

  ```text
  chromapm: warning: github.com/watchexec/watchexec v2.9.0 lists no release asset at all; the newest older release that carries an asset for the platforms looked for is v2.8.0, so that is the release this lookup answers with (version 2.8.0)
  ```

  A request that names a version never takes this fallback:
  a pin whose release carries no asset fails with the sentence above,
  so the tag an entry writes into its `request` is always the tag that is installed.
  When no release carries an asset at all,
  the lookup fails naming every release it walked past,
  and says so when the search stopped at its page cap.
- A release answer whose `assets` field is missing,
  null or not a list is an invalid answer,
  not a release that lists no asset:
  whether it is the release `releases/latest` returned or one the fallback considers as an answer,
  the lookup fails with a sentence naming the release and the field,
  and no older version is selected or locked on the strength of it.
  That failure follows "A tool whose lookup fails is held":
  a plain `update` holds the tool's row,
  and a named `update` or `install` writes nothing and ends 1.
  Only a real `"assets": []` is an empty release the fallback answers.
- A platform with no matching asset is left out of the lock
  and fails at `install` with a refusal naming the platform,
  the rule that left the row out,
  and the steps that settle it.
  A name is dropped when it is a checksum,
  a signature,
  a metadata file,
  an installer package,
  a script,
  a baseline build,
  a debug build,
  a source or documentation bundle,
  a profile-guided build,
  or an extras bundle,
  when it says another operating system or CPU,
  and,
  unless an `options.asset` pattern matches it,
  when it says a GPU build.
  For a platform the lock records,
  the refusal prints `update <id>` alone,
  which re-reads a request that names a range.
  It prints a version step as well.
  Write the release's tag,
  as it is written or with a leading `v`,
  into that entry's `request` in the plan file the refusal names,
  which pins every platform that reads the plan,
  and then run `update <id>` and `install`.
  A package-registry request ends the refusal only when it is set on that entry's `request` and `route` together,
  and its `bins` name the programs the new request's package holds.
  `cargo:` with `cargo-binstall` is printed on every arm.
  `cargo binstall` places the crate itself,
  so it needs only `cargo` and `cargo-binstall` on `PATH`.
  Each manager form starts the plan's own manager row:
  `npm:` starts `pnpm`,
  `pipx:` starts `uv`,
  and `go:` starts `go`.
  A form is printed only where the plan declares that row,
  where the lock holds a row of it for the platform,
  and where its route reads that row.
  The refusal names the row a form needs instead,
  and where that row has no artifact for the platform,
  it says that row's own install is refused too.
  Deleting the entry ends the refusal,
  and a platform the lock never records gets one more step:
  set the entry's `os` to a family list that platform is not in,
  for example `"os": ["linux", "macos"]` on a Windows host,
  or delete the entry,
  and the next install writes the lock without it.
  Neither a program placed by its own installer or by the system package manager
  nor a new entry added beside the refused one ends it.
  `options.asset` narrows the names the chooser may pick from:
  it lets a GPU build's name through,
  and a pattern of your own that matches none of the release's names takes every name away,
  so it cannot give a platform a name the release does not carry.
  On a platform the lock never records,
  no name a pattern matches gives that platform a row at all.
- A tool this repository publishes gets one more fact rather than another step.
  Its crates are never compiled from a `cargo:` request,
  and a release of it carries a `musl` archive only where its build job in
  `.github/workflows/cargo-publish.yml` listed that platform's `musl` target.
  The [static archive record](../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md)
  names the first verified releases of these shadows for both `musl` platforms.
  A release that predates that target carries the GNU archives alone.
  Pinning it gives a `musl` platform no matching row.
  Select a version with the archive for that CPU and library.
  A build from a checkout cannot supply the missing row because `install` reads only the tool's version directory.
- The version is the tag without its `v` or `name-v` prefix.
- `options.tagPrefix` picks one program's releases in a repository that tags several
  (this repository tags `monochromatic-chromapm-v0.3.0-alpha.2`,
  `monochromatic-lint-v0.4.0`,
  and so on).
  With `"request": "github:Aquaticats/Monochromatic@latest"`
  and `"tagPrefix": "monochromatic-chromapm-v"`,
  the resolver reads the release list
  (100 per page,
  newest first) until a short page or the tenth page,
  and takes the highest version among the releases that are neither a draft nor a prerelease
  and whose tag is the prefix followed by one whole version
  (`1.2.3` or `1.2.3-rc.1`;
  a `v` in front of it only when the prefix does not end in `v`);
  the version is that rest of the tag.
  When several selected tools use different prefixes in the same repository,
  one walk of that repository's list answers all those requests.
  It retains the best release for each selected prefix only after the entire walk succeeds.
  A page request accepts gzip or uncompressed JSON.
  If the connection breaks during a successful response,
  the client discards the partial body and requests that page once more.
  The pages it already read still count.
  If a page still fails,
  a named update or an install that needs a new lock already has to stop.
  Every selected prefix in that repository reports the same page error.
  A missing tag in a complete list still affects only its own program.
  A plain update can hold one tool while moving another,
  so another tool can try the list again.
  The same applies to `outdated`.
  Retries after setup and later commands read fresh lists.
  The list is ordered by creation,
  not by version:
  a backport released later sits ahead of the newer line,
  so the first match is not necessarily the highest version.
  A tag such as `monochromatic-foo-2-v1.0.0` is a release of another program and never matches
  the prefix `monochromatic-foo-`.
  A range names a tag:
  the prefix and the range as written,
  then (unless the prefix ends in `v`) the prefix,
  `v` and the range;
  a tag that does not continue the prefix with a version is refused.
  A list with no such release is an error that names the prefix,
  and says so when the search stopped at its cap of ten pages.
  Taking the highest version means reading every page until a short one (up to ten),
  so one lookup can cost ten API requests before any retries.
  A broken body can add one request per page.
  Each request opens a new connection.
  GitHub's primary limit for unauthenticated requests is 60 an hour
  (see [the REST API rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)),
  and the resolver sends the token of `GITHUB_TOKEN`,
  or of a logged-in `gh`,
  when there is one.
  Changing the prefix is a resolution-affecting edit:
  it needs `chromapm update`.
  Characters other than letters,
  digits,
  `.`,
  `_`
  and `-` are refused.
- An exact `github:` request whose resolution fields changed
  (for example its `os` or `options.asset`) is looked up again,
  and the rows the lock already held stay beside the rows the release now gives;
  an exact request whose fields are unchanged still needs no lookup.

#### The `node` resolver

- The `node` request asks `https://nodejs.org/dist/index.json` for the first release whose version
  is exactly `v<major>.<minor>.<patch>`,
  so a pre-release listed ahead of it is skipped,
  and takes the version the request names instead of reading the index.
- The rows come from two publishers,
  and each row's digest is read from the checksum file of the host its URL names:
  `https://nodejs.org/dist/v<version>/` for `linux-x64`,
  `linux-arm64`,
  `linux-x64-musl`
  and `macos-arm64`,
  and `https://unofficial-builds.nodejs.org/download/release/v<version>/` for `linux-arm64-musl`
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`).
  A Linux row's archive is `node-v<version>-linux-<x64|arm64>[-musl].tar.gz`,
  and the macOS arm64 archive is `node-v<version>-darwin-arm64.tar.gz`.
- The two files list different bytes under one file name
  (`doc/troubleshooting/node-checksum-files-list-different-bytes-per-host.md`),
  so a row never carries the other publisher's digest:
  the name is looked up in the file of the host that serves the row,
  and the URL is built from that same file.
  A platform has one publisher,
  so a row the file of that publisher lacks is never taken from the other file.
- An archive a read checksum file does not list fails the lookup naming that file and the archive.
  A file that could not be read fails it saying whether the archive is listed is unknown,
  and naming the reason the fetch gave,
  so a night with no network is not reported as a release that lacks the archive.

#### Lock rows

- A downloaded tool is recorded for the four Linux platforms and macOS arm64:
  `linux-arm64`,
  `linux-arm64-musl`,
  `linux-x64`,
  `linux-x64-musl`
  and `macos-arm64`.
  A resolver whose source names no asset for one platform leaves that key out,
  and a tool with no macOS arm64 build is marked with `"os": ["linux"]` in its plan entry instead of guessing a row.
  A platform the lock never records has no row for it:
  Windows,
  and a Linux CPU those five do not name.
  Windows is no host at all,
  because the crate runs on `std::os::unix` systems only
  (`src/toolchain/runner/ending_a_program_at_its_deadline.rs`).
  `install` there prints the refusal that names the platform and the steps that end it:
  a `cargo:` request set on that entry's `request` and `route` together,
  the entry deleted,
  or the entry's `os` set to a family list that platform is not in.
  It names no version step and no `update`,
  because no plan and no release can give that platform a row,
  and it prints no `npm:` form,
  no `pipx:` form,
  and no `go:` form,
  because each of those starts a row of the plan.
  Such a row's own install has no artifact for that platform.
  A platform the lock does record,
  whose release carries nothing that platform can take,
  is the other case.
  There the refusal names the rules that left the row out,
  the `update` that re-reads a range request,
  the version step,
  and the two plan edits as well.
  A macOS arm64 row needs an asset whose name says macOS and arm64;
  an Intel Mac asset is never recorded.
- Zig,
  Go,
  Node,
  rustup,
  conda
  and GitHub publish checksums,
  which the lock records.
  Java uses the release asset's digest.
  The Android command-line tools and the AWS CLI publish none,
  so `update` downloads each once and records the hash of what it got.

### The lock

- The lock is derived from the plan and nothing else.
  Deleting `chromapm.lock.json` and running `update` rebuilds it
  (the same versions for exact requests,
  the newest for `latest`).
  No resolver reads a previous lock row to learn a repository,
  a tag shape,
  an asset
  or a platform list.
- Tool entries keep the key order `request, version, route, manager, packageId, bins, os, env, options, artifacts`.
- A top-level `digest` (`sha256:` and the hash of the compact JSON of everything else) covers the whole content.
  `install --lockfile-only --frozen-lockfile` recomputes it,
  so a hand edit of a resolved version,
  a URL or a hash fails the gate.
  A reformatted file keeps its digest.

### What the cutover converter must write

For every entry the converter writes a `request` string.
Package-manager entries keep their specifier:
`cargo:<crate>@latest`,
`npm:<name>@latest`,
`pipx:<name>@latest`
(`@<version>` where the old request was `pinned`,
for example `cargo:cargo-fuzz@0.13.2`).
`manager` and `packageId` become optional because the request names the package;
`routes`,
`bins`,
`os`
and every `options` field except `cargoGit` (replaced by `git:<url>@<revision>`)
and `assetPattern` (renamed `asset`) carry over unchanged.

The `{version}` placeholder is required.
Where a field must equal the resolved version,
the converter must write `{version}`,
never today's literal:

- `rust`:
  `"packageId": "{version}"` and `"env": { "RUSTUP_TOOLCHAIN": "{version}" }`.
- `java`:
  `"env": { "JAVA_HOME": "java/{version}" }`.
- `android-sdk`:
  `"env": { "ANDROID_HOME": "android-sdk/{version}", "ANDROID_SDK_ROOT": "android-sdk/{version}" }`.

A literal such as `nightly-2026-10-30` there would make the first `update` move `version`
while `packageId` keeps the old date,
and `rustup toolchain install` would install the stale channel.

Requests for today's downloaded tools.
A live `update` has run over the whole plan since the `musl` guard shipped:
the daily lock step of 2026-12-08T01:49:16-05:00 (`e9bd07060b`) resolved the whole plan
(`doc/what-a-platform-with-no-artifact-row-is-told-2026-12-07.md`,
"The keys this state has already taken out of the lock").
The `musl` guard is the `github:` resolver's own,
and the coordinating session chose it on 2026-12-07T11:20:03-05:00 with the owner's veto open,
so it is not an answer of the owner.
A `github:` request gives a `musl` platform a row only where the release names a `musl` build,
so a release naming none leaves both `musl` keys out;
the Zig resolver and the Android SDK and conda resolvers give a `musl` platform the glibc platform's file,
so their `musl` rows are written by those resolvers and no `update` takes them out.
The `musl` rows today's lock still holds for a `github:` request whose asset name says no `musl`
were resolved before the guard,
and the request decides what the next `update` does with them:
an exact request the lock already holds keeps every row it holds,
so the pinned `github:ggml-org/llama.cpp@b9829` keeps both of its `musl` keys while its request text is unchanged,
and a floating request's keys go on the next `update` that resolves that request.
The lock's `java` rows are `alpine-linux` builds,
so they are not a glibc archive under a `musl` key,
and neither the exception nor the floating rule is about them:

- `bin`:
  `github:marcosnils/bin@0.29.4` (pinned;
  keep the `bootstrap` option).
- `bun`:
  `github:oven-sh/bun@bun-v1.3.14` (pinned tag;
  keep `binAliases`).
  The baseline platforms (`linux-x64-baseline` and the musl baseline) are no longer recorded.
- `pnpm`:
  `github:pnpm/pnpm@latest` (keep `binAliases`).
- `ripgrep`:
  `github:BurntSushi/ripgrep@latest`.
- `node`:
  `node@latest`.
- `harper-cli`:
  `github:Automattic/harper@latest` with `"asset": "harper-cli-*"`.
- `dprint`:
  `github:dprint/dprint@latest`.
- `uv`:
  `github:astral-sh/uv@latest`.
- `hyperfine`:
  `github:sharkdp/hyperfine@latest`.
- `caddy`:
  `github:caddyserver/caddy@latest`.
- `watchexec`:
  `github:watchexec/watchexec@latest`.
- `sops`:
  `github:getsops/sops@latest`.
- `age`:
  `github:FiloSottile/age@latest`.
- `cargo-binstall`:
  `github:cargo-bins/cargo-binstall@latest`.
- `cmake`:
  `github:Kitware/CMake@latest`.
- `zig`:
  `zig@0.15.2` (pinned).
- `conda:bubblewrap`:
  `conda:bubblewrap@latest` (keep `os: ["linux"]`;
  the package is a `.conda` file,
  which `install` unpacks with `unzip` and `tar --zstd`).
- `taplo`:
  `github:tamasfe/taplo@latest` (keep `binAliases`).
- `tombi`:
  `github:tombi-toml/tombi@latest` with `"asset": "tombi-cli-*"`.
- `marksman`:
  `github:artempyanykh/marksman@latest`.
- `rumdl`:
  `github:rvben/rumdl@latest`.
- `github:Feel-ix-343/markdown-oxide`:
  `github:Feel-ix-343/markdown-oxide@latest`.
- `zizmor`:
  `github:zizmorcore/zizmor@latest`.
- `superhtml`:
  `github:kristoff-it/superhtml@latest`.
- `github:docker/docker-language-server`:
  `github:docker/docker-language-server@latest`.
- `llama.cpp`:
  `github:ggml-org/llama.cpp@b9829` (pinned).
- `opentofu`:
  `github:opentofu/opentofu@latest`.
- `hcloud`:
  `github:hetznercloud/cli@latest`.
- `betterleaks`:
  `github:betterleaks/betterleaks@latest`.
- `java`:
  `java:temurin@21` (a major line that moves;
  the version is `temurin-<release>.0.LTS`).
- `android-sdk`:
  `android-sdk@latest` (keep `androidPackages`).
- `rust`:
  `rust@nightly` (keep `rustComponents` and `rustTargets`).
- The machine-global plan also holds `go: go@latest`,
  `aws: aws@latest`,
  `rustup: rustup@latest`
  and `go:github.com/charmbracelet/crush@latest` on the `go-install` route.

### A second llama.cpp under another bin name

The machine-global plan holds two llama.cpp builds.
`github:lemonade-sdk/llamacpp-rocm` is the ROCm build for the GPU,
and it declares `llama-cli` with the other `llama-*` names.
`llama.cpp-cpu` is the plain `ubuntu-x64` release asset of `ggml-org/llama.cpp`,
which is the CPU build,
pinned to `b9829` like the `llama.cpp` entry of the repository plan.
A bin name declared twice is refused,
so the CPU build exposes its `llama-cli` as `llama-cpu-cli`.
In `binAliases` the key is the exposed name and the value is the executable inside the archive,
the same direction as the `bunx` and `pnpm` entries.

```jsonc
// ${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/chromapm.plan.jsonc
"llama.cpp-cpu": {
  "request": "github:ggml-org/llama.cpp@b9829",
  "route": "archive",
  "bins": ["llama-cpu-cli"],
  "options": { "binAliases": { "llama-cpu-cli": "llama-cli" } }
},
```

Adding it is the ordinary lifecycle,
never `update --all`:

```sh
# Lock the new entry alone, then converge the machine-global tools; both are the machine-wide pair,
# so they work from any directory.
chromapm update -g llama.cpp-cpu
chromapm install -g
```

The lock then records `llama-b9829-bin-ubuntu-x64.tar.gz` for `linux-x64`,
and `command -v llama-cpu-cli` names the exposure directory.
The `llama-cli` of the ROCm build keeps its name.

#### Xiaomi-OCR-0 on the CPU with `llama-cpu-cli`

Issue 2576 asked for a global CPU-only command for `xiaomi-research/Xiaomi-OCR-0` without Python written by this repository.
The research is `doc/research/xiaomi-ocr-without-python.md`,
and the measurements are in `doc/troubleshooting/xiaomi-ocr-0-cpu-inference.md`.
Release `b9829` loaded the community GGUF files of `prithivMLmods/Xiaomi-OCR-0-GGUF`
and printed the same text for the sample image as the Transformers recipe did on 2026-11-01.
Xiaomi says it has not evaluated those community conversions,
and the check covered one image.

Weights are not a tool the plan installs,
so they are pinned with `hf download`,
which the global plan already provides through `pipx:huggingface_hub`.
They live in `${HOME}/models/Xiaomi-OCR-0-GGUF`,
inside the `models` directory of the home directory,
where the paused `package-paused/hall-monitor/daemon/src/analyze/llama.ts` also keeps its GGUF files.
Both files match the SHA-256 values that the Hub listed for them at the pinned revision:
`1e497ff06b91a3d822c543066df3e9ef69c62c5423be09d739dfa1db55630d3a` for the Q4_K_M text model
and `634d6bc95781ebf4a3f06570a59859fa5082d488db540fd474bc6b4061aec90e` for the BF16 projector.

```sh
# Fetch the text model and the projector at a fixed revision of the community repository.
hf download prithivMLmods/Xiaomi-OCR-0-GGUF Xiaomi-OCR-0.Q4_K_M.gguf Xiaomi-OCR-0.mmproj-bf16.gguf \
  --revision 7bbfa072e0f3d70ac722e26fbccef5b9f64b7121 --local-dir "${HOME}/models/Xiaomi-OCR-0-GGUF"

# Fetch the published sample image at the revision the Transformers recipe uses.
hf download xiaomi-research/Xiaomi-OCR-0 example_pics/qianziwen.jpeg \
  --revision bbd8cf8d21f256b3644b44cb860f3a7cecb93c30 --local-dir ./sample
```

The command line that was run:

```sh
# One-shot OCR of the sample on the CPU; the answer is on stdout between the prompt echo and the statistics line.
llama-cpu-cli \
  --model "${HOME}/models/Xiaomi-OCR-0-GGUF/Xiaomi-OCR-0.Q4_K_M.gguf" \
  --mmproj "${HOME}/models/Xiaomi-OCR-0-GGUF/Xiaomi-OCR-0.mmproj-bf16.gguf" \
  --image ./sample/example_pics/qianziwen.jpeg \
  --prompt "Extract the text in the image." \
  --reasoning off --temp 0 --single-turn --simple-io --no-display-prompt \
  --ctx-size 4096 --n-predict 256 --threads 2
```

- `--single-turn` makes the CLI exit after one answer.
  Do not use `--no-conversation`:
  `llama-cli` at `b9829` answers "please use llama-completion instead",
  and the run that carried it had written 16 GB to a redirected stdout when it was stopped after a few minutes.
- `--ctx-size 4096` bounds the context.
  Without it the CLI takes the model's own context length,
  and the peak resident memory of the sample run was 4.18 GiB instead of 1.21 GiB.
  A full page needs a larger value;
  that case was not measured.
- `--reasoning off` is honoured:
  `--reasoning on` changed the sample's answer,
  while `off` gave the text the Transformers recipe printed.
- `--threads 2` is the two-CPU budget that the measurements used.
- `llama-cli` prints a banner and a statistics line on stdout.
  `llama-mtmd-cli` prints the answer alone,
  after an empty `<think>` block,
  but the ROCm entry owns that name and no CPU alias exists for it.
- No `xiaomi-ocr` verb exists:
  chromapm links binaries as they are,
  and this repository ships no wrapper script.

[bootstrap-upgrade]: ../../../doc/troubleshooting/chromapm-global-command-breaks-when-the-bootstrap-archive-changes.md

## Commands

- `chromapm install --lockfile-only --offline`:
  rewrites the lock's declaration fields from the plan without the network,
  keeping every resolved version and artifact.
  It refuses a new tool or a resolution-affecting edit
  (`request`,
  `route`,
  `manager`,
  `packageId`,
  `os`,
  `asset`,
  `bootstrap`) and names `chromapm update <id>` for just those tools.
- `chromapm install --lockfile-only --frozen-lockfile`:
  the toolchain drift gate for CI,
  beside `file-enforcer check`.
  Writes nothing.
  Exits 1 when the plan and lock disagree or the digest does not match.
  In CI the frozen default applies when a lock exists,
  so `install --lockfile-only` alone is the same check there.
- `chromapm install --lockfile-only`:
  resolves the entries the lock lacks or holds for an older request,
  writes only their rows,
  and installs nothing.
- `chromapm update [<tool>...]`:
  resolves every tool and writes the whole lock,
  or,
  given tool ids,
  only those (see "Updating named tools").
  A tool whose lookup fails is held by a plain `update`,
  and every other tool moves
  (see "A tool whose lookup fails is held").
  A brand-new downloaded tool is just a new plan entry:
  every origin has a resolver,
  and none reads the previous lock.
- `chromapm outdated [<tool>...]`:
  reports what `update` would move,
  writes nothing,
  installs nothing,
  and exits 1 when something would move.
- `chromapm install [<tool>...] [--frozen-lockfile | --no-frozen-lockfile] [--compile-on-this-computer] [--folder <folder>]`:
  with a tool,
  first adds the ones the plan does not hold yet and then installs,
  as `pnpm i -g <package>` does
  (see "Adding a tool with install");
  then resolves the plan entries the lock lacks or holds for an older request
  (see "Installing a plan that is ahead of the lock"),
  then installs every locked tool that is not at its locked version,
  makes the postinstall links and removes the ones an earlier run made that the lock no longer declares
  (see "Postinstall links the lock no longer declares"),
  rebuilds the exposure directory (see "What the exposure folder holds"),
  writes the tool environment declaration (see "Tool environment"),
  runs the postinstall commands
  and then retires the old copies of this repository's tools
  (see "Old copies of this repository's tools").
  It starts no compiler on this computer without `--compile-on-this-computer`
  (see "No compiler starts unless the command asks").
  On Linux,
  when the data folder is another one than the account's default one,
  as in a test with a home of its own,
  a run for all tools first looks into the account's default folder.
  A tool that stands there complete at the locked version is used from there:
  nothing is downloaded or copied for it,
  the links and launchers lead to the account's copy,
  and one line names these tools.
  Only what is missing there is installed into the run's own data folder.
  chromapm itself only reads the account's folder.
  With `--folder <folder>`,
  the run acts on `<folder>` as if it had been started inside it.
- `chromapm add <tool>... [--frozen-lockfile | --no-frozen-lockfile] [--compile-on-this-computer] [--global]`:
  the same run as `install` with tools,
  with at least one tool required on its command line,
  so a bare `add` is a usage error (status 2) (see "Adding a tool with install").
- `chromapm leaves-out --folder <folder> --tracked-paths <file> [--whole-build-folders]`:
  prints NUL-terminated paths relative to `<folder>` on standard output,
  one for each file or folder a copy may leave out,
  and nothing when there is none.
  It reads only and uses no network.
  It reads only the folders where its tracked paths say output may stand:
  beside a tracked package or configuration file,
  which names output through `package.json`,
  `Cargo.toml`,
  `Cargo.lock`,
  `tsconfig*.json`,
  Gradle,
  Zig or pnpm files,
  it names the stores and caches `.pnpm-store`,
  `.gradle`,
  `.kotlin`,
  `.zig-cache` and `.cache`,
  the module folder `node_modules`,
  the Cargo `target` folder and the Gradle `build` folder,
  and inside them the caches,
  `incremental` and `zig-global-cache` below a `target`,
  the Cargo profile folders,
  local package build folders and lock-dropped package and unit folders;
  a tracked `.cargo/config.toml` also names its `target-dir` and `build-dir` folders.
  A cache or build folder no tracked package or configuration file names is copied along,
  so the copy is slower and loses nothing.
  A Cargo `target` folder stays in the copy and only the parts named inside it are left out,
  unless `--whole-build-folders` asks for each Cargo build folder itself
  (still never one holding a tracked file):
  the Git wrapper passes that option for every copy,
  ZFS clone and Btrfs snapshot,
  so no new worktree receives a Cargo build folder.
  It leaves the root `.cache`,
  other checkouts and every tracked path and its folders alone;
  a cache below a named folder still matches the cache rule,
  while run records themselves stay the wrapper's own leave-out;
  the wrapper leaves its own stage and trash out itself,
  whatever this command answers;
  the tracked paths come from the caller's file
  (`git ls-files -z --full-name`),
  because chromapm asks Git nothing.
  A tracked `Cargo.toml` that cannot be read or parsed leaves nothing out for its package,
  and a tracked `Cargo.lock` that cannot be read or parsed counts as no lock;
  the rest of the answer stands.
  Two differences from the wrapper's own rules stand:
  the wrapper's snapshot rule keeps local package and lock-dropped build folders
  because its Cargo repair cleans them after the add,
  while this command names them with the clone leave-outs;
  and the stale unit folders of two fingerprints of one key are left in here
  because the prewarm worker keeps that comparison.
  Leaving one in only costs space.
  It exits 0,
  or exits 1 with one `chromapm leaves-out: <reason>` line on standard error
  when a folder or tracked-paths file it needs cannot be read.
- `chromapm package-links --folder <destination> --from <source> [--leave-out <relative>]...`:
  copies the `node_modules` folders of the root and each workspace package of `<source>` into `<destination>`,
  taking the folders that hold packages from `<source>/pnpm-workspace.yaml` at any depth.
  A link whose target lies in `<source>` leads to the same place in `<destination>`;
  one whose target lies outside keeps that target;
  a dangling link keeps its text and is said in one line;
  regular files keep their modes.
  Inside every `node_modules` folder it takes only the pnpm entries `.pnpm`,
  `.bin`,
  `.modules.yaml` and `.pnpm-workspace-state-v1.json`,
  and every entry whose name does not begin with a dot;
  every other dot-leading entry is left out whole.
  Caches deeper inside package folders match `leaves-out`'s own rule,
  and every repeatable `--leave-out <relative>` path is left out too.
  It refuses a destination equal to or inside `<source>` and one that already holds `node_modules`,
  follows no link out of the destination while writing,
  and when it fails halfway it removes the folders it made and says nothing was left or which folder could not be removed.
  It starts no program,
  opens no connection,
  writes only below the destination,
  and leaves no installed-folder record,
  allowance,
  store marker or fetch record.
  It exits 0,
  or exits 1 with one `chromapm package-links: <reason>` line on standard error.
- `chromapm list`:
  compares the installed tools with the lock.
  Exits 1 on drift.
  Also names the old copies of this repository's tools that `install` would retire,
  which are not drift.
  A tool whose program link runs a build that `chromapm use --program` switched carries
  `(runs a build switched at <date>: <what the build printed for --version>)` on its line.
  It starts `rustup` twice for each `rustup-toolchain` row whose toolchain is at its version
  (see "The plan" for those two questions),
  and once more,
  `rustup default`,
  for a machine-global `rustup-toolchain` row whose options declare `rustupDefault`,
  whose different default it reads as drift of that row.
  A `rustup-components` row starts it once,
  for the components the toolchain its channel names holds,
  and its line names the declared part that is missing,
  or the command that installs the toolchain when rustup holds none of that channel
  (see "The plan" for that reading and for what each state prints).
  Both of those questions end at a deadline:
  `rustup which --toolchain <channel> rustc`
  and `rustup component list --installed --toolchain <channel>` each have 8 s to answer.
  If a query is still running after 2 s,
  the progress message names the command and its deadline.
  An expired query reports how long the command waited,
  explains that the parts could not be read and names the command to retry.

  An unanswered compiler lookup can print the following diagnostic.

  ```text
  chromapm: `rustup which --toolchain nightly-2026-12-22 rustc` gave no answer within 8.0 s of this command starting it, so this command stopped waiting for it, ending it if it was still running, and the toolchain's parts could not be read. That is not an answer that the toolchain holds nothing. This result cannot authorize an installation or removal. The deadline is 8.0 s, at least 10 times the slowest of 128 successful queries measured on one machine, on 2026-12-22. Try this command again. If the same question fails, run `rustup which --toolchain nightly-2026-12-22 rustc` directly and check its output and the installed toolchain folders
  ```

  What each command does when that first question is ended is under its own bullet:
  `list` prints no report and exits 1,
  `install` starts no `rustup` and adds nothing for that row,
  and no command writes down that the toolchain holds no parts.
  An ended `rustup component list --installed` is the other state:
  the toolchain itself was read,
  so `list` prints its report,
  the row is drift,
  and its `drift` line carries that question's sentence after `its components and targets could not be read: `,
  which "The plan" describes beside the listing it names.
  A question the deadline ends is stopped and then waited for at most 300 ms:
  a program the kernel is holding inside a call acts on no signal until that call returns,
  so a wait for the program itself would be the silence the deadline exists to end.
  When the 300 ms run out the sentence adds a clause saying the program was still there,
  that a program the kernel is holding acts on no signal until its call returns,
  and that it may still be in the process table and ends when that call does.
  That state is reported and not waited for.
  The 300 ms rests on two measurements,
  both in the record this paragraph ends at.
  The first is of the program this wait really holds,
  the installed repository link check,
  stopped the way the launcher stops it,
  2,226 times on 2026-12-01:
  its stops took 0.2768 ms at the median and 26.1044 ms at the slowest,
  so 300 ms is 11.5 times the slowest of them.
  The second is of `sh` and `sleep` stand-ins,
  1,200 stops measured on 2026-11-30,
  600 of one that had closed both its pipes and 600 of one that had not,
  whose medians were 0.1830 ms and 0.1903 ms and whose slowest samples were 4.5965 ms and 5.8619 ms,
  and that measurement is what the bound was set from before the check itself was stopped;
  the real program's slowest stop is 15.9 times the stand-in's.
  The bound is below the question's own deadline,
  so the 8 s deadline and the 300 ms stop allowance together budget 8.3 s.
  While a question whose pipes have closed is awaited before its deadline,
  the command asks the system whether the program has ended once a millisecond.
  Two counts of what that costs are in the record,
  and they differ because a pause of a millisecond really takes a little longer than a millisecond:
  by the grain alone it is a thousand asks a second,
  0.405 ms of this command's own CPU per second of waiting,
  and 8,000 asks and about 3.24 ms in the full 8 s deadline.
  In the measurement the same loop made 911 to 925 asks a second,
  about 0.37 ms of CPU per second,
  and at the midpoint about 7,344 asks and 2.97 ms in that whole deadline.
  One ask was measured at 0.4045 microseconds over 2,000 asks on 2026-11-30,
  and the rates came from ten rounds of three seconds at this grain.
  What that trades is the lag between a program ending and this command noticing it,
  which the grain makes one millisecond and a measured pause makes that little bit more.
  The three measurements,
  their commands and their figures are in the package's record `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`.
  The longest of 128 successful answers measured on 2026-12-22 took 748.023 ms.
  Four answers exceeded the old half-second deadline.
  The 8 s deadline retains at least ten times the observed maximum.
  The full method,
  the ratios with their ranges,
  and what the measurement does not cover are in `doc/the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md`.
  Every other program a toolchain command starts through that runner keeps no deadline and is waited for however long it needs,
  and its exit is waited for by the system's own blocking wait rather than by any timer,
  so a `cargo binstall`,
  a `tar`,
  a `rustup toolchain install` or a compile that takes minutes is not ended;
  one that never answers makes that command wait for ever,
  and the line below is the only word it gives.
  Two starts do not go through the runner and print no such line,
  which is what each needs:
  a launcher replaces itself with the program its record names (`src/toolchain/launcher/starting_it.rs`),
  and the check for the repository link to the 860 drive starts its own program under its own deadline (`src/toolchain/repository_link_cause.rs`).
  What such a wait says is one line on standard error once it has passed 2 s,
  naming the program and every argument it was started with:

  ```text
  chromapm: still waiting for `cargo binstall --no-confirm fd-find` to answer, 2.0 s after this command started it; no deadline ends that wait
  ```

  The 2 s comes from what an ordinary answer costs.
  The round that shipped the line measured it on 2026-11-28 with three arms interleaved in each of 40 rounds:
  this machine's `rustup 1.29.3` answering `--version` took 4.39 ms at the median and 45.61 ms at its slowest,
  and a stand-in answering `which` and `component list` took 12.85 ms and 12.63 ms at their medians
  and 26.58 ms and 26.28 ms at their slowest.
  So 2 s was 44 times the slowest answer a real `rustup` gave in that round,
  30 times the slowest sample of the two stand-in arms,
  and above the spread of the control arm,
  whose slowest sample was 10.4 times its median.
  The November timing of the real queries placed 2 s at 58 times their maximum.
  What that costs when `rustup` answers:
  20 to 116 ms for the whole `list` command with the row's components and targets declared,
  against 6 to 15 ms for a row that declares none and so asks only which toolchain the channel is,
  measured on 2026-11-27 in seven interleaved rounds run three times over,
  with this account's own `rustup 1.29.3`
  and a hard-linked copy of this machine's pinned toolchain,
  on a machine other sessions were loading;
  one question alone cost 4 to 31 ms at the median of those rounds.
  A cut-off for those other programs is not shipped:
  a crate that compiles for minutes would be ended,
  and an ended `cargo install` leaves a partial build.
- `chromapm use <tool> --program <file> [--global]` and `chromapm use <tool> --released [--global]`:
  switches the program link of a tool this repository publishes as a release archive
  between the released program and a copy of a program built from the checkout.
  `--program` copies the file into `<version folder>/<program>-<version>-built-<seconds>-<process id>/<program>`
  and starts the copy with `--version`:
  when the system refuses to start it,
  the copy folder is removed and the command answers one line with the system's own words,
  while a copy that starts and ends with a status other than 0 is a program that starts.
  The released program is `<archive file name without .tar.gz or .zip>/<program>` in the version folder,
  taking the archive file name from the lock's row for this platform,
  so an earlier install without any extra record works and a link a person pointed at a build by hand is never taken for the released program.
  The command writes a record of the UTC moment and the build's own lines,
  and then replaces the version folder's program link with one atomic rename to a relative path into that folder.
  `--released` replaces the link with that released target in the same atomic rename,
  and answers one line and changes nothing when the tool already runs the released program.
  The lock file is never written,
  the released program file is neither changed nor deleted,
  a `chromapm install --frozen-lockfile` leaves the complete version folder and its switched link as they are,
  earlier copies of the same version stay until the version goes,
  because running programs may still start themselves from them,
  removing an old version removes its build copies with the version folder,
  and a kill at any moment leaves either the released program or the build program.
  The program a person runs reaches the build through the same `current/<program>` link and launcher record as the
  released program,
  so a start adds no file access.
  A tool with several programs,
  a tool the lock does not name,
  and a file that is no program for this machine,
  each answers one line and changes nothing.
- `chromapm store prune [--global] [--dry-run] [--lockfile <file>]...`:
  deletes the cargo tool versions and the version directories the `archive`,
  `cargo-git`,
  `go-install` and `android-sdk` routes install directly under the toolchain root
  that are neither one of their tool's two newest finished versions nor a version a known lock pins
  (a crate this repository publishes keeps its newest finished copy alone),
  also keeps the version a `current` link beside the versions names,
  and settles those links before deleting anything so none is left leading nowhere,
  and the superseded versions of this repository's release archives (see "Cleanup").
  Before it deletes anything it says one line on standard error for each tool folder no known lock names,
  naming the folder and the `--lockfile` flag that keeps a copy in it,
  and one line for each copy it keeps for want of a completion marker,
  naming the copy and saying that a person removes that directory by hand once no lock of theirs wants it,
  and a dry run says the same lines.
  A copy is judged only once its own finish shows,
  so an Android copy that carries no completion marker stays:
  that is every copy installed before the release that writes one,
  and every copy an install was ended in before its marker.
  It removes no component and no target:
  the parts a `rustup-components` row added stay until the toolchain itself goes,
  which the Cleanup section says in the owner's words of 2026-11-30.
  `chromapm cache delete` is the separate question of cargo's registry cache:
  it deletes the superseded cached copies of this repository's own crates
  and leaves every installed version where it is.
- `chromapm prune [--global] [--dry-run] [--lockfile <file>]...`:
  removes what this tool installed for a row through `pnpm`,
  `uv`,
  `rustup` or the `bin` CLI once no known lock names it,
  and names the programs a manager placed that no record of this tool names
  (see "What a manager installed and the lock no longer declares").
  `--dry-run` prints the same lines and removes nothing,
  and `--lockfile` protects a folder no record names.
- `chromapm forget <folder>`:
  drops the folder's entry from the record of folders chromapm installed for,
  and when the folder is not there removes its `list` and `same-allowance-as` files,
  and the empty folders above them up to `allowed-lists`,
  keeping a `forbidden` marker;
  uses no network and deletes no other file,
  and prints whether an entry was there and whether an allowance was removed.
  A file it cannot remove is named in one line and does not stop the rest.
  It exits 1 when the record entry cannot be removed.
- `chromapm store status <tool> <file> [--platform <id>]`:
  hashes a downloaded file and compares it with the lock's SHA-256 for that tool and platform.
- `chromapm cache-folders [--folder <folder>]`:
  prints one line for each cache,
  store and build folder of `uv`,
  `cargo` and `pnpm`
  for the environment the command starts in,
  with the owner,
  the kind and the percent-encoded folder separated by tabs:
  `uv`'s cache,
  `cargo`'s build folder,
  build-script output and registry cache,
  and `pnpm`'s store.
  A folder that does not exist yet is still printed.
  It starts no other program,
  uses no network,
  writes nothing and exits 0.
  `--folder <folder>` sets the folder that pnpm workspace files and relative paths resolve against,
  defaulting to the current folder.
  It reads no Cargo configuration file,
  as the wrapper's guard reads only the environment today.
  It compares device numbers instead of pnpm's hard-link probe,
  so it does not see a folder on the same file system that refuses a write.
- `chromapm bin [--json]`:
  prints the directory the executables are linked into;
  with `--json`,
  `exposureDir`,
  `pathDirs`
  and `bins` as JSON for the IDE launcher.
  It reads only the plan and the file system.
- `chromapm catalog-specifiers --folder <folder> --which [--unfinished] [--all-tracked <file>]`:
  reads changed paths on standard input,
  each ended by a NUL byte and relative to `<folder>` with any bytes,
  and prints on standard output the paths whose content the check wants,
  each ended by NUL,
  in the order the second call takes them.
  Nothing wanted prints nothing and exits 0.
  A wanted path need not be among the changed ones:
  the workspace file is wanted whenever a manifest is judged as a whole.
  When the workspace file `pnpm-workspace.yaml` is among the changed paths,
  the first call needs every tracked path:
  it prints nothing and exits 4,
  `CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE` in `src/constants.rs`,
  and the caller calls again with `--which --all-tracked <file>`,
  a file of NUL-ended relative paths,
  to get the wanted workspace file and every tracked `package.json` beside the changed unsupported manifests.
  `--unfinished` says the paths are one step of a commit that is not whole (`git add`):
  only spelling is judged,
  the workspace file is not wanted and every tracked path is not needed.
  It exits 1 with one `chromapm catalog-specifiers: <reason>` line on standard error
  when the changed paths or the all-tracked file cannot be read,
  or when the wanted paths did not reach standard output whole.
- `chromapm catalog-specifiers --folder <folder>`:
  reads one frame for each path the first call named,
  in that order:
  a big-endian 64-bit path byte count,
  the path bytes,
  one presence byte,
  `0` when the file does not exist in the snapshot and `1` when a big-endian 64-bit content byte count and
  that many content bytes follow;
  the paths leave the command line,
  because a commit can touch more manifests than a command line holds.
  It finds the workspace file among the frames by its name `pnpm-workspace.yaml`.
  It judges each present manifest against the catalog-specifier rule,
  prints one JSON object on each line for every finding,
  exits 0 also when it finds some,
  and exits 1 with one `chromapm catalog-specifiers: <reason>` line on standard error
  when the workspace bytes or the frames cannot be read,
  or when the report did not reach standard output whole.
  An absent frame reports nothing,
  as a deleted manifest cannot add a literal version.
  It starts no program,
  uses no network and writes no file.
  It reads no file under `<folder>`:
  the folder is the workspace root the relative paths are named from.
  The bytes come on standard input because the Git wrapper judges a commit snapshot,
  which can differ from the files in the folder.
  Each finding is a JSON object with `kind`,
  `path` (with undecodable path bytes shown as the replacement character),
  `pathBytes` (the exact path bytes as an array of numbers),
  the optional `section`,
  `name`,
  `specifier`,
  `detail` and `catalog` fields where the rule carries them,
  `overridden` and `message` (the rule's sentence and the same text the wrapper's policy shows).
  A file whose last path segment is not `package.json` is judged by its name alone,
  so `package.json5`,
  `package.yaml` and `package.yml` are reported and any other file is ignored,
  as in the wrapper's policy.
  A caller that judges a push or an unfinished commit wants no workspace file,
  which checks specifiers by spelling only.
- `chromapm setup [--global] [--no-enable] [--unit-directory <folder>]`:
  writes the two systemd user units that start one store's cleanup pass when an install leaves the marker in that
  store,
  and enables the path unit that watches that file
  (see "Cleanup" for what the marker is and what the pass does with it).
  The record that decided this behaviour,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  calls the names proposals and leaves the command's own name open (lines 8308 and 8344 to 8345),
  so the verb name `setup`,
  the option names and the unit names are proposals the owner may veto.
  It writes one pair per store,
  and each file's name carries the store's own word:
  `chromapm-prune-repo.path` and `chromapm-prune-repo.service` for a checkout's store,
  `chromapm-prune-global.path` and `chromapm-prune-global.service` for the machine-wide one.
  The path unit holds `[Path]` with `PathExists=<store>/an-install-finished` and `[Install]` with
  `WantedBy=default.target`,
  and the service holds `[Service]` with `Type=oneshot` and the store's own pass,
  `ExecStart=<chromapm> store prune` (line 8311).
  A checkout's service also carries `WorkingDirectory=<that checkout>`,
  and `--global` writes a pair whose command is `store prune --global` and which carries no `WorkingDirectory=`,
  since a command started from `/` finds no plan and says so
  (`src/toolchain/scope.rs`,
  `find_repo_root`).
  Neither file types a duration,
  a burst or a limit:
  the manager's own defaults decide those,
  and the container run of 2026-12-04 measured which limit stops a failing pass
  (`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`).
  `ExecStart=` names the account's exposure farm link `chromapm` and never a build folder
  (see "The farm also carries the running `chromapm`"),
  and the command refuses in words when that path is not a file.
  Each unit goes into the folder a user manager reads,
  `$XDG_CONFIG_HOME/systemd/user` (`~/.config/systemd/user` when that variable is unset),
  or into the folder `--unit-directory` names;
  a manager reads only its own folder,
  so a copy written elsewhere is for a person to move or to paste.
  The four files are one pair per store,
  named for that store,
  so a machine that installs the checkout's pair and then the machine-wide one has both,
  and each store's install starts its own store's pass.
  The store's word is read from the scope's own kind,
  `repo` for a checkout and `global` for the machine,
  and never from the store folder's name
  (`src/toolchain/scope.rs`,
  `ScopeKind::store_word`).
  Run `chromapm setup` from a checkout and `chromapm setup --global` for the account.
  Each invocation writes the path and service files for its own store.
  No reload of the manager is asked for by any of this,
  which is the 2026-12-04 answer's own shape of the enable call:
  a manager that is already running keeps the units it loaded until it next reloads,
  and `systemctl --user daemon-reload` makes it read the folder again
  (`systemctl(1)`,
  "Reload the systemd manager configuration"),
  as the next login does.
  A path that a unit file cannot carry,
  because it holds a line break or another control character,
  a space at either end,
  or bytes that are not text,
  is refused before any file is written,
  in one sentence naming the path and the character.
  It then enables the path unit with `systemctl --user enable --no-reload` and starts it with `systemctl --user start`,
  which is the call the record settles as "enables its unit without a reload of the manager" (line 8357):
  `enable --now` reloads the manager,
  as the container run of 2026-12-04 showed,
  and the two calls do not.
  This command types no number for either call:
  the client is what ends it,
  which a container run of 2026-12-05 measured in three states:
  with the manager answering,
  `enable --no-reload` took 0.006 to 0.009 s and `start` 0.006 to 0.009 s over five rounds of each;
  with no user manager at all,
  each call ended in 0.004 to 0.005 s with "Failed to connect to user scope bus via local transport:
  Connection refused";
  and with the manager frozen by `SIGSTOP`,
  each call ended by itself after 90.096 s and 90.087 s with "Transport endpoint is not connected".
  So a manager that answers costs milliseconds and a wedged one costs about a minute and a half,
  and neither figure is one this tool chose
  (`doc/what-a-container-showed-the-marker-the-units-and-the-wheel-a-pass-can-take-2026-12-05.md`).
  A manager that refuses the enable or start request,
  or one whose wait for either request ends without an answer,
  makes the command say one sentence naming `systemctl` and the manager's own words and end 1,
  which is the record's "refuses with words where no user manager answers" (line 8358).
  `--no-enable` writes both files and asks no manager.
  Where no user manager runs nothing cleans up,
  which is the owner's answer of 2026-12-02:
  "where no user manager runs,
  nothing cleans up (no hard dependency on
  systemd)" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  lines 7186 and 7187),
  and a person runs `chromapm store prune` by hand there.

`list` refuses when the plan and lock disagree,
and names `chromapm install --lockfile-only --offline` or `chromapm update <ids>`;
`install` does the same when frozen,
and otherwise updates the lock itself:
it resolves the new entries and writes the plan's other declaration changes.

### The scope word of a printed command

Every sentence a refusal prints names a command a person is meant to paste,
and that command names the scope of the run that printed it:
a machine-wide run's command carries `-g` after its verb,
and a checkout's run names no scope word at all.
The scope word follows the verb,
so `chromapm update -g <tool id>` and `chromapm install -g --lockfile-only --offline` are one command each,
and every sentence still names the same repair it named before.

A machine-wide sentence may name a checkout's command when it says "inside a checkout",
and no machine-wide command does that work:
the sentence printed for an old copy,
in `src/toolchain/old_copies/why_the_copy_stays.rs`,
names `chromapm install` that way,
because a machine-wide install searches no checkout and keeps the copy,
and the note a machine-wide install records when it searched no checkout,
in `src/toolchain/old_copy_places.rs`,
names the same command for the checkouts it did not read.

Issue 6402 reported what the missing word cost.
In a disposable home that held a machine-global plan and lock,
`chromapm install --global --lockfile-only --offline` printed
`run chromapm update to resolve the plan's tools and write it`,
and that command,
run as printed in a shell outside any checkout,
exited 2 with `no chromapm.plan.jsonc in <dir> or any parent directory; run chromapm inside the repository, set MONOCHROMATIC_WORKTREE_ROOT,
or use --global`.
The pasted command was a second refusal instead of the repair.

Two sentences printed the word before this rule and are the model for the rest:
the machine-global older-lock warning (`chromapm update -g <tool id>`)
and the launcher's advice for a missing program (`chromapm install -g`).

The controls are in `tests/printed_remedy/`.
One reads the sentences its own list names.
It reads each of them in both scopes:
in a machine-wide run the command carries `-g`,
and in a checkout it reads as it did before this rule.
The sentences a run-as-printed control holds are held there instead.
One takes its sites from the source and not from a list somebody made:
it reads every `.rs` file of `src`,
joins a string a line continuation splits,
skips comment lines and the crate's test modules,
and every backticked command it finds must be one of two things:
one built from the scope of its run (`the_command` or `the_command_in_a_checkout`,
in `src/toolchain/the_command_a_remedy_prints.rs`),
or a site that file lists with the reason its own spelling is right.
A command a new sentence writes inside backticks is found and fails it by file and line,
and an entry left behind fails it too,
which is what a hand-made list of sites could not do.
What it cannot see is written down where the scan is:
a command assembled from pieces that are not one literal,
a command whose two ends stand on different lines of a raw string,
a doc comment a `clap` derive would print as help,
and text outside `src`.
Three more controls run a sentence's command where a person pastes it,
in a fresh shell outside every checkout over a disposable home:
the three machine-wide sentences earlier controls held,
the install a run that could not read rustup's host tuple names,
the install a `rustup-components` row whose channel this host does not hold names,
and the install a machine-global launcher whose record leads back names.
A run in a checkout names the same repairs through `chromapm` too,
because the tree's own install links that name into its exposure folder
(`tests/printed_remedy/` reads both).

One of these sentences is the old-copy cleanup's.
Its two arms are the two scopes,
as the heading "When a copy stays" under "Old copies of this repository's tools" says:
a checkout's run names this tree's plan,
`chromapm update <tool id>` and `chromapm install`,
and a machine-wide run names this machine's plan,
`chromapm update -g <tool id>`,
`chromapm install -g`,
and the `chromapm install` a checkout runs,
which is the run that removes the copy.
`tests/old_copies/` runs the built binary as a machine-wide run,
in a directory outside every checkout and over a disposable home,
and holds five things about that arm:
a cargo record above the managed version prints the machine's own words and leaves the copy and its link untouched,
a record that only ties it prints no upgrade at all and moves the link to the managed copy,
`list --global` prints the same words and writes nothing,
and the sentence's own commands,
read out of the printed text and run as printed,
end with the copy removed and the link on the managed copy.
The checkout's arm has the same control,
in that tree.

### Bins the exposure folder links nowhere

After the installers,
the postinstall links and the exposure rebuild,
`install` reads every bin the selected rows of the lock declare
and names each one the exposure folder holds no link for.
A bin of a tool the distribution supplies is left out,
because no link is expected for it:

```text
chromapm install: unresolved bins: uvx
```

That line is two cases,
and the counts and the exit status tell them apart.

- A bin whose tool's own install did not finish,
  which is a tool the counts already call failed,
  is not named in that line.
  One sentence follows the failures instead,
  naming the programs the plan asked for:

  ```text
  chromapm install: cargo:below counts as not installed: the plan declares the bin `below` for it, the exposure folder links none of them, and this run's install of it did not finish
  ```

  The run counts the tool as failed,
  so the command exits 1 and a later run installs it again.
  That was issue 6682's second run:
  `0 installed, 63 unchanged, 0 failed` and exit status 0 for two tools no install had made.
- A bin whose tool this run installed,
  or found already at its locked version,
  keeps the line above and changes no status:
  the install happened,
  and the program is one no install of that tool can add however often it runs.
  Those are a `rustup-toolchain` row's program that no component the row declares installs
  (the row's own rule,
  under "The plan"),
  a program a third-party archive does not hold,
  and a program a crate does not place under its own name.
  The remedy is the row's declaration:
  a component the row has to name,
  or a bin the plan has to correct or drop.

A postinstall link or command whose `sourceBin` program is not found is reported too:
the link as a warning naming the tool,
the link and the program,
and the command as a failed step naming the tool and the program,
so a configured postinstall step that did not run is never silent.
A tool that is not installed yet can be the reason,
and the next install makes the link or runs the command once its program exists.

### A program an install placed and a later change removed

A version directory a release archive was unpacked into says nothing about which of the plan's programs the
archive held,
so `list` could not tell a program the install placed and a later change deleted from a program
no install of that tool adds.
Every archive install now writes `.chromapm-programs` beside the completion marker:
one line for each declared program the copy held when the install finished,
written before the marker.

- A copy that no longer holds a program its record names is not finished.
  `list` reads drift,
  and the next install unpacks the archive again and replaces the copy,
  so the program comes back.
- A program the archive never held is not in the record,
  so it keeps the line the section above describes and changes no status:
  the row's declaration is what has to change.
- A copy an earlier release left carries no record,
  and is read as the directory alone was;
  the next install of that version writes one.
- The newest finished copy of a release archive of this repository is one that holds every program its record names,
  so a newer copy that lost one is not the one `current` names and `list` does not call it installed.

The routes this does not cover,
and why:

- `cargo-binstall` and the registry route:
  cargo's own `check_upgrade` asks only for the binaries it finds in the destination
  (`find_duplicates` tests whether the file exists),
  so a crate whose copy lost one of several programs is called fresh and the install would not put it back;
  making that drift would be a failure no install repairs.
- `pnpm`,
  `uv` and `bin-sourced`:
  their observers read the manager's listing,
  which names packages and not programs,
  and no record of the programs an install placed is kept.
  A record would have to be written by each install,
  and the repair would be the manager's own.
- `rustup-toolchain`:
  its row is judged by `rustup`'s account of the components and targets it holds,
  and the programs it declares are those components' own binaries.
- `go-install` and `android-sdk` already ask every declared program,
  so a lost one already reads drift and the install that follows puts it back,
  and an Android copy is also asked for the SDK's record of every package the plan names,
  which a package step that did not finish leaves no trace of.

### Tool environment

A tool's `env` block names environment variables the tool needs in every process that uses it:
`RUSTUP_TOOLCHAIN` for the Rust toolchain,
`JAVA_HOME` for the JDK,
`ANDROID_HOME` and `ANDROID_SDK_ROOT` for the Android SDK.
Nothing exports them into a terminal by itself:
`install` writes them into a generated JSON declaration for the programs that read it.

- The repository scope writes `.cache/chromapm.env.json` in the worktree.
  The `.cache` folder is gitignored,
  so the declaration stays out of git.
  The machine-global scope (`install --global`) writes no tool environment at all:
  tool variables are exported in this repository's worktrees only,
  never in a shell outside the repository,
  so a global lock's `env` block (its `RUSTUP_TOOLCHAIN`,
  for one) reaches no process through `install --global`.
  The hand-written global `config.toml` is never edited.
- The file is a JSON object mapping each variable name to its resolved string value,
  with members in name order and a trailing newline.
  A process that does not read this file does not see them from it.
- A value with a `/` is relative to the repository scope's toolchain root
  (`<data home>/monochromatic-dev/toolchain`) and is written as an absolute path:
  `android-sdk/23.0` becomes `<toolchain root>/android-sdk/23.0`.
  The lock holds the value with `{version}` already replaced,
  so a version bump moves the path on the next `install`.
  A value that names a directory holding exactly one directory,
  and that inner directory holds the tool's first declared program in its own `bin`,
  is written as that inner directory:
  an Adoptium archive unpacks the whole JDK into `jdk-<release>` below the tool's version directory,
  and Gradle refuses a `JAVA_HOME` one level above it
  (`ERROR: JAVA_HOME is set to an invalid directory`).
  With the layout on the machine,
  `JAVA_HOME` becomes `.../java/temurin-21.0.13+9.0.LTS/jdk-21.0.13+9`,
  and on macOS the archive's `jdk-<release>/Contents/Home` becomes `JAVA_HOME`,
  while `ANDROID_HOME` keeps the SDK root,
  which holds six directories.
  Any other value is a literal (`nightly-2026-11-01`).
  A literal that itself contains a `/` would be read as a path;
  no tool declares one.
- The declaration is rewritten whole from the lock on every full `install`,
  so a tool removed from the lock loses its variables,
  and a lock with no `env` removes the declaration.
  `update` and other partial syncs leave it alone.
  Tools for another OS family are skipped.
- A name that is not a plain identifier,
  a relative value that is absolute or holds an empty,
  `.` or `..` segment,
  a value with a control character,
  and one name declared with two values are refused.
  The refusal fails the `install` with the tool,
  the variable and the remedy,
  and leaves the declaration of the last good run as it was.
  JSON string escaping carries quotes and backslashes back unchanged.
- A terminal gets them from the settings of the account,
  not from this file:
  `JAVA_HOME` names `<data home>/monochromatic-dev/toolchain/java/current`,
  `ANDROID_HOME` and `ANDROID_SDK_ROOT` name `<data home>/monochromatic-dev/toolchain/android-sdk/current`,
  links that `install` makes,
  and rustup's default toolchain names Rust's:
  a machine-global `rustup-toolchain` row whose options declare `"rustupDefault": true`
  has `install --global` make the row's toolchain that default,
  and a row without the option changes no default a person chose
  (see "The plan").

For each row whose `env` block has a value naming its own version folder
(`JAVA_HOME: "java/{version}"` for `java`,
and `ANDROID_HOME` and `ANDROID_SDK_ROOT` for `android-sdk`),
`install` keeps a link named `current` beside the versions,
`<toolchain root>/<tool folder>/current`.
It leads to the locked version's home,
the same directory `.cache/chromapm.env.json` names for that variable,
so `~/.config/environment.d` can name `.../java/current` or `.../android-sdk/current`
and the account settings do not change with each version.
The declaration in `.cache/chromapm.env.json` keeps the version paths as before,
which `cargo-shadow`,
`gradlew` and the writer of library checksums read.

The link is there at every moment:
a new link is renamed over the old one in one step,
never removed first,
and only after the new version's install finished.
Several checkouts share one toolchain root and can lock different versions.
The link never moves back to an older version while the newer one it leads to is there.
A link that leads nowhere is moved to the version that was just installed.
So a checkout whose lock pins an older version still declares that older version in its own `.cache/chromapm.env.json`,
while the shared `current` link can keep leading to the newer version another checkout installed.
A directory or ordinary file already named `current` that chromapm did not make stays,
and that `install` prints one warning line naming it.
`store prune` keeps the version a `current` link names even when the count and locks would delete it,
repairs a link that leads nowhere to the newest finished version it keeps,
and removes the link when no version is left to point at.

### Updating named tools

`chromapm update <tool>...` mirrors `pnpm update <pkg>...`:
it looks up and moves only the tools it selects,
and every other lock row keeps its version and artifacts
(and takes the plan's current `bins`,
`env`
and `options`,
as offline `install --lockfile-only` would give it).
Adding a tool to the plan and running `chromapm update <new id>` locks that tool alone,
the way `pnpm install` after adding one dependency resolves only that dependency.

- A name is a tool id,
  or a pattern in which `*` stands for any run of characters
  (`chromapm update 'npm:*'`);
  a leading `!` excludes
  (`chromapm update 'npm:*' '!npm:wrangler'`),
  and only exclusions select everything else.
  This is the pattern grammar of `pnpm update "@babel/*" "!@babel/core"`.
- A name that matches no tool of the plan is refused with exit code 2,
  before any lookup,
  naming it and listing every valid id.
  pnpm 12.16.1 accepts such a name silently and reports "Already up to date";
  that hides a typo here,
  where a name selects what to resolve.
- A plan entry the lock cannot hold as it is
  (no lock row,
  or an edit of `request`,
  `route`,
  `manager`,
  `packageId`,
  `os`,
  `options.asset`
  or `options.bootstrap`) that the names left out is refused,
  before any lookup,
  with the ids to add to the command.
  Writing a lock with such a row kept would fail `install --lockfile-only --frozen-lockfile`,
  and resolving it unasked would move what the command line did not name.
  With no lock file every entry is such a row,
  so a named update cannot create the lock;
  plain `update` does.
- `outdated` takes the same names:
  it reports only the selected tools and exits 1 when one of them would move.
- A name may carry the version to set,
  as `pnpm update <pkg>@<version>` does:
  `chromapm update cargo:fastmod@2.0.0` writes that version into the one entry's `request`
  and resolves that row to it,
  keeping every other row,
  every comment and the file's layout.
  pnpm writes a version back to the place the dependency is declared,
  so this spelling is pnpm's own and not an addition of this tool's:
  measured with pnpm 12.23.0 on 2026-12-01 in disposable directories
  (every case and what it printed:
  `doc/what-pnpm-update-does-with-a-version-2026-12-01.md`),
  `pnpm update is-odd@3.0.1` over a declared `^1.0.0` wrote `^3.0.1` and exited 0,
  and the same command over a `~1.0.0` wrote `~3.0.1`,
  over `1.0.0` wrote `3.0.1`,
  over a `latest` declaration wrote `3.0.1`,
  and given a range of its own (`is-odd@^2.0.0`) wrote that range as it was typed.
  This tool's requests hold no range operator at all:
  a range is `latest`,
  an exact version,
  a channel or a major line,
  so the version is written as it was typed and there is no prefix to carry.
  pnpm also rewrites `package.json` whole and sorts its dependencies while doing it;
  the plan is a file people comment,
  so this tool splices one JSON string and leaves the rest of the bytes as they were.
- A version is resolved,
  never guessed:
  a version this tool cannot resolve leaves both files untouched,
  as `pnpm update is-odd@9.9.9` exits 1 with `ERR_PNPM_NO_MATCHING_VERSION` and writes nothing
  (measured 2026-12-01).
  What a request routes to decides whether the version is asked for:
  an `npm:`,
  `github:` or `pipx:` wheel request asks its registry or API,
  so a version that does not exist fails and nothing is written,
  while a `cargo:` request is locked as written
  (`update cargo:fastmod@2.0.0` asks no registry),
  which is what lets a person raise a pinned crate with no network at hand.
  A version that is not one plain directory name is refused by the same check every resolution passes.
- The tool id is the plan's key and the version is that entry's own request's suffix,
  so the two need not look alike:
  `chromapm update llama.cpp@b9830` writes `github:ggml-org/llama.cpp@b9830`.
- A version naming a tool the plan does not hold is refused with exit code 2,
  before any lookup,
  with the same sentence an unknown name gets.
  pnpm refuses the same thing for the same reason
  (`ERR_PNPM_UPDATE_VERSION_ON_INDIRECT_DEP`,
  "the requested version cannot be recorded",
  measured 2026-12-01),
  and exits 1 there;
  the exit code stays 2 because the mistake is a name the plan does not hold.
- Not mirrored:
  `--latest` (a request's range already says what is wanted;
  `@latest` on the command line is one way of writing it),
  `--interactive`,
  `--depth`,
  and the workspace flags have no counterpart.
  `update` installs only to retry a failed npm or PyPI lookup,
  so it already behaves as `--lockfile-only` does.
- `install --lockfile-only --offline` stays offline.
  `install` resolves a plan that is ahead of the lock,
  as the next section says.

### Looking up independent registries together

In the first pass of `update` and `outdated`,
crates.io,
npm and PyPI can reply at the same time.
Each registry receives its own lookups one at a time in plan order.
The calling thread handles other sources and owns the GitHub release lists.
Exact requests already locked to the same request need no registry read.
Choosing tools by name still limits which tools can make requests.

The updater waits for every first-pass result before it retries a lookup,
reports outcomes or writes the lock.
A tool keeps its position in the plan even when its response arrives last.
If a registry worker cannot start,
the caller does that work.
The HTTP client reserves a system lookup worker before those registry workers can use the last thread.
If even a host lookup cannot start,
the error names the affected URL and the system's reason.
A run where every lookup failed writes nothing.
See [the refused host lookup reproduction][host-lookup-refused] for the diagnostic and recovery.

[host-lookup-refused]: ../../../doc/troubleshooting/chromapm-runs-out-of-threads-while-resolving-a-host.md

### A tool whose lookup fails is held

A plain `chromapm update` (no tool names) sweeps the whole plan.
When one tool's lookup fails there,
that tool is held:
the lock keeps the version and artifacts its row already holds,
every other tool moves,
and the lock is written.
A held tool the lock has no row for keeps none:
no row is invented,
and the plan stays ahead of the lock until a night resolves it.
A run that could resolve nothing at all is a failure and writes nothing,
which is what an unreachable registry met before this rule existed.

- The report names each held tool on a line of its own:
  `held      <tool id>  <why the lookup failed>`,
  and its last line counts what moved and how many tools were held,
  as `wrote chromapm.lock.json (12 tools moved, 1 tool held)`,
  or `is already current (0 tools moved, 1 tool held)` on a night where the held tool was the only news.
- The command then ends `3`,
  which tells this run from one that held nothing (`0`),
  and from one that wrote nothing (`1`),
  as "Exit codes" says below.
  It ends `3` even when nothing moved,
  because a held tool is what a caller has to learn about that night.
  The night of 2026-12-01 to 2026-12-04 met exactly this state four times:
  one Node.js checksum file lacked one archive's row,
  and a plain `update` wrote nothing at all (issue 6917).
- A held row is the lock's own bytes,
  its declaration included.
  A plan entry this run could not resolve therefore leaves the plan ahead of the lock,
  which `install`,
  `list` and the frozen check refuse and name `update <id>` for,
  rather than pairing the new request with the version the lock already had.
- A named `update` and `install` do not hold:
  each asks for particular rows,
  so a lookup that fails there writes nothing and ends `1`,
  as before.
  `outdated` writes nothing and keeps its own contract:
  it reports a failed lookup as a failure and ends `1`.
- A lookup that fails is not retried on this night,
  and the next run tries the same request again by itself,
  because a held row says nothing about what the next night should resolve.
  A newest `github:` release that carries no asset at all no longer holds the tool:
  the lookup falls back to the newest older release that carries one and warns
  (see "The `github:` resolver").

### Adding a tool with install

`chromapm add <tool>...` declares a tool and then converges every row of the lock
that applies to this host,
and `chromapm install <tool>...` (alias `i`) does the same when its command line names tools,
the way `pnpm add <package>` writes a package into a project and the install that follows brings in
every package the manifest and lockfile name.
That is what pnpm says of its own install,
"pnpm install is used to install all dependencies for a project",
at <https://pnpm.io/cli/install>,
read 2026-12-01.
`add` is the spelling whose command line requires at least one tool,
where `install` with none converges what the plan already holds,
and an argument adds a tool the way pnpm's does
(read with pnpm 12.18.0 on 2026-11-13 in a disposable home:
`pnpm i -g is-odd` printed `+ is-odd 3.0.1` and `pnpm ls -g` then listed it).
With `--global` the command writes the machine's plan and lock;
without it,
this repository's.
A run that leaves the machine-wide lock in place also records it in
`<data home>/monochromatic-dev/chromapm/read-locks`,
which is what keeps a checkout from reading that lock's absence as a lock that names nothing
(see "Cleanup",
under the machine-wide lock's questions).
With no tool the command keeps its meaning:
it brings everything the plan holds to its lock.

A tool on the command line does not narrow that reach:
the command runs the same sync a bare `install` runs,
so every locked tool that is not at its locked version is installed,
the postinstall links and commands of every row run,
the exposure folder is rebuilt,
and the old copies of this repository's tools are retired.
A row that fails is printed as one line,
`chromapm install: <id> failed: <message>`,
whether or not the command line named that row,
and a failure on any row ends the command with exit code 1,
the rows that did install left installed.
The frozen switch changes only whether a plan ahead of the lock is resolved or refused,
never what is installed.
No verb of this tool installs a tool on request and nothing else:
`update <tool>` writes and locks only what it names but installs only to retry a failed lookup,
and `--lockfile-only` installs nothing.

- An argument is a tool id the plan already holds (`chromapm i -g tokei`),
  or a request the command adds to the plan first (`chromapm i -g cargo:fastmod`).
  An id the plan holds is installed as it is and the plan is not written at all.
- A request is `<prefix>:<name>` with an optional `@<version>`;
  without a version it asks for the newest,
  which the entry records as `@latest` so the plan keeps floating requests.
  Several tools in one command are allowed.
- A bare name that is neither an id of the plan nor a request is refused,
  naming the prefixes it could take;
  the command never guesses a route.

The prefixes a request can add,
and what names each route's binaries:

- `cargo:<crate>` adds the `cargo-binstall` route,
  which runs the `cargo` the machine has and needs no plan entry.
  Its `bins` are crates.io's own `bin_names` for the version the request asks for
  (`GET https://crates.io/api/v1/crates/<crate>`,
  and `.../<crate>/<version>` for a pinned one).
- `npm:<package>` adds the `pnpm` route,
  whose installer is the plan's `pnpm` entry.
  Its `bins` are the `bin` field's names from the registry's manifest
  (`GET https://registry.npmjs.org/<package>/<version-or-tag>`),
  or the package's own name when `bin` is one text.
- `go:<module>` adds the `go-install` route,
  whose installer is the plan's `go` entry.
  Its `bins` are the module path's last segment,
  which is the name `go install` writes;
  a path that ends in a major-version suffix (`/v2`) names no program and is refused.

A plan that lacks the installer a route runs holds no way to install what the command adds,
so that request is refused before any lookup,
naming the entry to add first.
Both plans this repository ships hold `pnpm` and `go`.

Every other route needs an entry a request cannot describe,
so the command refuses it and names the plan file and this section:
`github:` picks between `archive` and `bin-sourced` and names no binary (`github:owner/repo`),
`pipx:` installs the entry points PyPI does not publish,
`git:` needs `packageId`,
the conda route carries `options`,
and the named origins (`node`,
`go`,
`zig`,
`rustup`,
`aws`,
`rust`,
`android-sdk`,
`java:temurin`) are products whose entries carry fields a request cannot name.
Those entries are written by hand:
"The plan" (above) lists every field,
and "The `github:` resolver" shows how one release's assets are chosen.

The entry the command writes carries the three fields a request and its route settle:

```jsonc
// chromapm.plan.jsonc, the entry `chromapm install cargo:fastmod` writes
"cargo:fastmod": {
  "request": "cargo:fastmod@latest",
  "route": "cargo-binstall",
  "bins": [
    "fastmod"
  ]
},
```

- It is appended after the last entry of `tools`,
  in the order the command named the tools,
  and every other byte of the file stays as the person wrote it:
  comments,
  trailing commas,
  the indentation of the entry above it,
  and the file's own order.
  A comment beside the last entry stays with that entry:
  the comma goes in front of it and the new entry after it.
- It lands without the comment that says why the tool is there.
  Only a person knows that,
  so the command prints
  `chromapm install: no comment says why <id> is there; write one beside its entry in <plan file>`;
  write that comment above the entry.
- The write is one temporary file renamed over the plan,
  under the scope's OS lock,
  and only when the plan still has the content the command read.
  A file another chromapm wrote meanwhile is not overwritten:
  the command refuses and says to run it again.
  The plan also keeps the permissions it had.
- The plan is written first and the lock second.
  A run killed in between leaves the new entry in the plan with no lock row,
  which is exactly the state a plain `chromapm install` finishes
  (see "Installing a plan that is ahead of the lock").
- With `--frozen-lockfile`,
  or in a CI environment,
  the entries the command line added are still resolved and locked,
  as `pnpm add --frozen-lockfile <package>` writes `package.json` and the lockfile.
  Nothing else moves:
  if any other entry needs a lookup,
  or the plan differs from the lock anywhere a run could write without one,
  the frozen refusal stands and no lock is written.
- `install --lockfile-only --frozen-lockfile` is the CI drift check,
  so it adds nothing;
  `install --lockfile-only --offline` resolves nothing,
  so it adds nothing either.
  Both refuse before the plan is touched and name the switch to drop.

### Background downloads and fetch status

`chromapm install --frozen-lockfile --background` links and reuses every tool that is already on this computer,
and for each locked tool whose version is nowhere here it starts one background worker that downloads it.
It requires `--frozen-lockfile` and refuses without it in one line.
The command returns 0 without opening a connection,
and prints one line per missing tool:

`chromapm install: fetching <id> <version> in the background; status: chromapm fetch status --folder <folder>`

Without `--background` an install is unchanged and downloads missing tools itself.

On Linux,
when the folder has a `pnpm-lock.yaml` file and a `node_modules` directory,
and either a symbolic link directly under `node_modules` leads outside the folder unless it points into pnpm's store
(`$PNPM_HOME` or `$HOME/.local/share/pnpm`),
or `node_modules/.modules.yaml` records a `virtualStoreDir` that,
resolved from where the folder stands now,
leads outside the folder,
outside pnpm's store,
and to no directory that stands there,
the same background worker also relinks the copied folder's pnpm links.
It runs the copied-folder repair library's pnpm relink:
`pnpm install --offline --frozen-lockfile`,
with one online `pnpm install --frozen-lockfile` retry only after `ERR_PNPM_NO_OFFLINE_META`.
The command prints:

`chromapm install: relinking packages in the background; status: chromapm fetch status --folder <folder>`

A folder whose links already lead into the folder itself or into pnpm's store,
and whose `.modules.yaml` names a virtual store inside the folder,
under pnpm's store,
or a directory that stands where it says,
is only read,
and no relink is scheduled.
A missing,
unreadable or unparsable `.modules.yaml` relinks nothing by itself and never refuses the install.
The relink runs after the downloads and the local sync in the same worker,
records its state and failure cause in the same record,
and a worker killed part way leaves the relink for the next `chromapm install` to finish.

Without `--background`,
or on the old `chromapm install --frozen-lockfile` command an installed wrapper calls,
no pnpm relink is scheduled and that command stays as it was.

The worker keeps one record per folder and lock digest under `<data home>/monochromatic-dev/chromapm/fetches/`,
with a lock file beside the record and the worker's output in the log file there.
It downloads missing tools one by one into the existing staging directory,
publishes each with the existing completion marker and rename,
links what is installed with a local sync,
and then relinks the copied folder's pnpm links when the record asks for that.
A failure records its cause in the record and leaves any existing version directory and links untouched.

`chromapm fetch status [--folder <folder>]` reads that folder's record and prints one line per tracked tool:
`waiting`,
`downloading`,
`done`,
or `failed` followed by the cause,
and one line `chromapm fetch: relinking packages: waiting|running|done|failed` when the record carries a relink,
with its cause after `failed`,
or `the worker ended before it was done; the next chromapm install tries again` when no worker holds it.
When the record exists it ends with `chromapm fetch: worker is running` while the worker holds the record,
or `chromapm fetch: no worker is running` once the worker has ended,
so a caller reads a running worker from an ended failed or killed one.
A failed or offline fetch is not retried by a loop that runs on.
The next `chromapm install` tries again;
`fetch status` only tells and starts nothing.

The worker starts in a session of its own with `setsid`,
no standard input,
and its output in the record's log file,
so it outlives the command,
its terminal,
and a caller that ends its own process group.
It does not leave the caller's cgroup:
where a caller kills its whole cgroup and no user service manager exists to give the worker a transient scope,
the worker is ended with it.
No unit file is written.

A launcher whose tool is still downloading prints one line on standard error naming the tool and its locked version,
waits on the record's lock with no deadline of its own,
and then runs the tool;
a failed download ends the call with the recorded cause.
When the record says the tool is unfinished and no worker holds the lock,
the launcher runs the worker itself in the foreground and then runs the tool.
Ctrl-C while waiting ends the call and leaves the background worker downloading.

### Installing a plan that is ahead of the lock

`chromapm install` mirrors `pnpm install` after a dependency was added to `package.json`:
the entries the lock cannot hold as they are
(the same set the named `update` refuses to leave out:
no lock row,
or an edit of `request`,
`route`,
`manager`,
`packageId`,
`os`,
`options.asset`
or `options.bootstrap`) are resolved,
only their rows are written to the lock,
and then the install runs.
No other row moves,
exactly as with `chromapm update <those ids>`,
and the report prints `chromapm install: locked <id> <version> ...` for each.

- Frozen:
  with `--frozen-lockfile`,
  or when a CI environment is detected,
  `install` resolves nothing into an existing lock:
  it refuses as before,
  names `chromapm update <ids>` for exactly those entries,
  and says why it did not resolve.
  pnpm's `--frozen-lockfile` is "true by default in CI environments"
  and "pnpm detects a CI environment with the same rules as the ci-info package.
  Set `CI=false` to turn detection off" (<https://pnpm.io/cli/install>).
  chromapm ports those rules (`src/toolchain/ci_detect.rs`):
  `CI=false` means not CI,
  otherwise `CI`,
  `BUILD_ID`,
  `BUILD_NUMBER`,
  `CI_APP_ID`,
  `CI_BUILD_ID`,
  `CI_BUILD_NUMBER`,
  `CI_NAME`,
  `CONTINUOUS_INTEGRATION`,
  `RUN_ID`,
  or a CI vendor's own variable (for example `GITHUB_ACTIONS`) means CI.
- `--no-frozen-lockfile`:
  resolves even in CI,
  like pnpm's `--no-frozen-lockfile`.
  The two switches cannot be combined.
- **A lock that does not exist** is resolved in full and written by `install`,
  frozen by CI or not,
  and then the install runs.
  pnpm's `--frozen-lockfile` defaults to "true,
  if a lockfile is present" in CI,
  so `CI=true pnpm install` with no `pnpm-lock.yaml` resolves and writes one
  (checked with pnpm 12.16.1 in a disposable directory).
  `--frozen-lockfile` given explicitly refuses instead,
  as `pnpm install --frozen-lockfile` does with no lockfile
  (it fails with `ERR_PNPM_NO_LOCKFILE`),
  and names `chromapm update`.
- **A failed lookup** stops `install` before anything is written or installed,
  naming the entry and the URL.
  `install` never holds a tool:
  the entries it resolves are the ones it came to install,
  so a lock written without one would install everything except the entry that started the run
  (a plain `update` holds instead,
  see "A tool whose lookup fails is held").
- Offline-fixable edits:
  a plan that differs from the lock only in what `install --lockfile-only --offline` fixes
  (`bins`,
  `env`,
  the install options,
  a removed entry,
  the order) is written into the lock by a non-frozen `install`,
  without a lookup and without moving any version,
  and the report prints `chromapm install: lock updated from the plan: ...` for each change.
  This is pnpm's non-frozen install,
  which updates the lockfile for any manifest change.
  The same write also carries these edits when a new entry is resolved in the same run.
  Frozen (`--frozen-lockfile`,
  or CI with a lock present) refuses instead,
  writes nothing,
  and names `chromapm install --lockfile-only --offline`.
- **A lock whose digest does not match** is refused naming the restore,
  under either policy.
  `list` never resolves and never writes.

### No compiler starts unless the command asks

`install` and `add` start no compiler on this computer.
`--compile-on-this-computer` lets one run build from source what has nothing prebuilt.
Without it:

- A `cargo-binstall` row of a third-party crate runs with `--disable-strategies compile`.
  cargo-binstall still takes the crate's own release archive or a quick-install build,
  and compiles nothing.
- A `cargo-git` row and a `go-install` row can only build,
  so nothing is built for them.
  A `cargo-git` version directory that already holds a finished build is still taken as installed.
- A `uv` row runs `uv tool install` without `--no-build`,
  so uv may build a plain Python package that ships only a source distribution.
  The run gives uv a folder first on `PATH` whose stand-ins for `cc`,
  `gcc`,
  `g++`,
  `c++`,
  `clang`,
  `clang++`,
  `rustc`,
  `cargo`,
  `go`,
  `make`,
  `cmake`,
  `ninja` and the other compilers and build tools named in `src/toolchain/the_folder_that_refuses_compilers.rs`
  each write one line naming the refused program and exit 127,
  and sets `CC`,
  `CXX`,
  `CARGO`,
  `RUSTC`,
  `AR`,
  `LD`,
  `GO`,
  `MAKE`,
  `CMAKE`,
  `NINJA` and the rest of that module's compiler variables to those stand-ins.
  uv 0.14.0's isolated build environment inherits the process's own `PATH`
  (`crates/uv-build-frontend/src/lib.rs` reads `env::var_os(EnvVars::PATH)` into `modified_path` and sets it on the
  backend with `.env(EnvVars::PATH, modified_path)` in `PythonRunner::run_script`,
  [uv 0.14.0 source](https://github.com/astral-sh/uv/blob/0.14.0/crates/uv-build-frontend/src/lib.rs)),
  with uv's temporary virtual environment's `bin` folder ahead of it and the refusal folder next.
  A build that needs a compiler therefore fails with the stand-in's line naming it,
  and uv's error carries that line into the stay-behind sentence.
  Measured with uv 0.14.0 on 2026-12-25:
  a plain `proxy-tools` 0.1.0 source build finished,
  a C extension failed with `chromapm refused to start cc`,
  and a Rust extension failed with `chromapm refused to start cargo`.
  An absolute path to a compiler inside a package's own build script gets past this folder:
  that is the limit of this fence,
  and `--compile-on-this-computer` leaves no fence in the way at all.

A tool that would have to be compiled stays behind:

- The installed version stays and stays linked,
  the other tools are installed,
  and the run does not fail for this one.
  It prints `chromapm install: <id> stayed behind at <old> (the lock pins <new>): <why>.
  To compile it on this computer, run \`chromapm install --compile-on-this-computer\`` on one line,
  with `-g` for the machine-wide pair,
  and after it the downloader's own reason lines.
  A download that timed out can look the same as a missing archive,
  and those lines say which it was.
- The run's summary line counts it in its own slot:
  `chromapm install: <n> installed, <n> unchanged, <n> failed, <n> stayed behind`.
- With no installed version the tool the lock names is missing,
  so the run counts it as failed and exits 1,
  saying `<new> was not installed and no other version of <id> is`.
- `list` reports drift for it with both versions:
  `drift   <id>  locked=<new>  observed=<old>`,
  not `observed=(absent)`.

A CI run is no exception:
a job that needs a tool built passes the option.
`update` has no such option and starts no compiler:
all it installs are the `pnpm` and `uv` tools its lookups need.
The option does not reach two things the plan can ask for by name:
the build scripts `pnpm add --global` runs for the packages a row's `allowBuilds` names,
and a row's postinstall commands.

## How it installs

- `rustup toolchain install --no-self-update <channel>`,
  then `rustup component add` and `rustup target add`,
  straight from the lock.
  For a machine-global row whose options declare `"rustupDefault": true`,
  `install` then asks `rustup default`
  and runs `rustup default <channel>` only when another toolchain is the default,
  after the toolchain and its components and targets are complete,
  whether this run installed the toolchain or found it at its version;
  a refused `rustup default` fails that row and leaves the toolchain installed.
  A row without the option never asks or changes rustup's default.
  A toolchain that is already at the locked version,
  which another program installed,
  is not skipped:
  `install` asks `rustup component list --installed` for that toolchain,
  adds only the declared parts `rustup` does not list,
  and reports the tool as installed with one line per part it added.
  A target counts as installed when its `rust-std-<triple>` line is in that listing,
  which is the listing `rustup target list --installed` filters for,
  so the target question costs no second start.
  A listing or an add that fails fails that tool rather than counting it unchanged.
  `install` then asks `rustup which --toolchain <channel> rustc` once for the row,
  after the installers ran,
  to learn the directory the farm links from (see "The plan");
  `list` does not build the farm and never asks that question of an install.
  That question and the component listing each have an 8 s deadline.
  A question ended there fails that tool with a sentence saying the toolchain's parts could not be read,
  and nothing is added and nothing is written down for it
  (the measurement behind that bound is under the `list` bullet of "Commands").
  Every other program this command starts keeps no deadline,
  and a wait that passes 2 s prints one line on standard error naming the program and its arguments.
- `cargo binstall --no-confirm --root <toolchain root>/cargo/<crate>/<locked> --version <locked> <crate>`
  (see "Cargo tool installs").
- `cargo install --git <url> --rev <locked revision> --root <hidden directory> <package>`,
  only with `--compile-on-this-computer`,
  built in a hidden directory beside the version's name
  and given that name only when the build has finished
  (see "A build from a Git source").
  A build that fails removes the hidden directory and touches nothing at the version's name,
  and a run killed at any step of it leaves a hidden name that no version scan lists.
  `list` reads a version of this route as installed when that directory carries the completion marker
  and holds every executable the plan declares:
  the directory alone proves nothing,
  because `cargo install --root` creates it before it fetches anything.
- `pnpm add --global <package>@<locked>`,
  after which `install` reads the package back with the `pnpm list --global --depth=0 --json` that `list` uses:
  pnpm exits 0 for a package whose links it wrote unreadably,
  so a package that is still absent or listed at another version fails the install,
  naming the package and what was observed.
  `uv tool install --force <package>==<locked>`,
  or a wheel whose SHA-256 the lock records,
  is read back with the `uv tool list` that `list` uses,
  for the same reason
  (without `--compile-on-this-computer` it runs with the compiler refusal folder first on `PATH`
  and in the compiler variables,
  see "No compiler starts unless the command asks"):
  a tool that is still absent,
  or listed at another version,
  fails the install with the package,
  the locked version,
  what the listing said and the directory `uv tool dir` names.
  The command links use the directory printed by `uv tool dir --bin`.
  A nonempty `UV_TOOL_BIN_DIR` wins,
  then an absolute `XDG_BIN_HOME`,
  then `$XDG_DATA_HOME/../bin` for an absolute `XDG_DATA_HOME`,
  then `$HOME/.local/bin`.
  The parent step follows directory symlinks.
  Keep these settings the same when installing and running the tool.
  If the package is present but the commands are missing,
  [check both directories](../../../doc/troubleshooting/chromapm-cannot-find-the-tools-uv-installed.md).
  uv 0.14.0 removes the old environment and its entrypoints before it builds the new tool
  (`crates/uv-tool/src/lib.rs` calls `uv_fs::remove_virtualenv` before creating the replacement),
  so a failed build would otherwise leave no old program.
  chromapm first installs the new version into a staging folder under the state directory's
  `uv-install-staging/<operation>` with its own `UV_TOOL_DIR` and `UV_TOOL_BIN_DIR`;
  when that staging install cannot finish without a compiler,
  the old version stays untouched and the tool stays at its old version,
  the run prints the stayed-behind line naming `--compile-on-this-computer`,
  and links stay as they were.
  When the staging install succeeds,
  chromapm backs up the old environment beside the real uv tools folder
  in `.chromapm-uv-backup-<tool>-<operation>` by renaming it on the same file system
  (or under `<state dir>/uv-install-backup/<tool>/<operation>` by copying when that rename fails),
  writes a `manifest.json` naming its entrypoint links,
  runs the real install with `--no-build`
  (retrying once without it only when uv refuses source distributions under that option,
  still under the compiler fence when this run may not compile),
  and restores the old environment and entrypoints if the real install or its read-back fails.
  The staging and backup folders are removed after a successful install or restore.
  A run killed between uv removing the real tool and the restore leaves the backup behind;
  the next run that observes or installs the tool restores that backup first,
  unless the real tool stands there whole,
  in which case it removes the leftover backup.
- `go install <module>@v<locked>`,
  only with `--compile-on-this-computer`,
  with `GOBIN` set to the `bin` directory of the version's install directory,
  after which `install` reads back the executables that directory holds.
  A Go install writes no record anywhere and no manager lists a Go tool,
  so the executables `go` writes are the whole record:
  a `bin` directory holding none of the declared binaries fails the install,
  naming the module,
  the locked version,
  the binaries it expected and the directory to check.
  The version directory itself proves nothing,
  because `install` creates it before `go` runs,
  and `list` reads the same executables,
  so a Go tool with no binaries is absent there too.
- `archive` tools are downloaded,
  checked against the lock's SHA-256,
  and only then unpacked with `tar` or `unzip` when the URL ends in one of these suffixes:
  `.tar.gz`,
  `.tgz`,
  `.tar.xz`,
  `.tar.bz2`,
  `.tar` or `.zip`;
  any other URL is one program,
  gunzipped when it ends in `.gz` and otherwise copied,
  saved under the tool's first `bins` name.
  A file that does not match is deleted and nothing is installed from it.
  Every `archive` tool,
  not only the ones this repository publishes,
  is unpacked into a hidden staging directory,
  marked complete,
  and given the version's name in one exchange where the file system can do that,
  or in two renames where it cannot (see "Repository-published tools keep only the newest version");
  only a release archive of this repository is also checked for its first program before it is published.
  Every archive install writes one more file beside the marker,
  `.chromapm-programs`,
  naming the declared programs it found in the copy,
  and a copy that no longer holds one of them is not finished:
  `list` reads drift and the next install replaces it (see "A program an install placed and a later change removed").
  A program is looked for up to four levels below the version directory,
  matching the archive's inner folders by exact spelling on case-insensitive file systems,
  so macOS `CMake.app/Contents/bin/cmake` and `jdk-<release>/Contents/Home/bin/java` are found
  while `CMake.app/Contents/MacOS/CMake` never stands in for `cmake`.
- `bin-sourced` tools go through the `bin` CLI.
- `android-sdk` tools are unpacked from the locked archive into `<install dir>/cmdline-tools/<version>`,
  then `android sdk install` runs the packages the plan names,
  and the install writes the completion marker into `<install dir>` last,
  after that step exits 0.
  The marker is taken away before a re-install writes anything inside the version directory,
  so a process killed at any instruction of an install leaves a copy no marker calls finished.
  The marker records the tool and the version and no digest:
  the packages are fetched after the archive was verified,
  so the archive's SHA-256 would not describe what the directory holds,
  and nothing publishes an Android copy the way the `archive` route publishes a marked one.
  `list` reads the tool as installed when the `cmdline-tools` directory is there,
  every program the plan declares is found,
  and every package the plan names carries the SDK's own record of it,
  because the unpacking finishes before the package step runs,
  so neither the directory nor the marker says anything about the packages.
  What it reads is the programs and the SDK's records,
  and not the marker:
  the marker stays `store prune`'s to read,
  which is the decision of 2026-11-30T20:54:38-05:00,
  taken by the coordinating session with the owner's veto open,
  not an answer of the owner's:
  see the section "The shadow tools' later questions:
  what the session takes,
  with the owner's veto open"
  of `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  whose words say the marker is written and read this way.
  The programs alone are not enough.
  The shipped plan declares seventeen programs,
  every one of them exists in an SDK whose package step finished,
  and `platform-tools` is the last package the plan names while `adb` is one of the declared programs,
  so a package step that failed after `platform-tools` landed leaves a copy every declared program is in.
  The SDK writes one `package.xml` into a package's own directory once it has installed that package,
  beside the files it placed,
  so a package the step did not finish has its directory and no record of itself,
  and `list` reads such a copy as drift rather than `ok`.
  The next `install` then runs the package step again over the copy that is there.
  This is the SDK's record and not this tool's own:
  an Android copy an install of this tool finished carries both,
  and one whose packages the SDK's own programs fetched into it carries only the packages' records.
  Two limits stay open.
  A copy whose packages are all recorded but whose install was killed between the last package and this tool's
  marker still reads as installed here,
  while `store prune` keeps it for want of the marker;
  a package whose own installation `sdkmanager` records before its files are all in place would read as finished too,
  and nothing on a machine of this project can show that order without downloading a package.
  A re-run does `remove_dir_all` of `<install dir>/cmdline-tools/<version>` and then renames the fresh one in,
  so for that window the command-line tools a person uses are gone;
  no exchange covers that step.
  The packages the earlier run fetched are not removed by it.
  Both of those limits are open too,
  and closing the first needs an exchange of the tools' directory rather than a removal and a rename.
- A name taken from the plan,
  the lock or a release tag is joined onto the toolchain root,
  so each must be one plain directory name:
  a tool id (after `/`,
  `:` and `@` are turned into `-`) and a version must not be empty,
  `.` or `..`,
  hold `/`,
  `\` or NUL,
  or start with a dot,
  a version must not be `current`,
  and a tool id must not map to a directory the toolchain root keeps for something else
  (`cargo`,
  `downloads`,
  `exposure`,
  `launchers`,
  `bin.config.json`;
  the ids `bin` and `node` stay allowed,
  because the shipped lock owns them).
  A bin name must not be empty,
  `.` or `..`,
  or hold `/`,
  `\` or NUL.
  The plan and lock decoders,
  the reader of other worktrees' locks,
  `update` (for a version taken from a release tag) and the path builders all refuse such a name,
  and the message names it.
  A bin name is also refused when the file system the exposure folder is on cannot hold the temporary
  name its link is written under:
  every link is written as `.{bin}.tmp.{process id}.{start time}.{namespace}.{boot}` and then renamed over
  the link's name,
  which adds at most 95 bytes to the bin name,
  so the check is made where the plan is read through the reader that carries it
  (`bin --json` opens the plan through a reader without it,
  so `bin` still prints its document for such a plan),
  against the longest name the file system itself reports for that folder,
  and the refusal names the row,
  the bin,
  that limit and the longest bin name that would fit.
  On a file system holding 255 bytes that is a bin name of at most 160 bytes;
  a declared bin of 161 bytes or more is refused before anything is downloaded
  (see "What the exposure folder holds" for the temporary name and why it carries those facts).
  A file system that cannot be asked leaves the question open,
  and the link write's own error is what a person meets then.
  Entries in the plan's `postinstall` are not checked this way.

## Cargo tool installs

Each `cargo-binstall` tool installs into a cargo root of its own,
`<toolchain root>/cargo/<crate>/<version>`:

```text
# shape of the command install starts for a third-party crate (the paths are examples);
# with --compile-on-this-computer the --disable-strategies pair is left out
cargo binstall --no-confirm --root <toolchain root>/cargo/fd-find/10.4.2 --version 10.4.2 \
  --disable-strategies compile fd-find

# the same for a crate this repository publishes: the compile and quick-install strategies are switched off
cargo binstall --no-confirm --root <toolchain root>/cargo/monochromatic-chromapm/0.2.5 --version 0.2.5 \
  --disable-strategies compile,quick-install monochromatic-chromapm
```

- Binaries land in `<root>/bin` and cargo's own record in `<root>/.crates.toml`.
  Nothing is written to `$CARGO_HOME/bin` or `$CARGO_HOME/.crates.toml`;
  only cargo's registry cache and `binstall.toml` still live below `$CARGO_HOME`.
- `--root` rather than `--install-path`:
  cargo-binstall 1.26.1 (the locked version) documents `--install-path` as having no effect on a package built from source,
  and its source (`crates/binstalk/src/ops/resolve/resolution.rs`) fails with `CargoInstallDoesNotSupportInstallPath`
  when the build-from-source fallback runs with it.
  `--root` is passed on to the fallback's `cargo install --root`,
  so one flag isolates both ways of installing.
  The fallback runs for a third-party crate only,
  and only with `--compile-on-this-computer`.
- A crate this repository publishes never compiles,
  with that option too:
  `--disable-strategies compile,quick-install` makes a missing or unusable release archive fail the install instead of building the
  crate from source (cargo-binstall 1.26.2 otherwise builds it silently;
  measured 2026-11-04:
  the installed `cli-git-native` of `monochromatic-git-policy-cli` 0.5.34 was 13,710,088 bytes
  against the archive's 13,728,056,
  beside a `cli-git-service` the archive lacks).
  When cargo-binstall stops with `Fallback to cargo-install is disabled`,
  the failure names the tool,
  the crate,
  the version,
  cargo-binstall's own `WARN resolve:` and `ERROR resolve:` lines,
  and the ways forward (publish a release whose archive holds every declared program,
  lock a version whose archive fits,
  or,
  for a timeout or rate limit,
  give the install a GitHub token or a longer `BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT`).
  Any other binstall failure keeps the generic message.
  A third-party crate with no prebuilt archive is compiled only with `--compile-on-this-computer`.
  The same flag switches off the quick-install strategy (the third-party cargo-quickinstall host of prebuilt binaries)
  for these crates,
  so their binaries come only from the crate's own release archive.
  cargo-binstall still finds that archive itself from the crate's published binstall metadata;
  chromapm passes no URL.
  Owner decision 2026-11-04 (question tool),
  "A:
  one flag,
  our crates (Recommended)":
  "The point of cargo-binstall is for us to not manually point to gh releases ourselves!"
  Since 2026-11-07 the repository's seven locked tools no longer take this path:
  they use the `archive` route of the repository's GitHub releases,
  because their later `-alpha` releases skip crates.io;
  the owner's answer and what is still open are in `doc/decision/chromapm-adoption.md`,
  "Our seven tools install from GitHub release archives".
  A third-party crate keeps quick-install in every run (measured 2026-11-04:
  `fastmod` and `apple-codesign` resolve only through quick-install).
- Tracking stays on (no `--no-track`):
  the root's `.crates.toml` is the record `list` and `install` read,
  and cargo-binstall's own lock then covers two trees installing one version at once.
- A directory without a record for the crate is an unfinished install and counts as absent.
  The legacy `$CARGO_HOME/.crates.toml` and `cargo binstall --list` are never read for this route.
- The `cargo-git` route installs with `cargo install --git <url> --rev <revision> --root <hidden directory> <package>`
  and gives the version's name the finished build in one rename
  (see "A build from a Git source").
- Third-party crates coexist per version:
  each tree's `.cache/chromapm-bin` links the version its own lock names.
- A tool whose crate name starts with `monochromatic-` (the prefix the registry prune already uses for this
  repository's own crates) is repository-published.
  Letter case and `_` versus `-` are ignored,
  as crates.io ignores them,
  so `Monochromatic_X` is the same crate;
  a name that merely contains `monochromatic` elsewhere is not.
  The same rule decides the newest-only layout and the never-compile rule,
  so the two cannot disagree.
  So is an `archive` tool whose request names `github:Aquaticats/Monochromatic`
  (in any letter case,
  because GitHub owner and repository names are case-insensitive)
  and whose `options.tagPrefix` starts with `monochromatic-`:
  a release archive of this repository,
  such as `chromapm` itself,
  whose plan entry is `github:Aquaticats/Monochromatic@latest` with `"tagPrefix": "monochromatic-chromapm-v"`
  so that the lock records the archive's SHA-256 for the bootstrap.
  A tool of any other repository is never judged by this rule,
  whatever its tag prefix.
  The plan and lock carry no second list of them.
  See the next section.

### A build from a Git source

`cargo:below` and the tool built from the slint repository came this way,
both `cargo install --git` builds whose `git fetch` was refused (issue 6682).
The build is made in a hidden directory beside the version's name:

```text
<toolchain root>/<install dir name>/.<version>.staging.<process id>.<process start time>.<process namespace>.<boot id>
```

`cargo install --root <directory>` creates that directory and the `bin` inside it
before it fetches anything,
so the version's name is given to a build only when the build has finished:

- The completion marker is written into the hidden directory last,
  after `cargo install --git` exited 0 and after every executable the plan declares was found there.
  It records the tool and the version and no digest,
  because nothing hashed those bytes;
  no lock vouches for such a copy,
  so no later install publishes it.
- The finished build is then given the version's name by the publish the `archive` route uses:
  one rename where that name is free,
  and the exchange or the two renames that route describes where an unfinished copy stands there.
  A copy already at the version's name is kept only when it carries the marker and holds every executable the
  plan declares,
  which is the same question `list` asks,
  so a marked copy that lost one of them is replaced by the fresh build instead of making every later install
  throw its build away.
  A finished copy another install published in the instant between is kept,
  and this run's copy is dropped.
- A build that fails removes the hidden directory it made,
  so nothing stands at the version's name and no later run can take the failure for an installed tool.
- A build that exits 0 but does not hold every executable the plan declares is no install:
  it fails naming the hidden directory,
  the programs the plan asks for that the build does not hold,
  and that the plan's `bins` for that tool must name programs the crate holds.
  Nothing is given the version's name.
- A publish that fails keeps the finished build under the hidden name,
  and its failure says what the later install does with it:
  that install builds the version again rather than publishing those bytes,
  no install publishes or removes the directory,
  `store prune` removes it once the process that made it has ended,
  and that prune names the one it cannot judge and leaves it.
  No task or timer runs `store prune`,
  so a killed installer's hidden directory stays until a person runs it
  (see "What a kill leaves and what the next install does about it").

`list` reads a version of this route as installed when its directory carries the completion marker
and holds every executable the plan declares,
which is the same question the install asks before it gives the version its name.
An older version directory whose build finished is what `list` names as the installed one
when the locked version's own directory holds no finished build.
A version directory an earlier release left for this route carries no marker,
because the marker is this release's,
and the directory itself tells nothing:
`cargo install --root` makes it before it fetches anything.
Cargo's own record does tell,
and the install reads it:
`cargo install` copies the binaries into a staging directory under the root,
renames them into `bin`,
and writes `.crates.toml` and `.crates2.json` last,
while its tracker creates both files empty at the start of an install.
So a directory whose `.crates.toml` names the crate with every program the plan declares,
and which still holds each of them as an executable file,
is a build that finished:
`install` writes the completion marker and builds nothing,
and a later `list` reads it installed.
Anything else is built once:
a killed build's empty record,
a record that names a program the directory no longer holds,
or no record at all.
That reading is cargo's source at the version this machine runs
(`cargo 1.102.0-nightly`,
commit `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`:
`src/ops/cargo_install.rs` renames the staged binaries into `bin` and calls `tracker.save()` after them,
and `src/ops/common_for_install_and_uninstall.rs` writes the two record files and creates them empty when it loads
them).

What a kill leaves at each step,
and what removes it,
is under "What a kill leaves and what the next install does about it".

### Repository-published tools keep only the newest version

Older repository-published tools are never kept once a newer one is installed,
whichever route installed them.

- `install` never installs a version older than the newest finished one in either toolchain root
  (see "One set across both toolchain roots"),
  and after installing a version it deletes every older one
  (for a release archive also the archives downloaded for them).
  A cargo version is finished when cargo's record names the crate;
  a release-archive version is finished when its directory carries the completion marker `.chromapm-installed`
  or an earlier installer’s `.chromapm-installed`
  and the tool's first declared bin is found in it as an executable file
  (a tool that declares no bin finishes on the marker alone).
  The installer writes both names so an earlier cleanup sees the same completed copies
  (`src/toolchain/archive_staging/the_completion_marker.rs`).
- An archive is unpacked into a hidden staging directory beside the version directory
  (`.<version>.staging.<process id>.<process start time>.<process namespace>.<boot id>`,
  or the shorter `.<version>.staging.<process id>.<process start time>` by a run that cannot read its own boot or
  namespace,
  which no later install judges;
  see "What a kill leaves and what the next install does about it"),
  the first bin of a release archive is looked for in it,
  the marker is written last,
  and only then is the version's name given the finished copy.
  `tar` creates a file with its final mode before it writes the content,
  so without this a truncated archive would leave an executable of the right name and the wrong bytes
  at the version's name,
  count as finished and cause the working older version to be deleted.
  A failed install removes its staging directory and touches no copy that was already there.
  A publish that fails keeps the finished copy under the hidden name that run holds it at,
  which an install either publishes or removes as a second one,
  depending on what the version's name holds by then,
  and its message names that path and the version's name.
  A directory without the marker (one an earlier release unpacked in place,
  or one cut short) is never finished:
  it is never the newest,
  so it never causes a deletion or moves `current`,
  and the next install of that version replaces it.
- Giving the version's name the finished copy is one step where the file system can exchange two names
  (`renameat2` with `RENAME_EXCHANGE`):
  the staged copy and the copy at the version's name change places in that call,
  so no reader ever finds the name absent,
  and the copy that was there is removed under the hidden name afterwards.
  Where the file system cannot exchange them
  (the kernel answers `EINVAL` or `EOPNOTSUPP` for a flag the file system does not support,
  `EPERM` or `EACCES` for a rename of the type it does not allow,
  and `ENOSYS` on a kernel without the call),
  the copy that is there is moved aside first
  (`.<version>.replaced.<process id>.<process start time>.<process namespace>.<boot id>`)
  and the finished one renamed in after it,
  which leaves one instant in which the version's name holds nothing.
  Two of those answers,
  `EPERM` and `EACCES`,
  are denials of permission rather than a file system that cannot exchange two names,
  so a policy that refuses only the exchange would be silent;
  one of them is named on standard error:
  `chromapm: warning: <the error>: changing <the finished copy's path> and <the version's name> in one exchange was refused, so they are changed in two renames instead, and the instant between those renames, in which <the version's name> names nothing, is back; a file system that cannot exchange two names answers the same way, and so does a policy that refuses only that one call`.
  The other three answers fall back in silence.
- A release archive of this repository gets one link per declared program before the marker is written:
  `<version directory>/<program name>`,
  pointing at the program inside the folder the archive unpacked into
  (a relative target,
  so a moved toolchain root still resolves).
  The program is then reachable at `current/<program name>`,
  a path that names no version,
  which is the shape a `cargo-binstall` tool already has (`current/bin/<name>`).
  Without it the program below `current` sits in a folder whose name carries the version,
  and any tree that installs a newer version deletes that folder.
  A version directory an earlier release unpacked in place carries no such link,
  and its program is still found below `current`.
- Downloaded archives are kept in `<toolchain root>/downloads/<tool>/<version>/`
  and removed with their version or by `store prune` once the package step finished.
  When an install needs an archive again,
  it checks the regular file there against the lock's SHA-256 before making a network request.
  A missing file,
  a symlink,
  an unreadable or oversized file,
  or a different digest triggers a fresh download.
  A failed download leaves the previous file in place.
- The wheel passed to `uv` and the Android command-line tools archive use the same SHA-256 check.
  A matching download can be reused until `store prune` removes it.
  Installing Android SDK packages can still require the network after the archive is unpacked.
  Both files sit directly in `<toolchain root>/downloads` alongside any earlier flat downloads.
  `store prune` deletes every version's download directory under `<toolchain root>/downloads/<tool>/<version>/`
  that no file ending `.download` protects and no readable process record names,
  and every flat file directly inside `downloads` that carries no `.download` suffix and no readable process record
  names:
  the owner decided on 2026-12-23 that a downloaded and unpacked archive is no copy a program can be using,
  while an archive an install is unpacking stays while that install's process holds it or names it on its command line.
  It names each one it deletes in its own report (`deleted <path>`,
  or `would delete <path>` under `--dry-run`,
  which touches nothing).
  A file nobody recognises is deleted with the rest,
  and a link or socket directly inside `downloads` stays;
  a folder directly inside `downloads` that is not a plain tool and version directory stays as well.
  A download an install left unfinished when it died keeps its `<file>.download` name,
  and the pass never removes it.
  The removal is the pass's last step,
  and the pass reads this account's own processes once,
  at its start,
  so a finished download whose reader has not opened it yet when the pass reaches that step can be removed,
  and that install ends with its tool's own error and is run again,
  while a reader that already holds the file open is named by a readable record and keeps the archive.
  The owner answered "Delete flat downloads (Recommended)"
  at `doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
  lines 49 and 50.
- `<toolchain root>/cargo/<crate>/current` (for a release archive,
  `<toolchain root>/<tool id>/current`) is a link to the newest finished version.
  Every tree's exposed link goes through it,
  and two trees syncing at once converge on the newest.
  Neither the link nor the program named through it dangles when an older version is deleted:
  a crate's program is `current/bin/<name>`,
  and a release archive's is `current/<program name>`,
  because of the link the previous bullet describes.
- A running `chromapm` that installs a newer `chromapm` has just deleted its own file.
  That no longer stops the launchers:
  they are copied from the newest install,
  through its `current` link,
  so nothing reads the running file.
  Only a program that belongs to no install (a build folder,
  a copy fetched to a scratch path) is read from its own file,
  through `/proc/self/exe` on Linux;
  elsewhere such a deleted running program cannot be read,
  and the sync reports an error that names the vanished path and says to run the command again with the new copy.
- `list` counts an installed version that is newer than the locked one as satisfied,
  not drift.
- A tree whose lock pins an older version than the one that runs is warned,
  in the same words everywhere:

  ```text
  <tool id> is locked at <locked> in this tree's lock, <path to that lock file>, but <used> runs, because older repository tools are never kept once a newer one is installed; upgrade this tree's lock with `chromapm update <tool id>` or merge main
  ```

  The lock file is named because a launcher and a shell read whichever lock their own record names,
  so a warning from another checkout's launcher looks stale until the file it read is visible.

  `install` and `list` print it as `chromapm <verb>: warning: ...` in their report on standard output;
  `install --lockfile-only`,
  `update`,
  `outdated` and `bin` print the same line on standard error
  (`bin` writes JSON on standard output).

### What a kill leaves and what the next install does about it

A process killed at any instruction is normal on this host,
so each step of an archive install either leaves nothing that a start reads
or leaves what a later install finishes.
The three hidden names carry the installer that made them:
its process id,
the moment that process started,
the process namespace that gave the id out,
and the boot's identifier.
The moment is counted from the start of the boot,
so the same number and the same moment can come back after a reboot;
the boot's identifier separates one boot from the next.
A process id means one thing only inside its own namespace;
the namespace's identifier separates one namespace from the next.
A run that cannot read its own boot's identifier,
or its own process namespace,
writes the shorter name an earlier build wrote,
which carries the process id and the start time alone:
the facts it could not read are left out rather than made up,
and no later install judges such a name,
so a copy a kill leaves under it is never published and never removed.

- During the download:
  the half file `<file>.download` in `<toolchain root>/downloads/<tool>/<version>/`,
  which the next download of that version writes over,
  and no hidden directory.
- During the unpacking,
  before the marker:
  `.staging` holds an unfinished copy.
  The next install of that tool removes it and unpacks the archive again.
- After the marker and before the version's name is given the copy:
  `.staging` holds a finished copy,
  and the next install of that version publishes it,
  downloading nothing.
- Between the two renames a file system without the exchange needs:
  the version's name holds nothing,
  `.replaced` holds the copy that was there,
  and `.staging` holds the finished copy.
  The next install of that version publishes the finished copy,
  downloading nothing;
  when that copy is gone,
  it puts the `.replaced` one back instead.
- During a recovery,
  after a dead install's finished copy was claimed:
  `.recovered` holds it,
  and the next install of that version publishes it,
  downloading nothing.
- After the rename and before the `.replaced` name is removed:
  the version is finished,
  and `.replaced` holds the unfinished copy it replaced,
  which the next install of that tool removes.

A build from a Git source leaves one hidden name too,
and nothing ever publishes it:

- During the build:
  `.<version>.staging.<process id>.<start time>.<namespace>.<boot>` beside the version's name holds the build,
  and the run that made it removes that directory when the build fails.
  A run killed in it leaves it where it is,
  and the next install of that version builds again under a name of its own,
  because no lock vouches for bytes nothing hashed.
  `store prune` removes the dead one once it can show that installer ended,
  and names the one it cannot judge and leaves it.

A hidden copy that holds a finished install is published by the next install of that version,
downloading nothing,
unless that version's name holds a finished copy by then,
which makes the hidden one a second one that install removes.
That is an install in this process namespace,
and an install after a reboot is the same,
because a name from another boot belongs to an installer that reboot certainly ended.
An install in another process namespace does not judge such a name at all:
it publishes nothing from that copy and removes nothing,
and `store prune` prints the name on standard error with what deleting it costs.
A newer version of a tool this repository publishes,
installed by then,
leaves the hidden copy where it is,
because an older repository tool is never kept.

The sentence every failed publish ends with is that rule,
written out,
and it names the copy the failure kept:
it is the last thing an ordinary install prints about the failure,
because no install of that tool follows in the same run.
An install reaches six of those failures,
one for each way its publish can go wrong:

- `cannot move the finished install to <version's name>: <error>`:
  the version's name held nothing,
  and the rename that would have given it the finished copy failed.
- `cannot put the finished install in place of the copy at <version's name>: <error>; that copy is as it was`:
  an unfinished copy stood at the version's name,
  and the one exchange that would have replaced it failed with an answer that is not "this file system cannot exchange".
- `cannot move the copy at <version's name> aside to install over it: <error>; that copy is as it was`:
  the file system cannot exchange the two names and the rename that moves the copy aside failed.
- `cannot put the finished install that was at <version's name> back from <aside name>: <error>`:
  a second install published the version in the instant since this one read the name,
  so the copy this one moved aside was a finished one,
  and the rename that would have put it back failed.
- `cannot move the finished install to <version's name>: <error>; the copy that was there is back at <version's name>`:
  the second of the two renames failed after the copy that was there had been moved aside and put back.
- `cannot move the finished install to <version's name>: <error>; the copy that was there could not be put back from <aside name>: <error>`:
  both of those renames failed.

Each of them ends with `the finished copy this run holds is still at <hidden name>`,
following the words above,
and that copy is the one a later install publishes without downloading while that version's name holds no finished copy,
in this process namespace and after a reboot;
an install in another process namespace does not judge that name and leaves the copy where it is,
and a newer version of one of this repository's tools,
installed by then,
leaves the copy hidden,
which is what the sentence itself then says:

```text
chromapm install: chromapm failed: cannot move the finished install to <toolchain root>/chromapm/0.2.7-alpha.13: Input/output error (os error 5); the finished copy this run holds is still at <toolchain root>/chromapm/.0.2.7-alpha.13.staging.4242.99.424242.22222222-2222-2222-2222-222222222222. A later install of that version publishes that copy without downloading when the version's name holds no finished copy by then, and removes it as a second finished copy when that name holds one; it acts on that name in this process namespace and after a reboot, but an install in another process namespace does not judge that name and leaves the copy where it is, and store prune prints that name and what deleting it costs; a newer version of a tool this repository publishes, installed by then, leaves that copy hidden, because an older repository tool is never kept
```

A recovery's own failure carries the same words and no sentence of its own,
because the install that follows it in the same run changes what is at the version's name;
that report's warning ends with the sentence instead,
and its own words say what this run then did.

The finished copy is what a later install publishes rather than the copy that was there,
because the marker is written after the archive's SHA-256 matched the lock and after the program was found,
while the copy at the version's name was unfinished,
which is why it was being replaced at all.

The completion marker records the tool,
the version,
and the archive's SHA-256 that the download matched before the copy was unpacked.
A later install publishes a hidden copy only when all three match the lock's row for that version,
so the path that skips the download keeps the same check the download makes.
A marker an earlier build wrote records the tool and the version but no archive digest;
it cannot vouch for the bytes,
so its copy is never published.
A name an earlier build wrote carries neither a boot nor a namespace,
so no run can show that its installer ended,
and a copy such a name holds is never removed either:
`store prune` prints that name on every run,
says what it read there,
and leaves it for a person.
An install of that version that cannot download leaves the version's name empty,
and its failure says that a finished copy of that version sits under that hidden name,
which is what an offline machine has left.
A copy this build wrote the name for is removed as an unverified leftover once its installer has ended,
and an unfinished copy of any version goes the same way;
a finished copy of another version is left for that version's own install to publish.

A recovery whose own publish fails keeps the copy it claimed:
the copy stays under its `.recovered` name with that run's pair,
and the failure names both the version's name and the path the copy is at.
Such a sentence promises nothing about a later run,
because only the run that follows reads what that one would find:
an install publishes the copy when the version may be kept and its own name holds no finished copy by then,
and removes it as a second one when that name holds one.
A recovery that fails does not stop the install that follows it:
the tool is installed from the network when the network is there,
the recovery's message is then a warning in the report,
and when that install fails too the report names both causes in one failure.
That warning ends with what this run then did.
When the install that follows put the version at its name,
the warning says `so the run does not fail for it`
and then the sentence for that state,
which names the removal alone,
because the version's name holds a finished copy by then and no install can publish the kept copy any more:

```text
A later install of that version removes that copy as a second finished copy, because the version's name holds a finished copy by then; it acts on that name in this process namespace and after a reboot, but an install in another process namespace does not judge that name and leaves the copy where it is, and store prune prints that name and what deleting it costs; a newer version of a tool this repository publishes, installed by then, leaves that copy hidden, because an older repository tool is never kept
```

when that install failed too,
the copy stays where the run's own sentence put it.
A put-back that fails names the copy that was there rather than a finished one,
so its warning stops at what this run then did and says nothing about a later install.
The one failure that names no copy is the tool's directory that could not be listed:
its warning says what this run then did and that the run does not fail for it,
and nothing about a copy it never read.
A recovery that failed is a warning,
and not a failure,
whenever this tree's lock is satisfied after the run:
the install that followed put the version there,
another install had already done so,
or a newer version runs,
and that run ends 0.
For a recovery that failed,
the run ends 1 only when the locked version is not at its name afterwards,
which is when the install that followed failed too.
A run whose recovery put the version at its name also ends 1 when the link that names the newest finished version cannot be placed,
even when a later step of the same run places it:
nothing is removed under a link that does not name the newest finished version yet,
so the version directories older than it stay until `store prune` removes them.
A publish that finds a copy at the version's name in the instant between its own check and its rename replaces it,
in the same step it uses for a copy that was there all along,
so a second install's put-back costs no finished copy.

The copy a killed install moved aside is put back only when no installer that may still run holds a claim or
a staging name for that version:
such an installer is between its claim and its publish,
and a copy put at the version's name in that instant would make its rename fail.
An installer that may still run is one the system reports as running,
and one whose name belongs to this boot but that this reader cannot see:
a process id in another process namespace,
a record `/proc` hides,
and a name that carries no start time.
Then the copy waits where it is,
and a later install puts it back once nothing may hold that version.
The wait has no end when the name belongs to this boot and its installer died where this reader cannot see it:
an install killed in another process namespace leaves such a name,
no later run can judge it,
the version's name stays empty after every install,
and each install prints which hidden name holds the wait and whether that name holds a finished copy.
A person ends it,
by copying that finished copy's contents into the version's name,
which reaches a name that holds nothing and one that already holds a copy,
or by deleting the unjudged name and letting the next install put the copy that was moved aside back,
which loses the finished copy the unjudged name holds.
A name written by an earlier build carries neither a boot nor a namespace,
so it cannot be placed in any boot,
and no install ever removes it;
waiting for it would keep the copy of a killed install aside for ever,
so it does not hold the copy back.
That is the cost this rule accepts for an earlier build's name:
a live install of an earlier build holding such a name loses the finished copy it holds,
because its own publish does not retry over a name that appeared.
`store prune` prints such a name,
and its line says what deleting that directory costs.

A dead install's copy is claimed before anything is published from it:
one rename to a `.recovered` name of this process's own,
so two installs recovering the same copy cannot both take it,
and the one that loses finds the name gone and publishes nothing.
Without the claim both would replace the copy at the version's name in turn,
and the second would leave the unfinished copy there and delete the finished one.

A hidden directory is removed only when its installer is known to have ended.
That question is answered by the facts in its name:
a name from another boot names an installer that reboot certainly ended;
a name from this boot and this process namespace is judged by the process id and the start time;
a name from another process namespace is not judged,
because a process id there means another process.
The answer has three values and only one of them allows a removal:
running,
ended,
and the system did not say.
A record that cannot be read is the third,
because an unreadable record is not a dead process.
When `/proc/<pid>/stat` says the number is free,
the kernel's `pidfd_open` is asked whether any process holds it,
so a `hidepid` mount that hides a live process's record does not make it read as ended.
A hidden directory whose name carries no boot or no namespace was written by an earlier release,
so it cannot be judged and is left where it is.
Nothing is read of that other process except its own `/proc/<pid>/stat` record and whether its number is held.
A finished copy under another version's name may be the only copy of that version,
so it is left for that version's own install to publish,
and `store prune` removes it once no known lock names that version.

`install` prints one sentence for each version a recovery touched,
and the blocks here are that sentence,
clause by clause:
the head says what became of a hidden copy,
and a removal is joined to it with `, and `.
The sentences the steps around a recovery print about what they found are not in this list:
the version the newest-only rule then removed (said below),
the warning a failed recovery becomes rather than a failure (said above),
the copy a failed download names,
and the tool directory no run could list.
The publish it finished,
naming the hidden name the copy was read at:

```text
chromapm install: finished the publish of chromapm 0.2.7-alpha.13 from the finished copy an earlier install left at <toolchain root>/chromapm/.0.2.7-alpha.13.staging.4242.99.424242.22222222-2222-2222-2222-222222222222
```

The copy it dropped because another install published the version meanwhile:

```text
chromapm install: dropped the copy of chromapm 0.2.7-alpha.13 that an earlier install left, because another install published that version meanwhile
```

The finished copy it left hidden because an older repository tool is never kept:

```text
chromapm install: left the finished copy of chromapm 0.2.7-alpha.13 under the hidden name an earlier install left it at, because 0.2.7-alpha.14 is installed and an older repository tool is never kept
```

The copy an earlier install had moved aside and this run put back:

```text
chromapm install: put back the copy of chromapm 0.2.7-alpha.13 that an earlier install had moved aside
```

The copy it left where it is,
because an install that is still running holds a hidden name for that version:

```text
chromapm install: left the copy of chromapm 0.2.7-alpha.13 that an earlier install had moved aside where it is, because an install that is still running holds the hidden name <toolchain root>/chromapm/.0.2.7-alpha.13.staging.4343.101.434343.22222222-2222-2222-2222-222222222222
```

and,
when no run can judge the install that holds that name,
with the finished copy that name holds when it holds one:

```text
chromapm install: left the copy of chromapm 0.2.7-alpha.13 that an earlier install had moved aside where it is, because the hidden name <toolchain root>/chromapm/.0.2.7-alpha.13.recovered.4343.101.434343.22222222-2222-2222-2222-222222222222 may belong to an install that is still running, and nothing here can judge that install; that name holds a finished copy of 0.2.7-alpha.13, which nothing here publishes while that install cannot be judged
```

and the hidden directories it removed,
counted in the singular or the plural,
left behind by installs whose process the system reports ended,
with what went with each one that held a finished copy:

```text
chromapm install: removed 2 hidden directories left behind by installs of chromapm that have ended
```

A removed finished copy is either a second one,
when the run reads the version's own name as finished,
or the one copy the version had here.
The sentence says what that read at the version's name was,
and never what a start of either copy does:
the test is a completion marker and a program found,
so a program cut short under its marker reads as finished too,
and the copy the version's name holds may be the one that cannot run.
A stronger test of that clause was priced and not taken:
keeping a second copy whose program differs means reading both programs on every recovery,
and it still cannot tell a program cut short from one rebuilt at the same size.

```text
chromapm install: removed 1 hidden directory left behind by an install of chromapm that has ended, 1 of which held a second finished copy of 0.2.7-alpha.13, because 0.2.7-alpha.13 holds its completion marker and its program at its name
```

```text
chromapm install: removed 1 hidden directory left behind by an install of chromapm that has ended, 1 of which held a finished copy of 0.2.7-alpha.13 that this run did not publish, because that copy's completion marker does not record the archive this lock names; no finished copy of 0.2.7-alpha.13 is at its name, so that copy is gone
```

A copy of a version that may not be kept beside a newer one says that rule instead:

```text
chromapm install: removed 1 hidden directory left behind by an install of chromapm that has ended, 1 of which held a finished copy of 0.2.7-alpha.13 that this run did not publish, because 0.2.7-alpha.14 is installed and an older repository tool is never kept; no finished copy of 0.2.7-alpha.13 is at its name, so that copy is gone
```

A recovery never publishes an older version beside a newer installed one:
an older repository tool is never kept,
which the run also warns about,
so a version that is older than a finished one installed in either toolchain root stays under its hidden name,
where a later install publishes it if that version may be kept again.
A finished copy of that version whose marker records the lock's row stays with it;
one whose marker the lock does not vouch for is removed instead,
since no install can ever publish it.
After a recovery that does put a version at its name,
`install` points `current` at the newest finished version and then removes every version directory older than it,
the order an install keeps,
so a start between those two steps runs the newest finished version,
and a run killed there leaves a `current` that resolves.
A recovery that puts back the copy a killed install had moved aside counts here too,
even when that copy is unfinished:
`install` points `current` at the newest finished version,
which may be an older version than the one the lock names,
and when the install that follows fails,
`current` names that older version,
so a start runs it while `list` reports the version the lock names as drift.
The report names each version it removed that way and says what that version was in this run:
the one the recovery published,
or one that was installed before the run.

`store prune` also reports and removes hidden directories whose installer has provably ended,
except a finished copy whose marker records an archive digest,
for a version some known lock names:
such a copy is one that version's own install publishes or removes,
so `store prune` leaves that decision to the install.
A hidden name it cannot judge is printed on standard error and left,
and the line says what that run read there and what deleting that directory would cost.
When a known lock names the program that finishes the tool's install,
a copy the run reads as finished is the version's only one here unless the version's own name reads as finished by the
same test:

```text
chromapm: left <toolchain root>/chromapm/.0.2.7-alpha.13.staging.42.100: the installer that made it cannot be judged, so it is not removed; it holds a finished copy of chromapm 0.2.7-alpha.13, and deleting it by hand loses that copy, which nothing publishes while its installer cannot be judged
```

```text
chromapm: left <toolchain root>/chromapm/.0.2.7-alpha.13.staging.42.100: the installer that made it cannot be judged, so it is not removed; it holds a second finished copy of chromapm 0.2.7-alpha.13, because 0.2.7-alpha.13 holds its completion marker and its program at its name, and deleting it by hand loses that second copy
```

That line names the two reads and no conclusion drawn from them:
whether the copy the version's name holds behaves when it is started is something this run did not read.
A directory the run reads as holding no finished copy loses nothing:

```text
chromapm: left <toolchain root>/chromapm/.0.2.7-alpha.13.staging.42.100: the installer that made it cannot be judged, so it is not removed; it holds no finished copy, so deleting it by hand loses no finished copy, once no install uses it
```

A tool no known lock names gives the run no program to look for,
so the completion marker is the whole read there:

```text
chromapm: left <toolchain root>/chromapm/.0.2.7-alpha.13.staging.42.100: the installer that made it cannot be judged, so it is not removed; it holds a completion marker, but no known lock names the program that would finish a copy of chromapm 0.2.7-alpha.13, so deleting it by hand loses whatever that name holds, which nothing publishes while its installer cannot be judged
```

```text
chromapm: left <toolchain root>/chromapm/.0.2.7-alpha.13.staging.42.100: the installer that made it cannot be judged, so it is not removed; it holds no completion marker, so deleting it by hand loses no finished copy, once no install uses it
```

To delete such a directory by hand,
remove the hidden name whose version and purpose it carries,
for example `rm -r <toolchain root>/chromapm/.0.2.7-alpha.13.staging.4242.99.424242.22222222-2222-2222-2222-222222222222`
on the shape this build writes,
or `rm -r <toolchain root>/chromapm/.0.2.7-alpha.13.staging.4242.99` on the shape an earlier build wrote,
once no install is using that tool.

Eight more moments,
what each leaves and the smallest repair,
are in [the reading of 2026-12-31](doc/eight-more-moments-a-kill-of-an-install-or-update-leaves-something-behind-2026-12-31.md).

### One set across both toolchain roots

The repository scope installs into `<data home>/monochromatic-dev/toolchain` and the machine-global scope into `<data home>/monochromatic-dev/toolchain-global`.
For this repository's own tools the two roots are one set,
by the owner's decision:
the newest finished copy wins wherever it is.
- The copy that runs is the newest finished version across both roots,
  and the same version in both goes to the scope that asks.
- A scope whose lock pins an older version than the one that runs installs nothing for the tool (`list` counts the newer copy as satisfied),
  keeps no older copy of its own,
  links and launches the newer copy,
  and warns on every run:
  in `install`,
  `list`,
  `update`,
  `outdated` and `bin`,
  and each time the tool runs through its launcher.
- The warning names the upgrade command of that scope as chromapm's own pnpm-style verb with the tool id,
  so it moves only that row:
  `chromapm update <tool id>` for a tree,
  and `chromapm update -g <tool id>` for the machine-global lock.
  The id is printed as one shell word,
  single-quoted when it holds anything other than letters,
  digits and `@%+=:,./_-`,
  so the command can be pasted as it is.
  It names no task runner,
  because the repository uses Pants.
- The machine-global sentence names `chromapm`,
  the program every sentence prints.
  A shell outside every checkout finds it through that scope's exposure farm,
  which links the running `chromapm` under its own name,
  so the command runs as printed there
  (see "The farm also carries the running `chromapm`").
- The exposed links,
  postinstall links and postinstall commands of both scopes use the winning copy,
  so `chromapm install --global` makes `~/.local/bin/git` run the repository root's newest wrapper (through the global launcher) when that is the newest.
- A scope whose lock pins a newer version than any copy installs it into its own root,
  and `install` then retires the older managed copies in the other root.
- The sentence for the machine-global lock,
  in the same words everywhere the tree's sentence appears:

  ```text
  <tool id> is locked at <locked> in this machine's global lock, <path to that lock file>, but <used> runs, because older repository tools are never kept once a newer one is installed; upgrade the global lock with `chromapm update -g <tool id>`
  ```

#### Older managed copies

After its own installs and links,
every `install` removes the older managed copies of this repository's tools:
- Every finished version older than the one that runs,
  in either root,
  is removed (a release archive's downloads with it),
  except a version a running process of this account executes or maps,
  which is kept with one warning line naming its directory and how many processes hold it.
- Equal versions stay,
  and a directory that is not finished is never judged.
- Links that resolve to such a version (in `~/.local/bin`,
  the global farm and every checkout's `.cache/*-bin`) move to the copy that runs first,
  with the same atomic replacement as for old copies in the shared cargo bin directory,
  and the places are searched again before the removal.
- The root whose finished versions are all the planned older ones keeps its `current` link,
  which now forwards to the other root's `current`,
  whether those older copies go now or stay only for a running process:
  a launcher record or a link that names that root's `current` keeps running the newest copy and never dangles.
  The forward is made before the versions go,
  and only if the root still holds no finished version outside the planned older ones when the plan is applied
  (another tree may have installed a newer one meanwhile,
  and it owns its `current`).
- When that root's scope installs a newer version,
  its `current` becomes a real link again and the other root forwards instead.
- `store prune` leaves a crate directory that holds only such a forward,
  and never removes a cargo version that the other root's `current` forwards to (it reads only this scope's locks).
- Every `install`,
  in either scope,
  that finds the tool already installed points the winning root's `current` at that root's newest finished version first,
  so a link left stale there by a run killed between the completion marker and the link cannot make another scope run an older copy.
- A version a running process of this account executes or maps is kept,
  with one warning line naming its directory and how many processes hold it,
  while the other older copies still go and a later install removes it once no process uses it.
  The kept file stays on disk for the process already running it,
  while the root's `current` still forwards to the winner so later starts find the newest copy.
- The older copy is never the only working one:
  it is kept when the tool's own install failed in this run,
  or when the newest copy's program for a bin is missing or not executable.
- In the other scope's root it is kept while a place could not be searched (a folder record entry could not be read,
  a directory could not be read),
  because that scope's links are not this run's own.
- An `install --global` searches no checkout,
  so it keeps the repository root's older copies and a later `install` inside a checkout removes them.
- The scope's own older copies go whatever the search found.
- A folder no record names is unseen:
  its launchers keep working through the forward,
  and a link that names a version directory itself dangles until that tree's next `install`.

### What the exposure folder holds

The scope's exposure folder is the directory its `PATH` puts first,
and it holds one link per declared bin of a tool `chromapm` installs itself
(`.cache/chromapm-bin` in a checkout,
`<data home>/monochromatic-dev/toolchain-global/exposure` for the machine-global scope).
A tool the distribution supplies has no link there;
its commands are called by name.

A program a toolchain command starts reads a `PATH` built here,
which holds the scope's exposure,
toolchain and manager `bin` directories,
then every entry of the environment's own `PATH`.
That inherited list is read as operating-system text,
so a `PATH` whose bytes are not valid UTF-8 no longer ends a toolchain command.
`chromapm list` with one entry holding byte `0xFF` used to abort on the standard library's own panic (`exit status 134`),
and it now reads the toolchain as it does from a list of text alone.
The child's own environment is text,
so an inherited entry whose bytes are not valid UTF-8 is written there as its nearest text,
which names a directory the program finds nothing in;
every other entry stands as it was,
and the one entry it cannot read costs no other entry its place.
A `PATH` that is not set at all gives the child the scope's directories alone.

- A link is named after the bin its row declares,
  and points at the program that row's route finds.
  A repository-published tool's link points at this tree's launcher instead,
  so a run through it can warn about the lock (see "The launcher").
- Every link an install makes is replaced atomically,
  so a run killed while the folder is rebuilt leaves no half-written name:
  the new link is written under a dotted temporary name beside the real one and renamed over it,
  and a kill between those two steps leaves that temporary name behind.
- A link that cannot be placed is reported with its name,
  its tool or the running `chromapm`,
  its destination in the folder,
  and its target,
  and the rebuild goes on to the other declared names;
  a file or directory at the destination is never removed to make room for it.
- Every rebuild also removes what the lock no longer declares
  and every link for a tool the distribution supplies:
  a symbolic link whose name no row of the lock declares is removed,
  a symbolic link whose name only distribution-supplied rows declare is removed,
  and the install's report names each one as it removes it and says where it pointed
  (`removed the exposure link rustup (it pointed at ...), which no row of the lock declares`,
  `removed the exposure link node (it pointed at ...), because the distribution supplies node`).
  When that target sits in a package manager's own folder and no record of this tool names it,
  the report also says what the program is and which command removes it
  (see "What was installed before this record existed").
  A run that fails at a later removal still names the removals it made before that failure,
  and a link another run removed or renamed away in the instant before this run reached it is no failure here:
  the removal reads the entry's own metadata,
  then the link's target,
  and then takes the link away,
  and a name that any of those three calls no longer finds is gone,
  which is what both runs wanted,
  and the run that took it named it.
  A regular file,
  a directory,
  or anything else at such a name belongs to a person and stays.
  Two kinds of link stay that a name alone would mark:
  - the program's own link,
    which the rebuild made when the running binary belongs to an install,
    and which a rebuild keeps while it resolves into an installed `chromapm` of either toolchain root,
    whatever binary runs that rebuild
    (see "The farm also carries the running `chromapm`");
  - the dotted temporary name of a link an install is in the middle of writing,
    which is that install's while that install may still run,
    and which a rebuild removes and names once it can show that install has ended
    (`removed the temporary link .thirdbin.tmp.... (it pointed at ...), a name of the shape an install writes while it holds a link, and the process that name records is not running`).
    The name carries the facts that answer that question:
    its process id,
    the moment that process started,
    the process namespace that gave the id out,
    and the boot's identifier,
    the facts a hidden name of an install carries too
    (see "What a kill leaves and what the next install does about it").
    The sentence says what the name is and what the run could show of the process it records,
    never that an install wrote it:
    a person's own dotted link can carry the same shape,
    and nothing in the folder tells the two apart.
    A name this build cannot judge against those facts,
    such as one from another process namespace,
    keeps its link,
    and a rebuild names it once and says what deleting it by hand would risk:

    ```text
    chromapm install: left the temporary link <name>: this run cannot judge the install its name records, so it is not removed, and deleting it by hand may make that install fail where it gives the link its name
    ```

    The pass reads the folder's entries in the order the directory lists them,
    and a failing read or removal stops it,
    so a rebuild that stops at a failing read or removal names the names it reached before that failure
    and the next install names the ones after it.

    A name an earlier build wrote carries the process id alone,
    and the shorter name this build writes when it cannot read its own boot or process namespace carries a process id and a start time and no namespace:
    no run can show that either name's process is the one that wrote it,
    or that the process was ever in this run's process namespace,
    so both stay,
    named the same way,
    and a person deletes one by hand once no install is running in the folder.
  The `rustup` link this repository's `rust` row left behind when it stopped declaring it
  (issue 6626) is the case the rule comes from:
  it dangled once the proxies went,
  and `list` said the toolchain was in sync (issue 6634).

#### The upgrade, from a release that removes temporary links by number

A release before this one tells a temporary link from a leftover by the process number alone,
and takes any such link whose number no process holds in its own process namespace.
A farm that two sessions rebuild,
one with this release and one with an earlier one,
therefore has two removers with two rules:

- The earlier release takes this release's live temporary link wherever the number is free in its own namespace,
  and the install that holds the link then fails at the rename that gives it its name
  (`cannot place the link <farm>/thirdbin: No such file or directory`).
- This release keeps a live temporary link an earlier release wrote,
  because that name records no process namespace for this run to judge,
  so an install of this release no longer takes an earlier release's live link.

Nothing here can change what an earlier release's remover does.
The window closes when every session that rebuilds the farm runs this release,
and this repository's lock has named `0.2.7-alpha.19` alone since 2026-11-27,
so the scopes that lock covers are past it.

### The farm also carries the running `chromapm`

Every sentence `chromapm` prints tells a person to run `chromapm`,
so every command that syncs a scope (`install`,
and the `update` that syncs the tools it needs) makes that name reachable from a fresh shell:

- The scope's exposure farm holds a link named after the running `chromapm`,
  pointing at the installed program through the tool's `current/chromapm` entry.
  A global link created by an older bootstrap may still name a release folder under `current`.
  If that command disappears on upgrade,
  [refresh the affected scope][bootstrap-upgrade].
  It is made when no tool of the scope's lock declares that bin:
  a plan row that declares it owns the farm link and the launcher record behind it,
  even when that row installed nothing.
  It is never made for a program that belongs to no install,
  so a run from a build folder puts no build on the machine's `PATH`
  (`src/toolchain/exposure.rs`,
  `expose_running_shadow`).
  A rebuild keeps it while it resolves into an install of `chromapm` in either toolchain root,
  whatever binary runs that rebuild,
  so a run from a build folder,
  a `cargo install` binary or the bootstrap archive
  no longer takes the name away from a scope that has the program installed.
  An install of `chromapm` is the program's own install directory below either toolchain root:
  `<root>/chromapm` for a release archive,
  or `<root>/cargo/monochromatic-chromapm` for the cargo route.
  A file named `chromapm` inside another tool's install directory is not one,
  and the link to it goes with the other links no row declares.
  A scope that has the program installed nowhere,
  or a link that resolves nowhere,
  removes it as a link no row declares
  (see "What the exposure folder holds").
- A machine-global plan need not declare a `chromapm` row at all,
  and this machine's does not,
  so before the farm link held it the machine-global sentences
  (`chromapm update -g <tool id>`,
  `chromapm install -g`) named a program nothing outside a worktree could find
  (`/bin/sh: line 1: chromapm: command not found`,
  exit status 127,
  measured 2026-11-11 in a home laid out like this machine's).
- An install is found by the file it is,
  never by the spelling of its path.
  `/proc/self/exe` reports the resolved spelling (on this machine `/home` is a link to `/var/home`),
  while a scope's root keeps the spelling `HOME` gives,
  and comparing the text found no install at all,
  so every launcher was a copy of whichever program ran `install` instead of the newest installed one.
  A launcher made from a program reached through a per-program link is a hard link of the file itself,
  never of the link,
  because a hard link of a symbolic link resolves its relative target beside the launcher and dangles.
- `tests/printed_remedy.rs` builds a disposable home with that layout,
  runs each printed sentence's own command in a fresh shell,
  and asserts every program it names resolves through the scope's install
  (measured 2026-11-11:
  `chromapm update -g cargo:monochromatic-git-policy-cli` moved the fixture's global lock to the version that runs
  and the warning was gone).

### The launcher

A bare symlink to the binary has nowhere to check the tree's lock,
so the exposed link of a repository-published tool (`.cache/chromapm-bin/<bin>`)
and its postinstall links (`.cache/monochromatic-git-policy-cli-bin/git`) point at a launcher in `.cache/chromapm-launchers/<bin>`.

- The launcher is a hard link of the newest installed `chromapm` (a copy across file systems),
  whichever copy ran `install`:
  the running program's install directory is found from its own path (the nearest ancestor that holds a `current` link),
  and the program under that link in whichever of the two toolchain roots names the newest version is copied
  (`src/toolchain/launcher_source.rs`).
  A program that belongs to no install (a build folder) is copied as it is.
  Before this rule the launcher was a hard link of whichever `chromapm` ran `install`,
  so an installer older than the newest installed one placed a launcher
  that followed no `current` and rewrote no record:
  that is how the machine-global `git` launcher stayed a `0.2.7-alpha.2` copy and started a deleted `0.6.0` folder
  (`doc/troubleshooting/chromapm-launcher-names-a-deleted-release-folder-after-a-newer-install.md`).
  The record beside it names the tool id,
  the tree's lock file,
  the real binary
  and which scope made it (the warning names that scope's upgrade command).
  The real binary is named through the tool's `current` link,
  `current/<program name>` for a release archive and `current/bin/<name>` for a crate,
  so the record names no version.
  The kernel resolves a symlink chain to its final file,
  so a hard link per tree is what lets the running process learn which tree's link started it
  (`/proc/self/exe`).
  The record also names the device,
  inode,
  size and modification time of the program the launcher was made from
  and of the launcher file it became.
  An install leaves a launcher and its record alone when those fields still agree,
  so an unchanged launcher is neither copied nor renamed,
  and one program copy in a launcher folder serves its other launchers as hard links.
- Started under that path,
  `chromapm` reads the record and the lock.
  A matching version string in a generated lock rules out a warning.
  The launcher can compare it without allocating all the download and install settings.
  Every warning and every repair message still uses the full lock reader.
  The launcher checks the program and follows its launch records before announcing a start.
  A loop prints only the refusal and repair advice.
  When the version behind `current` is newer than the lock pins,
  the launcher prints a warning on standard error
  (the line ends with `; starting <path>`,
  the program it is about to start,
  never a path a stale record named),
  then replaces itself with the real binary (`exec`):
  argv,
  environment,
  standard streams,
  exit code and signals are the real program's own,
  and standard output is never written.
  An unreadable lock or record never blocks a run.
- The program is the one the record names,
  or,
  when that file no longer exists,
  the program of the same file name under the `current` link above it.
  A record written by a release that carries the newest-only rule names `current/<program name>`,
  which survives every version move;
  one written before that rule names the folder the release archive unpacked into,
  whose name carries the version
  (`monochromatic-cargo-shadow-0.1.4-x86_64-unknown-linux-gnu`),
  so a record written while `current` named 0.1.4 holds a path through that folder,
  and installing 0.1.5 in any tree deletes it.
  Following `current` therefore runs the program the version that runs holds,
  and the rewrite below names `current/<program name>`,
  a path no later version move can stale.
  Before that rule every other tree's launcher exited 127 with `chromapm: could not start <path>: No such file or directory`
  although `current` named a working program
  (measured 2026-11-07:
  122 of the 853 launcher records in this repository's checkouts named a deleted folder).
  A launcher whose record is stale therefore runs the newest copy without a new `install` in its tree,
  and the older-lock warning still names the locked version,
  the version that runs,
  and the path of the lock file it compared,
  which is the lock its own record names.
  The launcher also rewrites its own record to name the program it started
  (atomically,
  only that field),
  so the shadows behind it (`cargo-shadow`,
  `pnpm-shadow`,
  `search-shadow`) skip a `PATH` candidate whose record leads back to them;
  a record that names a deleted folder cannot be resolved
  ([the defect that needed it](../../../doc/troubleshooting/chromapm-launcher-names-a-deleted-release-folder-after-a-newer-install.md#third-layer-the-shadow-behind-the-launcher-took-the-launcher-for-the-real-tool)).
  A record that cannot be rewritten is one warning line on standard error and the program still runs.
- A launcher never starts itself.
  Before it replaces itself with the program it chose,
  it follows the records from that program (`src/toolchain/launcher_chain.rs`):
  a program that is this launcher,
  a launcher already followed,
  or a chain of more than eight launchers is refused with exit status 126 and a message that says which,
  and nothing is started.
  Before this rule a record that named its own launcher,
  or two records that named each other,
  made each launcher replace itself with the other in the same process without end
  (measured 2026-11-07:
  both bounded tests ran into their five second bound).
  A launcher that names another launcher of a real program is fine.
  A launcher sets no arrival marker and checks none:
  a launcher in front of a shadow is the intended arrangement (`.cache/cargo-shadow-bin/cargo`),
  and the shadow behind it decides (it stops when a shadow that started the launcher's process is the one that reached it).
  It makes no check for a shadow either:
  a launcher in front of another shadow is the intended arrangement,
  and a launcher whose record names a shadow is that arrangement and not a loop,
  so the words for a refused shadow belong to the check that shadow makes on its own start
  (`tests/never_start_another_shadow/launchers_that_must_not_start_themselves.rs` runs the pair through).
  A tree that has not run `install` since these rules shipped still has the launcher binary it had,
  and such a binary exits 127 for a record that names a deleted folder until `pants --no-pantsd run //:chromapm.install`
  or `chromapm install` runs in that tree
  (that run places the newest binary and rewrites the record from `current`).
  The rule above fixes the binary a launcher is placed *with*,
  not the ones already on disk:
  a census on 2026-11-08 found 891 of 1132 launcher binaries without the follow-`current` and record-rewriting code.
- When no program of that name exists under `current` either,
  the launcher exits 127 without starting anything:
  it checks that the program is a file before it starts it,
  prints `chromapm: not starting <path>: no file exists there` with no older-lock warning,
  and then one sentence naming the tool,
  the version the lock pins,
  the version `current` names
  and the command to run:
  `chromapm install` in the tree,
  or `chromapm install -g` for the machine-global launcher,
  whose record no checkout owns.
  An unreadable lock or link leaves out the version it would have named.
  A file that vanishes between the check and the start still gets a `could not start` line:
  the message names the file that is missing,
  read from the program's own bytes (`src/named_interpreter.rs`):
  the interpreter its first line names for a script,
  or the dynamic linker a compiled program's own file names,
  and both kinds and neither when the program itself is gone,
  because `execve` answers one error for both;
  the message gives the command that writes the tool's links again,
  and then installing the interpreter or the linker when that is the file that is missing.
  A start the system refused because another process holds a file it needs open for writing gets the same explanation this program gives:
  some process holds open for writing the program's file,
  or the interpreter the program's own file names,
  which is the program after `#!` on a script's first line or a compiled program's dynamic linker,
  and which of the two whenever the program's own file says so,
  the launcher cannot tell which process holds it or why,
  the same command works once that write has finished and left a whole program,
  and a write cut short leaves a broken program,
  which installing the tool again replaces.
  It tries that start again first,
  inside the busy file's own budget,
  and says nothing when a later try worked,
  because `exec` never returns when it works:
  the only line its retry leaves is the one a start that stayed busy prints.
  A refusal that ends `126` then says what that status means,
  after the cause and,
  where the arm knows one,
  the remedy:
  `chromapm: exit status: chromapm exits with 126, ...`,
  built by `src/start_failure.rs` (`exit_status_sentence`),
  which names here the program this launcher could not start.
  It says the number is the shell's convention for a program that was found and not started,
  so the command reports `126` rather than an exit status of the program's own,
  and a reader never takes it for the status of something that ran and failed.
  The arm that explains a refusal no other arm knew prints that part after the system's own words,
  and the arms that end `127` keep the words they had,
  because a start that ends with another status needs a sentence of its own.
- The launcher never reads `PATH` or the working directory,
  so which tree's launcher runs depends only on the path it was started by.
  chromapm's shell hook puts the tree's own `.cache/*-bin` directories first on `PATH` in agent shells,
  and puts them behind the person's own folders in a person's shell,
  so a task started in that tree runs the tree's own launchers.
  A process started from another checkout's shell (an agent session begun in the main checkout,
  for one) finds that checkout's `.cache/*-bin` first.
  Both run the same newest copy;
  they differ only in which lock the older-lock warning compares,
  and the warning names that lock file's path,
  so two runs of the same message are told apart by the line's own text.
- Measured 2026-10-31 with `hyperfine` 2.0.0,400 runs per arm,
  `cli-git-native --version`
  (the git wrapper handing `--version` to git),
  order bare,
  launcher,
  copy of bare,
  launcher with warning,
  bare,
  launcher:
  median wall time 1.47 ms bare against 2.04 ms to 2.09 ms through the launcher,
  so the launcher adds about 0.6 ms (about 0.5 million instructions) to a call that takes 1.5 ms.
  Bare against a bare copy and a repeat of bare differed by at most 0.04 ms.

### Cleanup

What one pass keeps,
and what it removes.
Three records decide it,
and they are not one rule:

- Any tool keeps its two newest finished versions and every version a known lock pins,
  and at most those wherever the pass can place every name it holds.
  That is the owner's answer of 2026-11-15,
  a limit:
  "Only keep the newest 2 of any tool",
  and,
  asked whether a pinned version goes too,
  "Newest two plus pinned",
  at `doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
  lines 25 to 29.
- A crate this repository publishes,
  while a known lock names it,
  keeps every version that is not older than its newest finished copy,
  an unfinished one among them,
  and every older one goes,
  pinned or not;
  it keeps every version when none of them finished,
  and none when no known lock names it.
  "stale versions are deleted immediately after a new version is provisioned",
  at `doc/decision/chromapm-adoption.md`,
  lines 366 to 370;
  and "No older repo-maintained tools should ever exist when newer is present",
  with a sync never installing such a tool older than one installed,
  and removing the older when a newer arrives,
  and "a tree whose lock pins an older version runs the newer one",
  at `doc/decision/file-enforcer-rust-rewrite.md`,
  lines 261 to 267.
  Those two records are stricter than the limit,
  so they stand for these tools.
- **chromapm removes,
  by itself,
  what it itself made**,
  at `doc/decision/chromapm-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md`,
  line 29.

A version whose install did not finish is not a version of the tool:
it never counts toward the two that stay,
and it never makes a finished copy go.
What happens to such a name is what happened before this rule:
a name newer than the newest finished copy of one of this repository's crates stays,
and a name no lock names of any other crate goes with it.
The rule is one function (`the_names_that_stay`) for every tool that is not this repository's,
and this repository's own crates are the arm of `plan_prune` the three records above keep.
The version directories the `archive`,
`cargo-git`,
`go-install` and `android-sdk` routes install into keep the tool's two newest finished versions and every version
a known lock pins,
and also keep the version a `current` link beside the versions names,
because an account's environment names that link;
before deleting any version this pass settles such a link,
repairing one that leads nowhere to the newest finished version it keeps and removing it when none is left.
That is the answer of 2026-11-15,
"Only keep the newest 2 of any tool" with "Newest two plus pinned",
at `doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
lines 25 to 29,
read for every tool by the section of 2026-12-04:
"for every other tool the two newest finished versions and every pinned one",
at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
lines 8214 to 8218,
which landed as commit `ca42afc97e` on 2026-12-04T10:00:21-05:00.
So a copy no known lock names and outside the tool's two newest finished versions goes,
and a copy whose install did not finish takes no place among the two and is judged as it was before.

A name the version order cannot place is ordered by the number it ends with,
and one it still cannot place is kept and named in one line.
A name is compared as a version first (`compare_versions`),
and that order answers Equal for many names that are not dotted numbers:
`b1391` and `b1399` are one version to it,
and so are two 40-digit Git revisions.
So the count reads a name that is a common prefix followed by a whole number,
`b1398` or `b9829`,
by those numbers against a name of the same prefix,
which makes `b1399` newer than `b1398`,
and `b1398` newer than `b1392`.
A name goes for being outside the two newest only when two names that stay are provably newer than it,
so a name this still cannot place is kept while the two names that outrank it are the two it keeps.
It is not kept otherwise:
when two names it keeps are provably newer than both of a pair it cannot order between themselves,
both of that pair go,
the newer one included,
because the rule reads the two names that stay and never the pair between themselves,
and its one line about a pair it cannot order is said only when it keeps that pair,
as it says one line about a copy it keeps for want of a completion marker:
they stay until a person removes a directory by hand,
once no lock of theirs wants it.
A name the count cannot place is therefore kept when no dotted name that stays outranks it,
so a store whose version names are Git revisions keeps every revision,
and each pass says the one line about them.
The order by number reaches only names `compare_versions` answers Equal:
a name it places the wrong way round without answering Equal,
such as `v2.0.0` against `v1.9.0`,
or `r-b1001` against `r-b999`,
is still ordered wrongly
(the second-pass read of `0.2.7-alpha.36`,
L1;
no lock or store of this repository's account holds such a name).
That order is the keep rule's own and not `compare_versions`',
because a lock's update reads that order too,
and a build number is no version's precedence.
The second-pass read of `0.2.7-alpha.35` found the store's wrong deletion under M2,
with the four names `b1391 b1392 b1398 b1399`,
at `doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md`.

A tool directory this repository publishes is not judged by that walk at all:
it carries the `current` link that names the version that runs,
so its own release archives keep the newest finished version alone,
which is the stricter record the bullet above states.

A version stays only on readable evidence that a process uses it.
The owner decided on 2026-12-23 that the store cleanup follows evidence rather than program identity:
no program list,
name,
command name or class of program decides anything,
in either direction,
and a process that hides what it runs is evidence of nothing and keeps nothing,
whoever it is.
Issue 6381 records the loss the rule protects against:
38 processes of this account were running wrapper programs the store no longer held.
The pass reads this account's own processes once,
before it reads any lock and before it deletes anything,
and asks that one answer at each deletion site.
A process keeps a copy when a readable record shows it uses the copy:
the program it runs (`/proc/<pid>/exe`),
the folder it stands in (`/proc/<pid>/cwd`),
one of its open files (`/proc/<pid>/fd`),
one of its mapped files (`/proc/<pid>/maps`),
a file lock the kernel reports held on a file inside the copy (`/proc/locks`),
or a command-line word,
or the value after the first `=` of one,
that names a path inside the copy (`/proc/<pid>/cmdline`).
The kernel reports those paths resolved,
so the store's own path is resolved once for that comparison:
a store the account reaches through a symbolic link is then the same store the kernel names.
A refused or missing record of one kind is skipped and the other readable records are still read;
in particular a process that hides its executable,
working folder,
descriptors and mappings still answers its command line,
and a command line that names a copy keeps that copy.
A process that hides what it runs leaves no readable record naming a copy and keeps nothing.
A store this run cannot resolve,
an account number it cannot read and a process table it cannot list are failures to read the machine,
not a hidden process:
they keep every version and say so,
because a path or table nobody can place is no evidence about any copy.
A version kept for a running process is judged again by the next pass:
nothing marks it as kept,
so it goes once no process shows evidence of using it and no other rule keeps it.

Removing a version while a program uses it is made safe by the removal itself,
not by guesses about what the program is.
The pass moves a candidate version aside to a hidden name in one rename before it unlinks anything inside it,
so a run killed at any instruction leaves a hidden name a later pass judges rather than a half-deleted version.
The kernel keeps an open or mapped file alive after its path is unlinked until the last process closes or unmaps it,
so a program that already executes or maps a file of the copy can keep running from the unlinked bytes.
What can still go wrong is a later access by path:
a program that opens a file of the copy after it was unlinked,
loads a module lazily,
or starts a new program from the copy sees the path missing and fails,
and a process that opens a copy after this pass read the process table is not seen by it.
An install or service that races a pass can therefore fail and run again,
and a hidden process that uses a copy without leaving readable evidence may see the same path failures.
The store keeps the `current` link and the run instructions that name the newest version,
so a program started from `current` after the pass uses the copy that stays.

A downloaded archive stays only while a readable process record names it.
The owner decided on 2026-12-23 that an archive that was downloaded and unpacked is no copy a program can be using,
so every version's download directory under `<toolchain root>/downloads/<tool>/<version>/`
and every flat file directly inside `<toolchain root>/downloads` is removed or listed by `store prune`
unless a file carries the `.download` name an install writes before it renames the file into place
or a readable process record names the archive or a file inside its directory.
While an install is unpacking an archive,
the installer's process or the unpacker it starts holds the archive open or names it on its command line,
so the pass keeps the archive or its download directory until that process ends.
If the pass already read the process table before that process appeared,
the path is unlinked under the open descriptor:
the kernel keeps the bytes readable through the descriptor,
but a later open by path fails and the install ends with its tool's own error and is run again.
`a_flat_download_a_running_child_holds_open_stays` stands a real child holding the flat archive open and shows the
archive stays,
and `a_version_download_directory_a_process_names_stays` shows a version's download directory stays when a readable
process record names its archive.
The unpacked version directory is what programs run and map.

A pass that deleted nothing says how much room the versions it kept take.
When the report's empty sentence is printed and a version no known lock names stays because readable evidence shows a
running process uses it,
the sentence names the total bytes those versions take,
so a person learns why the store still holds copies the keep rule would otherwise remove.
The room is measured before the deletions from the copies the process check keeps,
and the count appears for a dry run and a real pass alike.

The known locks are read again immediately before each deletion,
and a version a lock names by then stays.
That is the owner's answer of 2026-11-15,
"Read again before each deletion (Recommended)",
at `doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
lines 44 and 45.
The read the plan is made from happens once,
before anything is deleted,
so a lock written after it,
or one whose row comes to name a version,
is not seen by it,
and the version it names is deleted;
that version is a working tool,
and the worktree that pinned it reinstalls at its next install.
So all four deletion sites,
the `cargo` versions,
this repository's release archives,
the copies the walk over the toolchain root judges,
and the hidden names an install left,
ask one question of the same lock files again,
through one function:
does a known lock name this version now.
A version a lock names now stays,
and the run says one line on standard error naming the lock that keeps it.
A lock this read cannot read keeps the version it may name,
which is the first read's own rule:
a lock read as naming nothing is a lock that protects nothing,
and here the run has already deleted what it deleted,
so it keeps rather than stopping.
A version a known lock already named when the plan was made is not kept by this read:
the rule that read the name decided that deletion,
and for a tool this repository publishes that rule is the newest finished copy alone,
pinned or not
("No older repo-maintained tools should ever exist when newer is present",
at `doc/decision/file-enforcer-rust-rewrite.md`,
lines 261 to 267,
and `plan_prune`).
Every known lock is read once per version a run deletes,
which is what the answer asks for:
a store with many versions to delete pays that read once for each of them.
This repository's release archives and the hidden names an install left ask the same function,
and neither of those two sites has a control of its own.

What a pass cannot judge it keeps and says so:
a copy whose finish does not show,
a directory whose name two tool ids share,
a name this build would spell differently,
a directory a row of a route this build does not know names,
and a version that arrived after the run listed the versions.
A row of a known lock that this build cannot read is not such a copy:
a known lock holding one stops the run before anything is deleted,
and the refusal names the lock file and the row,
because the owner answered "Whole file,
and name it" for "a damaged row in a lock file" (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`,
lines 30 to 32).
Neither the space the stores may keep nor an age is here:
the answer of 2026-11-13 says the cleanup chooses "by size and last-modified time",
and the section of 2026-12-04 decides that no typed size bound,
age floor or work limit ships,
because what stays is decided by count,
a copy whose install has not finished is no version,
and a version a running process holds stays
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
lines 8203 to 8241),
which answers the largest values that `doc/handover/questions-for-the-owner.md`,
section "Moved from the old handover",
bullet "chromapm's cleanup (tip `3a96da6dbf`)",
held open.

`chromapm store prune [--global] [--dry-run] [--lockfile <file>]...` deletes every copy the keep rules do not keep.
It runs only when asked;
`install` never deletes another tree's version folder.
The owner chose on 2026-12-04 what starts it when nobody types the command
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "The owner's answer on what starts `chromapm`'s cleanup pass"),
in the answer's own words:
"`install` writes the marker file when it ends,"
(line 8312);
"The manager sees the file and starts the service."
(line 8314);
"The pass removes the file first,"
(line 8315);
"then cleans."
(line 8316).

What that is,
as this release builds it.
An install that reaches the end of its install step leaves one empty file,
`<store>/an-install-finished`,
where `<store>` is the toolchain root of the scope that install converged:
`<data home>/monochromatic-dev/toolchain` for a checkout,
and `.../toolchain-global` for `--global`
(`src/toolchain/the_marker_an_install_leaves.rs` holds the name and the path).
Both `--lockfile-only` arms install nothing and leave no marker,
which is this build's reading of a sentence that says only that `install` writes the file when it ends,
and a proposal the owner may veto:
a run that installed nothing would leave a pass with nothing to judge.
An install whose marker cannot be written says one line naming the file and the store with the kernel's own words,
and ends 1,
as a run that cannot record its lock's line does,
because a miss in silence would hide that no pass will run on that account.
`chromapm setup` writes the two user units that watch that file and run this pass,
for the store the run named,
and enables the path unit (see "Commands").
Where a user manager runs,
one pass then runs in the journal as `chromapm-prune-repo.service` or `chromapm-prune-global.service`,
named for the store it cleans,
with its final status.
Where no user manager runs nothing cleans up,
which is the owner's answer of 2026-12-02 (lines 7186 and 7187 of the same record),
and a person runs `chromapm store prune` by hand there.

The pass removes the marker first and reads nothing it judges before that,
so no second pass starts while one runs.
An install that ends during a pass writes the file again,
and the manager starts one more pass when the first ends,
which the container run of 2026-12-04 measured at 8.227 ms between the two passes' own journal lines
(`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`).
`prune` removes no marker:
it answers a different question,
and the marker belongs to the store a toolchain pass cleans.
A `--dry-run` removes nothing and names the marker it would remove.
No line calls that file a tool folder:
it is a file at the store's root and no tool directory,
and a run that read it as one would tell a person about a tool they do not have.
Once a cleanup finishes successfully,
the oneshot's `ExecStartPost=systemctl --user reset-failed %n` clears that service's start count.
Systemd expands `%n` to the name of the running service,
including its store and `.service` suffix.
This keeps a burst of successful installs from exhausting the manager's allowance for new starts.
It costs one `systemctl` call per successful pass.
The install still just writes the marker.
A failed pass skips this call,
and a failed `systemctl` call is visible in the service's status.

Updating the executable alone leaves the installed unit files unchanged.
From the checkout,
run `chromapm setup` to rewrite its pair.
Use `chromapm setup --global` for the machine-wide pair.
A running manager can keep the previous definitions after the files change.
Check `NeedDaemonReload` and `ExecStartPost` with `systemctl --user show` for each service.
A new manager reads the files at startup.
An explicit `systemctl --user daemon-reload` reads all the user's units together and
[can affect a running desktop](../../../doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md).
If a watcher has already failed,
check the journal before
[resetting that pair](../../../doc/troubleshooting/chromapm-successful-installs-stop-the-cleanup-watcher.md).
A pending marker can trigger cleanup immediately.

A pass that cannot even start,
because `ExecStart=` names a path that is not there,
leaves the marker where it is and is started again until the service's own start limit stops it:
the manager used for the reproduction allowed five starts in ten seconds.
The generated files inherit the manager's limits.
The service then answers `Result=start-limit-hit` and the path unit `Result=unit-start-limit-hit` in the state
`failed`,
which `systemctl --user status chromapm-prune-repo.service chromapm-prune-repo.path` shows for a checkout's pair
in one command,
and the same two names with `global` in place of `repo` for the machine's pair.
A container run of 2026-12-05 measured that with this release's own `chromapm`,
and it also measured what this pass does to a wheel another install has finished downloading and not yet opened:
the pass removes the wheel at its last step,
that install ends with `uv`'s own error and is run again,
and nothing of the wheel is left
(`doc/what-a-container-showed-the-marker-the-units-and-the-wheel-a-pass-can-take-2026-12-05.md`).
That is the state the flat-download paragraph in "Repository-published tools keep only the newest version" states,
met rather than reasoned about.

What the removal's order costs:
a pass that removes the marker and then refuses leaves none,
so nothing starts that pass again until the next install leaves a marker,
and the option's own sentence about the start limit is about the other state,
"A pass that fails with the file still there is started again until systemd's start limit stops the path unit,"
(line 8326),
which "then shows as failed" (line 8327).
A pass that cannot read a lock it knows,
or cannot remove the marker,
refuses before it deletes anything.
What a manager installed is not a version folder:
the same pnpm package,
uv tool,
rustup toolchain or `bin` program is one install for the account,
so `install` does take one another tree shares,
but only while no known lock names it,
which is what the same known-lock list is for.
`chromapm prune [--global] [--dry-run] [--lockfile <file>]...` is a different question:
it removes what a package manager installed for a row no known lock asks for,
which `--toolchain` never looks at (see "What a manager installed and the lock no longer declares").
Both read the same known locks,
from one list in the code.

- The parts a `rustup-components` row added outlive the row until the toolchain itself goes.
  Such a row writes nothing under `<toolchain root>` and installs nothing of its own:
  it asks that the toolchain its channel names hold some components and targets,
  and they sit in rustup's own toolchain folder,
  beside the profile the toolchain was installed with.
  So `store prune` removes neither a component nor a target,
  and `chromapm` never runs `rustup component remove` or `rustup target remove`:
  taking one away would change what that toolchain builds for every plan that uses it,
  and the `rustup-toolchain` row that installed the toolchain is what decides whether the toolchain goes.
  A row that leaves every plan therefore leaves its parts behind,
  and they stay until the toolchain itself goes.
  The owner chose this answer on 2026-11-30 over removing what the row added
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  the section "What `prune` leaves of a `rustup-components` row,
  and two picks the session made itself").

- Known locks are this scope's lock,
  the `chromapm.lock.json` of every recorded folder that exists,
  the recorded tool rows of every recorded folder whose lock cannot be read,
  the machine-wide scope's lock when the run is a repository scope,
  and each file given with `--lockfile` (a folder no record names).
  The machine-wide scope knows no checkout of this repository,
  so it reads its own lock and the ones `--lockfile` names.
- The machine-wide lock is the one known lock no recorded folder holds,
  so its absence is the one absence this tool has to ask about before it reads it as a lock that names nothing:
  a folder a person removed,
  a mount point whose file system is not mounted,
  a link whose target is not there,
  and a machine where nobody ever ran `chromapm install --global` all answer "no such file or directory".
  The rule asks about the deepest folder above the lock that is there,
  in this order,
  and the first question that answers decides:

  1.  Is that folder a symbolic link whose target is not there,
      a folder this run cannot list,
      or is a component above the lock a file?
      The lock could not be read,
      and the line names that folder.
  2.  Could the kernel's own mount table not be read,
      for a folder inside this tool's own config area?
      The lock could not be read,
      and the line names what could not be read.
  3.  Can the record of the locks this tool has read or written be read,
      and does it name a lock at or below that folder?
      A record this run cannot read says nothing about that folder,
      and a record that names a lock there is a lock that existed;
      both are a lock this run could not read,
      and the line names the record or the folder and the ways out.
  4.  Does the kernel's own mount table name that folder?
      A file system is mounted there now and holds no lock,
      so the lock names nothing.
      For the lock's own folder this question is asked before the record,
      and its answer stands whatever the record names below it;
      for a folder above the lock's own folder it is asked after the record,
      because a file system mounted above that folder can hide the folder the lock was read in.
  5.  Is that folder inside this tool's own config area and empty?
      It may be the mount point of a file system that is not mounted,
      so the lock could not be read,
      and the line names that folder,
      the machine-wide plan a person writes in it,
      and `chromapm install --global` as the ways out.
      The plan comes first because a folder that holds no lock holds no plan either,
      and that command reads the plan before it writes anything:
      measured on 2026-12-01 in that state,
      `chromapm install --global` ended 2 with
      `the toolchain plan /x/config/monochromatic-dev/toolchain/chromapm.plan.jsonc does not exist`.

  Anything else is the state before anyone ran `--global`.
  That lock names nothing.
  Each state a person meets keeps every install that lock may name.
  It prints one line naming the lock and the state and what to do:
  ``chromapm prune: left the pnpm package gone 1.0.0 alone: the lock
  /x/config/monochromatic-dev/toolchain/chromapm.lock.json is not there, and this tool has recorded a lock below
  /x/config/monochromatic-dev/toolchain before, which its record of the locks it has read or written names, so the
  folder above this one is a mount point whose file system is not mounted, or it was removed, so nothing it might
  still ask for is removed; mount the file system that holds it and run the command again, or delete its line from
  /x/data/monochromatic-dev/chromapm/read-locks if no machine-wide lock will be at that path again``.
  Two kinds of run write that line:
  a run of a verb that read the lock,
  and a run that leaves the machine-wide lock in place,
  whether it wrote the lock or found it current.
  The verbs that read it are the ones whose removal step runs:
  `install` and `prune` and `store prune` in a checkout,
  and the same two prunes with `--global`,
  and each of them records the machine-wide lock it read when that step runs.
  `install --global` and `install --global --lockfile-only` and `update --global` each add the line,
  as the step that leaves their lock in place ends,
  so an account that ran `install --global` once keeps what that lock names once the folder holding it goes away.
  A read-only verb writes nothing:
  `list`,
  `outdated`,
  both `--dry-run` verbs and a frozen lock check write neither the lock nor the record.
  The lock is written first and the record line second,
  so a lock this account's record does not name is one a kill can leave:
  the lock stands,
  the record does not name it,
  and no line was printed,
  because the process that would have printed it is gone.
  A run whose lock step ends with a lock the record does not name,
  because the record is a folder this account cannot write or a text this tool cannot read,
  says so in one sentence naming the lock,
  the record and what to mend,
  and ends non-zero;
  running that command again records the lock once the record can be written.
  A run that read the lock and could not record it says so in the same report,
  because a later run whose folder is unreachable would then read that lock as not there.
  What the verbs do in that state is not the same:

  - `install --global` and `install --global --lockfile-only` and `update --global` end with status 1,
    and the install step does not run:
    a run whose plan is ahead of its lock writes the lock and then stops,
    so **the lock stands and that run installs nothing**.
    Measured on 2026-12-01 in a throwaway account:
    the lock named both rows of a two-row plan afterwards,
    the toolchain root held no exposure folder,
    and the run printed no `chromapm install:` line.
  - `store prune --global` and `prune --global` end with status 0 and go on:
    a prune records the lock it read,
    so a record it cannot write does not change what it judges or deletes,
    and it prints the same sentence as a notice before the lines about what it removed.
    Measured on 2026-12-01 in the same state:
    `chromapm store prune --global` printed the notice and then deleted a copy no lock names,
    and `chromapm prune --global` printed the notice and ended 0.

  The sentence names what a person does first,
  and then the command.
  What to do first is about the record:
  its path,
  the operating system's own words for what is wrong with it,
  and then what to mend.
  Three kinds of record failure are told apart that way:
  a record that cannot be read,
  at `<data home>/monochromatic-dev/chromapm/read-locks`,
  with the kernel's `Permission denied (os error 13)` or the first line that is not this tool's header;
  a record whose folder may not be written,
  which names the temporary file it could not publish;
  and a record whose folder cannot be made at all,
  which names that folder and the answer the kernel gave.
  A record of a text this tool does not read as its own is the first of the three,
  and its mend says what the file has to be,
  or that an account that never read or wrote a lock may delete it.
  The command comes last,
  and it is the command that run was in its plain form,
  without the optional flags it may have carried:
  `chromapm install -g`,
  `chromapm update -g`,
  `chromapm store prune -g`,
  or that same command for a checkout's own scope with no `-g`.
  A run whose command line is not this tool's own keeps the older words,
  `then run the command again`,
  because no command it never ran may be printed for a person to paste.
  A path in such a sentence is shown with every character nobody can see escaped,
  so a folder named with a line break or a terminal escape cannot end the line the sentence is on,
  and a path inside one of these commands is quoted as one word a shell reads back,
  so a folder named with a space or a quote still reaches the program as one path
  (`src/a_path_in_a_printed_line.rs`,
  and `tests/printed_remedy/a_path_in_a_printed_line_is_quoted_for_a_shell_or_shown_on_one_line.rs`
  reads the words a shell makes of each printed command).
  A record this tool cannot read is not overwritten and keeps every install it would qualify.
  A person edits its lines by hand:
  one line is `lock <path>`,
  and the line of a lock that will never be at that path again is deleted.
  The record's first line still says `read`,
  because a record an earlier release wrote must stay readable;
  this release writes a first line that names both,
  and reads either.
  `cargo-shadow` keeps the same kind of record for the mount points its build folder sits on
  (`package/cargo-shadow/cli/doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`).
- The one state this rule could not close is now closed by the run that writes the lock:
  a mount point whose file system is away,
  whose folder something wrote into while it was away,
  on an account whose record names no lock below it.
  That folder holds entries,
  the mount table does not name a file system there,
  and the record names no lock below it,
  so the fifth question above answers "not empty" and the rule says the lock names nothing.
  On 2026-11-30 the owner chose this answer
  ([the owner's answer](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#how-mpm-shadow-closes-the-state-of-a-mounted-config-folder-that-is-away-the-owners-answer)):
  `install --global` records the lock it writes,
  as one line in the record that already exists,
  so the third question above finds that line and every install the lock may name stays,
  with the line quoted above.
  What that leaves open,
  in plain words:
  - An account is covered only after an `install --global`,
    or a removal step that read the lock,
    has run on a machine with this release or a later one.
    A machine-wide lock an earlier release wrote and no run read stays uncovered until then.
  - A machine-wide lock put at that path by hand is never covered,
    because no run of this tool wrote it or read it.
  - A machine-wide lock whose write a kill cut short before its record line stays uncovered until an
    `install --global` or an `update --global` runs again
    (neither has to write the lock for it:
    the record is written as the run's lock step ends)
    or a removal step in a checkout reads the lock while its folder is there.
  - The keep line says the tool has recorded a lock below that folder,
    and no longer that it has read one,
    because the run that wrote this lock never read it.
    Those words are the owner's to veto.
- The other answer was a record of seen mounts,
  as `cargo-shadow` keeps for its build folder:
  a file of its own listing the mount points this tool has seen a file system at,
  so that a folder the mount table does not name and that file does would be read as a file system that is away.
  The owner chose to record the lock instead
  ([the owner's answer](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#how-mpm-shadow-closes-the-state-of-a-mounted-config-folder-that-is-away-the-owners-answer)).
  This tool keeps no such file;
  the record it keeps names the locks a run read or wrote,
  and the run that writes the machine-wide lock is the one that adds it.
- Hidden installs under `<toolchain root>/<tool id>/` are judged too:
  one whose installer has provably ended is removed,
  except a finished copy whose marker records an archive digest,
  for a version some known lock names.
  Such a copy is one that version's own install publishes or removes,
  so `store prune` leaves that decision to the install.
  A name whose installer cannot be judged is printed on standard error and left,
  and its line says what the run read there and what deleting the directory would cost;
  that covers another process namespace,
  a name an earlier release wrote without a boot and a namespace,
  and a copy whose marker an earlier release wrote without an archive digest.
  Delete such a directory by hand once no install is using that tool,
  which costs the copy its line names.
  One name is a run's own rather than an install's:
  a copy under `<tool id>/.<version>.removing.<facts of the run>` is one `store prune` moved aside in order to delete it,
  which it does in one rename so that a run killed while it removes the copy leaves that name
  and not a version directory part of whose tree is gone.
  Such a copy is removed whatever the known locks say,
  because it was already decided against,
  and a name whose run cannot be judged is printed and left,
  with words that name which run judges it,
  or that no run does.
  Such a run reads three facts before it removes anything:
  its own boot,
  its own process namespace,
  and the record of the run that moved the copy aside;
  a run after a reboot needs the first two and no record,
  because no process survives one.
  So a `store prune` of the process namespace that wrote the name removes the copy once that run has ended,
  and any prune after a reboot does,
  each of them once its own reads answer.
  Two states are narrowed in their own words:
  a name that carries no boot and no process namespace is one no run ever judges,
  not even after a reboot,
  so deleting it by hand is the only thing that removes it,
  and a name of this boot whose start time is the zero is one no run of this boot judges,
  so only a run after a reboot that can read its own boot and process namespace removes it.
  A copy this run cannot place,
  because it cannot read its own boot or its own process namespace,
  is one the next prune that can read both judges by the facts its name carries,
  which the line says instead of promising a removal it cannot know of;
  a copy whose remover's record this run could not read is removed by a run whose own read of that record answers.
  Deleting any of those by hand loses nothing a prune keeps,
  because the run that moved the copy aside had already chosen to delete it whatever the known locks say.
- A third-party version is kept when any known lock names it;
  a repository-published crate keeps only its newest finished version,
  and nothing when no known lock names the crate.
  A release archive of this repository that some known lock names keeps only its newest finished version too,
  and its `current` link follows;
  a directory that holds a `current` link and that no lock names as a release archive keeps the versions in it,
  because the newest-finished rule needs a known lock to say which tool a directory belongs to.
- The version directories the other routes install directly under the toolchain root are judged by the same rule:
  `archive` (of a repository other than this one,
  and of this one through the rule above),
  `cargo-git`,
  `go-install` and `android-sdk` each install one copy per version into `<toolchain root>/<tool id>/<version>`,
  so a row that leaves would otherwise keep its directory and its program for ever,
  and a version any known lock names stays while the rest goes.
  A copy is judged only once its own finish shows,
  because a copy whose install is still running belongs to that install:
  an `archive`,
  `cargo-git` or `android-sdk` copy carries the completion marker the install writes last,
  and when a known lock names the tool's directory the copy must also still hold the first program that lock declares,
  while a Go copy is a `bin` directory alone,
  holding the executables `go install` wrote.
  The `archive` and `cargo-git` shapes are the whole of what those routes write:
  both build the copy under a hidden name and rename a marked copy into the version's name,
  so a copy with no marker is no copy of theirs and is read as a Go copy only when its `bin` directory is the whole of
  it.
  Android is the route whose shape this release changed:
  that route unpacks `cmdline-tools/<version>`,
  runs `android sdk install` for as long as the packages take,
  and writes the completion marker last,
  so a marked Android copy whose version no known lock names goes
  and a copy without the marker stays.
  The marker is taken away before a re-install writes anything inside the version directory,
  so a re-install that ends before its own marker leaves an unmarked copy rather than a marked half one.
  A copy installed before this marker existed carries none,
  and every Android copy on a machine whose SDK predates the release that writes it is in that state.
  No install runs over it unasked:
  `list` reads that copy as installed,
  because its `cmdline-tools` directory,
  its programs and its packages' records are all there,
  and an `install` then leaves it alone rather than downloading over it.
  A person has two ways to end the state.
  Remove that copy's `cmdline-tools/<version>` directory and run `install`,
  and the next install unpacks the command-line tools again,
  runs the package step,
  and writes the marker last,
  at the price of the download.
  Or remove the version's directory by hand,
  which is what `store prune` names the copy for in its line about it.
  Taking away the marker alone changes nothing,
  because no command but `store prune` reads it.
  The same directory is `ANDROID_HOME` and `ANDROID_SDK_ROOT` for the rest of the repository,
  so an install's copy can also receive packages written by the SDK's own programs,
  `sdkmanager` among them and a Gradle build that installs a missing component:
  those writes carry no marker of their own,
  the copy is judged by the marker the install wrote,
  and the packages go with it when no known lock names its version any more,
  which costs one download of them.
  A copy this run deletes is moved aside in one rename first,
  so a run killed at any instruction leaves a name the pass over hidden names judges,
  never a version directory that only a person's hand frees.
  A directory whose name two different tool ids share,
  one this build would spell differently,
  and one a row of a route this build does not know names,
  is not judged.
  The tool's own directory stays after its last version goes,
  so the hidden names an install left inside it are still judged by the bullet above.
  A copy this rule keeps for want of a completion marker is named too,
  one line per copy on standard error before the first deletion and in a dry run alike:

  ```text
  chromapm: kept <the version directory>: it carries no completion marker, so nothing shows an install of it finished, and no lock this run reads names it at that version; delete the directory by hand if no lock of yours wants it
  ```
  The line is keyed to the copy and not to the folder:
  a marked copy that this run deletes is not named,
  a version a known lock names is not named,
  and a copy whose finish is a Go install's `bin` directory alone is not named,
  because that route writes no marker and its copies are judged by their executables.
  It changes no decision:
  what this run deletes is what it deleted before the line existed,
  and the copies it names are the ones it kept in silence.
  The line above about a tool folder no known lock names is a different one about a different state,
  and a folder can earn both.
- It refuses,
  deleting nothing,
  when a folder record entry cannot be read,
  when a recorded folder holds a lock this run cannot read,
  or when a known lock exists but cannot be read,
  or when this scope's own lock is not there at all,
  or when a known lock names a release archive of this repository under an id,
  version or first bin that is not one plain directory name.
  A recorded folder whose lock cannot be found keeps what its entry recorded.
  When the entry recorded nothing,
  a folder that is there names nothing,
  and one that is gone with its parent is a lock that could not be read.
  "What a manager installed and the lock no longer declares" names every one of them,
  with each state's own words and the command that ends it,
  because `prune` meets the same list and keeps what it cannot read instead of refusing.
  The scope's own lock is the one state where the other three verbs and this one have to agree:
  `install` and `list` and `prune` refuse a checkout with no lock with
  ``<lock> does not exist; run `chromapm update` to resolve the plan's tools and write it``,
  and this verb refused nothing and deleted the versions only that lock names,
  in silence;
  it now refuses with the same words.
  A lock whose text is not a lock refuses with the remedy its own state needs,
  and the refusal says nothing was deleted,
  for each of the four states a text can be in:
  a merge in the middle,
  a write that died,
  a folder where the file belongs,
  and a link loop.
  A row of a lock that this build cannot read is the state beside those four:
  a row whose value is not an object,
  and a row that carries no `route`,
  stop the run with the file and the row named,
  before anything is deleted
  (see "What a pass cannot judge it keeps and says so").
  A lock in the TypeScript tool's format is read for `tools.<id>.version`,
  `route` and `packageId` only.
  A row whose `route` is there and is not text is read as a route this build does not know:
  the directory it names is kept,
  and the crate version it names is kept,
  because a later lock format that changes that field's shape is no licence to delete what it asks for.
- When two known locks name the same release archive with different first bins,
  the lock read last decides which program shows an install finished
  (this scope's lock first,
  then the recorded folders',
  then each `--lockfile` file).
- A `--lockfile` is the only way to protect a folder no record names.
  The toolchain root is one per account,
  so a repository whose lock is none of the locks this run reads installs into the same root this checkout prunes,
  and its finished copies go with the versions that are no longer named.
  Before the first deletion this run therefore says one line on standard error for each tool folder under the root
  that no lock it reads names,
  naming the folder and the `--lockfile` flag that keeps a copy in it.
  The line is keyed to the folder and never to a copy,
  and a person must not read it as covering every copy another repository needs:
  a copy that sits in a folder some known lock names at another version is not named by it,
  and that copy goes when no lock names its version.
  Nor does a folder earn a line when this run deletes nothing from it:
  a folder holding no copy whose finish shows,
  a folder whose name this build would spell differently,
  a folder holding the `current` link an install of a tool this repository publishes writes,
  and a folder a row of a route this build does not know names are all left out.
  The lines are said before any deletion and before any link is moved,
  so a run that then refuses at its first deletion has said them,
  and said that nothing was deleted.
  A copy the same run keeps is no exception:
  the line is about the folder,
  so a folder holding both a finished copy no lock names and a copy whose finish does not show is named once.
- What it reads is a snapshot:
  the plan is made from the known locks as this run reads them once,
  so a lock another command writes after that read changes no part of the plan.
  Every deletion of a version asks those locks again first,
  which keeps a version no lock named when the plan was made and one names now,
  with one line on standard error naming the lock,
  and leaves a version a lock already named then to the rule that read the name.
  The removal of flat files inside `downloads` asks no lock,
  since no lock names a flat download.
  What is left is the instant between that read and the unlink:
  a lock written inside it can name a version this run deletes,
  and the next `install` puts the version back.
  The `cargo` version directories and every tool directory's version directories are listed before the first lock is
  read,
  so a version of those that arrives after that listing,
  which is any concurrent install,
  is never in the plan at all.
  A release archive of this repository is listed inside the pass that judges it,
  after the locks are read,
  and that pass removes only versions older than the newest finished one of that tool,
  and nothing at all when no version of it finished.
  So a version arriving in that window is kept when it is newer than that one,
  and removed when it is older even if its own install has not finished,
  which is a state the completion marker of the `archive` and `cargo-git` routes makes unreachable for them
  and not for an older release a person asked for.
  A `cargo` version directory is judged by cargo's own record inside it,
  and a copy of another route by the shapes above.
  Each of those reads is made twice:
  once when the run lists the versions,
  and once when it judges the copy.
  A copy is judged only when both reads show its finish,
  so a copy that only reached its finish between the two,
  which is an install that finished inside that window,
  and a copy whose marker or `bin` directory is gone by then,
  which is an install replacing it,
  are both kept.
  One state that stays open is a Go install still copying its program at the listing moment:
  `go` creates its target with its final mode and its execute bit before it writes the bytes,
  so a listing-time read and a judging-time read both see an executable,
  and nothing on disk tells that copy from a finished one.
  When a run deletes nothing it says so and names what it may have left behind:
  it prints that it found no version it may delete,
  and that a copy whose finish does not show,
  a directory it does not judge,
  a version an install finished after the listing,
  and the newest finished version of a tool this repository publishes are all kept.
- A concurrent install's `current` link is read just before the prune would remove it,
  and a link naming a version that still exists and is not one of this run's deletions is left alone.
  The instant between that read and the unlink is the remaining window:
  a `current` another command moves inside it can still be removed.
- The link is likewise read just before the prune would move it:
  a version that is not on disk at that moment is never what `current` is pointed at,
  and a link already naming a finished version newer than the one the plan would pick stays.
  The window left is the instant between that read and the link write,
  so a version another command deletes inside it can still leave the link naming a directory that is gone;
  the next `install` repoints it.
  No lock and no wait is added for it.

### Migration from the shared `$CARGO_HOME/bin`

The first `install` with this layout finds no version directory,
installs every `cargo-binstall` tool into its own,
and links the tree's exposure and postinstall links to it.
`list` reports such a tool as absent until that first `install`.
Nothing copies or moves the legacy files,
and a third-party tool's file in `$CARGO_HOME/bin` and its entry in `$CARGO_HOME/.crates.toml` stay exactly as they were.
This repository's own tools are different:
their legacy copies in `$CARGO_HOME/bin` are old copies,
which the same `install` retires (see "Old copies of this repository's tools").

### Postinstall links the lock no longer declares

A postinstall link (such as `cargo` for `cargo-shadow` in `.cache/cargo-shadow-bin`) that is dropped from the plan,
renamed,
or moved to another directory used to stay where it was,
and a directory early on `PATH` kept running a tool the plan had stopped linking.
`install` now keeps a record of the links it makes,
`.postinstall-links.json` in the scope's launcher directory,
and removes a recorded link the lock no longer declares.

Before removing a command link,
`install` reads `chromapm.lock.json` again.
This protects commands and aliases that a second installer added while the first was still building.
If the lock is missing,
too large or unreadable,
the link and its record stay in place.
Restore the lock and run `install` again to finish cleanup.

- A recorded link is removed only while it is still the symlink the record names.
  A regular file,
  a directory,
  or a symlink to somewhere else at that path belongs to a person:
  it stays untouched,
  `install` prints a warning that names the path and what is there,
  and the path leaves the record so the warning appears once.
- A link made before the record existed is not in it,
  so it is never removed;
  delete such a link by hand once.
- A repository scope retires only links inside its own checkout,
  and none inside a checkout nested in it
  (a directory with a `.git` entry between the checkout root and the link).
  A new worktree starts as a snapshot of the checkout it was made from,
  `.cache` included,
  so its first record names that checkout's links by absolute path;
  `install` in the new worktree never inspects or removes those paths and leaves them out of the record it writes.
  Before this rule,
  that install removed the source checkout's links and left its `.cache/*-bin` folders empty
  (`doc/troubleshooting/chromapm-record-copied-into-a-new-worktree-retires-the-source-links.md`).
- The global scope keeps retiring every path its own record names,
  because nothing copies that record.
- A repository scope no longer retires a link whose plan `linkDir` is an absolute path outside the checkout;
  the plan uses only relative ones,
  and such a link is left where it is.
- A partial run (the `update` that installs a few) keeps the recorded links of the other tools;
  a named `install` is not partial,
  since it converges every row of the lock.
- An unreadable record retires nothing and says so.
- Each removal is one line of the install report (`retired the postinstall link ...`).
- Where the link is a hard link instead of a symlink (a platform without symlinks),
  it counts as a person's file
  and is left with a warning.

### Launchers and records of a tool the lock no longer declares

An `install` whose lock no longer declares a tool retires that tool's launcher,
its launch record and the postinstall links that reach it
(issue 6431).
Before this rule all three stayed behind:
a link early on `PATH` kept a name that ran a tool the plan had stopped declaring,
a link an install left before it wrote the record dangled for good,
and the launcher,
which is a hard link of this program,
stayed in the tree's launcher folder where nothing would ever start or remove it.
The pass runs after the postinstall links and the exposure folder are written,
under one lock on the launchers and the links
(`src/toolchain/links_and_launchers.rs`).

- The lock:
  a scope's launchers and the links that reach them are guarded by one file,
  `.links-and-launchers.lock` inside the launcher folder.
  A run waits ten seconds for it and then refuses:
  it writes nothing,
  retires nothing,
  and its report says which run holds the lock and what that run was doing.
  No run goes on without it.
  The owner's answer of 2026-11-15 is "ten seconds,
  then refuse" (`doc/decision/chromapm-and-cargo-shadow-owner-answers-2026-11-15.md`).
- The record of postinstall links:
  its read,
  its merge and its write are one section under the record's own lock file beside it,
  bounded at the same ten seconds,
  so two runs that each add a link lose neither addition.
- The order of one retirement is the order of what proves what:
  the links that reach the launcher first,
  then the launcher,
  then its record.
  A launcher behind a link is still reached,
  and the record is the only proof that the file is a launcher,
  so the record goes last.
- A launcher is retired only while a record beside it parses,
  names this scope's own lock file,
  and names a tool the lock read from disk at that instant does not declare.
  A launcher folder is part of a worktree's `.cache`,
  so a new worktree starts with the launchers and records of the checkout it was made from;
  a record naming another checkout's lock file is not this scope's to retire,
  and is left where it is.
- A link is retired only while it is a symbolic link pointing into this scope's launcher folder
  at a name the lock does not declare,
  and while the path it stands at is not a link the lock declares.
  A link the lock declares stays,
  and the launcher it reaches stays with it.
  A regular file,
  a directory or a hard link at such a name is a person's,
  and is left alone.
  A link whose removal fails is named,
  and the launcher it reaches is kept:
  removing the launcher would leave that link pointing at nothing,
  which is the state this pass exists to end,
  and the next `install` retires both.
- A link this tool never recorded is retired the same way,
  by what it points at rather than by what the record says about it,
  which is how a link an install left before writing the record stops dangling.
- An entry of `.postinstall-links.json` this tool cannot read as a path and a target holds every launcher back,
  because such an entry may name the link that still reaches one;
  a record this tool cannot read at all holds them back too,
  and says so.
  Both the record and `chromapm.lock.json` are read with a size bound,
  and a file larger than that bound is not read rather than read without end.
- A launcher with no record beside it,
  or a record naming no launcher,
  is left and named:
  nothing distinguishes such a file from one a person put there.
- Each retirement is one line of the install report:
  `retired the postinstall link ...`,
  `retired the launcher ...`,
  and `retired the record ...`.
  Each file this pass leaves is one warning naming it and the reason.
  `install` has no dry run;
  `store prune --dry-run` lists what a prune would delete.

#### The names one removal stands under, and what a kill leaves

One removal of an entry judges it first,
then holds it under a second name beside it,
and only then removes the name it stands at
(`src/toolchain/taking_an_entry_aside.rs` states every step).
The names and the states between them are:

- `<name>`,
  the path the entry stands at,
  and `.⟨name⟩.⟨pid⟩.⟨attempt⟩.retired` beside it,
  made with one hard link,
  which writes over nothing and fails on a name already taken.
- A kill before the link leaves nothing.
  A kill after it leaves that second name,
  which is one more name of the same entry,
  with the visible name still holding it;
  the next `install` removes the second name.
- A kill after the visible name is unlinked and before the second name is,
  leaves the entry under the second name only;
  the next `install` decides it from the launcher's own record,
  and a name nothing proves is left and named.
- A name whose process number still runs is never touched:
  it belongs to a removal that is happening.
- A link writer that replaces an entry between the judgement and the removal is caught by judging the entry that
  was taken aside and the visible name again immediately before the unlink.
  The limit no order of these steps closes:
  a process that already holds a descriptor of the entry can write through it after that last look,
  the unlink included,
  and a file put at the visible name between that look and the unlink is removed as the name it stands at.

### What a manager installed and the lock no longer declares

A row can install through a package manager rather than into a directory of this tool's own:
`pnpm add --global` for the `pnpm` route,
`uv tool install` for the `uv` route,
`rustup toolchain install` for `rustup-toolchain`,
and `bin install` for `bin-sourced`.
Such an install lives outside the toolchain root,
where `store prune` never looks,
and its folder sits early on `PATH`;
a row taken out of the plan used to leave it installed and first on `PATH`
while `list` read every tool in sync (issue 6687).

`install` now keeps a record of what it installed for a row through a manager,
`.manager-installs.json` in the scope's launcher directory,
beside `.postinstall-links.json`.

- One entry per install this tool made:
  the row,
  the scope whose lock asked for it,
  the route,
  the manager,
  the package (or the rustup channel),
  the version the lock pinned,
  and the programs the row declared.
  The entries of the installs the current rows ask for sit under `installs`.
- An install a row moved away from is not dropped when the new one is recorded:
  it is kept under `superseded`,
  with the row and the version it was installed for,
  because the install is still on the machine and only this file can say the tool made it.
- Only the run that itself started the manager writes an entry.
  A package already at its locked version,
  installed by a person or by an earlier release,
  is never recorded as this tool's,
  which is what keeps a hand-installed package with the same name as a row that once existed.
- A full `install` removes a recorded install once no known lock names it,
  through the manager that route uses:
  `pnpm remove --global <package>`,
  `uv tool uninstall <package>`,
  `rustup toolchain uninstall <channel>`,
  and `bin remove <the full path of each program>`,
  one call for every program a bin-sourced row declared.
  Each removal is read back with the same listing the install was verified with,
  and each is one line of the report:
  `removed the pnpm package wrangler 1.2.3 (it was installed for the row npm:wrangler, which no row of the lock declares any more)`.
- Just before each uninstall,
  `chromapm` checks the current worktrees and reads the known locks again.
  This includes any extra lock named with `--lockfile`.
  If another checkout now needs the package,
  the package and its install record stay in place.
  A lock that becomes unreadable also stops the removal.
- A row that still installs the same tool through the same manager has not left,
  whatever version it names now.
  A pnpm or uv row is the package its entry records,
  and a `bin` row is the programs of its manager,
  so a version the lock now pins keeps the install,
  and the entry's recorded version follows the row once this run's own install of that row succeeded.
  The record follows only an install this run made:
  a version a person installed first,
  or one another checkout installed,
  is not this tool's,
  so the entry keeps naming what this tool put there and the line says where the install comes from now:
  `left the pnpm package foo 1.0.0 alone: the lock still declares the row npm:foo, which now names 1.1.0, and that install was already there, so this tool installed nothing for it and the record keeps naming 1.0.0; a manager listing the other version is not this tool's to remove`.
  That is what keeps a person's install:
  on the night the row leaves,
  a manager holding their version is not holding the version the record names,
  so that install is left and named with the command that removes it.
  A failed install keeps the entry as it was,
  because a record renewed to a version the manager does not hold,
  or to one this tool never installed,
  would make another program's install read as this tool's and be removed with the row.
  The programs stay as they were recorded,
  because they are what the manager installed for the row that existed then.
  Such an entry is one line of the report when the version moved:
  `left the pnpm package foo 1.2.3 alone: the lock still declares the row npm:foo, which now names 2.0.0, so the record follows it`.
  A pnpm,
  uv or `bin` install is upgraded in place by the install that follows,
  so the move leaves nothing behind.
- A row that now asks for another install has not left either:
  another route,
  another package,
  another rustup channel.
  A channel is a toolchain of its own,
  so a row the daily update moved from `nightly-2026-10-30` to `nightly-2026-10-31`,
  or from a numbered release to the next one,
  asks for another install,
  and the toolchain it moved away from is judged like any other replaced install.
  Its install before the move leaves only when this run's install of the one it asks for now succeeded,
  so a refused install keeps the row's old install and the report says so:
  `left the uv tool bar 2.0.0 alone: this run's install of its row failed, so what is there is not removed this time`.
  An install that was already there when the lock moved is not proof either:
  the older one stays and the line says this tool installed nothing for the row.
  The line for a removal it does make names both installs:
  `removed the uv tool bar 2.0.0 (it was installed for the row bar, which now asks for the pnpm package bar; this run installed that one first)`.
  `prune` installs nothing,
  so it has no such proof and leaves that entry to `install`,
  with a line saying which install the row asks for now.
- The known locks are the ones `store prune` reads,
  from one place:
  this scope's lock,
  the `chromapm.lock.json` of every recorded folder that exists,
  the recorded tool rows of every recorded folder whose lock cannot be read,
  the machine-wide scope's lock when this scope is a repository one,
  and each file given with `--lockfile`.
  An install a manager shares is one for the whole account,
  used by the machine-wide scope,
  the main checkout and every worktree,
  so it stays while any of those locks names it,
  and a uv tool is compared by the name uv itself uses,
  with every run of `-`,
  `_` and `.` folded into one hyphen,
  so a lock that spells `foo_bar` or `foo.bar` names the tool uv installed as `foo-bar`,
  and a rustup channel is compared by the directory rustup resolves it to with this machine's host tuple,
  which is the directory `rustup toolchain uninstall` resolves it with,
  so `stable`,
  `stable-gnu` and `stable-x86_64-unknown-linux-gnu` are one toolchain and a lock that spells it another way
  still names it,
  including a machine-wide plan this checkout cannot see any other way,
  and the line names the lock that still asks for it:
  `left the pnpm package wrangler 1.2.3 alone: the lock /x/chromapm.lock.json still names it (it was installed for the row npm:wrangler)`.
  The lock of a folder no record names is not a known lock unless it is named with `--lockfile`,
  which `prune` takes as `store prune` does.
- A known lock that cannot be read keeps every install a stale entry would have removed,
  because a lock read as naming nothing is a lock that protects nothing,
  and the run goes on:
  each entry it would have judged is one line naming the file,
  what is wrong with it and what a person does about it.
  A worktree in the middle of a merge is the ordinary case:
  ``left the pnpm package foo 1.0.0 alone: the lock /x/chromapm.lock.json is not JSON: expected value at line 1 column 4, so nothing it might still ask for is removed; finish the merge and commit it, or abort it with `git merge --abort`, or put the committed copy back with `git checkout HEAD -- /x/chromapm.lock.json` where that checkout is; the machine-wide lock, which is in no checkout, is put back from the copy you keep of it``.
  `git restore -- chromapm.lock.json` is not one of those commands:
  git refuses it while the path is unmerged (`error: path 'chromapm.lock.json' is unmerged`,
  exit 1),
  and for the machine-wide lock there is no checkout to restore anything from
  (`fatal: not a git repository`,
  exit 128).
  No verb of this tool rewrites a lock it cannot read,
  and `chromapm update` refuses on the same text,
  so putting the committed copy back is what a person does.
  A recorded folder whose lock is not there is judged by what its entry recorded at its last install:
  the tools and packages named there stay,
  and the line names the lock that still asks for them.
  That holds for a folder that is gone with its parent (a disk that is not mounted)
  and for a folder that is there without its lock (a managed clone that is not mounted leaves its slot so).
  An entry that recorded nothing names nothing while its folder is there.
  When the folder is gone with its parent it is a lock that cannot be read,
  and its line says what ends the keep:
  ``left the pnpm package foo 1.0.0 alone: the lock /x/wt/chromapm.lock.json is behind the folder /x/wt, which is missing and whose lock was not recorded when the record was made, so what it might name cannot be read, so nothing it might still ask for is removed; mount that disk if the folder is on one, or run `chromapm forget /x/wt` if it is gone``.
  A lock file that is there is read,
  and a lock file that is there and cannot be read through is a lock this run could not read too:
  that is what a `chromapm.lock.json` which is a symbolic link into a folder that is no longer reachable leaves,
  the link resolves to nothing,
  and reading through it reports "no such file or directory" for a path that is there.
  A folder above the lock that is a link whose target is gone leaves the same answer for a lock that may name any
  install.
  That state is read the same way:
  a lock this run could not read.
  So such a lock keeps what it may name and its line names it and why,
  and a link whose target cannot be read,
  a link to a directory and a link that points at itself are that same state;
  a worktree whose `.git` file is gone and whose lock file stands keeps and removes by what that lock names;
  `store prune` deletes version directories,
  so it refuses for each of the states whose lock cannot be read rather than deleting on their silence.
  The line for such a lock names the file and where the link points.
  It also names the remedy that fits its state:
  ``left the pnpm package foo 1.0.0 alone: the lock /x/wt/chromapm.lock.json is a symbolic link whose target /x/moved-away/chromapm.lock.json is not there, so the lock it points at cannot be read, so nothing it might still ask for is removed; check where the link points and put its target back, or replace the link with the lock itself``,
  and one whose folder above is the link names that folder instead:
  ``… the lock /x/config/monochromatic-dev/toolchain/chromapm.lock.json is behind /x/config/monochromatic-dev, which is a symbolic link whose target /x/a-disk-that-is-not-mounted/monochromatic-dev is not there, so the lock behind it cannot be read …``.
  A folder where the lock belongs,
  a link loop and a file this account may not read keep the same way,
  and each of those three earns the remedy that fits it rather than one remedy for all three:
  a folder is moved aside,
  a loop is broken by following `readlink` up the path,
  and a permission is widened for the account.
  A lock whose text this release cannot read,
  a file cut short by a write that died or a text of merge markers,
  refuses with the outcome and the remedy as well:
  ``… is not JSON: …; nothing was deleted; finish the merge and commit it, or abort it with `git merge --abort`, or put the committed copy back with `git checkout HEAD -- …` where that checkout is; a lock that a write that died cut short is put back from the copy you keep of it …``.
  A single unreadable lock is named in the line of each install it keeps;
  with several,
  those lines carry the count and each lock has a line of its own,
  so no file and no remedy goes unnamed:
  ``left the uv tool bar 2.0.0 alone: 3 known locks could not be read, so nothing they might still ask for is removed; each is named below``.
  A checkout whose worktrees `git` cannot list names the command to run in it.
  Nothing is removed in any of those cases,
  and the command's status is that of its installs and its removals,
  never that of a lock it could not read:
  a night whose installs all succeeded is a night that succeeded.
  The one refusal is a `--lockfile` file a person named that is not there,
  which ends the command non-zero,
  because only the person who typed that path can say which file they meant.
  A recorded folder whose lock file is not there and whose entry has no recorded rows is a lock that declares nothing,
  which is what its own lock says,
  and that folder's next `install` puts back what it made look unwanted.
  The locks are read only when a recorded install is one no row of this scope's lock asks for.
  The records of other folders are read only then too:
  a full `install` first judges its own record and the programs its exposure folder links,
  and reads the record of every recorded folder that exists only when that own step has a candidate to judge,
  because a folder may hold the only entry that says this tool made the install a checkout wants to remove.
  `list` and `prune` read all of them every time.
  An install with nothing to remove opens no file in another folder,
  and when another folder must be asked,
  its record and lock are read side by side with the others.
- A dated nightly toolchain is never uninstalled by this tool.
  Its retirement belongs to `cargo-shadow lean`,
  which also asks rustup's settings,
  `RUSTUP_TOOLCHAIN`,
  a seven-day age and whether a process uses it,
  so the entry is forgotten and the line says whose retirement it is and when it happens:
  ``forgot the record of the rustup toolchain nightly-2026-10-30 (it was installed for the row rust): a dated nightly toolchain is retired by `cargo-shadow lean` once no checkout pins it, when that command runs, and nothing starts it for you, so this tool leaves it alone``.
  Nothing here starts `lean`:
  it retires a nightly a person (or a schedule that person set up) starts it for,
  so between runs the nightly it would take stays on the machine and this tool's record no longer names it.
  The same line is printed for a nightly whose row moved to the next one,
  so the older toolchain of a nightly update is never left unnamed.
  A rustup channel that is not a dated nightly (a numbered release,
  `stable`,
  the bare `nightly`,
  a custom name) has no other owner,
  so its toolchain leaves with its row,
  and leaves too when the row moves to another channel:
  that is what `removed the rustup toolchain 1.80.0 (…)` says.
- A manager that lists the package at another version than the record names
  is holding an install another run of this tool or another program made since,
  so that install stays and is named with the command that removes it.
  For a pnpm package,
  a uv tool and a `bin` program that version is the install's identity,
  so only an equal version counts:
  a pre-release of the recorded version is another build and stays.
  A rustup channel is compared with the host suffix rustup spells it with
  (`nightly-2026-10-21-x86_64-unknown-linux-gnu` for `nightly-2026-10-21`).
- A manager that lists nothing is only forgotten.
- A manager that cannot be asked keeps its entry,
  is named,
  and is asked again by the next run.
  "Cannot be asked" includes a listing that exited 0 and printed something this release cannot read:
  a `pnpm list --global` whose output is not JSON,
  and a `uv tool list` or `bin list` that names nothing after a warning on stderr
  (uv skips a tool whose environment or receipt is broken and says so there).
  A rustup row is asked through `rustup toolchain list`,
  because `rustup which --toolchain <channel> rustc` exits 1 both for a channel that is not installed
  and for a settings file rustup cannot read.
  Once that listing has answered,
  the answer about the host tuple is one question for the whole run,
  `rustup show`,
  whose first line is the default host tuple:
  `rustup toolchain uninstall <channel>` resolves the channel with that same tuple,
  so it is the tuple that decides which installed directory the row's own install is.
  One `rustup show` answers every rustup entry the run judges and every removal's read-back,
  so a run that judges ten rustup entries starts rustup once,
  and a run that judges only pnpm or uv entries asks nothing.
  It is asked only when this run judges a rustup entry that is not a dated nightly:
  a dated nightly keeps the design that `cargo-shadow lean` retires it,
  so a lock whose only rustup row is a dated nightly costs no `rustup show` at all.
  When that question could not be read,
  nothing compares the channel and nothing is removed:
  every rustup entry this run would have judged stays,
  because a toolchain another lock names under another spelling is one toolchain written two ways,
  and by channel text alone it looks unwanted.
  The run says so once.
  That line comes before any line about a removal.
  and each entry it keeps says which question went unanswered and names the command that removes the toolchain by hand:
  ``kept every rustup toolchain this run would have removed, because the host tuple `rustup toolchain uninstall` resolves a channel with could not be read: rustup exited with status 1: …; a toolchain another lock names under another spelling is not removed on a comparison by channel text alone, and `chromapm install` removes them once `rustup show` answers``,
  then
  ``left the rustup toolchain stable alone: the host tuple that decides which toolchain the channel stable names could not be read (…), so this run cannot tell it from the toolchain another lock names under another spelling; `rustup toolchain uninstall stable` removes it if no lock wants it``.
  So the matching below holds when `rustup show` answers and prints that first line,
  and a run that could not read it keeps what a comparison it cannot make might have taken:
  The cost is a toolchain left on the machine.
  What removing on that comparison costs is a checkout's toolchain.
  Every `rustup` question is run with `RUSTUP_TERM_COLOR=never` and `RUSTUP_AUTO_INSTALL=0`,
  whatever the caller's own environment says,
  because rustup paints the toolchain names and the first line of `show` when `RUSTUP_TERM_COLOR` is `always`
  and a painted line is one this tool cannot read.
  A row's channel is therefore matched by the toolchain that channel resolves to on this machine:
  rustup installs a channel as `<channel>[-<date>]-<target triple>` and prints that name,
  fills a missing architecture and operating system from the host tuple,
  fills a missing environment from the host tuple only when the name itself names no operating system,
  settles `1.0` to `1.8` on `x.y.0` before it reads them,
  and prints the resolved name,
  so the row is listed only by the name resolving its channel gives,
  and never by a name that merely begins with the channel or that spells the channel for another target.
  A dated nightly beside the bare `nightly`,
  `1.80.0-beta.1` beside `1.80.0`,
  or `nightly-x86_64-unknown-linux-musl` beside `nightly`,
  is another toolchain,
  so the bare or numbered one leaves with its row and the run ends 0.
  A row that spells the channel with the host's own triple (`1.80.0-x86_64-unknown-linux-gnu`) resolves to itself,
  so it is the toolchain rustup installed for that row and leaves with it.
  A row that spells `1.8` and a row that spells `1.8.0` are the same toolchain,
  because rustup settles the two-part `1.8` on `1.8.0` before it reads it,
  and a name that names an operating system but no environment (`stable-unknown-linux`) is
  `stable-<arch>-unknown-linux` rather than `stable-<arch>-unknown-linux-gnu`,
  because rustup does not fill an environment in from the host for a name that names an operating system:
  a `1.80.0-beta.01` names no channel either,
  because rustup's own pattern matches it and the channel reader behind
  that pattern refuses a numeric prerelease identifier with a leading zero,
  which makes it a custom toolchain there.
  A name that rustup's own pattern refuses is a custom name,
  and it matches no channel:
  `1.80.0linux` has no hyphen before its target,
  and `nightly-` has none after its hyphen.
  A custom toolchain whose name begins with a channel (`nightly-mytoolchain`) matches no channel either,
  and a channel that is gone is one this tool forgets rather than one it reports as still listed.
- A removal the manager refuses,
  or one its own listing still shows afterwards,
  fails that row and ends `install` non-zero with the manager's own words;
  the entry stays,
  so the next run tries again.
  For a `bin` row the entry is gone only when none of the programs the row declared is listed any more,
  so a row one of whose programs could not be removed keeps its entry.
  The `bin` CLI is given each program by the full path of the file it installed,
  which is the spelling its own configuration holds,
  because it resolves a bare name on the child's `PATH`,
  where the exposure folder still links the program while the retirement runs;
  one call takes every program the row declared.
- A row whose install failed in the same run keeps its install,
  whether that row still asks for the same install or now asks for another one,
  and the report says why.
- A record that cannot be written after a removal is reported beside the removals,
  not in place of them:
  the install is gone and the line says so,
  and the write's own error is the run's failure,
  so the next run asks about the entry the file still holds.
- A record this release cannot read is refused:
  `install` and `list` end non-zero and the line names the file and both ways out,
  `restore it from a copy` or `delete it and run install again`.
- An entry this release cannot decode names no install:
  an unknown manager,
  an unknown route,
  or a missing `scope` is left out of the record this run reads,
  and the next write would drop it from the file with no line about it.
  What it costs is a memory rather than an install:
  nothing is removed for an entry nobody read,
  and the install it named can never be retired as this tool's.
  This state stays open (F6 of the second-pass read of `0.2.7-alpha.29`):
  a run that rewrites the record drops the entry and prints no line about it,
  so a person sees a file shorter than it was and nothing else.
  An entry of a newer release is kept by not writing the file:
  `list` and both `--dry-run` verbs write nothing,
  and a reinstall of the same row is what rewrites it.
  Keeping the entry as it stands needs a record type that carries a text this release cannot read,
  which the record's own shape does not have.
  A record is written by rename,
  so a text that is not one was edited or lost to a disk.
- A name in the record that starts with `-` names no install:
  the tool writes every name it records from a lock,
  so such a name can only come from an edited file,
  and it would reach a manager's command line as an option.
- `list`,
  `prune` and an install whose own folder has a candidate to judge read the record of every recorded folder that exists,
  not only their own,
  and act on an entry of any of them.
  An install whose own folder has no candidate opens no file in another folder.
  A folder whose record exists and cannot be read is left out of that list with no line,
  which stays open (F10 of the second-pass read of `0.2.7-alpha.29`):
  leaving it out keeps every install it names,
  so nothing is removed on a record nobody read,
  and a person who wants to know which install was not judged reads the file by hand.
  A new worktree starts as a snapshot of the checkout it was made from,
  `.cache` included,
  so the record it starts with names that checkout's installs:
  those entries stay in the copy as they are,
  and the checkout whose lock asked for them judges them.
  An install only a worktree's record named is removed by whichever run reads that record next,
  once no known lock names it,
  and the removal is written back to the file the entry lives in.
  A worktree that is gone takes its record with it,
  so an install only that record named cannot be named again:
  what is left is the program on `PATH`,
  and the line about a program no record names says so.
- The write of one record file reads and writes that file,
  and no lock spans the two.
  Two runs of one scope at the same moment can therefore lose an entry or bring back a removed one,
  which costs a forgotten or a stale entry and never removes an install a lock names.
  Closing that needs one file per install,
  so a writer touches only its own,
  or an exclusive lock file held across the read and the write.
- `chromapm prune [--global] [--dry-run] [--lockfile <file>]...` is the same question on its own,
  reads the same known locks and the same records,
  and its dry run is what a person is shown before an install removes anything.
- `list` prints one line per install the next `install` would remove,
  counts it as drift,
  and its summary no longer reads `tools in sync` alone.
  It also prints the lines `install` prints for what stays and for what is forgotten,
  so the two verbs cannot say different things about one record,
  and those lines are not counted in the summary:
  an install another run made since is not one this tool made for a row that has left.
  A program that a manager placed and no record names is drift too,
  so `list` exits non-zero for it.
- `pnpm remove --global <package>` removes the whole install group the package belongs to,
  and `pnpm add --global <package>` replaces every group that holds it.
  A person who bundled the recorded package into one `pnpm add --global a b c` command took it out of the
  per-package group this tool made,
  so that group goes with the row.
  It needs the person's own bundle to hold the recorded package at the recorded version,
  which is the same limit as a hand install at that version.
- An install of one of those routes that a run made before this record existed cannot be told from one a person made,
  so it is named and left;
  see "What was installed before this record existed".

#### What was installed before this record existed

No run can tell a package this tool installed before it kept this record
from one a person installed by hand through the same manager,
so nothing removes it.
The exposure link that leaves when its row leaves is the one place that still shows it,
and the line that removes the link names the program it pointed at,
the manager's folder it sits in,
and the command that takes it away.
Where the manager's own listing maps a program to what installed it,
the command is exact:

- `uv tool list` names each tool's programs,
  so the line says `uv tool uninstall <tool>`.
- A rustup toolchain is the directory below `$RUSTUP_HOME/toolchains` that holds the program,
  and `rustup toolchain uninstall` takes that directory's own name,
  so the line says so.
- The `bin` CLI's folder is the scope's toolchain `bin` directory,
  so the line says `bin remove <the full path of the program>`,
  which is the spelling that command accepts for a program its own configuration still lists.
- `pnpm list --global` names packages and their versions and never the programs a package places,
  so that line gives the removal,
  `pnpm remove --global <package>`,
  and the listing that names the package to put in it,
  rather than a package name this tool cannot establish.

In every case the program stays:
which of them was this tool's and which was a person's is exactly what the missing record would have said.


### Old copies of this repository's tools

Only the newest copy of a repository-maintained tool is kept:
no older copy of one of this repository's tools exists while a newer one is present
([the owner's rule and decision](../../../doc/decision/file-enforcer-rust-rewrite.md#toolchain-mpm-shadow)).
An old copy is a regular file in the shared cargo bin directory (`$CARGO_HOME/bin`,
default `~/.cargo/bin`) that is named like a bin the scope's lock declares for a repository-published tool and that chromapm did not install.
Repository-published has the meaning of the section "Cargo tool installs":
a `cargo-binstall` crate named `monochromatic-*`,
or an `archive` tool of `github:Aquaticats/Monochromatic` with a `monochromatic-` tag prefix.
The retired TypeScript sync put such copies there (measured on the owner's machine on 2026-11-01:
`cli-git-native`,
`chromapm`,
`search-shadow`,
`monochromatic-lint` and `monochromatic-nested-wayland-session`),
and links in `~/.local/bin` and in every checkout's `.cache/*-bin` still run them.
Cargo's records cannot say which copies are old:
on that machine `.crates2.json` named `monochromatic-git-policy-cli` 0.2.13 for a 0.4.5 binary and had no entry for `chromapm`,
and a copy placed by hand has no record at all.
So the decision rests on where the file is.
`.crates.toml` (the file `cargo uninstall` reads) is consulted for three things only:
to leave alone a bin it attributes to a crate this repository does not publish,
to keep a copy it says is newer than the managed one,
and to choose between `cargo uninstall` and removing the file.
No runbook step removes an old copy by hand:
`install` does it,
as the headings of this section describe.

#### The order

After its own newest copy is installed,
`install` re-points links in known places (`~/.local/bin`,
every checkout's `.cache/*-bin` and the global farm) that target an old copy to the managed copy,
then removes the old copy and its cargo record,
printing each action
([the owner's choice and cost](../../../doc/decision/file-enforcer-rust-rewrite.md#toolchain-mpm-shadow)).
The cost accepted:
chromapm edits links it did not create,
but only links that resolve to an old copy of this repository's own tool.
Every `install`,
in the repository scope and with `--global`,
does this once its own installs,
links,
exposure directory and postinstall commands are done:
- Each link in a known place that resolves to the old copy is replaced by a link to the managed copy,
  atomically:
  a temporary link is renamed over the old one,
  so a reader sees one or the other,
  and the file the old link pointed at is never written through.
- Only when no link that could be seen resolves to the copy any more,
  and the managed copy is still an executable file,
  the copy is removed:
  with `cargo uninstall --root <cargo home> --bin <bin> -- <crate>` when `.crates.toml` names the bin (which updates cargo's records and leaves every other bin of that crate alone),
  otherwise the file itself.
- The crate name comes from a file this program did not write,
  so it is read again at removal,
  must still start with `monochromatic-`,
  and follows `--` so cargo never reads it as an option.
- A copy that another run already removed (the file,
  or the file and its record after a `cargo uninstall` that failed on the lock) counts as done,
  not as a failure.
- A copy that `.crates.toml` does not name at all (placed by hand,
  or from a release archive) is removed the same way after its links moved,
  by the owner's answer of 2026-11-01 to "delete it or keep it":
  "Keep it as built:
  any unrecorded copy with a declared bin name is removed after its links are re-pointed."
- Each action is printed after the counts line,
  as `chromapm install: re-pointed <link> -> <managed copy>` and `chromapm install: removed <copy> (...)`.
- A second `install` finds nothing to do and prints nothing.

The chromapm that runs can itself be the old copy it removes.
On Linux it keeps running from its open file,
and the launchers it made were made before the removal.

#### Known places

- `~/.local/bin` (the global scope's link directory) and the global exposure directory (`<data home>/monochromatic-dev/toolchain-global/exposure`).
- The shared cargo bin directory itself,
  because a link beside the copy (`git` to its sibling `cli-git-native`,
  relative) would dangle once the copy is gone;
  rustup's proxies and links to other programs there are never touched.
- Every directory under `.cache` whose name ends in `-bin` (`monochromatic-git-policy-cli-bin`,
  `search-shadow-bin`,
  `chromapm-bin`) in the scope's own folder and in every recorded folder that exists.
- Only symbolic links directly in those directories are looked at.
- A link is judged by the file it finally resolves to,
  never by its text:
  on the owner's machine `/home` is a link to `var/home`,
  and links to one copy spell its path both ways.
- A link to a foreign file,
  a link that dangles and a regular file (even one with the old copy's bytes) are never touched.

#### Which managed copy a link gets

A re-pointed link names the `current` path of the copy that runs (`<toolchain root>/cargo/<crate>/current/bin/<bin>`,
or for a release archive the program under `<toolchain root>/<tool id>/current`),
so a later version change never leaves it dangling.
That copy is the newest finished one across both toolchain roots (see "One set across both toolchain roots"),
for a link in `~/.local/bin`,
in the global farm and in a checkout alike.
The next `install` in a checkout replaces its link with that tree's own launcher link as usual.

#### When a copy stays

An old copy is kept,
with `chromapm install: warning: old copy <path> of <id> is kept ...` and the reason,
when:
- the tool's own install failed in this run,
  or no finished managed copy of the bin exists (a version directory that cargo never recorded does not count),
  because the old copy may be the only working one.
- cargo's record says the old copy is newer than the managed one:
  the version a scope installs is the version its plan's `request` names,
  and the lock keeps that entry until the plan's text changes,
  so this copy goes only after the request is raised to the copy's version and an install follows:
  `chromapm update <tool id>@<the copy's version>` then `chromapm install` in a checkout,
  and for a machine-wide run `chromapm update -g <tool id>@<the copy's version>`,
  `chromapm install -g`,
  and then `chromapm install` inside a checkout,
  because a machine-wide run searches no checkout and so never removes the copy itself.
  The sentence names those commands and no file a person has to edit:
  `update <tool id>@<version>` writes the request (see "Updating named tools").
- the entry in the cargo bin directory is a symbolic link and not a copy.
- a running process of this account still executes or maps the copy:
  it is kept with one warning line naming the copy and how many processes hold it,
  and a later install removes it once no process uses it.
- some place could not be searched:
  a folder record entry could not be read,
  a directory could not be read,
  or the run is `install --global`,
  which has no repository and searches no checkout (run `chromapm install` inside a checkout to finish).
  The links that can be seen are still moved.
- a link to the copy appeared after the search,
  or a link could not be re-pointed (that is also a failure,
  so `install` exits 1).

A file that cargo's record attributes to a crate this repository does not publish is another program and is not judged at all.
A `cargo uninstall` that fails (a locked package cache,
an unreadable record) keeps the copy,
whose links already moved,
and is a failure with cargo's message and the remedy:
fix what cargo reports and run `install` again.

#### Flags and other commands

- `install`,
  `install --no-frozen-lockfile` and `install --frozen-lockfile` (the default in CI) all do the cleanup:
  freezing the lock only stops `install` from resolving plan entries into it,
  and the cleanup reads the lock and the file system and uses no network.
- `install --lockfile-only`,
  with or without `--frozen-lockfile` or `--offline`,
  installs nothing,
  so no managed copy is made or checked and nothing is re-pointed or removed (`--offline` exists only together with `--lockfile-only`).
- `update` and `outdated` never do it,
  not even when `update` installs a prerequisite for a lookup.
- The removal of older managed copies in either root (see "Older managed copies") follows the same flags:
  `install` does it with or without `--frozen-lockfile`,
  `--lockfile-only` never does,
  and `list` names what `install` would remove.
- `list` only reads:
  for each old copy it prints a `chromapm list: warning:` line that says what `install` would do (which links it would re-point,
  and that it would remove the copy) or why the copy stays,
  and an old copy is not drift,
  so the exit code does not change.
- `store prune` does not remove old copies:
  it deletes version directories under the toolchain root that the keep rules of "Cleanup" leave,
  an old copy lies outside that root,
  and judging one needs the managed copy that only `install` makes sure of.
- A tree still on the TypeScript toolchain keeps using `$CARGO_HOME/bin`,
  so a copy it installs there is an old copy again,
  and the next `install` removes it.

#### Measured behaviour of cargo

Measured on 2026-11-01 (UTC) with cargo 1.101.0-nightly in disposable homes that held copies of the owner's records:
- `cargo uninstall --root <cargo home> monochromatic-git-policy-cli` removed the file and the entries of both records although `.crates2.json` named another version.
- A crate named only in `.crates2.json` is "did not match any packages" (exit 101),
  and so is a crate named in neither record,
  so `.crates.toml` decides whether cargo is asked.
- `--bin <name>` on a crate with several bins removed that bin only and rewrote the entry with the others.
- `cargo uninstall --root <cargo home> --bin <name> -- <crate>` is accepted:
  `--` before the crate name changes nothing for a real name.
- An unparseable `.crates2.json` made `cargo uninstall` fail with a message naming the file,
  in a run of the built binary against a disposable tree.

## Network

Every npm and PyPI version,
first or later,
is looked up directly at `registry.npmjs.org` and `pypi.org` over HTTPS.
crates.io,
`static.rust-lang.org`,
`nodejs.org`,
`go.dev`,
`proxy.golang.org`,
`ziglang.org`,
`api.adoptium.net`,
`dl.google.com`,
`api.anaconda.org`
and the GitHub API are asked the same way.
The client is `hyper` with `hyper-rustls` (native root certificates),
HTTPS only,
with bounded timeouts and sizes,
and every failure names the URL.
`curl` is never started.

For an in-memory metadata lookup,
a failure while reading a successful response body permits one fresh GET.
Both attempts share the original 120 second deadline.
The 60 second idle timeout,
an HTTP refusal,
a size violation or invalid gzip data ends the read without another request.
The GitHub release list asks for gzip.
Both the transferred body and all decoded members together must fit the 32 MiB limit.
A release page measured on 2026-12-15 at 03:01:41 UTC used 69,502 bytes with gzip and 993,690 bytes without it.
Codex compared the decoded responses byte for byte.
Archives still stream directly to disk with their own limits and SHA-256 check.

When an npm or PyPI lookup fails for a tool that is in the lock but not installed,
plain `update` installs just the missing tools (and `node`,
`pnpm`
or `uv` when they need them),
then looks each one up again once.
A second failure is final and says the lookup was made twice.
`outdated` never installs.

## Concurrency

`install --lockfile-only` and `update` read the plan and lock,
remember their content hashes,
take an exclusive OS lock for the scope,
read the hashes again,
and publish the new lock (a temporary file renamed over the old one) only if neither file changed.
A changed file refuses the publish and names the file.

## Bootstrap

A fresh machine needs one prebuilt `chromapm` archive whose SHA-256 is in the lock,
or a build of `package/chromapm/cli`,
whose binary is `chromapm`,
after a verified `rustup` install.
The archive route installs no `rustup`,
and neither does `chromapm` on any route:
both need a `rustup` the machine already has,
from `rustup-init` or from the distribution's package,
because the `rust` row asks it for the toolchain,
its components and its targets.
The `cargo install` route is the other way a machine gets `chromapm`,
and the `cargo` it runs is the one a verified `rustup` install provides.
The `0.3.0-alpha.7` release carries Linux archives only,
so its plan row keeps `os: ["linux"]`.
The release workflow builds `monochromatic-chromapm-<version>-aarch64-apple-darwin.tar.gz`
and lists it in the release's checksums file beside the four Linux archives;
the first release that carries it gives the lock a `macos-arm64` row,
and its plan row can then drop `os: ["linux"]`.
`chromapm store status` checks a downloaded archive against the lock before it is run.
Containers and CI can use the same `jq`,
`curl`
and `sha256sum` pattern they use for Node and pnpm.

## When a stream refuses a write

Every word this program says of its own goes through one writer in `src/notices.rs`:
the report on standard output,
the lines about its own work on standard error,
and the sentence that ends a command that failed.
No write a stream refuses ends the command in the middle of its own steps:
`install <tool>` names the entries it added to the plan after that write and before the sync,
so a full disk or a pipeline that stopped reading changes what a caller reads and never what happened.

- The report is the command's product.
  A verb whose whole result is the text it prints ends non-zero when that text did not reach standard output whole:
  `bin`,
  `bin --json`,
  `list`,
  `outdated`,
  and a `store prune --dry-run`,
  which deletes nothing and so has only its list to give.
  A verb that changed something keeps the status its work gave it:
  `install`,
  `update`,
  `prune`,
  `store prune` without `--dry-run`,
  and `store status`,
  whose answer is its exit status and whose line is a courtesy beside it.
- A report that did not arrive whole is named on standard error.
  One line gives the report's name,
  how many of its bytes the stream took,
  and what the stream answered,
  for example
  `chromapm: the report on standard output did not reach it whole (0 of 76 bytes): the stream answered No space left on device (os error 28); what it had to say is lost`.
  A notice's own loss is dropped without a word,
  because the only channel left for it is the one that refused it.
- A stream another process left non-blocking that answers "not now" is waited out for up to 1 s.
  The write that runs out the bound is remembered on the stream it was refused by,
  so every write after it makes one attempt and drops rather than paying the bound again,
  and the memory clears as soon as that stream takes bytes:
  a reader that drains and stalls a second time is waited for again,
  so a reader that comes back receives the lines it makes room for.
  A reader that never takes another byte costs the command one wait and no more;
  one that keeps taking a few bytes and then stalling can cost one wait for each line it takes bytes for,
  and every one of those waits is bounded.
  A reader that drains a full pipe delivers every line whole and in order;
  the wait for a pipe whose reader takes whole pages was 0.082 ms at its slowest in twenty interleaved rounds on
  2026-11-28.
  A blocking stream whose reader stopped holds the command until that reader reads,
  which no bound here changes.
- A line and its line end are written in one piece,
  so a notice or a report line a stream takes at all is never left without its end.
  A pipe answers that piece as one write only up to its atomic size,
  which is 4096 bytes here:
  a longer sentence,
  such as a refusal that echoes a long argument or a long list of paths,
  can be taken in part and left without its end;
  when it is a report,
  the line on standard error says how much of it arrived.
  A report that is several lines is the same:
  a stream that refuses it part-way can leave it short.
- A notice of several lines is written one line at a time,
  each line shown by the sentence rule and followed by its own line end
  (`src/notices.rs`,
  `say_lines`),
  so the parts of a refusal stand apart where a person reads them:
  the cause,
  the remedy where its arm knows one,
  and the exit status.
  A launcher's refusal is those three parts,
  each written through `notices::say` once,
  and the exit status's words come from `src/start_failure.rs` (`exit_status_sentence`).
  A line break inside one of those lines is a character of a path or of the system's own words,
  and is still shown as `\n` rather than ending the line,
  which is the rule for a path in a sentence
  (`src/a_path_in_a_printed_line.rs`).
- A toolchain verb's refusal is a list of parts too,
  one per line,
  written through the same writer
  (`src/toolchain/error.rs`,
  `say_the_refusal`):
  the opening sentence,
  one line per thing the plan and the lock disagree about,
  and the command that resolves them,
  or the two commands that fix a lookup an install could not do.
  The program's name stands in front of the first part alone,
  because the later parts are indented under it.
  Such a refusal printed as one line holding the two characters `\n` until every builder of one came back as its parts,
  which is what this release does.
- The argument parser's own `--version` and `--help` text is written by clap's writer,
  which is not this module's:
  it makes no wait at all,
  so an answer a non-blocking stream refuses is dropped at once rather than retried,
  and it writes its text in several pieces,
  so one of those pieces can be cut while the rest is dropped.
  `--version` and `--help` end 0 in every state of the stream.
- A standard output the caller closed before the program started is the one state that is not a lost report.
  The Rust runtime this program is built with opens `/dev/null` on a closed standard descriptor before the
  program's first line runs
  (`library/std/src/sys/pal/unix/mod.rs` in the Rust standard library:
  `sanitize_standard_fds`,
  which opens `/dev/null` with `O_RDWR`),
  so `chromapm bin >&-` writes its report into `/dev/null` and ends exactly as it would for a reader that read
  the report.
  A caller that closes the stream it wanted the answer on therefore gets no answer,
  no word on standard error,
  and the status of the work;
  the program cannot tell that state from `> /dev/null`,
  and reading the descriptor's open flags to guess would refuse a real redirect.
- What a caller can tell.
  A verb whose only product is its report says so with its status,
  and every verb says so on standard error when a report was lost;
  a caller that reads nothing but standard output still cannot,
  and that is the cost this section names.
  The statuses below are the work's own in every state.

## Exit codes

- `0`:
  success.
- `1`:
  the plan and lock disagree,
  the lock's digest does not match,
  an install,
  download or lookup failed
  (a tool that stays behind because it would have to be compiled is not a failure,
  see "No compiler starts unless the command asks"),
  `list` found drift,
  `outdated` found a tool that would move,
  `leaves-out` could not read a folder or tracked-paths file it needs,
  `package-links` refused a folder or failed halfway,
  or the only product a verb had,
  the report on standard output,
  did not reach that stream whole.
  A tool whose install did not finish is one of those failures:
  the run counts it as failed,
  and it names the programs the plan declares for it
  (see "Bins the exposure folder links nowhere").
  A recovery whose own publish failed is a warning rather than a failure when the lock is satisfied afterwards
  (see "What a kill leaves and what the next install does about it"),
  so that case ends 0.
- `2`:
  a bad command line,
  or a plan or lock file that cannot be read.
- `3`:
  `update` held at least one tool whose lookup failed.
  Every other tool moved,
  each held tool keeps the row the lock holds,
  and the lock was written when anything moved
  (see "A tool whose lookup fails is held").
  A caller that lands the lock treats it as done with a note,
  never as the failure `1` names,
  and the next run tries the held tools again.
  `outdated` never answers `3`,
  because it writes nothing.
- `126`:
  the program a launcher's record names was found and the kernel did not start it,
  or the launcher refused to start it because the records led back to the launcher or to a chain of more than eight.
- `127`:
  no program exists at the path a launcher's record names,
  and none exists under the `current` link above it.
  The line says which of the two it read.

## What a release note must hold

A release's note is one line of at most 200 characters
(`package/crate-release/cli/README.md`,
"Release options"),
and it becomes the subject of the release commit,
so it cannot carry a list of what changed.
`0.2.7-alpha.26` shipped the work of three rounds
(the answers to the alpha.23,
alpha.24 and alpha.25 reads) and its note named only the last one,
while its GitHub release page names no change at all
(the second-pass read of `0.2.7-alpha.26`,
L3).

What a release that carries more than one round must therefore hold:

- its note names the newest round and the file that holds the others,
  so a person reading the commit or the release page has one place to go;
- `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` holds a section for every round the release
  carries,
  and each section says which release first shipped it;
- the release ships no round whose section is missing,
  so the file is the record the note points at.

The check before a release is a reading of that file,
not a test:
every round between the previous release's commit and the one being released has its section,
and each section's "first shipped" line names a release at or before the one being released.

## Checks

```bash
pants --no-pantsd run //package/chromapm/cli:format.rust
pants --no-pantsd export-codegen //package/chromapm/cli:lint
pants --no-pantsd export-codegen //package/chromapm/cli:lint.types
pants --no-pantsd export-codegen //package/chromapm/cli:lint.clippy
pants --no-pantsd export-codegen //package/chromapm/cli:test
pants --no-pantsd export-codegen //package/chromapm/cli:test.speed
```

`test.speed` runs the package's speed tests on an optimized build:
`tests/how_fast_the_shell_hooks_are.rs`,
which compares each shell with its hook against one without it,
and `tests/how_fast_the_launcher_and_an_install_are.rs`,
which compares a launcher start against the same program started directly
and an in-sync `install --frozen-lockfile` against the same binary printing its version.
Each test takes turns with its control and holds the ratio to a bound written beside its measurement,
so it measures the program rather than a loaded computer.
The ordinary `test` task excludes the same `binary(/^how_fast_/)` filter that `test.speed` selects.

`format:rust` lays the crate's Rust out as the root `rustfmt.toml` says,
and `pants --no-pantsd run //package/chromapm/cli:format.rust -- --check` prints every file it would rewrite,
changing nothing.
As of 9a8cfa9b63 the crate's Rust is laid out by it:
that commit holds the formatter's output for 168 files and 917 hunks.
The check above exits 0 on it.
The reformat was issue 6877's round,
which changed no line by hand.
What the check printed before it is kept,
at `doc/planning/the-format-task-in-each-shadow-crate-and-what-its-check-prints.md`.

### No test reads or writes a folder of the account's own

Every folder this crate keeps something in is computed from the process environment,
and in a test process those variables name the person's own folders,
so no test of this crate may let it resolve one (issue 6873).
A test hands its own folders in instead,
and a test that reaches such a resolution without doing so fails with a sentence naming the call:

- the environment map:
  `EnvMap::from_pairs` gives the scope the folders the test names,
  and `EnvMap::from_process` refuses a test that never stated the process environment is its subject
  (`src/test_scratch/stated_process_environment.rs`).

One sharing of the same kind is not a folder but this account's process table:
a case that drives `store prune` names the process-table answer the pass judges by,
through `read_the_table_as` in `src/toolchain/prune_cargo/what_the_running_processes_hold/`,
because a readable process of the account that uses a copy keeps it,
so an answer nobody named leaves the verdict to whichever processes the account happens to be running,
as the controls of `src/toolchain/prune_cargo_tests/what_the_running_processes_hold_tests.rs` do.
Three cases keep the real table instead,
and each is named here so a reader does not read the rule above as one the code breaks:
`a_version_a_running_child_stands_in_stays` and
`a_version_a_running_child_stands_in_stays_when_the_store_is_reached_through_a_link`,
both of `src/toolchain/prune_cargo_tests/what_the_running_processes_hold_tests.rs`,
and `a_flat_download_a_running_child_holds_open_stays`
of `src/toolchain/prune_cargo_tests/the_flat_downloads_a_finished_install_left_tests.rs`.
Each stands a real child of the test's own inside a copy and asserts that the copy stays,
so a keep another process adds cannot turn its verdict,
and naming an answer there would take away this crate's only proof
that the walk reads `/proc/<pid>/cwd`
and a store the account reaches through a link.
`a_locked_file_inside_a_copy_keeps_that_copy` names a lock on a fixture file through `a_scan_a_control_named`,
and `the_held_locks_tests.rs` holds the `/proc/locks` parser against a real lock on a file of its own.

The controls that run the built binary read a table of their own rather than an answer:
the prune runs as another program,
so `read_the_table_as` cannot reach it,
and the fixture each of those controls runs in makes an empty folder and hands it to the child as
`CHROMAPM_TEST_PROCESS_TABLE`
(`src/toolchain/the_process_table_this_run_reads.rs`).
Every control of the seven test files that drive `store prune` reads such a folder,
so no verdict among them rests on whichever processes this account happens to be running.
A named table that exists and holds nothing names no process and keeps nothing,
which is the answer those controls mean,
and the folder has to exist:
a folder this run cannot list is the arm of the walk that keeps every copy.
A control that judges what the pass does with a process writes that process into a table of its own,
as `tests/toolchain.rs` does with `a_process_table_the_control_owns` and `a_process_that_shows_nothing`:
`the_prune_names_the_tool_folders_no_known_lock_names_before_it_deletes` builds such a table for both of its runs,
`a_hidden_process_that_shows_nothing_under_the_store_keeps_no_copy` writes a hidden process whose known records name
nothing in the store and expects the copy to go,
`a_hidden_process_whose_command_line_names_a_copy_keeps_it` writes a hidden process whose readable command line names
a file of the copy and expects the copy to stay,
`the_room_the_versions_a_process_keeps_take_is_named_when_nothing_is_deleted` expects the room bytes in the empty-pass
sentence,
`every_downloaded_archive_goes_whatever_processes_are_there` expects both downloaded archive layouts to go beside a
hidden process and a readable process that show no evidence of using them,
and `downloaded_archives_a_readable_process_names_stay` expects both archive layouts to stay when a readable process
record names them.
That variable is compiled out of a release build behind the crate's `test-seams` feature,
the shape `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md` chose for the git wrapper's switches.
Each of this crate's tasks that run a test binary passes it,
which are `test`
and `test.filter` in the package's `BUILD` file,
and the clippy and type tasks pass it to the all-targets arm.
A bare `cargo test` or `cargo nextest run` builds without the feature unless `--features test-seams` is given;
the control `the_test_build_enables_the_process_table_seam` fails and names that flag
before a prune control reads `/proc`,
so a test run with the feature reads its own table and the release build carries no read of the variable.
