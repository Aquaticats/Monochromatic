# pnpm store link for a `link:` override dangles and `pnpm install` will not repair it

Observed on 2026-11-10 in this repository's `.claude/worktrees` checkout,
Node v26.13.0,
`pnpm --version` reporting `pnpm-shadow 0.1.3-alpha.1` over pnpm 12.18.0,
store root `~/.local/share/pnpm/store/v11`.

This record states only what was probed.
Which program writes the bad link is not established:
the pnpm in `PATH` here is the repository toolchain's shadow build,
so the writer may be that shadow rather than upstream pnpm.

## Symptom

Loading any module of `@earendil-works/pi-coding-agent` from a worktree fails:

```text
Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'proper-lockfile' imported from
~/.local/share/pnpm/store/v11/links/@earendil-works/pi-coding-agent/1.5.0/<hash>/node_modules/@earendil-works/pi-coding-agent/dist/core/settings-manager.js
```

`proper-lockfile` is the dependency `pnpm-workspace.yaml` substitutes through a `link:` override:

```yaml
# pnpm-workspace.yaml
overrides:
  'proper-lockfile': 'link:package/pnpm-override/shim-proper-lockfile'
```

## Mechanism

Inside the resolving store link directory,
`node_modules/proper-lockfile` is a relative symlink whose target assumed the
logical `$HOME` (`/home` is a symlink to `/var/home` here).
Resolving it from the real parent path yields a path that does not exist:

```sh
# Resolving from the real parent overshoots the filesystem root.
node --input-type=module -e "const fs=await import('node:fs'); const path=await import('node:path'); \
const l='<store-link-dir>/node_modules/proper-lockfile'; \
console.log(path.resolve(fs.realpathSync(path.dirname(l)), fs.readlinkSync(l)))"
# /var/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/<worktree>/package/pnpm-override/shim-proper-lockfile
```

Node resolves a package symlink against the real path,
so the module never loads.
The same `@earendil-works/pi-coding-agent` version resolved from the main
checkout's store link (`1.5.0/6997a68d...`) was intact,
which is why the breakage appeared only inside the worktree.

`pnpm install --offline --frozen-lockfile` does not repair it:

```text
Lockfile is up to date, resolution step is skipped
Already up to date
```

## Repair

This hand repair is the fallback for a store that `pnpm install --force` cannot rewrite;
the pnpm-driven repair at `## Repair with pnpm itself` is what worked on `@earendil-works/pi-coding-agent` 1.5.1.

Repoint that single store entry at a checkout that outlives the worktree,
then re-probe resolution:

```sh
ln --symbolic --force --no-dereference \
  /var/mnt/encrypted/repository/Monochromatic/package/pnpm-override/shim-proper-lockfile \
  ~/.local/share/pnpm/store/v11/links/@earendil-works/pi-coding-agent/1.5.0/<hash>/node_modules/proper-lockfile

node --input-type=module -e "import { createRequire } from 'node:module'; \
const r = createRequire('~/.local/share/pnpm/store/v11/links/@earendil-works/pi-coding-agent/1.5.0/<hash>/node_modules/@earendil-works/pi-coding-agent/dist/core/settings-manager.js'); \
console.log(r.resolve('proper-lockfile'))"
```

## Repair with pnpm itself

Reprobed at 2026-11-10T02:05:55-05:00 against `@earendil-works/pi-coding-agent` 1.5.1,
the version this repository pins today
(the 1.5.0/`6997a68d` directory this record first named no longer receives installs):
`pnpm install --force --offline --frozen-lockfile`,
run in the affected worktree,
rewrote the link and needed no hand-written symlink.

Before the `--force` run,
seventeen of the twenty-five `1.5.1/<hash>` link directories
under the store carried a dangling `node_modules/proper-lockfile`,
including `a0e03dcc9a3e104accb0b5668344df7db96167cc345e0684dff316a3ac16121a`,
the one the worktree's `package/advisor/pi-plugin` resolves.
Its target climbed thirteen levels and then named `var/mnt/...`,
so resolution from the real parent landed on `/var/var/mnt/...`:

```text
../../../../../../../../../../../../../var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/<worktree>/package/pnpm-override/shim-proper-lockfile
```

