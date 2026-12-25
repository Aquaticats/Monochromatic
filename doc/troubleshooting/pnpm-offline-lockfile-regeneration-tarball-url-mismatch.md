# PNPM 12.26.0 `install --lockfile-only --offline` refuses an entry whose version the local metadata mirror has not fetched: `ERR_PNPM_TARBALL_URL_MISMATCH` while no URL differs

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
This record keeps the names of its time.

This page is unapproved and non-final,
and was written by an agent on 2026-12-06.
What was done and checked is in "Verification":
the refusal was reproduced from a copy of this machine's cache,
and the source path that produces it was read at the release the toolchain lock names.
What is open:
no tree of the failing merge owner survives,
so the incident's tree is reconstructed from the three lock entries it named
and from the daily update that wrote them,
never from that tree itself.

## Symptom

A session that regenerates `pnpm-lock.yaml` in a throwaway merged tree with the offline form of the repository's own
lockfile command gets exit 1 and this:

```text
✗ Lockfile failed supply-chain policy check (959/959 entries in 3s)
Error: ERR_PNPM_TARBALL_URL_MISMATCH

  × installing dependencies
  ╰─▶ 3 lockfile entries failed verification:
        @valibot/to-json-schema@1.8.1 could not be verified against the registry's published metadata
        typebox@1.4.8 could not be verified against the registry's published metadata
        valibot@1.6.0 could not be verified against the registry's published metadata
  help: The lockfile contains entries that pnpm cannot verify, whatever the configured policies. This can mean
  the lockfile is stale, or that it was tampered with — inspect recent changes to pnpm-lock.yaml before trusting
  it. If the changes look expected, run "pnpm clean --lockfile" and then "pnpm install" to rebuild from a fresh
  resolution.
```

The surface pattern is `install` with `--lockfile-only` together with `--offline`,
in a tree whose lockfile is complete and whose manifests the lock already satisfies.
Nothing needs resolving there,
so the install goes straight to the lockfile-verification gate and fails inside it.
As that session reported it,
the same command without `--offline` exits 0 and writes no byte of the lock,
and `install --frozen-lockfile` exits 0 as well.

What makes the refusal hard to place is that the same offline command passed on the same machine,
in another merge owner's tree,
about forty minutes earlier,
and `main`'s own unchanged lock passed it too,
so the failure reads as intermittent.

On 2026-12-06 the three entries named were exactly the three the repository's daily lock update had replaced
a few hours before,
at 01:36:06 that morning:
`valibot` 1.5.0 to 1.6.0,
`@valibot/to-json-schema` 1.8.0 to 1.8.1,
and `typebox` 1.4.7 to 1.4.8.
"Root cause" carries that match through to the code,
and "Verification" reproduces it entry for entry.

### Two shapes of one code, and which shape this is

`ERR_PNPM_TARBALL_URL_MISMATCH` covers two different states,
and only the reason line tells them apart.
The line quoted in section `Two shapes of one code, and which shape this is`,
"could not be verified against the registry's published metadata",
is the shape where the metadata that was read lists no row for the version at all,
or lists it without a tarball URL.
The other shape prints both URLs,
and looks like this:

```text
        valibot@1.6.0 has a tarball URL (https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz) that does not match the registry's published metadata (https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz)
```

No URL differed in the incident:
the three recorded URLs equal the ones the registry publishes and the ones the mirror holds,
to the byte,
and so do the three integrities.
Both shapes are measured in "Verification".

## Root cause

The chain is short:
the gate asks the registry's metadata to vouch for each recorded tarball URL,
the offline form of that ask is answered from a mirror file,
and a version the mirror file does not hold is reported as a mismatch of the URL.

### Step 1: the gate binds every recorded URL to the registry's record, on every install

The binding runs on every install,
whichever lockfile policy is in force,
and is not narrowed by the age or trust policy settings
([`run_registry_artifact_check`][gate]):

```rust
// pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/registry_artifact.rs:35-41
    /// Fail-closed: the entry passes only when the registry metadata
    /// affirmatively lists this version with a matching tarball URL. If the
    /// metadata can't be fetched, doesn't list the version, or omits
    /// `dist.tarball`, the entry can't be confirmed and is rejected;
    /// otherwise a tampered lockfile could smuggle a malicious URL past the
    /// check by pointing it at a `name@version` the registry can't vouch for.
    pub(super) async fn run_registry_artifact_check(
```

The error code is one variant of the gate's report ([`VerifyError::TarballUrlMismatch`][variant]):

```rust
// pnpm/crates/lockfile-verification/src/errors.rs:115-120
    #[display("{count} lockfile entries failed verification:\n{breakdown}")]
    #[diagnostic(code(ERR_PNPM_TARBALL_URL_MISMATCH), help("{STRUCTURAL_HINT}"))]
    TarballUrlMismatch {
        #[error(not(source))]
        count: usize,
        breakdown: String,
    },
```

