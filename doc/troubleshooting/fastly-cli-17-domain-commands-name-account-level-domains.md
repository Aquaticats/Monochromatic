# Fastly CLI 17: `fastly domain` names account-level domains, and `fastly domain update` takes no `--json`

Recorded 2026-12-04T08:18:05-05:00,
while moving `fastly.aquati.cat` between services
(`package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md`,
step 18).

## Symptom

On Fastly CLI `v17.2.0`:

- `fastly domain list --service-id <id> --version active` answers
  `ERROR: error parsing arguments: unknown long flag '--version'.`
- `fastly service domain list --service-id <VCL service> --version active --json` answers `[]`,
  although that service serves `fastly.aquati.cat`.
- `fastly domain update --domain-id <id> --service-id <id> --json` changes nothing;
  piped into `jq`,
  the error it prints is lost,
  and `fastly domain list` still shows the old service.

## Root cause

`fastly domain` is the command group for Fastly's account-level Domains API:
its help lists `create`,
`delete`,
`describe`,
`list` and `update`,
with `--fqdn` and `--service-id` filters and no version.
The versioned,
per-service domains moved to `fastly service domain`
(`fastly service --help`:
"domain  Manipulate Fastly service version domains").
`fastly.aquati.cat` and `mirror.fastly.aquati.cat` are account-level domains linked to the VCL service
(`fastly domain list --fqdn fastly.aquati.cat --json` names `service_id` for each),
which is why no service version lists them.
`fastly domain update --help` lists no `--json` flag.

## Verification

```sh
fastly domain list --fqdn fastly.aquati.cat --json
fastly domain update --domain-id <id> --service-id <Compute service id>
fastly domain list --fqdn fastly.aquati.cat --json
```

The update answered `SUCCESS: Updated domain 'fastly.aquati.cat' (domain-id: …, service-id: …)`,
the second list named the Compute service,
and `https://fastly.aquati.cat/en/about` then answered with the same `etag` and `last-modified`
as the Compute service's own `*.edgecompute.app` hostname,
with no `server: Caddy` or `via: 1.1 varnish`,
which the VCL service's pass-through still sends on `mirror.fastly.aquati.cat`.

## Verified workaround

Move an account-level domain with `fastly domain update --domain-id … --service-id …`,
without `--json`,
and read the result with a second `fastly domain list`.
Tradeoff:
none;
the move is one call,
with no gap between services.

## What does not work

- Cloning a VCL version and deleting the domain from it:
  the version holds no domain to delete.
- `--json` on `fastly domain update`.

## Upstream filing decision

Nothing to file:
the help text states each command's flags;
the trap was a script written for the older versioned commands.
