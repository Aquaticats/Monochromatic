# nodejs.org and unofficial-builds.nodejs.org publish a `SHASUMS256.txt` each,

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/src/toolchain/update_resolve_tests.rs` is now `package/chromapm/cli/src/toolchain/update_resolve_tests.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/update_rust_node.rs` is now `package/chromapm/cli/src/toolchain/update_rust_node.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/verify_archive.rs` is now `package/chromapm/cli/src/toolchain/verify_archive.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

and the two files list different bytes under one Node.js archive name

## Symptom

Two shapes of the same cause,
both met by the toolchain nightly.

The first is the held `node` row of issue 6919,
which ran from 2026-12-01 to 2026-12-04 and again on 2026-12-05:

```text
SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz
```

That sentence names neither of the two files the lookup reads,
so it does not say which publisher lacked the archive;
issue 6919's first comment established by hand that it was the unofficial one.

The second is quieter and was never reported by a night:
a `linux-x64-musl` row could be written with the digest from one host's file and the URL of the other's,
and a lock row like that can never verify.
The resolver read both files into one map keyed by archive name
(before this record's change,
`package/mpm-shadow/cli/src/toolchain/update_rust_node.rs`,
`resolve_node`,
commit `f262797330`):

```rust
    let mut sums: BTreeMap<String, String> = BTreeMap::new();
    for host in hosts {
        let url: String = format!("{host}/v{version}/SHASUMS256.txt");
        match ctx.http.get(&url, &[], super::http::DEFAULT_MAX_GET_BYTES) {
            Ok(response) if (200..300).contains(&response.status) => {
                sums.extend(parse_shasums(&response.text()))
            }
```

and then built every row's URL from one host and took its digest from that shared map:

```rust
        let Some(digest) = sums.get(&name) else {
```

## Root cause

### Two hosts, one file name, other bytes

`curl -sS https://nodejs.org/dist/v26.14.0/SHASUMS256.txt` on 2026-12-10 lists
`node-v26.14.0-linux-x64-musl.tar.gz` and `node-v26.14.0-linux-x64-musl.tar.xz`,
and no `arm64` musl row at all,
while `curl -sS https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt` lists both musl rows.
The two `x64` musl rows carry other digests:

```text
nodejs.org/dist/v26.14.0/SHASUMS256.txt
aa2362a7060d38d68e42eec92b6044117a447b1435053d0d7a732584520fc75f  node-v26.14.0-linux-x64-musl.tar.gz

unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt
fc9dc1fe503d016738415448e8514d163a2db632ba10a96185bfc618f401520c  node-v26.14.0-linux-x64-musl.tar.gz
```

The official musl offering is not an accident of one release:
of the four releases checked on 2026-12-10,
the official file lists an `x64` musl row for every one
(`v26.13.0`,
`v26.13.1`,
`v26.14.0`
and `v26.15.0`) and an `arm64` row for none of them,
while the unofficial file lists both musl architectures for all four.
The unofficial index (`https://unofficial-builds.nodejs.org/download/release/index.json`)
gives each version one date for all of its files,
so it does not say when within that day a platform's archive appeared.

### The shared map could pair one host's digest with the other host's URL

`resolve_node` reads the official file first and the unofficial one second,
so `sums.extend` let the unofficial rows win every name both files list.
That keeps `linux-x64-musl` right only for as long as the unofficial file lists the name:
on a night when the unofficial file lacks an `x64` musl row and the official one has it,
the row took the official digest and built the unofficial URL,
and `install` then refuses it
(`package/mpm-shadow/cli/src/toolchain/verify_archive.rs`,
`verify_archive`):

```text
SHA-256 mismatch for <file>: the lock expects <digest> for node on linux-x64-musl (<url>), the file is <observed>; do not run it
```

The digest check is what keeps that safe,
and it is why the state cannot be reproduced as a wrong program:
it is a lock row that no download can satisfy.

### The held nights were upstream, not this pairing

For `v26.14.0` only the unofficial file can supply the `arm64` musl row,
and its `arm64` row is the one issue 6919 records as absent on 2026-12-04.
The official file for that release lists no `arm64` musl row on 2026-12-10 either,
and a published checksum file describes a fixed release.
So the held nights were the unofficial builds publishing the `arm64` archive later than the release,
which is their schedule to keep;
today the row is there,
and this repository's lock moved to `26.15.0`,
whose four rows all resolve.

## The publisher assignment (issue 6919)

