---
"@monochromatic-dev/fs-path-core": patch
---

`normalize` and `join` keep the trailing slash `node:path/posix` returns for a relative path that resolves to `.`.
`findRoot` resolves a relative `cwd` against the process working directory before walking,
so it returns an absolute root and `RootNotFoundError.startDir` instead of stopping at `.`.
`MISE_MONOREPO` matches TOML-equivalent `[monorepo]` table headers with whitespace inside the brackets.
