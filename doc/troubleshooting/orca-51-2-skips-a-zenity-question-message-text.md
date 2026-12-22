# Orca 51.2 skips a zenity question dialog's message text

## Symptom

In a `--screen-reader orca` session,

```sh
# package/nested-wayland-session/cli/README.md
monochromatic-nested-wayland-session --headless --socket /run/user/<uid>/nws.sock \
  --screen-reader orca -- zenity --question --title "Signal check" --text "Proceed?"
```

Orca speaks `Screen reader on.`,
`Signal check dialog`,
`Yes button`,
`Y`,
and `Alt+Y`.
The message text `Proceed?` is never spoken,
and neither the control-socket speech records nor Orca's debug log contain a `Proceed` speech line.
The dialog title and focused button are spoken,
so the session's accessibility bridge and Orca's dialog presentation work.

## Root cause

Orca 51.2,
installed at `/usr/lib/python3.14/site-packages/orca/`,
skips this label in its dialog static-text filter.
The session does not cause it.

Orca's speech generator for the `dialog` role includes static text after the dialog's accessible label and name
(`speech_generator.py:2873-2886`,
`_generate_dialog`;
the call is at `speech_generator.py:2884`):

```python
# /usr/lib/python3.14/site-packages/orca/speech_generator.py:2873-2886
    def _generate_dialog(self, obj: Atspi.Accessible) -> list[Any]:
        """Generates speech for the dialog role."""

        result = self._generate_default_prefix(obj)
        if self._get_prior_obj() != obj:
            result = self._generate_text_expanding_embedded_objects(obj)
            if result:
                return result

        result += self._generate_accessible_label_and_name(obj)
        result += self._generate_accessible_role(obj)
        result += self._generate_accessible_static_text(obj)
        result += self._generate_default_suffix(obj)
        return result
```

`_generate_accessible_static_text` asks `unrelated_labels` for the dialog's labels
(`generator.py:784-814`,
with the call at `generator.py:809`).
`unrelated_labels` has two independent exclusions that reject this label
(`script_utilities.py:359-430`):

- Its default `minimum_words` is three (`script_utilities.py:363`),
  and the filtered loop skips any name with fewer than that many words
  (`script_utilities.py:424-425`).
  `Proceed?` is one word.
- The `_include` filter rejects a label that is not showing,
  has any relation (`object_is_unrelated`,
  `ax_utilities_relation.py:431-434`),
  or is focusable when the root is not a notification
  (`AXUtilities.is_focusable`,
  `ax_utilities_state.py:200-213`;
  the filter is at `script_utilities.py:400-407`).
  The label is focusable,
  so it is rejected even when its text is longer than one word.

GTK 4 exposes the message label as focusable because
zenity 4.2.2's UI file marks it `selectable` while setting `can-focus` false
(`src/zenity.ui:365-378` in zenity tag 4.2.2,
commit `c0f30c18e55b6a0cf5c2deb1c7449debb79027dc`).
A plain GTK 4 label with `selectable=true` and `can-focus=false` shows the same `focusable` state,
and a `Gtk.MessageDialog` label without `selectable` does not.

## Evidence from the accessibility tree

In the measured `Signal check` session,
the session's `a11y` command showed this label record:

```text
# a11y control answer, measured session
depth=8 role=label name=Proceed%3F states=focusable,sensitive,showing,visible bounds=0,0,179,49
```

The same tree shows the dialog `depth=1 role=dialog name=Signal check states=sensitive,showing,visible`,
the focused button `role=push button name=Yes states=focusable,focused,sensitive,showing,visible`,
and the button labels `role=label name=No` and `role=label name=Yes`
with states `sensitive,showing,visible` and no `focusable` state.
The `a11y` command prints its fixed subset of states;
the direct AT-SPI state set of the message label also carries `has-popup`.

