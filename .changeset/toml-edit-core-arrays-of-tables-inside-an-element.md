---
"@monochromatic-dev/toml-edit-core": patch
---

`tomlSet` on an array of tables inside one element of another array of tables,
such as the path `['a', 0, 'b']`,
replaces that element's tables.
It kept them and appended `[[a.0.b]]` before.
`tomlGetValue`,
`tomlHas` and `tomlKeys` read such tables under their element,
where they filed them under a key `"0"` before.