The owner chose (`2026-12-11T11:27:44-05:00`,
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`):
`linux-x64-musl` resolves from `nodejs.org/dist` alone,
and `linux-arm64-musl` from `unofficial-builds.nodejs.org` alone,
each taking both its URL and its digest from that host's file
(`node_archive_is_unofficial`,
`resolve_node`).
The tradeoff the `Read each row against its own publisher's file` workaround used to state as open
is therefore settled:
a release whose official file carries an `x64` musl build locks the official archive,
and one whose unofficial file lacks the `arm64` musl build holds the tool,
because each platform has exactly one publisher and the other file is never a substitute.

## Verification

- `mpm-shadow` 0.2.7-alpha.43 (this worktree),
  2026-12-10.
- The real files,
  read on 2026-12-10 with
  `for v in 26.13.0 26.13.1 26.14.0 26.15.0; do curl -sS https://nodejs.org/dist/v$v/SHASUMS256.txt | grep musl; curl -sS https://unofficial-builds.nodejs.org/download/release/v$v/SHASUMS256.txt | grep musl; done`
  and by `jq` over `https://unofficial-builds.nodejs.org/download/release/index.json`.
- The pairing defect,
  as a unit control with a table-driven fake network
  (`package/mpm-shadow/cli/src/toolchain/update_resolve_tests.rs`).
  Before the change the resolver answered a `linux-x64-musl` row whose URL was the unofficial archive,
  with the digest `e7a83be2447ecdc18851d000dbc1f95ed69bafdd20d96780bad60822fc06df60`:
  the official file's row for that name.
  The publisher assignment that replaced that answer,
  and the controls measuring it,
  are recorded under the heading `The publisher assignment (issue 6919)` in this record.
- The two refusal shapes,
  each with its own control:
  a file that was read and lacks the archive
  (`a_missing_node_musl_x64_row_in_the_official_file_names_it_and_takes_no_unofficial_row`,
  `a_missing_node_musl_arm64_row_in_the_unofficial_file_names_it`),
  a file that could not be read
  (`a_node_checksum_file_that_could_not_be_read_says_the_archive_is_not_known_to_be_listed`),
  both unreadable
  (`a_node_checksum_file_that_could_not_be_read_names_the_other_one_that_also_failed`).
- The rows this repository's lock holds for `26.15.0` carry the unofficial digests
  (`chromapm.lock.json`,
  `node.artifacts["linux-x64-musl"]`),
  which is the pairing the two files supported before the publisher assignment.
  That row stays installable,
  because its URL and its digest name one archive,
  and the next `update` rewrites it from the official file.

## Verification of the publisher assignment

- `mpm-shadow` 0.2.7-alpha.43 (this worktree),
  2026-12-11.
- The controls ran red before the resolver moved,
  with the three that name the official host as `linux-x64-musl`'s publisher
  failing on the unofficial URL the old lookup answered
  (`node_musl_x64_archive_takes_both_url_and_digest_from_the_official_host`,
  `node_follows_the_latest_stable_release_and_builds_the_four_rows_from_the_version_alone`,
  `a_missing_node_musl_x64_row_in_the_official_file_names_it_and_takes_no_unofficial_row`,
  the last one resolving where it should refuse).
  The same run passed the other six tests,
  whose state the change does not move,
  including `node_musl_arm64_archive_takes_both_url_and_digest_from_the_unofficial_host`,
  which `linux-arm64-musl` already had.
- The ten tests a `node` filter selects all passed after it,
  including `the_lock_row_written_for_the_node_musl_x64_archive_names_the_official_host`
  (`update_tests.rs`),
  which reads the row `update` writes rather than the resolver's answer alone.
- The gate,
  run on 2026-12-11 in this worktree:
  `mise run //package/mpm-shadow/cli:lint`,
  `lint:clippy`,
  `format:rust -- --check`,
  and `test` over the whole crate.

## Verified workarounds

### Read each row against its own publisher's file

`package/mpm-shadow/cli/src/toolchain/update_rust_node.rs` reads each file into a `ChecksumFile`
(NODE_OFFICIAL_HOST,
NODE_UNOFFICIAL_MUSL_HOST,
`ChecksumFile`,
`ChecksumFile::read`,
`resolve_node`),
looks the archive name up in the file of the host that serves the row's platform,
and builds the URL from that same file:

```rust
                url: format!("{}/v{version}/{name}", file.host),
                sha256: digest.clone(),
```

A file that was read and lacks the archive fails the lookup naming the file and the archive,
and a file that could not be read fails it saying whether the archive is listed is unknown,
naming the reason.

### Wait for the unofficial builds to publish the platform

The held shape needs nothing from this repository:
the unofficial builds publish each platform after the release,
and a later release that has the archive resolves the row
(as `26.15.0` did on 2026-12-09).
Pinning `node` to the version whose four rows exist is the other option,
and it has the same tradeoff as any pin:
the row stops floating.

## What does not work

- Assuming the official dist carries no musl builds:
  it lists an `x64` musl tarball for every `v26.13` and `v26.15` release checked on 2026-12-10.
- Assuming the shared map is harmless because the unofficial file is read second:
  it is harmless only while that file lists the name,
  and the night the unofficial file lags is the night the pairing breaks.
- Reading issue 6919's hold as this resolver's fault:
  the `arm64` musl archive had no row in either file on that night,
  and the unofficial file has one on 2026-12-10.
- Reading the issue's sentence as pointing at `nodejs.org`:
  it named no host at all,
  and only the unofficial host could have carried the row.

## Upstream filing decision

Nothing to file,
on 2026-12-10:

1. Is it really upstream's fault?
   Not as a defect:
   the unofficial builds publish platforms on their own schedule,
   and the official dist shipping an extra `x64` musl build is their choice,
   not a bug our lookup needs from them.
2. Can upstream fix it?
   Nothing is broken to fix.
3. Are they supporting this use case?
   Yes:
   both hosts publish the checksum files the resolver reads.
4. Would the repo welcome our contribution?
   Not applicable:
   no code change exists to send.
5. Will they likely fix it?
   Not applicable.
6. Have we prototyped a minimal fix?
   Yes,
   on this side:
   the per-host pairing above,
   with its controls.

The defect this record fixes was in this repository's resolver,
and it is fixed here rather than reported.
