---
"@monochromatic-dev/toml-edit-core": patch
---

`parseTomlEdit` takes time in proportion to a document with comments,
and `tomlGet`,
`tomlGetValue`,
`tomlHas` and `tomlKeys` to the document they read.
Both took the square of its size before:
a file with one comment at its top and 4,000 keys took over half a second to parse,
and reading one value from 4,000 keys took more than a second.
