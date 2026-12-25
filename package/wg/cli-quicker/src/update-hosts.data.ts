/**
 Hosts the toolchain's resolvers and installers fetch from,
 as named by the plan and lock (`chromapm.lock.json`),
 the toolchain resolvers,
 and `chromapm`'s network client.

 `update-hosts.unit.test.ts` scans those sources and fails when a host appears there that neither this list nor
 `FETCH_HOSTS_LEFT_IN_THE_TUNNEL` has.
 */
export const PLAN_UPDATE_HOSTS: readonly string[] = [
  'api.adoptium.net',
  'api.anaconda.org',
  'api.github.com',
  'awscli.amazonaws.com',
  'conda.anaconda.org',
  'crates.io',
  'dl.google.com',
  'github.com',
  'go.dev',
  'nodejs.org',
  'proxy.golang.org',
  'pypi.org',
  'registry.npmjs.org',
  'static.rust-lang.org',
  'unofficial-builds.nodejs.org',
  'ziglang.org',
];

/**
 Hosts the plan never names but its downloads reach.

 - GitHub release downloads redirect from `github.com` to `objects.githubusercontent.com`,
 and currently to `release-assets.githubusercontent.com`.
 - `cargo` and `cargo-binstall` read the sparse index from `index.crates.io` and download crates from
 `static.crates.io`.
 */
export const REDIRECT_UPDATE_HOSTS: readonly string[] = [
  'index.crates.io',
  'objects.githubusercontent.com',
  'release-assets.githubusercontent.com',
  'static.crates.io',
];

/**
 Every host whose traffic the wg tools keep outside the tunnel for every program.
 */
export const UPDATE_HOSTS: readonly string[] = [
  ...PLAN_UPDATE_HOSTS,
  ...REDIRECT_UPDATE_HOSTS,
];

/**
 Hosts the toolchain fetches from whose traffic stays in the tunnel,
 because the same host serves much that has nothing to do with this toolchain,
 and `UPDATE_HOSTS` counts for every program, browsers included.

 - `s3.amazonaws.com` is shared storage under which anybody's bucket can be read; the toolchain fetches the AWS session
 manager plugin there. Whether it leaves the tunnel is open: `doc/handover/questions-for-the-owner.md`.

 `update-hosts.unit.test.ts` fails when an entry is no longer named in the toolchain's sources.
 */
export const FETCH_HOSTS_LEFT_IN_THE_TUNNEL: readonly string[] = [
  's3.amazonaws.com',
];

/**
 Hosts that appear in toolchain sources but are not fetched at update time:
 documentation links.
 `update-hosts.unit.test.ts` fails when an entry is no longer named there.
 */
export const NON_FETCH_HOSTS: readonly string[] = [
  'pnpm.io',
];
