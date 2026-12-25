---
"@monochromatic-dev/oxlint-plugin-prefer-readonly-parameter-type": patch
---

The time to analyse a function no longer doubles with each constant of a chain such as
`const next = previous;`.
Twenty of them took twenty seconds before.