### Step 2: `--offline` answers from the mirror file verbatim, without asking the registry

The metadata lookup has exactly one offline branch,
and it returns whatever the mirror file holds ([`fetch_document_cached`][offlinebranch]):

```rust
// pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs:250-258
    if opts.offline {
        if let Some(meta) = load_meta_async(mirror_path.as_deref()).await {
            return Ok(FetchedDocument { meta, requested: None });
        }
        let hint = legacy_mirror_for(pkg_name, opts).await.map(|path| legacy_mirror_hint(&path));
        return Err(FetchMetadataError::NoOfflineMeta {
            pkg_name: pkg_name.to_string(),
            pkg_mirror: mirror_path.unwrap_or_default(),
            hint,
        });
    }
```

There is no version check and no freshness check on that path:
a mirror file written before a version was published is served as it stands.
The online form of the same call revalidates the mirror first,
and when the answer still lists no locked version,
it makes one further request that bypasses the cache,
which is the one thing the offline flag forbids ([`published_artifact`][artifact]):

```rust
// pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/registry_artifact.rs:239-258
        let fetch_error = |message| ResolutionVerification::FetchFailed { message };
        let mut meta = self.fetch_abbreviated_meta(registry, name).await.map_err(fetch_error)?;
        if !self.metadata.offline
            && !meta.version_artifacts
                .as_ref()
                .is_some_and(|artifacts| artifacts.contains_key(version))
        {
            meta = self
                .abbreviated_meta_lookup(registry, name, MetadataCacheMode::Revalidate)
                .await
                .map_err(fetch_error)?;
        }
```

That revalidation is the fix upstream merged for a cache that predates a locked version,
and its summary states the limit this incident met:
"Online frozen-lockfile installs refresh registry metadata once when cached metadata omits the locked version;
offline installs do not refresh" ([#18309][pr18309]).
The same fix says the refreshed listing is written before "a subsequent offline install reads the mirror",
which is why the offline command passes once anything online has fetched the version.

### Step 3: a version missing from that projection is reported as a URL mismatch

The projection of the mirror carries,
per version,
the tarball URL and the integrity.
A version it does not hold is `None`,
and `None` reaches the violation builder ([`missing_artifact_violation`][missing]):

```rust
// pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/artifact_binding.rs:22-38
pub(super) fn missing_artifact_violation(
    resolution: &LockfileResolution,
    lockfile_tarball: Option<&str>,
) -> Option<ResolutionVerification> {
    if lockfile_tarball.is_none() && lockfile_revision(resolution).is_none() {
        return None;
    }
    Some(ResolutionVerification::Err {
        code: if lockfile_tarball.is_some() {
            TARBALL_URL_MISMATCH_VIOLATION_CODE
        } else {
            TARBALL_REVISION_MISMATCH_VIOLATION_CODE
        },
        reason: "could not be verified against the registry's published metadata".to_string(),
    })
}
```

A lock entry that records a URL but whose version the metadata lacks therefore reports a URL mismatch
whose reason names no URL,
which is the line the incident printed.
The comparison itself is between the lockfile's URL and the metadata's URL,
after normalizing the scheme,
a default port and the `%2f` scope separator
([`canonical_tarball_url`][canonical]),
and it never ran in the incident,
because the metadata side of the comparison was absent.

### Step 4: the three entries the incident named are the three the daily update had just written

The repository's daily update,
commit `61996acb45` at 2026-12-06T01:36:06-05:00,
replaced exactly three package entries in `pnpm-lock.yaml`:

```text
-  '@valibot/to-json-schema@1.8.0':
+  '@valibot/to-json-schema@1.8.1':
-  typebox@1.4.7:
+  typebox@1.4.8:
-  valibot@1.5.0:
+  valibot@1.6.0:
```

Three entries refused,
three entries bumped,
about nine hours apart.
The dependency group runs the update in this checkout itself
(`package/deps-update/cli/src/update.ts`,
which the group calls as `mise run deps:update`),
so the process that writes the lock is also the one that fills the mirror,
and the namespace it fills is not the namespace the offline read reads;
the section "Which namespace the night writes,
and which the offline read uses" measures that,
and it replaces this page's earlier reading that the update resolves its lock somewhere other than in a session's tree.
A version the night wrote need not have been fetched into the two namespaces the offline read uses,
and this machine's mirror is written only by a fetch of its own:
a `304 Not Modified` revalidates a mirror by touching the file's time and rewrites nothing
([`renew_mirror_freshness`][renew]).
Recorded 2026-12-06T12:37:32-05:00.

