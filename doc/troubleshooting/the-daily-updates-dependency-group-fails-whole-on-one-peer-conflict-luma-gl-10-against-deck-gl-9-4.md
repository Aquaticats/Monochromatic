# pnpm 12.23.0 fails the daily update's whole dependency group when the luma.gl floor crosses 10 and deck.gl 9.4 still asks for luma.gl 9.4

## Ended on 2026-12-26

deck.gl 10.0.0,
the first stable release that accepts luma.gl 10,
was published 2026-12-25T11:22:33Z.
The catalog now holds deck.gl from 10.0.0,
luma.gl from 10.0.7 and `@loaders.gl/core` from 5.0.10,
and `package/dependency-catalog/cli-cube` lists the peers the family asks its user for.
The hold this file describes stays in the daily update for the next family that moves in two steps.
It is the daily update's alone:
until this move,
any other command that resolved the open floors anew,
such as `pnpm update` by hand,
printed the block of "Symptom".
`@deck.gl/layers` 10 brought a defect of its own,
[an import it does not declare](deck-gl-layers-10-imports-apache-arrow-without-declaring-it.md).

## Symptom

The nightly `toolchain-daily-update.service` run of 2026-11-30 ended `failed` with exit status 1 after 1 hour 20 minutes,
and the one desktop notification said:

```text
Daily update needs a look
dependency locks: "update the pnpm lock" failed and its files were put back; the rest of the group went on. `mise run deps:update` exited with status 1. Last output:
dependency locks: "tighten the catalogs, render the manifests, make every lock satisfy them" failed, so nothing from this group was landed and its files were put back. `mise exec -- pnpm install` exited with status 1. Last output:
The journal has the full output: journalctl --user --unit toolchain-daily-update
```

The repository toolchain group landed (2 files,
commit `25d45433e1`),
and the dependency group committed nothing,
the Cargo locks among them.
Both problems end with `Last output:`,
which in the journal is followed by pnpm's own words from the pnpm update and then from the tail's `pnpm install`,
quoted verbatim here:

```text
[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies
package/dependency-catalog/cli-cube
  ✕ unmet peer @luma.gl/engine
    Installed: 10.0.0
    Wanted:
      ~9.4.0:
        @deck.gl/layers@9.4.2
        @deck.gl/mesh-layers@9.4.2
        @luma.gl/gltf@9.4.2
  ✕ conflicting peer @luma.gl/core
    Wanted:
      ~10.0.0:
        @luma.gl/engine@10.0.0
        @luma.gl/graph@10.0.0
      ~9.4.0:
        @deck.gl/layers@9.4.2
        @deck.gl/mesh-layers@9.4.2
        @luma.gl/gltf@9.4.2
  ✕ missing peer @luma.gl/shaders
    Wanted:
      ~10.0.0:
        @luma.gl/engine@10.0.0
        @luma.gl/graph@10.0.0
hint: To auto-install peer dependencies, add the following to "pnpm-workspace.yaml" in your project root:
  autoInstallPeers: true
hint: To disable failing on peer dependency issues, add the following to pnpm-workspace.yaml in your project root:
  strictPeerDependencies: false
```

The block has three section kinds,
and each says something different:

- `✕ unmet peer` names a peer found installed at a version a dependent refuses,
  with the version and who wants what.
- `✕ conflicting peer` names a peer two dependents disagree about,
  with both ranges and the packages wanting each.
- `✕ missing peer` names a peer no package in the tree provides at a wanted range.

The failure needs no unusual input:
it appears on any night on which one open `>=` floor lets a family cross a major while another package in the same tree still asks for the old one.
It does not appear when the tree is installed as it stands,
which is why the repository's own `pnpm install` was green until the floor moved.

## Root cause

1.  The catalog lets both families float.
    `pnpm-workspace.yaml:21-23` declares `'@deck.gl/core': '>=9.4.2'`,
    `'@deck.gl/layers': '>=9.4.2'` and `'@deck.gl/mesh-layers': '>=9.4.2'`,
    and `pnpm-workspace.yaml:75` declares `'@luma.gl/engine': '>=9.4.2'`.
    `package/dependency-catalog/cli-cube/package.json` takes all four with `catalog:`,
    so one package both uses deck.gl and declares a luma.gl engine of its own.

