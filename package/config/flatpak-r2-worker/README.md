# flatpak-r2-worker

Cloudflare Worker serving the desktop music player's Flatpak update source from
the `music-player-flatpak` R2 bucket,
deployed on `workers.dev` like the LFS Worker.
A domain of our own is not possible there now.

## Routes

- `GET /<path>` and `HEAD /<path>`:
  stream the bucket object under `<path>` (anonymous).
  Paths are the repository's own file names:
  `repo/...` for the OSTree repository,
  `music-player.flatpakrepo` and `music-player.flatpakref` at the root,
  and `repository-index.json`,
  the list of immutable repository files the release step reads to rebuild its
  local copy of the published tree.
  An object that is not there is `404`;
  a path that is empty,
  has an empty segment,
  or walks with `.` or `..` is
  `404` too.
- `PUT /<path>`:
  store the request body under `<path>` (requires the `FLATPAK_WRITE_TOKEN`
  secret,
  sent as the HTTP Basic password with any user name).
  A missing,
  wrong,
  blank or unconfigured secret answers the same `401`;
  the log names the check and never the secret.
  A PUT with no body is `400`.
  This Worker does not delete objects;
  old content-addressed files stay in
  the bucket after the repository tree prunes them.

Any other method on a valid path is `405` with `Allow: GET, HEAD, PUT`.

## Caching and content types

- Files whose path is content-addressed
  (anything under `objects/`,
  `deltas/`,
  `delta-indexes/` or `summaries/`)
  carry `Cache-Control: public, max-age=31536000, immutable`.
- The summary files (`summary`,
  `summary.idx`,
  `summary.sig`,
  `summary.idx.sig`) carry `Cache-Control: no-store`.
  These are the mutable pointers and signatures the client asks for on every
  update.
- Everything else the repository publishes (`config`,
  `refs/...`,
  `music-player.flatpakrepo`,
  `music-player.flatpakref`,
  `repository-index.json`) carries `Cache-Control: no-cache`,
  so a cached copy is revalidated each time.

`music-player.flatpakrepo`,
`music-player.flatpakref`,
`config` and
`.json` files are served as `text/plain; charset=utf-8` or
`application/json`;
every other file is `application/octet-stream`.
No HTTP Range handling is implemented:
the trial on Flatpak 1.14.6 recorded no Range request
(`doc/planning/music-player-desktop-the-flatpak-repository-of-our-own.md`).

## Build, test, deploy

The shared parts (bucket binding contract,
in-memory store,
Basic credential
comparison,
logger lifecycle) live in
`package/config/r2-bucket-worker-support`.

```sh
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:build
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:test.unit
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:lint
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:deploy.dry-run
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.write-token < "${HOME}/temp/flatpak-write-token.txt"
pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:secret.remove
```

The bucket,
Worker,
secrets,
signing key and key rotation are in
`doc/runbook/music-player-flatpak-repository.md`.

## Local development

```sh
./node_modules/.bin/launcher exec -- wrangler dev --cwd package/config/flatpak-r2-worker
```

Wrangler runs the Worker locally with a local R2 store;
the commands a session
runs and what needs a person are in the runbook.
