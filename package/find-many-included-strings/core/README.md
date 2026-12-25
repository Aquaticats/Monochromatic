# @monochromatic-dev/find-many-included-strings-core

For each of some texts,
which of some strings it includes,
in time that grows with the strings and the texts together.

`String.prototype.includes` in a loop over both reads every text once for every string,
so two lists that grow together cost the square.
It is also far quicker for each character than anything written in JavaScript,
so `includedInEach` asks one pair at a time while that is at most a fixed amount of work,
and past it builds a tree of the strings by the method of Aho and Corasick
and reads each text once.

## Use

```ts
// consumer.ts
import { includedInEach, } from '@monochromatic-dev/find-many-included-strings-core/ts';

includedInEach({
  needles: ['he', 'x',],
  texts: ['the', 'fox',],
},);
// [Set { 'he' }, Set { 'x' }]
```

- `includedInEach({ needles, texts })` answers one set for each text,
  in order.
  Each set holds the needles `text.includes(needle)` is true for,
  each once;
  the empty needle is in every one.
  The order inside a set is not promised.
- `createTreeStringFinder(needles)` is the tree on its own:
  a finder that answers the same set for one text at a time.

## What it costs

Past the fixed amount,
time is in proportion to the needles' and texts' total length
and the number of needles found.
Memory is in proportion to the needles' total length,
some twenty bytes for each character,
since a node with one child takes no map.

The fixed amount,
and the measurements it was chosen from,
are beside
`MOST_WORK_ASKED_ONE_PAIR_AT_A_TIME` in `src/included-in-each.ts`.

## License

LGPL-3.0-or-later.
