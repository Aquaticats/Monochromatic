---
"@monochromatic-dev/agent-harness-shared-text-scan": patch
---

`stripBetweenDelims` with `disallowedInside` takes time in proportion to the text
when the closing delimiter differs from the opening one and stands far away.
It searched the rest of the text again from every opening delimiter before.