A plain `pnpm install --offline --frozen-lockfile` in the same worktree reported
`Already up to date` and changed nothing,
matching the symptom above.
The `--force` run finished in 24 seconds and wrote the same thirteen levels against `mnt/...` instead,
which resolves through `/var` to the worktree's shim:

```text
../../../../../../../../../../../../../mnt/encrypted/repository/Monochromatic/.claude/worktrees/<worktree>/package/pnpm-override/shim-proper-lockfile
```

Re-probed after the run,
`os.path.exists()` through that link answered `true`,
and the four unit suites of `package/advisor/pi-plugin` that load `@earendil-works/pi-coding-agent` at runtime
(`extension`,
`operation-failure-accounting`,
`rendering-error`,
`rendering-operation`) ran green;
before it,
each failed with `ERR_MODULE_NOT_FOUND: Cannot find package 'proper-lockfile'`.

`--force` repairs only the resolution the install used.
The sixteen other dangling `1.5.1/<hash>` directories stayed dangling when that run finished.

## A second override hits the same defect

Observed on 2026-11-10T08:57:00-05:00 in worktree `.claude/worktrees/pi-open-issues-aquati-cat`.
The `@ungap/structured-clone` override
(`link:package/pnpm-override/shim-ungap-structured-clone`)
was broken in the two store link directories that worktree resolves:

- `links/@/mdast-util-to-hast/13.2.1/053862084a402c679ed21142fe0b4952f00c28390f94bdf41a864fb3c2d206e8/node_modules/@ungap/structured-clone`
  carried the same fourteen-level climb against the worktree path,
  so resolution from the real parent landed on `/var/var/mnt/...`
  and `os.path.exists()` answered `false`;
- `links/@/rehype-autolink-headings/7.1.0/2020553868367a9104dc5829cd3919ffbc1195a19fb21046f1748959f11ee027/node_modules/@ungap`
  was empty,
  so the package simply did not resolve.

Before the repair,
every unit suite of `package/ssg/aquati.cat` failed with
`ERR_MODULE_NOT_FOUND: Cannot find package '@ungap/structured-clone'`,
raised from `mdast-util-to-hast/lib/footer.js`
and `rehype-autolink-headings/lib/index.js`.

An absolute target that outlives the worktree repairs both entries
and does not depend on the climb count
(the empty `@ungap` directory is created first):

```sh
mkdir -p '<store-link-dir>/node_modules/@ungap'
ln --symbolic --force --no-dereference \
  /var/mnt/encrypted/repository/Monochromatic/package/pnpm-override/shim-ungap-structured-clone \
  '<store-link-dir>/node_modules/@ungap/structured-clone'
```

`pnpm install --offline --frozen-lockfile` in the worktree answered `Already up to date` and changed neither entry.
`pnpm install --force` was not run here:
its documented result in section `A second override hits the same defect` writes links into the current worktree,
which dangles once that worktree is removed,
and it rewrites store directories other sessions resolve through.

After the repair,
`mise run //package/ssg/aquati.cat:test:unit` exited 0 with 31 passing suite lines across the twenty test files.

## Every checkout gets entries of its own, and they stay

The same overrides give each checkout path its own graph hash,
so a package version under `links/` collects one entry for every checkout that ever installed it,
most of them leading into folders that are gone.
How many there are,
how to tell that one is dead,
and what would end the growth:
[a `link:` override gives every checkout its own store entries](pnpm-global-virtual-store-keeps-an-entry-for-every-checkout-behind-a-link-override.md).

A sandboxed Pants step is linked to the entries the checkout's own install links
([the sandbox setup](../../package/monorepo-task/pants-build/README.md#the-sandbox-setup)),
so it takes neither another checkout's entry nor a dangling one of a folder that is gone.

## Limits

- The store link directory is machine-global state,
  not repository state,
  so the repair is outside version control and another install may rewrite it.
- The `<hash>` segment depends on the resolved dependency set;
  a lockfile change produces a different directory that has to be re-probed on its own.
- Pointing the link into a worktree makes it dangle when that worktree is removed,
  so prefer a path that survives,
  such as the main checkout.