The `a11y` command prints roles,
names,
states,
and bounds but not relations.
A Python `Atspi` query on the same private accessibility bus
(`AT_SPI_BUS_ADDRESS` read from the session's startup log) returned these relation sets:

```text
# Atspi.Accessible.get_relation_set, measured private accessibility bus
dialog name='Signal check' relations=
label name='Proceed?' states=focusable,sensitive,showing,visible,has-popup relations=
button name='No' relations=labelled-by[label:'No']
label name='No' relations=label-for[button:'No']
button name='Yes' relations=labelled-by[label:'Yes']
label name='Yes' relations=label-for[button:'Yes']
```

The message label has no relation at all,
so it passes Orca's unrelated check,
but its `focusable` state and its one-word name each exclude it.

## Evidence from Orca 51.2's debug log

The kept Orca debug log for the measured session
(`/run/user/1000/nws-orca-log-2716820-0/orca-debug.log`)
shows Orca presenting the dialog and getting an empty static-text list:

```text
# /run/user/1000/nws-orca-log-2716820-0/orca-debug.log, Orca 51.2
06:26:14.550152 - SPEECH GENERATOR: speech_generator.SpeechGenerator._generate_dialog for [dialog: 'Signal check' (0x7f3a610aa580)]
06:26:14.551074 - AXUtilitiesRelation: [dialog: 'Signal check' (0x7f3a610aa580)] is labelled by: []
06:26:14.552705 - AXUtilitiesRelation: [dialog: 'Signal check' (0x7f3a610aa580)] is described by: []
06:26:14.556600 - AXUtilitiesObject: find_all_descendants: 1 matches found in 0.0037 s
06:26:14.557005 - GENERATOR: _generate_accessible_static_text: []
06:26:14.557733 - SPEECH OUTPUT: 'Signal check dialog'{'established': 'False', 'voice-type': 'system'}
06:26:14.586667 - SPEECH OUTPUT: 'Yes button'{'established': 'False', 'voice-type': 'system'}
06:26:14.587308 - SPEECH OUTPUT: 'Y'{'established': 'False', 'voice-type': 'system'}
06:26:14.587562 - SPEECH OUTPUT: 'Alt+Y'{'established': 'False', 'voice-type': 'system'}
```

`find_all_descendants` found the one label object in the dialog,
and `_generate_accessible_static_text` still returned `[]`.
The log has no `SPEECH OUTPUT` or other speech line containing `Proceed`.

## Verification

Versions measured on 2026-12-22:
Orca 51.2 (rev `41ae4a543`),
zenity 4.2.2-1.1,
GTK 4.24.2,
libadwaita 1.10.0,
`at-spi2-core` 2.62.2,
and `monochromatic-nested-wayland-session` 0.7.1 (this branch's build).

Commands and probes:

- The measured `zenity --question --title "Signal check" --text "Proceed?"` session
  produced the speech record list above
  and the `a11y` answer with the `focusable` label.
- The same session with `--text "Proceed with this action?"` still spoke only the title and the Yes button speech,
  because the label remains focusable.
- A positive control in the same `--screen-reader orca` session,
  a `Gtk.MessageDialog` with title `Message probe`
  and a non-selectable message label `Do you want to proceed with this action?`,
  made Orca speak `Message probe dialog Do you want to proceed with this action?`
  and `Close button`.
  That label's `a11y` record had states `sensitive,showing,visible`
  and no relation,
  and the session spoke the dialog's static text with its title.
- Two GTK 4 probes in `--accessibility` sessions showed that a plain `Gtk.Label` has no `focusable` state,
  while the same label with `selectable=true` and `can-focus=false`
  has `focusable,sensitive,showing,visible` plus `has-popup`.
  A `Gtk.MessageDialog` label without `selectable` has states `sensitive,showing,visible` and no relation.

The session's first-focus delay
(`doc/troubleshooting/gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md`,
`src/focus.rs`;
replaced on 2026-12-22 by the accessibility readiness wait) is not the cause here.
With that delay in place during the measurement,
Orca received the dialog's active and focused events alive,
spoke the dialog title and the focused Yes button,
and ran `_generate_dialog` after the dialog was active.
The static-text result is empty because of the label's own states and name,
not because the label arrived before its accessible object existed.
The earlier failing catalog without the delay also lacked the message text while it lacked the title.

## What does not work

- Removing or shortening the session's first-focus delay during the measurement:
  the existing title finding shows the delay was needed for the dialog title then,
  and changing arrival time cannot change the label's `focusable` state
  or Orca's one-word filter.
- Reading the message from the dialog's relations:
  the label has an empty relation set,
  and Orca's dialog label and description relations are both empty.
- Setting a shorter Orca speech verbosity:
  `unrelated_labels` is not gated by verbosity level.

## Upstream filing decision

Nothing is filed.
Orca 51.2's filter is deliberate behavior in its generic dialog presenter:
it excludes focusable labels and labels shorter than three words from its generic dialog static-text list.
The label's `focusable` state comes from GTK 4's handling of zenity's `selectable=true` property on the message label,
not from the session.
No upstream issue or patch was opened,
and no session fix or session regression test is added.
