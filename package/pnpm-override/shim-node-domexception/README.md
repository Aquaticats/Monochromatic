# @monochromatic-dev/pnpm-override-shim-node-domexception

Not published:
`.changeset/config.json` ignores this package,
and it exists only as a `link:` target inside this workspace.

API-compatible shim for [`node-domexception`](https://www.npmjs.com/package/node-domexception).
Its `index.cjs` is a single line:
`module.exports = globalThis.DOMException`,
identical to the final line of `node-domexception@1.0.0/index.js` after the Node-<17 fallback block runs.
Its `index.d.cts` types that export as `typeof globalThis.DOMException`,
so a TypeScript consumer gets the platform constructor with `code`,
`name`,
`message` and the static error-code constants the runtime value carries.
The package declares `type: module` so its unit test loads as ESM,
while the shipped `index.cjs` stays CommonJS by its extension.

`pnpm-workspace.yaml` substitutes the deprecated upstream package with this shim
via `overrides: { 'node-domexception': 'link:package/pnpm-override/shim-node-domexception' }`.
The override is dormant:
no workspace package depends on `node-domexception` today.
The substitution silences pnpm's install-time deprecation warning
and would keep `fetch-blob`'s `import DOMException from 'node-domexception'`
(and its `new DOMException(...)` throw site) working unchanged on Node 17+ and Bun;
the last workspace consumers,
the webapp,
forge and desktop-daemon packages,
were paused on 2026-05-25.

See `doc/troubleshooting/dependencies.md` for the audit trail
and `doc/dependency-blocklist.md` for when to reach for a shim package
versus a generic stub or removal.