The mirror files for the three packages carry times from that morning,
10:49:43 for `valibot` and `@valibot/to-json-schema`,
11:05:08 for `typebox`,
hours after the bump.
Those times are the only trace the machine keeps of the fetch that cured it,
and a `304` can move a mirror file's time without changing its contents,
so they are corroboration and not the proof.
The proof is the three-entry match together with the reproduction in "Verification",
which turns the offline verification red for exactly these three entries from a mirror that lacks exactly these
three versions,
and green from a mirror that holds them.

### Step 5: nothing in the lock, the metadata or the registry differs

Read at this machine now,
the lock,
pnpm's mirror and the registry agree on all three entries:

- `valibot@1.6.0` records `https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz` with integrity
  `sha512-r8Cpu38zehdfONp8KbtWDDAFR3S3sklmSm0hAn61yC5WUKJvMr4LTds+c3kQqkjw4bKliHlo29doqZk0mbiTXQ==`
  in `pnpm-lock.yaml:13295`;
  the mirror holds the same pair,
  and `https://registry.npmjs.org/valibot/1.6.0` publishes the same pair.
- `@valibot/to-json-schema@1.8.1` records
  `https://registry.npmjs.org/@valibot/to-json-schema/-/to-json-schema-1.8.1.tgz` with integrity
  `sha512-7/3ZZ22mE29z7Y+TPg0xW5/KhvZtTEhgRDBwA4PfxUKRaJBXH+01UO5yJci7YdSlN4Pkej4sehQPaZgEnoDq+A==`
  in `pnpm-lock.yaml:11494`,
  and the mirror and the registry agree.
- `typebox@1.4.8` records `https://registry.npmjs.org/typebox/-/typebox-1.4.8.tgz` with integrity
  `sha512-f+JRzrqPeTFAPWt7V8GA5T42MZHOIpjLVAqZYo/wQ4Wze/hjd3xz4Vul2ps53Bky1Ko+fees1Pe7CWH121Rhaw==`
  in `pnpm-lock.yaml:13184`,
  and the mirror and the registry agree.
  The older `typebox@1.3.27` entry at `pnpm-lock.yaml:13181` was never involved.

So the lock records what the registry publishes,
and the metadata the offline run read held neither a different URL nor a different integrity:
it held no row for those versions.
That is why the incident is not tampering,
not a republish and not a lockfile mistake,
and why the gate is right to refuse a lock it cannot vouch for.

### Step 6: why the same tree passes online, and why a repeat can pass offline

Online,
the locked version is absent from the fast lookup,
the revalidation of Step 2 runs,
the registry's answer lists the version with the recorded URL,
and the install proceeds and writes the refreshed listing back into the mirror.
Measured online,
in a tree whose mirror lacked all three versions:
10.1 s,
against 4.3 s for the same offline command once the listings were there,
the difference being the three fetches.

An offline repeat can still pass in the same tree,
which hides the cause from whoever tries it a second time.
The gate records a passing verdict in `<cache_dir>/lockfile-verified.jsonl`,
indexed by content hash so that "the same lockfile across paths" is recognised ([`cache.rs`][cache]),
and a hit lets the caller skip the verifier fan-out entirely.
Measured in a tree whose verdict had been cleared,
the lockfile content that failed took 2.7 s to 4.3 s to verify and passed,
and the same command took 0.7 s and printed no entry count when a verdict for that content hash was on file.
A merge owner whose tree carries the same merged lockfile as an earlier tree therefore sees a pass,
and one whose tree carries a new lock content sees the gate run.

### Which of the four holds the defect, and what this repository should change

None of the four does.
The lock records what the registry publishes;
no registry republished anything,
since the URLs and integrities match to the byte;
pnpm's offline branch and its fail-closed gate behave as their source and documentation say they do;
and the cache is merely older than the lock,
which is a state the consumer refreshes by fetching once.
So no lock entry and no setting of this repository is wrong,
and the rule this repository writes for regenerating a lock already asks for the online command,
`mise exec -- pnpm install --lockfile-only`
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).
What was missing was a record of this state and of the error it raises,
which is this page,
and one line in the older offline record that now points here.

### An earlier reading this record rejects

The first reading of the incident was that the lockfile and the metadata held different tarball URLs
for the three packages,
for instance because a registry had republished them under a new URL.
The measurement in Step 5 disproves it:
all three URLs and all three integrities are equal in the lock,
in the mirror and at the registry.
The code's own name for the refusal invites that reading,
and so does the hint it prints,
which tells the reader to inspect `pnpm-lock.yaml` for staleness or tampering.

The second rejected reading was that the mirror file was missing.
That state produces a different error,
`ERR_PNPM_META_FETCH_FAIL` wrapping `ERR_PNPM_NO_OFFLINE_META`,
measured in "Verification".

## Which namespace the night writes, and which the offline read uses

