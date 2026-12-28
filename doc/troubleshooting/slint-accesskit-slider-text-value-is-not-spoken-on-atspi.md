# Slint 1.19.1 sends a slider's text value to Windows and macOS but not to AT-SPI, so Orca 51.2 says only its name

## Symptom

The music player's seek bar is a Slint `slider` whose `accessible-value` was the text `0:03`,
with numeric minimum `0` and maximum the song's length.
Orca 51.2 said `Track position slider` and no time.
The Settings Volume slider,
whose `accessible-value` is the numeric text `100`,
was heard with its percentage (README,
"A screen reader hears a slider named `Volume`").

The seek bar needs to say the time as a person reads it,
such as `0:03 of 3:20`,
not a bare count of seconds,
and a playing song must not make the focused slider speak every second.

## Root cause

Slint's winit AccessKit adapter reads the accessible string properties and fills one AccessKit `Node`:

```rust
// i-slint-backend-winit-1.19.1/accesskit.rs:838-868
if let Some(min) = item
    .accessible_string_property(AccessibleStringProperty::ValueMinimum)
    .and_then(|min| min.parse().ok())
{
    node.set_min_numeric_value(min);
}
if let Some(max) = item
    .accessible_string_property(AccessibleStringProperty::ValueMaximum)
    .and_then(|max| max.parse().ok())
{
    node.set_max_numeric_value(max);
}
...
if let Some(value) = item.accessible_string_property(AccessibleStringProperty::Value) {
    match value.parse() {
        Ok(numeric) if role == Role::SpinButton => {
            node.set_numeric_value(numeric);
            node.set_value(value.to_string());
        }
        Ok(numeric) if !is_text_input_role(role) => node.set_numeric_value(numeric),
        _ => node.set_value(value.to_string()),
    }
}
```

So a Slider has a numeric value when the string parses as a number,
or a text value when it does not,
never both.
Minimum and maximum are always numeric,
even when the value itself is text.
Only a SpinButton receives both numeric and text values.

Each AccessKit adapter then handles that node differently:

- Linux AT-SPI:
  `accesskit_atspi_common` inserts the `Value` interface only when the node has a numeric value:

  ```rust
  // accesskit_atspi_common-0.21.2/src/node.rs:480-482
  fn supports_value(&self) -> bool {
      self.current_value().is_some()
  }
  ```

  and `current_value` is only the numeric property:

  ```rust
  // accesskit_atspi_common-0.21.2/src/node.rs:589-591
  fn current_value(&self) -> Option<f64> {
      self.0.numeric_value()
  }
  ```

  `interfaces()` at lines 510 to 512 adds `Interface::Value` from `supports_value()`,
  and `notify_property_changes()` at lines 636 to 669 emits a value property event only from `current_value()`.
  The text value is not in `org.a11y.atspi.Value` at all:
  `accesskit_unix-0.24.2/src/atspi/interfaces/value.rs:23-48` implements only these properties:
  `MinimumValue`,
  `MaximumValue`,
  `MinimumIncrement`,
  `CurrentValue` and `SetCurrentValue`;
  there is no `GetText` and no `valuetext` attribute.
  `NodeWrapper::name()` at lines 38 to 42 uses the value as the name only for a `Label` role,
  and an AT-SPI `Slider` is not one.
  So a text-valued Slider has no `Value` interface,
  and its numeric minimum and maximum are invisible to AT-SPI.
- Windows UI Automation:
  `accesskit_windows-0.35.3/src/node.rs:592-601` supports `ValuePattern` when the node has a text value
  (the condition is `has_value() && !label_comes_from_value()`),
  and supports `RangeValuePattern` only when `numeric_value().is_some()`.
  Pattern definitions are at lines 1345 to 1369.
  A text-valued Slider therefore hands over `ValuePattern.Value` as the text,
  with no `RangeValue` minimum,
  maximum,
  step or `SetValue(f64)`.
- macOS:
  `accesskit_macos-0.27.3/src/node.rs:344-366` returns `Value::String` for a text value before
  `Value::Number` for a numeric value,
  and lines 562 to 577 hand that to `accessibilityValue:` as an `NSString`.
  Lines 607 to 620 return `AXMinValue` and `AXMaxValue` from the numeric bounds,
  and lines 581 to 606 accept both `NSString` and `NSNumber` in `setAccessibilityValue:`.
  A text-valued Slider therefore has a string `AXValue` with numeric minimum and maximum.

Orca 51.2 reads the AT-SPI side in `/usr/lib/python3.14/site-packages/orca`:

- `ax_value.py:58-90`:
  `get_current_value_text` reads the `valuetext` attribute,
  then `Atspi.Value.get_text`,
  then falls back to formatting `get_current_value()`;
  it returns `""` immediately when `AXObject.supports_value(obj)` is false.
  `get_value_as_percent` at lines 92 to 116 also returns `None` without the `Value` interface.
- `speech_generator.py:3828-3842` generates a slider as name,
  role,
  value and percentage.
  With no `Value` interface those last two are empty,
  so only `Track position slider` is spoken.
- If the value were numeric seconds (for example `3`),
  `ax_value.py` would return the bare string `3`,
  and `get_value_as_percent` would add the percentage of the song;
  that says a bare count of seconds,
  not `0:03 of 3:20`.
- A description is spoken by default (`org.gnome.Orca.gschema.xml:514-517`,
  `speak-description` default `true`),
  through `speech_generator.py:2424` in the default suffix.
  A focused slider's description change is also announced by `scripts/default.py:552-556`,
  after `ax_utilities_event.py:1100-1126` accepts it when the source is the locus of focus.
  A value property change is announced by `scripts/default.py:1080-1109`,
  after `ax_utilities_event.py:1559-1587` accepts it when the source is the locus of focus.
  So binding either the description or a numeric value to the moving playhead would make Orca speak every second.

