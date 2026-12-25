---
"@monochromatic-dev/oxlint-plugin-prefer-readonly-parameter-type": patch
---

Analysing a file whose functions call one another no longer takes time that grows with the square of the chain
when each function is declared above the one that calls it.
Effects are carried from callees to callers in one pass whatever the order of the declarations.
