# Cachy-Update 4.5.1 opens Konsole with OdyTTY selected in Plasma

Codex is tracing launches and testing changes on this account.
The findings are unapproved.

## Symptom

At `2026-12-13T08:37:13-05:00`,
the desktop focused a Konsole window.
The user journal recorded its scope.
The matching audit records give the argument vector `/usr/bin/konsole -e arch-update`
and an `arch-update` child of that process.
They identify the command but do not record which button the user pressed.

## Work on this account

- [x] Identify the command behind the observed window.
- [ ] Make the repository launcher read the KDE default.
- [ ] Route desktop and application actions through the default terminal.
- [ ] Record direct Konsole requests without running the supplied command.
- [ ] Warn at startup of programs with fixed terminal choices.
- [ ] Check the launch paths and document recovery.

The owner requested a logging stub and changing configurable callers to follow the default terminal.
For programs outside this project's control that hardcode Konsole and lack a usable setting or extension,
the owner requested warnings on stderr and through desktop notifications each time the program starts.