## Verification

Versions read on 2026-12-28 from the lockfile and installed crates:
Slint `1.19.1` (`i-slint-backend-winit` checksum `2d170c0918bd38f3afd3dcced2056f8741b8652867ab2554d58a47ad870eab09`),
`accesskit` `0.25.2`,
`accesskit_atspi_common` `0.21.2` (checksum `49d8189d4f4ea662799d2ecfc5274643d6c00ae0537f3b117e59cb71674ebb0a`),
`accesskit_unix` `0.24.2`,
`accesskit_windows` `0.35.3`,
`accesskit_macos` `0.27.3`,
and Orca `51.2` (rev `41ae4a543`).

The source paths above were read whole at the quoted lines.
The round did not run Orca,
as the brief forbids it here;
the screen reader's own real run is the coordinating session's.

Working catalog:

- Numeric Slider (Volume,
  `accessible-value: "\{root.percent}"`,
  min 0,
  max 100):
  Slint sets `numeric_value`,
  AT-SPI publishes `Interface::Value`,
  and Orca can format the value and percentage.
- Text Slider with `accessible-description` carrying the same text:
  Slint hands the description to AccessKit,
  AT-SPI exposes it through `Accessible::GetDescription`,
  and Orca speaks it because `speak-description` defaults to true.
  This is what the seek bar now does;
  `src/ui_seek_bar_speech_window_tests.rs` reads the focused item's role,
  label,
  value,
  description and bounds,
  and checks that a playing position update does not change the accessible time while focus rests on the bar.

Failing catalog:

- Text Slider with `accessible-value` alone:
  no AT-SPI `Value` interface and no spoken text value.
- Numeric Slider with seconds as `accessible-value`:
  Orca says the bare number and a computed percentage of the song,
  not a clock time.
- Live-binding `accessible-description` or a numeric value directly to the playhead while focused:
  Orca's description-change and value-change handlers present the focused slider on every update.

## Verified workaround

`package/music-player/desktop-app/ui/deck.slint` gives the seek stop:

- `accessible-value` the spoken time,
  built from a `spoken-position` snapshot as `DeckLabels.clock(...) + " of " + root.total-label`,
  and `accessible-description` the same time on Linux only (`Platform.os`).
- The snapshot follows `position-seconds` while the keyboard is off the bar (and when focus leaves it),
  stays still while focus rests on it,
  and moves once when a seek key (Left,
  Right,
  Home,
  End) is pressed,
  or when the song moves by two seconds or more at once,
  as when another song starts or a media key moves it.
- `accessible-value-minimum: 0` and `accessible-value-maximum: root.duration-seconds` stay for macOS's numeric bounds.

Tradeoffs:

- Linux has no AT-SPI `Value` interface because the value is text;
  the screen reader hears the description,
  not a numeric slider value or percentage,
  and a screen reader's own increment,
  decrement or set-value action is not advertised or handled
  (it was not handled before this change either:
  the seek stop declared no increment,
  decrement or set-value action,
  and its default action called an unbound `activated` callback with `activates: false`).
- Windows exposes `ValuePattern` with the text value and no `RangeValuePattern`;
  numeric slider bounds and range-value actions are lost there.
- macOS exposes a string `AXValue` with numeric `AXMinValue` and `AXMaxValue`.
- Windows and macOS receive the text once,
  as the value.
  What Narrator and VoiceOver say of it has not been heard.

## What does not work

- Expecting AT-SPI to read `accessible-value` when it is text:
  AccessKit's AT-SPI adapter never puts a text value on the `Value` interface or in a `valuetext` attribute.
- Carrying numeric seconds as the accessible value:
  Orca presents it as a bare number and percentage,
  not clock text.
- Changing the description from one time to the next:
  Orca keeps silent when the new description is at least 85 percent the same as the old one
  (`_strings_are_redundant` in `ax_utilities_event.py`,
  Python's `SequenceMatcher`),
  and "0:05 of 0:40" is 92 percent the same as "0:00 of 0:40".
  A description that follows an empty one is always said.
  So after a jump the bar's description is empty for 150 ms,
  and then the new time comes;
  a held key gives one time at its end.
- Updating the description or value every position tick while focused:
  Orca announces each focused description or value change.
- Trying to add a `valuetext` property in Slint markup:
  Slint 1.19.1 exposes no such accessible property.

## Upstream filing decision

Nothing to file.
The behavior follows from each layer's interface:
AT-SPI `Value` is numeric-only,
Slint's accessible string property has no text-alternative field beside a numeric value for a Slider,
and Orca reads the text alternative only from `valuetext` or `Value.GetText`,
neither of which AccessKit's AT-SPI adapter implements.
The repository's fix stays at its own boundary (the seek stop's description and snapshot).

## Heard with Orca

On 2026-12-28 with Orca 51.2 in a container,
with a virtual sound device and a song that played.
This is **written by Claude**.

- On landing:
  "Track position slider",
  then "0:03 of 0:40".
- Nine seconds of rest while the song went from 0:03 to 0:14:
  nothing.
- Right,
  Right,
  Left,
  Home:
  "0:19 of 0:40",
  "0:25 of 0:40",
  "0:22 of 0:40",
  "0:00 of 0:40".
- Another song by `Ctrl+Right`:
  its title,
  then "0:00 of 0:40".
