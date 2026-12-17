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

## Run

```sh
mise run //package/toml-edit/core.conformance:test:conformance
mise run //package/toml-edit/core.conformance:test:unit
```

The encoder boundary file is also a `*.unit.test.ts`,
so `test:unit` runs it as well.
