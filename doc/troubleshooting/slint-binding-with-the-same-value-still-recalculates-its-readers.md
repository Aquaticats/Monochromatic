# Slint 1.20 recalculates everything that reads a binding, also when the binding's value stays the same

Checked with our copy of Slint,
`Aquaticat/slint` at `0a499eeced5befb255fa4129d2a3e7a8a6afca16`
(Slint's main branch of 2026-12-31 and the property `font-variations`).

## Symptom

Nothing looks wrong;
things cost more than they should.
A property that is computed from something that moves,
such as the number of the first visible row from the scroll position,
keeps its value for many frames.
Everything that reads it is computed again in every one of them.

In the desktop music player that was every property of every song row in view,
with every pixel of scrolling:
6,839 of the 14,655 allocations of one wheel step at 1,000 songs
(debug build,
commit `59d022fe748`).

## Root cause

A property that is **set** is compared with the value it has,
and only a difference goes on to its readers
([`internal/core/properties.rs`, lines 1185 to 1197](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/properties.rs#L1185-L1197)):

```rust
// internal/core/properties.rs:1185
let has_value_changed = self.handle.access(|_| unsafe {
    *self.value.get() != t && {
        *self.value.get() = t;
        true
    }
});
if has_value_changed {
    self.handle.mark_dirty(
```

A property with a **binding** is not.
When something the binding reads changes,
the binding and all its readers are marked as outdated at once,
down to the last one,
before anybody has computed the new value
([lines 984 to 1008](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/properties.rs#L984-L1008)):

```rust
// internal/core/properties.rs:998
(&*dependencies).append(sub_cursor);
mark_dirty(binding, was_dirty);
DependencyListHead::for_each_from_cursor(sub_cursor, |binding| {
    mark_binding_dirty(*binding)
});
```

When a reader is asked for its value next,
it only sees that it is outdated.
That the binding between came out the same is not looked at.

Slint's own document describes it so:
["Changes propagate instantly through the dependency graph, but evaluation is deferred"](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/docs/development/property-binding-deep-dive.md?plain=1#L16),
and under performance
["Batching property changes to reduce dirty propagation"](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/docs/development/property-binding-deep-dive.md?plain=1#L349).

## Verification

A program of its own,
with the Slint commit named at the top,
`default-features = false`,
`features = ["std", "compat-1-2"]`
and `i-slint-backend-testing` from the same commit.
Both readers count how often they are evaluated.

```rust
// src/main.rs
use std::cell::Cell;
use std::rc::Rc;

slint::slint! {
    #[edition = "1.20"]
    export component Demo inherits Window {
        in property <length> offset;
        property <int> first-row: floor(root.offset / 50px);
        pure callback seen-bound(int) -> int;
        out property <int> reads-the-binding: root.seen-bound(root.first-row);

        in property <int> stored-row;
        pure callback seen-stored(int) -> int;
        out property <int> reads-the-stored: root.seen-stored(root.stored-row);
    }
}

fn main() {
    i_slint_backend_testing::init_no_event_loop();
    let demo = Demo::new().expect("a window of the testing backend");
    let bound = Rc::new(Cell::new(0));
    let stored = Rc::new(Cell::new(0));
    let counter = Rc::clone(&bound);
    demo.on_seen_bound(move |row| { counter.set(counter.get() + 1); return row; });
    let counter = Rc::clone(&stored);
    demo.on_seen_stored(move |row| { counter.set(counter.get() + 1); return row; });
    let _ = (demo.get_reads_the_binding(), demo.get_reads_the_stored());
    bound.set(0);
    stored.set(0);
    for pixel in 1..50 {
        demo.set_offset(pixel as f32);
        demo.set_stored_row(pixel / 50);
        assert_eq!((demo.get_reads_the_binding(), demo.get_reads_the_stored()), (0, 0));
    }
    println!("{} {}", bound.get(), stored.get());
}
```

What it answered on 2027-01-01:

- Recalculated for nothing:
  49 steps of one pixel within the first row evaluated the reader of the binding 49 times.
- Not recalculated:
  the same steps with the number set from outside evaluated its reader 0 times.
- One more step,
  into the next row,
  evaluated each of them once,
  so both notice a real change.

## Verified workarounds

Let the property be set instead of bound,
and set it only from what moves:

```slint
// any .slint file
property <int> first-row;
changed offset => { root.first-row = floor(root.offset / 50px); }
```

The player's song list does it this way
(`update-visible-rows` in `package/music-player/desktop-app/ui/tracks.slint`).
One frame of one pixel within a row asked for 2,975 allocations with the binding
and 71 with the property,
with eighteen rows built.
A slow drag of 4 px per frame took 0.72 times as long
(median of twelve turns,
0.71 to 0.74,
release build,
software renderer,
rented machine,
2027-01-01).
Wheel steps of 120 px cost the same as before,
because each of them brings a new row into view.

What it gives up:

- A `changed` handler runs later than a binding.
  No frame is drawn in between:
  before each one Slint runs the waiting handlers until nothing changes any more
  ([`internal/core/window.rs`, line 2459](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/window.rs#L2459),
  [lines 1202 to 1207](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/window.rs#L1202-L1207)).
  But code that moves the list and reads the number right after still gets the old one,
  so a function that moves it has to bring the number up to date itself.
- Slint itself is such code.
  After a wheel step it looks at once which element lies under the pointer
  ([`internal/core/input.rs`, lines 2070 to 2087](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/input.rs#L2070-L2087)),
  before the `changed` handlers run.
  With the number set only in `changed content-y`,
  the hover shade fell on a row two places below the pointer
  and stayed there until the pointer moved.
  The `Flickable` calls `flicked` between the move and that look
  ([`internal/core/items/flickable.rs`, lines 1556 to 1560](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/items/flickable.rs#L1556-L1560)),
  so the number has to be brought up to date there as well:
  `flicked => { root.update-visible-rows(); }`.
- Everything the number depends on needs a handler of its own:
  the position,
  the rows,
  their heights and the size of the pane.
  A forgotten one is a wrong row that no compiler reports,
  so the player's tests look at every first frame after each kind of move.

## What does not work

- Handing several values over as one struct.
  The struct is outdated as a whole,
  and every binding that reads a field of it is computed again:
  the second wheel step cost 3,862 allocations instead of 3,686.
- Leaving out the properties between,
  so that fewer bindings hang on the moving one,
  makes each frame cheaper but repairs nothing:
  what is left is still computed for the same result.

## Upstream filing decision

No bug report:
every value Slint shows is right,
and its own document describes the behavior,
so the first of the six constraints fails.

Slint's developers do treat what follows from it as bugs where it can be seen.
[Issue 9218](https://github.com/slint-ui/slint/issues/9218),
opened by one of them,
is about a `for` that made its elements again
because its number was outdated "despite not changing its value";
it was closed on 2026-11-03 by a mend of `for`,
not of bindings in general.
A search of their issues on 2027-01-01
("binding dirty",
"unchanged property binding",
"dirty propagation",
"bindings evaluated unnecessarily",
"memo")
found no issue about bindings in general.

What could be offered is an improvement:
to compare a binding's new value before its readers are computed again.
We have not tried that in Slint's code.
By the owner's word nothing goes to Slint before the player's next alpha
([issue 7390](https://github.com/Aquaticats/Monochromatic/issues/7390)).
