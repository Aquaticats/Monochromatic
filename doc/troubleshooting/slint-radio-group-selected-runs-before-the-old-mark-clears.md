# Slint's `RadioGroup.selected` runs while a bound `checked` still has its old value

Checked on 2026-12-25 with Slint 1.19.1,
in `package/system-monitor/app/ui/settings-panel.slint`.

## Symptom

Two radio buttons are bound to two properties so that Rust can set them:

```slint
RadioGroup {
    selected => { Settings.show-space-in-percent(root.is-percent-checked); }
    percent := RadioButton { text: "How full, in percent"; checked <=> root.is-percent-checked; }
    RadioButton { text: "How much, like 120 GiB"; checked <=> root.is-amount-checked; }
}
```

The first choice after the window opens arrives in Rust as the old one,
and the window springs back to it.

## Cause

`RadioGroupBase.select` sets `current-index` and calls `selected` at once
(`widgets/common/radiogroup-base.slint` in `i-slint-compiler`).
A button with a replaced `checked` binding is brought in line by `changed group-current-index`,
and Slint runs `changed` handlers later,
from the event loop.
So inside `selected` the bound properties still say what was chosen before.

## What works

Take the choice from the argument,
which is the text of the button:

```slint
selected(choice) => { Settings.show-space-in-percent(choice == percent.text); }
```

The two-way bindings stay for the other direction,
from Rust to the buttons.
