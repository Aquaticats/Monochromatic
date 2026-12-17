# Intentional lint suppressions

## Rule and configuration

`package/config/oxlint` enables `typescript/no-unsafe-type-assertion` and
`typescript/no-unsafe-class-instance-assignment` at error severity against
the type-aware TypeScript rules.

## Why the config cannot express this package

`src/provider.ts` `toAssistantMessageEventStream` presents one structural
`DshAdvisorStreamSurface` as the nominal pi-ai `AssistantMessageEventStream`.
That class carries private class state,
so a structural implementation cannot
typecheck against it,
and the shared completion seam consumes only event
iteration and `result()`,
which the surface implements.
The assertion is the
single documented shim boundary (README,
"Capability gaps and fallbacks").

No lint configuration can express that one boundary without exempting every
file or loosening both rules,
so the assertion carries one disable comment
naming both rules and its reason in place.
