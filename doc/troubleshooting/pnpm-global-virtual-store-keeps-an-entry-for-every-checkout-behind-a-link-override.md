# pnpm 12.29.0: a `link:` override gives every checkout its own store entries, and nothing removes them

A store entry here is one folder `links/<scope>/<name>/<version>/<hash>/` of pnpm's global virtual store,
under `~/.local/share/pnpm/store/v11`.
Measured on 2026-12-25 by a Claude agent,
on this repository's workstation;
unapproved and non-final.

## Symptom

A sandboxed build step spent minutes reading before its own command started.
The task that asked for this fix recorded it:
`//package/config/pnpr:check.config` ran 490 seconds with 7 seconds of processor time,
in state `D`,
on 2026-12-25T01:11-05:00,
where the same check without the sandbox took a few seconds.

The step's first program,
`package/monorepo-task/pants-build/src/sandbox-setup.ts`,
then listed every entry of each package version and read every entry's `package.json`.
Some versions have thousands of entries:
`links/@/mdast-util-to-hast/13.2.2` held 6,039 by the same task's count,
while its neighbours hold one to four.

## Root cause

`pnpm-workspace.yaml` replaces some packages with folders of the checkout:

```yaml
# pnpm-workspace.yaml
overrides:
  '@ungap/structured-clone': 'link:package/pnpm-override/shim-ungap-structured-clone'
  'micromark-extension-math>katex': 'link:package/pnpm-override/shim-katex'
  'node-domexception': 'link:package/pnpm-override/shim-node-domexception'
  'proper-lockfile': 'link:package/pnpm-override/shim-proper-lockfile'
```

pnpm names a `link:` dependency in the graph hash by its absolute target,
[`graph_hash.rs` lines 139 to 140][gvs-link]:

```rust
// pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs
let resolved = pnpm_fs::lexical_normalize(&lockfile_dir?.join(link_target));
Some(format!("link:{}", resolved.to_string_lossy()))
```

The hash is recursive,
so every package whose graph reaches an override gets an entry of its own in each checkout path
([the checkout-dependent hash](pnpm-global-virtual-store-hash-includes-workspace-link-path.md)).

Who writes entries:
every install of a checkout,
whether a person or an agent starts it,
`//:prepare.pnpm` runs it,
or the Git wrapper's commit service relinks a checkout after a merge that changed the lockfile.

Who removes them:
nothing in this repository.
pnpm removes entries only in `pnpm store prune`,
a mark-and-sweep over the projects registered in the store
([`prune.rs` lines 1 to 19][prune-doc]),
and no task or program here runs it.
The Git wrapper's removal of a worktree deletes the worktree's folder
(`package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/`
holds no path into the store),
so the entries that folder's installs wrote stay.

## Verification

Versions:
pnpm 12.29.0 (`pnpm --version`),
Node 26.15.1,
store layout `v11`.

### What the real store holds

