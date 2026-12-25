---
'@monochromatic-dev/oxlint-plugin-stylistic': patch
---

`stylistic/comma-dangle` no longer puts its comma inside the parentheses around a tuple's last element type,
which left a syntax error.
It also no longer reports a tuple whose comma already follows those parentheses.
