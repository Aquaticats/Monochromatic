# module-caught-value

Ready to publish.

Formats values caught from `catch` blocks without discarding diagnostic information.

`caughtValueText` returns `Error.message` for genuine Error values.
`caughtValueStack` prefers `Error.stack` and falls back to that message.
`errorCodeOf` reads the code a failure carries,
such as `ENOENT`,
and answers empty text when there is none.
For every other value,
those two follow JavaScript string conversion so objects can provide diagnostic text through `Symbol.toPrimitive`,
`toString`,
or `valueOf`.
Those hooks can execute caller-defined behavior,
so they expose that uncertainty through their `@mutates value` contracts.
When no conversion hook can produce a primitive,
such as for a null-prototype object,
those two throw a `TypeError`.

```ts
import { caughtValueText, } from '@monochromatic-dev/caught-value-core';

caughtValueText(new Error('offline')); // 'offline'
caughtValueText({ toString: () => 'provider details' }); // 'provider details'
```