The program at [Which entries are dead](#which-entries-are-dead),
run on 2026-12-25 from 02:59 to 03:30 (-05:00) on a busy disk,
found:

- 100,778 entries,
  of which 94,161 are bound to a checkout;
- 5,978 checkouts those are bound to that are gone
  (5,937 worktrees under `.claude/worktrees/`,
  36 folders under `~/temp`,
  5 elsewhere in the home folder),
  and 106 that are there;
- 92,402 dead entries;
  no entry bound to a gone checkout is held by a living folder;
- 1,759 entries bound to a checkout that is there,
  212 of them held by nothing (older installs of it);
- 6,617 entries bound to nothing,
  which every checkout shares;
- no link out of the store that leads elsewhere than into `package/pnpm-override`.

The most dead entries of one package version were 5,993,
for `@mdx-js/mdx` 3.1.1;
`mdast-util-to-hast` 13.2.2 had 5,976.
Nothing was removed.

Measured again on 2026-12-27 with the same program:
113,193 entries,
104,643 dead,
and 9 entries bound to a missing checkout still held by a living folder.

### One checkout, two checkouts, three kinds of override

A throwaway workspace whose dependency `a` depends on the overridden name `b`,
installed offline in two checkouts into a store of its own,
on 2026-12-25:

```text
# entries of a after installing both checkouts
b: link:./shim-b            2 entries
b: file:./shim-b            2 entries
b: file:./shim-b-1.0.0.tgz  1 entry
```

In the same store,
an entry deleted by hand was written again under the same hash
by `pnpm install --offline` in the checkout that uses it,
after its `node_modules` was removed.

### What the sandbox setup did before and after

Both programs over copies of one real sandbox of `check.config`,
its checkout's install current,
counted with `countDiskWork` of `package/test-harness/core` over the store:

- opens:
  27,078 before,
  151 after;
- reads:
  52,401 before,
  303 after;
- bytes read:
  60,366,579 before,
  294,452 after;
- looks at a path (`stat`,
  `readlink`):
  28,991 before,
  5,985 after;
- folder listings:
  1,828 before,
  none after;
- `package.json` files read:
  25,592 before,
  151 after.

The new program also reads the checkout's `node_modules/.pnpm/lock.yaml` once (674 kB) and looks at 4,912 paths
under the checkout,
where the old one looked at 151.

## Which entries are dead

An entry is:

- **bound** when a link in its `node_modules` leads into `<checkout>/package/pnpm-override/<shim>`,
  or leads to a bound entry;
- **held** when a `node_modules` of a living folder leads to it,
  directly or through other entries;
- **dead** when it is bound to a checkout that is not there,
  and held by no living folder.

The living folders are every folder `git worktree list` names,
and every folder the store's project registry (`v11/projects/`) names that still has a `node_modules`.
In each,
the `node_modules` of the root,
of `package/*/*`
and of every project its `node_modules/.pnpm-workspace-state-v1.json` lists are followed.

A dead entry's hash holds the path of a checkout that is gone,
so only an install at exactly that path would ask for it again,
and an install writes an entry it does not find.
An install that is running belongs to a checkout that is there,
so none of its entries is dead.

A second program,
written apart from this one,
walked from the main checkout's install and reached 801 entries,
none of them on the list of 2026-12-25.

To remove dead entries:

1.  Make the list with the program below,
    shortly before removing.
2.  Take one missing checkout at a time,
    look once more that it is still not there,
    and remove its entries,
    whole `<hash>` folders only.
    A worktree made again under an old name gets the old hash.
3.  Leave `files/` and `projects/` as they are.

Limits of the rule:

- A checkout on a filesystem that is not mounted reads as gone;
  its entries would be written again by its next install,
  and its links lead nowhere until then.
- A `node_modules` outside the places listed,
  such as a copy moved into a trash folder,
  holds nothing here.
- A link out of the store that leads elsewhere than into `package/pnpm-override` binds nothing;
  the program prints such links.

```ts
// count-dead-store-entries.ts, run with node from a scratch folder; it changes nothing in the store

const [store, worktreeList, outFolder] = process.argv.slice(2);
if (!store || !worktreeList || !outFolder) throw new Error('usage: <store>/v11 <worktrees.txt> <output folder>');
const links = join(store, 'links');
const worktrees = readFileSync(worktreeList, 'utf8').split('\n').filter((l) => l.startsWith('worktree ')).map((l) => l.slice(9));
const SHIM = /^(.*)\/package\/pnpm-override\/[^/]+$/;

const gone = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
function entriesOf(path) {
  try { return readdirSync(path, { withFileTypes: true }); } catch (error) { if (gone(error)) return []; throw error; }
}
const dirsOf = (path) => entriesOf(path).filter((e) => e.isDirectory()).map((e) => e.name);
// symlinks directly inside a node_modules folder and one scope deep
function linksIn(nodeModules) {
  const out = [];
  for (const e of entriesOf(nodeModules)) {
    if (e.isSymbolicLink()) out.push(join(nodeModules, e.name));
    else if (e.isDirectory() && e.name.startsWith('@'))
      for (const c of entriesOf(join(nodeModules, e.name))) if (c.isSymbolicLink()) out.push(join(nodeModules, e.name, c.name));
  }
  return out;
}
const targetOf = (link) => resolve(dirname(link), readlinkSync(link));
function entryOf(absolute) {
  if (!absolute.startsWith(links + '/')) return null;
  const parts = absolute.slice(links.length + 1).split('/');
  return parts.length < 4 ? null : parts.slice(0, 4).join('/');
}

// 1. every entry, what it links, and the checkouts its own links lead into
const entries = new Map();
const otherOutside = new Set();
for (const scope of dirsOf(links)) for (const name of dirsOf(join(links, scope))) for (const version of dirsOf(join(links, scope, name))) for (const hash of dirsOf(join(links, scope, name, version))) {
  const entry = [scope, name, version, hash].join('/');
  const held = { to: new Set(), into: new Set() };
  entries.set(entry, held);
  for (const link of linksIn(join(links, entry, 'node_modules'))) {
    const absolute = targetOf(link);
    const other = entryOf(absolute);
    if (other !== null) { if (other !== entry) held.to.add(other); continue; }
    const shim = SHIM.exec(absolute);
    if (shim !== null) held.into.add(shim[1]);
    else if (!absolute.startsWith(store + '/')) otherOutside.add(absolute);
  }
}

// 2. carry the checkouts back along the links
const users = new Map();
for (const [entry, { to }] of entries) for (const other of to) { if (!users.has(other)) users.set(other, []); users.get(other).push(entry); }
const bound = new Map();
const queue = [];
for (const [entry, { into }] of entries) if (into.size > 0) { bound.set(entry, new Set(into)); queue.push(entry); }
while (queue.length > 0) {
  const entry = queue.pop();
  for (const user of users.get(entry) ?? []) {
    if (!bound.has(user)) bound.set(user, new Set());
    const have = bound.get(user);
    const before = have.size;
    for (const folder of bound.get(entry)) have.add(folder);
    if (have.size > before) queue.push(user);
  }
}

// 3. what living folders hold
let registryEntries = 0;
const registered = [];
for (const e of entriesOf(join(store, 'projects'))) {
  registryEntries += 1;
  const target = targetOf(join(store, 'projects', e.name));
  if (existsSync(join(target, 'node_modules'))) registered.push(target);
}
const living = [...new Set([...registered, ...worktrees])];
const seeds = [];
let livingFoldersHoldingEntries = 0;
for (const folder of living) {
  const projects = new Set([folder]);
  try { for (const p of Object.keys(JSON.parse(readFileSync(join(folder, 'node_modules/.pnpm-workspace-state-v1.json'), 'utf8')).projects ?? {})) projects.add(p); }
  catch (error) { if (!gone(error)) throw error; }
  for (const category of dirsOf(join(folder, 'package'))) for (const pkg of dirsOf(join(folder, 'package', category))) projects.add(join(folder, 'package', category, pkg));
  let any = false;
  for (const project of projects) for (const link of linksIn(join(project, 'node_modules'))) {
    const entry = entryOf(targetOf(link));
    if (entry !== null) { seeds.push(entry); any = true; }
  }
  if (any) livingFoldersHoldingEntries += 1;
}
const held = new Set(seeds.filter((s) => entries.has(s)));
const todo = [...held];
while (todo.length > 0) for (const other of entries.get(todo.pop()).to) if (entries.has(other) && !held.has(other)) { held.add(other); todo.push(other); }

// 4. counts and the list
const there = new Map();
const isThere = (folder) => { if (!there.has(folder)) there.set(folder, existsSync(folder)); return there.get(folder); };
const dead = [];
const perPackage = new Map();
let boundToAThereCheckout = 0, ofThoseHeldByNobody = 0, boundToAMissingCheckout = 0, ofThoseStillHeld = 0;
for (const [entry, folders] of bound) {
  const missing = [...folders].filter((folder) => !isThere(folder));
  if (missing.length === 0) { boundToAThereCheckout += 1; if (!held.has(entry)) ofThoseHeldByNobody += 1; continue; }
  boundToAMissingCheckout += 1;
  if (held.has(entry)) { ofThoseStillHeld += 1; continue; }
  dead.push(missing[0] + '\t' + join(links, entry));
  const key = entry.split('/').slice(0, 3).join('/');
  perPackage.set(key, (perPackage.get(key) ?? 0) + 1);
}
dead.sort();
writeFileSync(join(outFolder, 'dead-store-entries.tsv'), dead.map((l) => l + '\n').join(''));
console.log(JSON.stringify({
  entries: entries.size,
  registryEntries, registeredFoldersThere: registered.length, gitWorktrees: worktrees.length, livingFoldersHoldingEntries,
  bound: bound.size,
  checkoutsThere: [...there.values()].filter(Boolean).length, checkoutsMissing: [...there.values()].filter((v) => !v).length,
  boundToAThereCheckout, ofThoseHeldByNobody,
  boundToAMissingCheckout, ofThoseStillHeld,
  dead: dead.length,
  otherLinksOutOfTheStore: otherOutside.size, examples: [...otherOutside].slice(0, 10),
  mostDead: [...perPackage].sort((a, b) => b[1] - a[1]).slice(0, 12),
}, null, 1));
```

Run it as:

```sh
# from the main checkout
git worktree list --porcelain > "${HOME}/temp/agent/dead-entries/worktrees.txt"
node count-dead-store-entries.ts "${HOME}/.local/share/pnpm/store/v11" \
  "${HOME}/temp/agent/dead-entries/worktrees.txt" "${HOME}/temp/agent/dead-entries"
```

It writes `dead-store-entries.tsv`,
one line for each dead entry:
the missing checkout,
a tab,
the entry's folder.
On a made-up store with one entry of each kind it listed the two dead ones
and kept the held one,
the unheld one of a living checkout and the unbound one.

## Verified workarounds

### The sandbox setup reads the checkout's own install

[`sandbox-setup.ts`](../../package/monorepo-task/pants-build/src/sandbox-setup.ts)
links each store dependency to the folder the checkout's own `node_modules` links,
so a full store costs a step nothing
([how](../../package/monorepo-task/pants-build/README.md#the-sandbox-setup)).
It also no longer takes another checkout's shim.

Tradeoffs:
a package the checkout's own install does not have is left out and named,
where a version any checkout had installed used to do;
the setup finds its checkout through `/proc`,
so it needs Linux;
and the entries stay in the store,
costing space and every tool that walks it.

### An override to a packed tarball

An override to a tarball of the shim,
`file:./shim-b-1.0.0.tgz`,
gave both checkouts of the throwaway workspace one entry,
because the tarball is known by its contents.

Tradeoffs:
the tarball has to be packed again after each change to a shim,
byte for byte the same from the same source,
or the lockfile's integrity changes.
Tried only in the throwaway workspace and applied nowhere.

## What would end the growth

Suggestions;
none is decided or applied.

- An override that does not lead into the checkout:
  the packed tarball tried in `Verified workarounds`,
  or the shims published to a registry and overridden by version,
  which was not tried.
- A worktree's removal takes its entries with it.
  That is the Git wrapper's (`package/git-policy`).
  pnpm keeps no record from a checkout to its entries:
  following the folder's links before removing it finds what its last installs left linked,
  and the entries of its older installs stay.
  Finding all of them takes the walk over the whole store,
  or a record the wrapper keeps of what each install linked.
- One cleaning now,
  by the list of the program.
  Without one of the changes named here the entries come back:
  each new worktree path writes its own.
  After a cleaning about 8,400 entries would remain,
  which the program would walk in about three minutes at the rate of the measured run.

## What does not work

- `file:` on the shim's folder instead of `link:`:
  still one entry for each checkout.
- `pnpm store prune` as the cleaning:
  besides unreachable entries it deletes every content file
  that has a single hard link
  ([`prune_cas.rs` lines 215 to 224][prune-cas]).
  This store imports by `clone-or-copy` (`pnpm-workspace.yaml`),
  so an entry's files are copies and give their source no second link:
  content that living entries were made from would go,
  and an offline install that needs it again would fail.
  Read in the source;
  not run.
- Taking the first entry whose links lead somewhere,
  as the setup did:
  it could link a step to another checkout's shim.

## Upstream filing decision

Do not file.

1.  Upstream's fault:
    no.
    The source says the absolute target is meant to be part of the identity,
    so that an entry is shared only between projects that resolve the link to the same folder
    ([`graph_hash.rs` lines 44 to 47][gvs-doc]).
    The other five constraints are not reached:
    there is no defect to fix,
    prototype or propose.

Searched `pnpm/pnpm` issues and pull requests on 2026-12-25 with `global virtual store prune links`,
`global virtual store link override hash worktree`,
`virtual store accumulates entries worktrees`
and `global virtual store link target hash`:
the hits are about other things
(#17466,
stale peer links;
#17907,
pruning with the global virtual store off;
#17631,
`store status`).
None is about entries piling up for each checkout.
`.out-of-scope/` holds no exemption for pnpm.

[gvs-link]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs#L139-L140
[gvs-doc]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs#L44-L47
[prune-doc]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/store-dir/src/prune.rs#L1-L19
[prune-cas]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/store-dir/src/prune_cas.rs#L215-L224