Recorded 2026-12-06T12:37:32-05:00.
Measured in a fixture of its own (its own `HOME`,
`XDG_CACHE_HOME`,
`XDG_RUNTIME_DIR` and store,
pnpm `12.26.0` from the toolchain lock,
every call through `mise exec --`),
whose settings are this repository's (`trustPolicy: no-downgrade`,
`minimumReleaseAge: 1440`,
`minimumReleaseAgeIgnoreMissingTime: false`,
`lockfileIncludeTarballUrl: true`) and whose three entries the daily update's own commands moved.
The arms and their logs are the round's report;
this section keeps the answer and the matrix.

### What the night writes, and what the offline read reads

- A resolution under `trustPolicy: no-downgrade` asks for the full packument and stores it filtered:
  `full_metadata_policy` answers true for `TrustPolicy::NoDowngrade`
  (`pnpm/crates/config/src/lib.rs:507-517`),
  the resolver asks for the full document filtered (`pnpm/crates/cli/src/config_deps/network.rs:64-74`),
  and `mirror_path_for` places it in `v12/metadata-full-filtered`
  (`pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs:377-384`;
  the three names are `pnpm/crates/resolving-npm-resolver/src/mirror.rs:149-161`).
- The offline read asks in two other shapes:
  the tarball-URL binding reads the abbreviated document and the trust check reads the unfiltered full one,
  both with `filter_metadata: false`
  (`pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/metadata_fetch.rs:405-428`),
  which are `v12/metadata` and `v12/metadata-full`.
- The verifier prefers the document the resolver already pulled in the same process
  (`metadata_fetch.rs:179-188`),
  so an entry that process has just resolved is answered from memory and no file is written into either namespace the
  offline read uses.
- Measured:
  from a cold cache,
  `pnpm update --recursive --no-save` alone wrote `v12/metadata-full-filtered` for all three
  entries and created no file in the two other namespaces;
  and the two installs the tail runs after it answered `Already up to date` at once and wrote no namespace at all.

So a night that moves entries writes the filtered namespace and leaves both namespaces the offline read uses behind the
lock it just wrote,
which is the next night's incident for every merge owner.

### The matrix the arms measured

- `v12/metadata` carries the tarball-URL binding.
  With a moved version missing from it and `v12/metadata-full` current,
  the offline regeneration printed `ERR_PNPM_TARBALL_URL_MISMATCH` and
  `could not be verified against the registry's published metadata` for the moved entries:
  the incident's own diagnostic,
  reproduced from the incident's own state.
- `v12/metadata-full` carries the trust check.
  With a moved version missing from it the same command printed `ERR_PNPM_TRUST_DOWNGRADE` and
  `missing version object for version ...`;
  with the file absent it printed `ERR_PNPM_META_FETCH_FAIL` wrapping
  `ERR_PNPM_NO_OFFLINE_META` and named the `v12/metadata-full` path.
- `v12/metadata-full-filtered` carries nothing the offline read reads:
  with its files removed and the two other namespaces current,
  the offline regeneration passed.
- An online `pnpm install --lockfile-only` with no verdict for the lock content wrote both namespaces the offline read
  uses,
  and the offline form then passed;
  the same command with a recorded verdict for that content took 14 ms and wrote nothing.

### What the daily update now does about it

The dependency group's own last step,
hard like the tail before it,
runs the repository's own lockfile command twice and lands the night only when the second passes:

- `mise exec -- pnpm install --lockfile-only --config.optimisticRepeatInstall=false --config.referenceTime=<the start of this step>`
  writes both namespaces the offline read uses.
  `optimisticRepeatInstall=false` takes it past the repeat-install shortcut,
  which returns before the verifier runs
  (`pnpm/crates/package-manager/src/install/run/fast_path.rs:62-100`);
  the fixed reference time makes its verification a cache entry of its own,
  since no record written before it holds one,
  so the gate fetches instead of answering from a verdict the tail's two installs recorded
  (`pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier.rs:438-497`).
- `mise exec -- pnpm install --lockfile-only --offline --config.optimisticRepeatInstall=false --reporter=ndjson --config.referenceTime=<one second before it>`
  is the proof:
  the command a merge owner runs in a tree whose lock is current and which has no `node_modules`.
  Its instant is one second before the writer's,
  because a record checked no later than the reader's answers for it and one checked later does not
  (`past_check_time_is_not_later`,
  `pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/policy_snapshot.rs:140-171`),
  so the writer's own record cannot answer for the proof.

Measured on the incident's state,
a moved version missing from `v12/metadata` with `v12/metadata-full` current and no verdict for the lock content:

- the merge owner's command refused over 3 of 3 entries,
  the three moved ones,
  before the writer ran;
- after the writer ran,
  the proof printed `"status":"done","entries":3,"checked":3` and passed,
  and the namespaces it read held all three moved versions;
