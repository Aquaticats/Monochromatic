# An extensionless Node forwarder inherits the repository module type

## Symptom

A research executable used a Node shebang and CommonJS `require()` calls,
but had no filename extension.
Under the frozen repository's root `package.json` line `"type": "module"`,
Node `26.12.0` rejected the actual compositor version probe:

```text
ReferenceError: require is not defined in ES module scope
```

Depot CI run `vg66k9ck9k`,
job `t3zwj3whn8`,
attempt `gzxpn8416k`,
at research harness `9d39515de6cdf01261746637626ab263c1d6a287` preserves the failure.
The producer archive and both executable hashes had already been verified,
but no desktop GUI body ran in that consumer.

## Cause and controls

Node's [package-format documentation][node-packages] defines the nearest `package.json` module scope
and the explicit `.cjs` CommonJS extension.
The initial local fixture omitted the repository's `package.json` scope,
so its successful extensionless execution did not represent the cloud invocation.

The corrected local fixture includes `"type": "module"`.
Its extensionless negative control reproduces the actual `require` error.
Its explicit `.cjs` positive control forwards the real version output unchanged
and adds `--headless` for an ordinary compositor launch.
The filename is the format boundary;
the shebang alone did not select CommonJS in the observed package scope.

Note 2026-12-15T17:59:04-05:00:
the corrected local fixture and its controls were scratch runs;
no repository path,
invocation or captured output for them survives.
The cloud forwarder is generated at `.research-desktop/compositor-headless.cjs`
under the repository root by `.depot/workflows/coverage-current-desktop.yml`
in harness `8070a3c83ec41a63ae8614ffe93dfcdbcd3ae435`,
whose version positive control runs `forwarder --version`;
its nearest manifest is the root `package.json`.
`.depot` left the tree on 2026-11-01 in `5ebb947a9d`,
and the workflow file is read at that harness commit.

Harness `8070a3c83ec41a63ae8614ffe93dfcdbcd3ae435` uses `compositor-headless.cjs`.
Its real cloud version control passed,
and the unchanged desktop E2E consumer reached 69 successful UI checks
before a separate source wait failure.
See [the Linux prerequisite and consumer evidence](music-player-linux-ci-prerequisites.md).

[node-packages]: https://nodejs.org/docs/v26.12.0/api/packages.html#packagejson-and-file-extensions
