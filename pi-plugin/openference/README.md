# pi-plugin-openference

Pi extension that registers [Openference](https://openference.com) as provider `openference`,
and the virtual provider `openference-free`.

## `openference`

- Lists the chat models the account's key may use,
  read from `GET https://api.openference.com/v1/models` when Pi starts.
  When that read fails,
  Pi starts without them.
- Offers only the thinking levels a model lists.
- Shows list prices,
  without Openference's discounts at set hours.

Store the key with `/login openference`,
or export `OPENFERENCE_API_KEY`.
Run `/reload` after a login.
The key must be stored as itself,
not as a `$NAME` or `!command` reference.

## `openference-free`

One model,
`deepseek-v4.1-flash-1214`,
which sends each request to:

- `openference/DeepSeek-V4.1-Flash-1214`,
  which is billed,
  until 2026-12-26 00:00 UTC.
- `openference/DeepSeek-V4.1-Flash-1214-Free` through 2027-01-31 UTC.
- Nothing after that:
  the request fails.

It is the first member of Pi's writer and reviewer pools
([`package/pi-shared/model-pool`](../../pi-shared/model-pool/README.md)).
Its own failures open with `402` or `503`,
which make those pools ask their next member.

Until 2026-12-26 00:00 UTC it answers `503` in a session that loads
[`model-retirement`](../model-retirement/README.md#retirement-rule),
which hides the billed model,
and Pi accepts a route only to a model in its catalog.
The free model is not hidden.

## Installation

```sh
# from the repository root: build the file Pi loads, then add this package to Pi's settings
pants --no-pantsd export-codegen //package/pi-plugin/openference:build
pants --no-pantsd export-codegen //package/pi-plugin/openference:install.global
```

## Why not the official package

[`@openference/pi-provider`](https://www.npmjs.com/package/@openference/pi-provider) 0.1.1,
the latest release on 2026-12-25,
accepts only Pi `>=0.80.0 <0.84.0`.
