# @monochromatic-dev/toml-edit-core.conformance

Conformance tooling for [`@monochromatic-dev/toml-edit-core`](../core/README.md),
kept as a private sidecar so the runtime package's `src/` stays pure production code.

The package holds the upstream `toml-test` decoder and encoder adapters,
which exercise the built runtime package across the consumer boundary,
and the encoder boundary unit test.

The corpus is the upstream `toml-test` suite embedded in the runner.
`test:conformance` resolves the latest GitHub release of `toml-test`,
checks the SHA-256 digest its release API publishes,
caches the binary under `node_modules/.monochromatic/toml-test`,
logs the resolved version,
and runs the decoder and encoder for TOML 1.0 and 1.1.
No case is skipped or allow-listed.

## GitHub token

The release lookup sends `Authorization: Bearer` when `GH_TOKEN` or
`GITHUB_TOKEN` holds a non-blank value,
and never prints the token.
Anonymous requests are limited to 60 per hour per IP address,
so the `push-checks` workflow passes `GH_TOKEN: ${{ github.token }}` to the
`toml-edit-fuzz` step.
That token is the workflow-provided job token,
which exists only in the
workflow environment and never in `.env.local.json`;
passing it through by name is the documented exception to reading credentials
with `@monochromatic-dev/env-local-json-core`,
and the reason sits here and
beside the workflow declaration.
`package.json` declares both names under `pants.tasks.test:conformance.env`
so the Pants target receives them too.
If the release API still refuses the request,
the diagnostic names the status,
likely cause,
and ways to fix it.

## Run

```sh
pants --no-pantsd export-codegen //package/toml-edit/core.conformance:test.conformance
pants --no-pantsd export-codegen //package/toml-edit/core.conformance:test.unit
```

The encoder boundary file is also a `*.unit.test.ts`,
so `test:unit` runs it as well.
