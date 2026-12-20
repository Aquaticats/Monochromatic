# @monochromatic-dev/advisor-reviewer-prompt

The built-in system prompt for the shared Advisor reviewer model.

The package holds `ADVISOR_SYSTEM_PROMPT`,
the string `package/advisor/core` uses as the reviewer system prompt,
and nothing else.
The prompt tells the reviewer to read the serialized conversation as evidence,
answer any focus question first,
and avoid performing the primary task.

`ADVISOR_SYSTEM_PROMPT` moved here unchanged on 2026-12-20 from
`package/advisor/core/src/constants.ts`.
The core imports it through the `/ts` subpath and re-exports it.
The Pi and DSH adapters reach it through the core,
and import the package directly when they need it.

The package imports no module,
so no import path from it reaches a Pi type.

## Exports

- `ADVISOR_SYSTEM_PROMPT` from `src/reviewer-prompt.ts`,
  re-exported from `src/index.ts`.

## Validation

```sh
pants --no-pantsd export-codegen //package/advisor/reviewer-prompt:test.unit
pants --no-pantsd export-codegen //package/advisor/reviewer-prompt:lint
```

`src/reviewer-prompt.unit.test.ts` checks the built package exports the reviewer
system prompt that the core held before the split.