- in a fresh tree with no `node_modules` and no verdict,
  the merge owner's own command then ran the gate over 3 of 3 entries and passed;
- and the same command in that tree with the verdict present printed `"status":"cached"` and passed,
  which is why the group's proof carries a reference time of its own instead of resting on one.

Its cost and its limits:

- the writer revalidates the registry's metadata for every locked entry once per night,
  which this page measures at 10.1 s
  for 959 entries,
  so the group's tail now needs the registry reachable at that point,
  and an outage there fails the tail
  and lands nothing;
- a night that writes the same lockfile content as a night already verified is answered by that night's verdict,
  and the proof then passes without running the gate,
  which is sound for unchanged content but is not evidence that the mirror is still in place;
- the proof's verdict is trusted by a merge owner's later run,
  so their regeneration answers from it,
  which is the pass they want;
- the two mirror commands evaluate pnpm's release age as of the start of their own step
  (`atStepStart` in `package/monorepo-task/core-exec/src/daily-update-plan-shapes.ts`),
  which is after every command that resolves a version.
  Until 2026-12-25 it was the instant the plan was built,
  and the night of that day lost its dependency group to it:
  the plan was built at 06:36:50Z,
  the update resolved at about 07:05Z and took `fast-xml-builder@1.3.4`,
  published at 2026-12-24T06:51:17Z and so a day old by then,
  and the writer refused it as of 06:36:51Z with `ERR_PNPM_MINIMUM_RELEASE_AGE_VIOLATION`
  ([issue 7308](https://github.com/Aquaticats/Monochromatic/issues/7308)).

## Verification

### Version under test and its source

- pnpm `12.26.0`,
  the version `toolchain.lock.json` pins,
  installed at `~/.local/share/monochromatic-dev/toolchain/bin/pnpm`,
  sha256 `95bf6454f13c4189fcfa4a6f58ec05a39cd916f909874d0669e34dca4f863044`.
- The lock's archive for `linux-x64` is
  `https://github.com/pnpm/pnpm/releases/download/v12.26.0/pnpm-linux-x64.tar.gz`,
  sha256 `1b27412c9d86763b5722a6e563c34f894e9ddcfa8f613d8778a476633b4e4402`.
- The source read is tag `v12.26.0`,
  commit `efe9d4f9042f73c46217a1810ea246d625d670c1`,
  cloned with `gh repo clone pnpm/pnpm <clone> -- --depth 1 --branch v12.26.0`.
  Every citation names that commit in its link,
  and each link was opened in `agent-browser` and compared line for line with the same lines of that clone
  before this page was written.
- The repository under test is this one at `49f4640aa5` (2026-12-06T11:07:44-05:00),
  in a throwaway clone of this worktree,
  never in the main checkout.
  The green arm and the three-entry red arm were run again after merging `origin/main` at `3e4c7ea8cf`,
  with the same results.

### The harness

The state under test is pnpm's metadata mirror,
so the harness copies this machine's cache and edits the copy.
The machine's own cache is read and never deleted,
and no command in section `The harness` changes this repository.

```sh
# <cache>: a copy of this machine's pnpm cache, so the real one stays as it is
cp --recursive ~/.cache/pnpm <cache>

# <clone>: a throwaway clone of this repository
git clone <this repository> <clone>
cd <clone>

# the clean arm: the machine's own cache, the lock as committed
pnpm install --lockfile-only --offline
```

Two things about that clean arm are worth knowing before trusting a green:

- The gate may answer from `<cache>/lockfile-verified.jsonl` instead of running,
  when a verdict for the same lockfile content is already on file.
  To see the gate run,
  clear that file in the copy,
  or make the tree's policy differ from the recorded one,
  for instance by adding one `minimumReleaseAgeExclude` pattern that matches no package.
- `XDG_CACHE_HOME` selects the cache,
  so `<XDG_CACHE_HOME>/pnpm` is the directory to copy and to point at.

The failing arm removes the pinned versions from the copy's three mirror namespaces,
which is the state the incident met.
A mirror file is one `pnpm-meta-v1` line naming two record lengths,
then the headers record,
then an index whose `versions` rows name byte spans into the fragments that follow;
the older filtered namespace keeps the same information as two JSON lines.
Dropping a version means dropping its index row,
re-laying the remaining spans,
and rewriting the two lengths.
A mirror written before a version existed also cannot carry the validator of the body that lists it,
so the `etag` and `fullEtag` fields get a stand-in,
which is a value of this harness and not a captured one.

```python
# trim one version out of a pnpm-meta-v1 mirror file
import json, pathlib
MAGIC = 'pnpm-meta-v1'

def trim(path, version):
    raw = pathlib.Path(path).read_bytes()
    magic, _, rest = raw.partition(b'\n')
    _, headers_len, index_len = magic.decode().split(' ')
    headers_len, index_len = int(headers_len), int(index_len)
    headers = json.loads(rest[:headers_len])
    index = json.loads(rest[headers_len:headers_len + index_len])
    fragments = rest[headers_len + index_len:]
    kept = [(n, fragments[o:o + l]) for n, o, l in index['versions'] if n != version]
    headers['etag'] = 'W/"pre-bump-stand-in"'
    index['versions'], blob, offset = [], b'', 0
    for name, fragment in kept:
        index['versions'].append([name, offset, len(fragment)])
        blob += fragment
        offset += len(fragment)
    head = json.dumps(headers, separators=(',', ':')).encode()
    body = json.dumps(index, separators=(',', ':')).encode()
    pathlib.Path(path).write_bytes(f'{MAGIC} {len(head)} {len(body)}\n'.encode() + head + body + blob)
```

### Catalog: states that pass

- The machine's own cache and the lock as committed:
  exit 0.
  The gate genuinely ran in a copy of that cache whose verdict file had been cleared,
  over 959 entries,
  in 4.3 s.
- The copy after one online install rewrote the three listings,
  then the offline command with the verdict file cleared:
  exit 0 over 959 entries in 4.3 s.
- The copy after `--prefer-offline` fetched the three listings,
  then the offline command:
  exit 0.

### Catalog: the version-absent failure

Three versions removed from all three mirror namespaces of the copy,
`valibot` 1.6.0,
`@valibot/to-json-schema` 1.8.1 and `typebox` 1.4.8,
the verdict file cleared,
and the offline command:

```text
✗ Lockfile failed supply-chain policy check (959/959 entries in 3s)
Error: ERR_PNPM_TARBALL_URL_MISMATCH

  × installing dependencies
  ╰─▶ 3 lockfile entries failed verification:
        @valibot/to-json-schema@1.8.1 could not be verified against the registry's published metadata
        typebox@1.4.8 could not be verified against the registry's published metadata
        valibot@1.6.0 could not be verified against the registry's published metadata
```

Exit 1.
Three entries,
the incident's three,
in the same code and with the same reason line.

### Catalog: the URL-differs failure

The same copy with `valibot@1.6.0` present but its `dist.tarball` retargeted to
`https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz?stand-in=retargeted`,
the verdict file cleared,
and the offline command:

```text
✗ Lockfile failed supply-chain policy check (959/959 entries in 3s)
Error: ERR_PNPM_TARBALL_URL_MISMATCH

  × installing dependencies
  ╰─▶ 1 lockfile entries failed verification:
        valibot@1.6.0 has a tarball URL (https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz) that does not match the registry's published metadata (https://registry.npmjs.org/valibot/-/valibot-1.6.0.tgz)
```

Exit 1.
Worth knowing for whoever reads a log:
the two URLs print identically when the difference is in the query string,
because the display form strips queries,
so this line can read as a mismatch with itself.

### Catalog: the mirror-file-absent failure

The same copy with `valibot`'s mirror file removed,
the verdict file cleared,
and the offline command:

```text
✗ Lockfile failed supply-chain policy check (888/959 entries in 5.1s)
Error: ERR_PNPM_META_FETCH_FAIL

  × installing dependencies
  ╰─▶ ERR_PNPM_NO_OFFLINE_META: Failed to resolve valibot in package mirror <XDG_CACHE_HOME>/pnpm/v12/metadata/https%3A+registry.npmjs.org/valibot.jsonl
```

Exit 1.
This is the error the sibling record of this repository already documents,
`doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md`,
and it is a different state:
no listing at all,
rather than a listing that predates a version.
The distinction matters because the two states need different cures,
and the second one fails as soon as the package is asked for,
before the entry count is printed.

## Verified workarounds

### Regenerate the lock with the network

The workaround merge owners already use,
and the form the repository's own rule asks for:

```sh
cd -- <throwaway merged tree>
mise exec -- pnpm install --lockfile-only
```

Tradeoffs:
the step needs the registry,
so a proxy or registry outage blocks the merge;
it writes fresh listings into the shared mirror,
which is the cure and also a side effect other sessions inherit;
and it spends one revalidation per package whose locked version the cache lacks.
The merge owner's report has it that a second run wrote no byte of the lock,
and that `install --frozen-lockfile` then exited 0;
this round's online run left `pnpm-lock.yaml` unchanged in one pass.

### Fetch only what is missing with `--prefer-offline`

```sh
cd -- <throwaway merged tree>
mise exec -- pnpm install --lockfile-only --prefer-offline
```

Tradeoffs:
this is not an offline mode,
and it must not be sold as one,
because it uses cached listings and network-fetches what the cache cannot answer,
so it fails where `--offline` would fail when the network is unavailable too;
and it bypasses staleness checks for what it does serve,
so a merge step running it trusts cached data that `--offline` would also have trusted.
Measured here:
with all three versions removed from the copy's mirror and the verdict file cleared,
exit 0 in 4.2 s,
and the copy's listings were rewritten with the registry's current validators.

### Force the gate when reproducing

Clear `<cache>/lockfile-verified.jsonl` in the copy,
or add one `minimumReleaseAgeExclude` pattern that matches no package,
to the throwaway tree's `pnpm-workspace.yaml`.

Tradeoffs:
it edits throwaway state,
so it must not be committed;
and it hides nothing when the failure is real,
which is exactly why the incident's first attempt in a fresh merge tree failed
and a later repeat in a warm one may not.

## What does not work

- Explaining the incident by comparing tarball URLs.
  All three URLs and all three integrities are equal in the lock,
  in the mirror and at the registry,
  and the refusal's reason line names no URL at all.
- Keeping `--offline` and hoping a setting repairs it.
  No setting in pnpm makes the offline branch consult the registry:
  the branch is an `if opts.offline` around a disk read,
  and the one revalidation that would help is guarded by `!self.metadata.offline`.
  Settings can invalidate the recorded verdict and make the gate run again,
  which reproduces the refusal rather than curing it.
- A missing mirror file,
  as the cause.
  That state is `ERR_PNPM_META_FETCH_FAIL` with `ERR_PNPM_NO_OFFLINE_META`,
  measured in section `What does not work`,
  and the incident's entries were reported by the gate,
  not by the fetch.
- Pruning the cache as a cure.
  pnpm's own documentation says the opposite
  (`pnpm/docs/cli/cache-prune.md:51` at commit `efe9d4f9`,
  [read here][prune]):
  after a prune,
  "Projects that use that pnpm refetch registry metadata after a prune,
  and their offline installs fail until they do".
- Trusting a single offline run as a control.
  A verdict keyed by lockfile content can answer for a tree that never verified,
  so a green on the second try says nothing about the first.
- Reading the default reporter's footer as proof that the gate ran.
  It prints `✓ Lockfile passes supply-chain policies` for a run that verified and for one a verdict answered
  (`pnpm/crates/default-reporter/src/state/notices.rs:148-162` sends both to the same footer line,
  and `state/checks.rs:217-221` prints it).
  Only `--reporter=ndjson` says which,
  in the `pnpm:lockfile-verification` event:
  `"status":"cached"` with the record's `verifiedAt`,
  or `"status":"done"` with `entries` and `checked`,
  and the cache's   own short-circuit carries no count at all
  (`pnpm/crates/reporter/src/lib.rs:484-500`).
  Recorded 2026-12-06T12:37:32-05:00.

## Upstream filing decision

Nothing is filed,
and the draft in section `Upstream filing decision` is kept only as an audit record.
Filing is the owner's decision,
and this page recommends nothing,
because constraints 1,
2,
5 and 6 fail.

### Existing reports, searches run on 2026-12-06

- `gh search issues --repo pnpm/pnpm 'TARBALL_URL_MISMATCH'`:
  one closed issue,
  #13364.
- `gh search issues --repo pnpm/pnpm 'tarball URL mismatch'`:
  five closed issues,
  #16866,
  #13558,
  #12489,
  #13364,
  #12139.
- `gh search issues --repo pnpm/pnpm 'offline metadata'`:
  two closed issues,
  #17888 and #5315.
- Read in full:
  #12489,
  #17888 and the merged pull request #18309.
- #12489 is the closest in symptom,
  and it is the reason the reason line exists as it does:
  a fetch failure used to be reported as a URL mismatch,
  and after that fix a transport failure reaches the caller as `ERR_PNPM_META_FETCH_FAIL`,
  while a version absent from readable metadata keeps the mismatch code.
- #17888 reports `--offline` failing with `ERR_PNPM_NO_OFFLINE_META` for `deploy` in two layout modes,
  closed after #18309.
- #18309 is the fix that revalidates online when a cached listing omits a locked version,
  and it states the limit this incident met:
  offline installs do not refresh.
- No open issue reports "offline lockfile-only regeneration refuses a lock entry whose version the local mirror has
  not fetched",
  and none of the searches above is that report.

### Work in progress on the code path, checked 2026-12-06

- `gh search prs --repo pnpm/pnpm 'create_npm_resolution_verifier'`:
  nine merged pull requests,
  none open.
- `gh api 'repos/pnpm/pnpm/commits?path=pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier'`:
  the newest commit on that directory is `59b6e22668` of 2026-11-21T22:17:53Z,
  two weeks before this reading,
  so no maintainer is working there now.

### Intake and trust checks, checked 2026-12-06

- pnpm's tracker uses issue forms:
  `.github/ISSUE_TEMPLATE/bug-report.yaml`,
  `regression-report.yaml` and a `config.yml`.
- `CONTRIBUTING.md` and the templates were read for a ban on external or AI-assisted reports;
  none was found.
- No trust or blocklist system was found in the repository files read (`.github/`,
  `CONTRIBUTING.md`).
  A filer must check the live repository again on the day of posting,
  because such systems can be added at any time.

### The six constraints, walked

#### 1. Is it really upstream's fault?

No.
The behaviour is documented and deliberate:
the offline branch never reaches the network,
and the fail-closed gate refuses what it cannot vouch for.
The state that surprises a merge owner is a cache older than a lock,
which is the consumer's to refresh.

#### 2. Can upstream fix it?

Not without contradicting `--offline`.
The one change that would help,
revalidating when the locked version is absent in the metadata,
is exactly what the offline flag forbids,
and upstream already applies it online only.

#### 3. Are they supporting this use case?

Yes,
with the same answer.
The documentation for `--offline` says pnpm uses only what is already available
and fails when a package is not found locally
(`pnpm/docs/cli/install.md:95-101` at commit `efe9d4f9`,
[read here][install]),
and #18309's summary states that offline installs do not refresh.

#### 4. Would the repository welcome the report?

Not measured as lacking:
no ban was found,
and no policy was read that forbids AI-assisted filings.
This is a soft pass,
not a reason to file.

#### 5. Will they likely fix it?

Unlikely,
because the behaviour is the feature.
The newer commits on the path,
#18309 and #18311,
strengthen the online refresh and keep the offline branch as it is.

#### 6. Has a minimal fix compatible with their architecture been prototyped?

No,
and it should not be:
a fix would have to change what `--offline` means.

With constraints 1,
2,
5 and 6 failing,
the decision is:
do not file,
do not comment on #12489 or #18309,
because neither thread lacks this page's facts,
and keep the draft in section `6. Has a minimal fix compatible with their architecture been prototyped?` for a future session.

The risk to any poster is the ordinary one for a public tracker:
a low-effort or duplicate report invites a maintainer's rebuke,
and some projects keep lists that follow a person across repositories.
This page does not ask anyone to take that risk.

### Draft, do not file as-is

~~~md
# `--offline` reports `ERR_PNPM_TARBALL_URL_MISMATCH` for a lock entry whose version the metadata mirror has not fetched

### pnpm version

12.26.0, native linux-x64, sha256 of the binary below.

### Which area(s) of pnpm are affected?

Lockfile verification, metadata mirror.

### Reproduction steps

1. Warm a pnpm cache by installing a lockfile that pins `valibot@1.5.0`,
   `@valibot/to-json-schema@1.8.0` and `typebox@1.4.7`,
   so the mirror holds listings that predate 1.6.0, 1.8.1 and 1.4.8.
2. Change the manifests so the lock pins `valibot@1.6.0`,
   `@valibot/to-json-schema@1.8.1` and `typebox@1.4.8`,
   as a daily dependency update does,
   and regenerate the lock online in another tree.
3. Run `pnpm install --lockfile-only --offline` in a tree whose `lockfile-verified.jsonl`
   holds no verdict for this lock content.

### Describe the bug

The install fails with

```text
Error: ERR_PNPM_TARBALL_URL_MISMATCH
  ╰─▶ 3 lockfile entries failed verification:
        valibot@1.6.0 could not be verified against the registry's published metadata
```

The three tarball URLs and integrities match the registry exactly;
the mirror has no row for the versions.
`pnpm install --lockfile-only` without `--offline` passes and rewrites the listings.

### Expected behaviour

Either the diagnostic should say the version is absent from the local mirror,
with the mirror path, as `ERR_PNPM_NO_OFFLINE_META` does,
or `--offline` should not claim a URL mismatch it never compared.

### Actual behaviour

A structural "cannot verify" report whose hint points at lockfile tampering,
for a cache that is merely older than the lock.
~~~

This draft is not fileable:
it restates what #18309 already settled,
and constraints 1,
2,
5 and 6 above fail.

[pr18309]: https://github.com/pnpm/pnpm/pull/18309
[install]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/docs/cli/install.md#L95-L101
[prune]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/docs/cli/cache-prune.md#L51
[canonical]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/artifact_binding.rs#L217-L230
[renew]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs#L543-L558
[cache]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/lockfile-verification/src/cache.rs#L1-L11
[gate]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/registry_artifact.rs#L35-L41
[variant]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/lockfile-verification/src/errors.rs#L115-L120
[offlinebranch]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs#L250-L258
[artifact]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/registry_artifact.rs#L239-L258
[missing]: https://github.com/pnpm/pnpm/blob/efe9d4f9042f73c46217a1810ea246d625d670c1/pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/artifact_binding.rs#L22-L38