2.  The nightly update moves every floor to the newest version each allows.
    `mise run deps:update` runs `pnpm update --recursive --no-save` (`package/deps-update/cli/src/update.ts:51-55`),
    so `>=9.4.2` resolved `@luma.gl/engine` 10.0.0,
    which the registry published at 2026-11-29T01:38:21.878Z.
    deck.gl's own floors moved nowhere,
    because its newest release was 9.4.2,
    published 2026-11-24.

3.  luma.gl 10 is a breaking major,
    and its packages move as one set.
    The release notes of `visgl/luma.gl` `v10.0.0` describe consolidating the public packages and entry points,
    and its upgrade guide opens with "This section covers upgrades from stable luma.gl 9.x to 10.0.
    Update the luma.gl packages together and regenerate your lockfile."
    ([`docs/upgrade-guide.md:5-6`](https://raw.githubusercontent.com/visgl/luma.gl/c003f4449f613a24f94b013016811cb5a37c863a/docs/upgrade-guide.md#:~:text=Update%20the%20luma.gl)).
    The same guide's package table moves `@luma.gl/webgl` and `@luma.gl/webgpu` into `@luma.gl/core/webgl` and `@luma.gl/core/webgpu` ([`docs/upgrade-guide.md:34-38`](https://raw.githubusercontent.com/visgl/luma.gl/c003f4449f613a24f94b013016811cb5a37c863a/docs/upgrade-guide.md#:~:text=%40luma.gl%2Fcore%2Fwebgl)).
    Those packages stopped at 9.4.2:
    the registry answered `@luma.gl/webgl latest=9.4.2`,
    `@luma.gl/webgpu latest=9.4.2`,
    `@luma.gl/constants latest=9.4.2` and `@luma.gl/shadertools latest=9.4.2` to `curl --silent https://registry.npmjs.org/@luma.gl%2fwebgl` (and the same for the other three) on 2026-11-30.

4.  deck.gl 9.4.2 was built against luma.gl 9.4,
    and says so twice.
    `@deck.gl/layers` 9.4.2 wants `@luma.gl/core` and `@luma.gl/engine` at `~9.4.0` as peers ([`modules/layers/package.json:59-63`](https://raw.githubusercontent.com/visgl/deck.gl/db4bbe3232f4e513c647b572fb4c209e27b6624f/modules/layers/package.json#:~:text=%40luma.gl%2Fengine)),
    and `@deck.gl/core` 9.4.2 depends on `@luma.gl/webgl` `^9.4.2` ([`modules/core/package.json:54-58`](https://raw.githubusercontent.com/visgl/deck.gl/db4bbe3232f4e513c647b572fb4c209e27b6624f/modules/core/package.json#:~:text=%40luma.gl%2Fwebgl)),
    a package luma.gl 10 no longer publishes.
    So the resolution that moves the direct engine to 10 does not produce one luma.gl:
    it produces luma.gl 9.4.2 under deck.gl and luma.gl 10.0.0 under the engine,
    two generations in one renderer.

5.  pnpm's peer check is what notices,
    and `strictPeerDependencies` is what makes it fatal.
    The check compares each dependent's peer ranges against the versions the resolution settled on and renders one section per issue ([`pnpm/crates/deps-inspection-peers/src/render.rs:77-147`](https://raw.githubusercontent.com/pnpm/pnpm/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-inspection-peers/src/render.rs#:~:text=unmet%20peer):
    `push_bad_sections` writes `✕ unmet peer`,
    `render_installed` the `Installed:` line,
    and `render_wanted` the ranges with the packages wanting them).
    `render_error` wraps that listing in the `[ERR_PNPM_PEER_DEP_ISSUES]` line and adds the two hints ([`pnpm/crates/deps-inspection-peers/src/lib.rs:143-161`](https://raw.githubusercontent.com/pnpm/pnpm/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-inspection-peers/src/lib.rs#:~:text=ERR_PNPM_PEER_DEP_ISSUES)),
    and the install turns the report into an error when the repository asked for that ([`pnpm/crates/package-manager/src/peer_dependency_issues.rs:88-92`](https://raw.githubusercontent.com/pnpm/pnpm/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/peer_dependency_issues.rs#:~:text=if%20config.strict_peer_dependencies):
    `if config.strict_peer_dependencies` returns `InstallError::PeerDependencyIssues`).
    This repository asks for it at `pnpm-workspace.yaml:592` (`strictPeerDependencies: true`),
    with `autoInstallPeers: false` at `pnpm-workspace.yaml:8`.

6.  The daily update lands a group as a unit,
    so one refusal costs the whole night.
    The dependency group runs `deps:update` and `cargo-shadow update` as soft steps and one hard tail (`package/monorepo-task/core-exec/src/daily-update-plan.ts`,
    the `dependency locks` group),
    and a hard step's failure puts every dependency file back (`package/monorepo-task/core-exec/src/daily-update-run-steps.ts`,
    `runSteps`).
    The tail failed a second time because `mise run catalog:tighten` had already raised the floor from what the failed resolution installed (`package/dependency-catalog/cli-tighten/src/index.ts:375-400`):
    the journal's own line is `TIGHT @luma.gl/engine: >=9.4.2 -> >=10.0.0 (installed 10.0.0)`.
    Nothing from the group landed,
    the Cargo locks included,
    and the next night would have met the same conflict.

## Verification

What was under test:
pnpm 12.23.0 (`mise exec -- pnpm --version`),
which is `pnpm/pnpm` at commit `2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e`,
published 2026-11-22T13:22:32Z;
the repository at `2056829186`.

Three harnesses,
each answering something the others cannot:

1.  The real run's capture.
    `~/temp/agent/daily-update-of-2026-11-30-journal.txt` holds the run's journal:
    the block in section `Verification`,
    the `TIGHT` line,
    both step failures and the service's exit.
    It is the only evidence of the crossing itself,
    because it is a real `>=` floor choosing 10.0.0 from the network.
2.  The daily update's own controls,
    which run without a network.
    `mise run //package/monorepo-task/core-exec:test:unit -- package/monorepo-task/core-exec/src/daily-update-peer-hold.unit.test.ts` runs five cases over a scripted pnpm that answers the way 12.23.0 does:
    a night that must land the rest,
    the same night's notice and journal,
    the record of a hold,
    a conflict no hold can be traced to,
    and a retry refused as well.
    The same file was red on `main`'s code (commit `3aa78a078a`) and green after the change.
3.  A probe of pnpm itself,
    offline.
    A throwaway workspace under `~/temp/agent` with the same four packages and the same `catalog:` specifiers,
    whose catalog value for `@luma.gl/engine` was moved by hand:

    ```sh
    # in the probe workspace, one step at a time
    mise exec -- pnpm install --offline --ignore-scripts      # family at 9.4.2: passes
    mise exec -- pnpm install --offline --ignore-scripts      # family at 10.0.0: refused, see below
    mise exec -- pnpm update --recursive --no-save --offline --ignore-scripts
    mise exec -- pnpm install --frozen-lockfile --offline --ignore-scripts
    ```

Its answers,
in order:
at `10.0.0` the install ends with `ERR_PNPM_NO_MATCHING_VERSION` here rather than the peer block,
because pnpm's offline metadata cache is older than luma.gl 10.0.0's publication and cannot name the version at all;
with the value back at `9.4.2` the install passes and the lock records `specifier: 9.4.2` beside `version: 9.4.2`;
with the value reopened to `>=9.4.2` a plain install re-records `specifier: '>=9.4.2'` and keeps `version: 9.4.2`;
and `--frozen-lockfile` then reports `Lockfile is up to date`.
Those three answers are what the built hold depends on,
and they were measured against real pnpm.

What the probe could not show is the crossing itself,
so the claim that an open floor picks 10.0.0 and is refused rests on harness 1 alone.
Two more answers were taken from sources rather than runs:
the peer ranges and dependency lists of deck.gl 9.4.2,
and luma.gl's package table,
both cited above.

## The forced install measured at 2026-12-05T03:14:06-05:00

The owner's words were "Try forcing 10.",
on the night's notice of 2026-12-05.
The trial ran in a worktree of its own,
on the branch `chore/dependency-catalog-cli-cube-luma-gl-10-forced-under-deck-gl-9-4-2-a-trial`,
under pnpm 12.26.0;
`main` holds none of it.
Its logs,
reports and screenshots are kept with the session and are not in the repository.

### The control and a defect it found

The control is the consumer's report generated on the unchanged tree,
`mise run //package/dependency-catalog/cli-cube:run`,
opened in `agent-browser`.
The first control run ended with `[UNRESOLVED_ENTRY] Cannot resolve entry module src/scripts/controller.ts`:
`package/dependency-catalog/cli-cube/src/render-html.ts` still built its entry from `scripts`,
a folder the commit `592d78b143` (2026-10-29T06:03:18-04:00) renamed to `script`,
and the renderer's unit test hands in a bundler of its own,
so no test builds the real entry.
The branch's first commit,
`f59e974003`,
mends the path;
`main` does not hold it.
With the path mended the control draws:
no page error,
a canvas of 895 by 577,
and the axis labels.

### What was forced and what each check answered

The force:
the catalog floors of `@luma.gl/core`,
`@luma.gl/engine` and `@luma.gl/shaders` at `>=10.0.0`;
overrides moving `@luma.gl/core` and `@luma.gl/engine` to `10.0.0` for every dependent;
`allowedVersions` accepting `10` for both;
and `@luma.gl/core` and `@luma.gl/shaders` listed by the consumer,
because `autoInstallPeers` is off.

- `pnpm install` exits 0.
  The lock holds one `@luma.gl/core` and one `@luma.gl/engine`,
  both 10.0.0,
  and `@luma.gl/webgl`,
  `@luma.gl/shadertools`,
  `@luma.gl/gltf` and `@luma.gl/gpgpu` at 9.4.2,
  wired to core 10.0.0,
  because the registry publishes no 10.0.0 of them.
- The consumer's `lint:types`,
  `build` and `test:unit` exit 0,
  and the report is generated.
- In the browser the report does not render.
  The console holds `deck: this.destroyResource is not a function` and,
  for every pipeline,
  `Vertex shader is not compiled`;
  the page shows luma.gl's shader error,
  `'DECKGL_FILTER_COLOR' : no matching overloaded function found`;
  and the canvas keeps its default 300 by 150.

So the conflict pnpm reports is real at run time,
and nothing the repository runs would have caught a forced install:
only opening the page did.

### A second arm the owner did not ask for

deck.gl `10.0.0-alpha.3` with luma.gl 10,
the pairing that the workaround "move the other side first" of "Verified workarounds" names.
With the three `@deck.gl/*` rows at `10.0.0-alpha.3` and no override or allowed version,
`pnpm install` exits 0 and the lock holds one generation:
deck.gl 10.0.0-alpha.3,
luma.gl 10.0.0 and loaders.gl 5.0.4.
The consumer's `lint:types`,
`build` and `test:unit` exit 0.
The report is 2,050,234 bytes against the control's 1,043,728,
and the bundler reports `apache-arrow` unresolved in `@deck.gl/layers`.
In the browser there is no page error,
the canvas is 895 by 577,
and the picture equals the control's.

### What the render check cannot say

On the control,
as on the second arm,
only the axis labels draw,
bunched at the centre of the canvas,
before and after the size dimension is switched and the view zoomed;
the point meshes show on neither.
The check therefore shows the forced install broken and the second arm no worse than luma.gl 9.4.2.
It shows the meshes drawing under no arm,
and why the control's scene looks that way was not looked into:
the run's download probes were refused 111 times with HTTP 429.

## Verified workarounds

1.  The daily update puts the family back and lands the rest (built by this round).
    On `ERR_PNPM_PEER_DEP_ISSUES`,
    the update reads the block,
    takes the package it names as installed at a version,
    sets that package's default-catalog value in `pnpm-workspace.yaml` to the version the lock's own `catalogs.default` record holds,
    retries the failed command once,
    puts the declared value back,
    and lets the group's tail re-record the declarations and prove them with the frozen install.
    The hold is a retry,
    never a landed pin:
    the commit carries the same catalog values it carried before,
    the lock keeps the held version,
    and the next night tries the move again with nothing to delete.
    It is said once in the journal,
    the notification and the commit body,
    and it reads:

    ```text
    dependency locks: `mise run deps:update` met a version conflict, so the update put `@luma.gl/engine` back to 9.4.2
    (the version the lock already held) instead of 10.0.0, and landed everything else in the group.
    ```

    followed by the two sides of the conflict,
    what would end it,
    the night it started,
    and pnpm's own verdicts.
    Tradeoffs:
    the family does not follow its floor until deck.gl moves,
    so the repository stays on luma.gl 9.4 for as long as the hold stands;
    a conflict whose package the lock records no catalog version for is not held at all and the group fails as it did before;
    and each hold night costs one extra resolution of the failed command.
    Since 2026-12-06T09:20:31-05:00,
    with commit `43bc9d8e4e`,
    a night that held a family reports that step as one that went through,
    and says the hold's sentence alone,
    where before it also said the step had failed and its files had been put back.

2.  By hand,
    the same hold written into the catalog.
    Set `'@luma.gl/engine': '9.4.2'` in `pnpm-workspace.yaml` and run `mise run deps:update`.
    Tradeoff:
    a person's pin,
    not a retry,
    so it stands until someone reopens it;
    `catalog:tighten` skips a value that is not a `>=` range,
    so nothing will lift it,
    and rule `PIN` of `AGENTS.md` asks for a comment saying why.

3.  By hand,
    move the other side first.
    Raise the three `@deck.gl/*` floors to a release that accepts `@luma.gl` 10.
    Today that is only `10.0.0-alpha.3`,
    published 2026-11-29T02:45:45.496Z,
    whose release notes list "Upgrade luma.gl to ^10.0.0";
    `@deck.gl/*` latest is still 9.4.2.
    Tradeoff:
    an alpha renderer in the dependency-catalog report,
    which is not a trade this repository should make for a nightly job;
    the hold ends by itself once deck.gl ships a stable release that accepts luma.gl 10.
    It was measured as a second arm of the forced install:
    it installs with no override and draws what the control draws,
    and the section "A second arm the owner did not ask for" holds the run.

## What does not work

- `strictPeerDependencies: false`,
  the second hint pnpm prints.
  It turns the check off for every package in the workspace,
  so the next real incompatibility lands in silence;
  the repository decided peers fail,
  and this conflict is that check doing its job.
- `autoInstallPeers: true`,
  the first hint.
  pnpm prints it only when a peer is *missing* (`render_error` adds it when `has_missing_peer`),
  and installing peers cannot settle a *conflict*:
  `@deck.gl/layers` would still want `@luma.gl/core` `~9.4.0` while the engine wants `~10.0.0`.
  The run stays fatal and the tree grows packages nothing loads.
- Forcing luma.gl 10 under deck.gl 9.4.2,
  with `peerDependencyRules.allowedVersions` and overrides.
  It was measured after the owner asked to try it,
  and the section "The forced install measured at 2026-12-05T03:14:06-05:00" holds the run:
  the install passes,
  every check of the consumer passes,
  and the report does not render in a browser.
  This entry's first text predicted two copies of the same classes in one renderer.
  The overrides leave one copy,
  and what fails is deck.gl 9.4.2 calling a luma.gl it was not built against.
- Pinning the family for one command through `PNPM_CONFIG_OVERRIDES` or `--config.overrides`.
  pnpm's config layers replace a whole map rather than merging into it ([`pnpm/crates/config/src/workspace_yaml.rs:203-207`](https://raw.githubusercontent.com/pnpm/pnpm/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/config/src/workspace_yaml.rs#:~:text=*target%20%3D%20value):
  `fn overlay` assigns `*target = value`),
  so the repository's security overrides would disappear for that run.
- Editing `pnpm-lock.yaml` to put the family back.
  The lock is the resolver's record;
  `AGENTS.md` rule `LFW` forbids hand-editing a lockfile,
  and the frozen install would refuse a lock whose catalog record no longer matches the declarations.
- Adding the family to `minimumReleaseAgeExclude`.
  That list is about how young a release may be,
  not about what the peers around it accept.
- Dropping the direct `@luma.gl/engine` dependency and taking it through deck.gl.
  `package/dependency-catalog/cli-cube` imports `Geometry` and other engine types from `@luma.gl/engine` directly (`src/deck-geometries.ts:31`,
  `src/deck-scatter.ts:32`),
  and deck.gl 9.4 does not re-export them.

## Upstream filing decision

Nothing is filed,
and no draft is kept.
`.out-of-scope/` was read;
no entry covers pnpm,
deck.gl or luma.gl install behaviour.

Constraint 1,
is it really upstream's fault:
no.
luma.gl 10 is an intentional breaking major whose own upgrade guide says to move the packages together;
deck.gl 9.4.2 declares the peer ranges it was built and tested against and never claimed to accept luma.gl 10;
pnpm does what the repository's floors and its own `strictPeerDependencies: true` ask it to do.
What happened is the timing of two releases in one stack:
luma.gl 10.0.0 was published 2026-11-29T01:38:21.878Z and deck.gl's first release accepting it,
`10.0.0-alpha.3`,
at 2026-11-29T02:45:45.496Z,
as a prerelease no `>=` floor will choose.
The one input the repository controls is its own open floor,
and that is a decision this repository made and can change.

Constraints 2 to 6 follow from that answer and were not pursued:
the fixes belong to deck.gl's own 10 line (in flight:
the alpha releases and the pull requests around them),
not to anything upstream must be asked to change.
For the audit trail:
`gh search issues --repo visgl/deck.gl "luma.gl 10"` and `gh search prs --repo visgl/deck.gl "luma.gl 10"` returned only luma.gl work inside deck.gl's own v10 line,
and `gh search issues --repo visgl/luma.gl "peer deck.gl"` returned one closed install report (`visgl/luma.gl#2449`) that is not this conflict;
no duplicate report and no not-invented-here question needed filing.

## Status

Written by the round for "the daily update's dependency group lands what can move when one family of packages cannot" on 2026-11-30.
Unapproved and non-final.
What was verified:
the block,
the `TIGHT` line and both step failures from the run's journal;
pnpm 12.23.0's rendering and error paths from its source at the commit above;
deck.gl 9.4.2's peers and dependency list and luma.gl's upgrade guide from their own commits,
each link opened in `agent-browser` and confirmed to hold the quoted words (GitHub's file view answered with its own outage page at the time,
so each link is the same file at the same commit served raw);
and the four probe steps in section `Status` against real pnpm,
offline.
What was not:
a network-free reproduction of the crossing itself,
and a night that ran the built hold against the real registry.

Added by the coordinating session at 2026-12-05T03:22:43-05:00,
unapproved and non-final:
the forced install and its second arm,
as the section "The forced install measured at 2026-12-05T03:14:06-05:00" says.
What was not verified:
the point meshes under any arm,
and the report opened by a person in a desktop browser.

The owner's answer,
recorded at 2026-12-05T03:34:41-05:00.
Asked what happens with the standing hold now that forcing is shown not to work,
with four ways put to them (the notice names a hold once and again when it changes;
leave it as it is;
move both families to deck.gl's 10 alpha;
pin the engine at 9.4.2 by hand),
the owner chose "Leave it as it is".
So the hold stands as built:
each night the update tries luma.gl 10,
puts `@luma.gl/engine` back to 9.4.2,
lands the rest and says so in that night's notice,
until a stable deck.gl accepts luma.gl 10.
Nothing of the trial lands,
and its branch stays as the record of the run.
