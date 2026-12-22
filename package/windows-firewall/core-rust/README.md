# windows-firewall core

The engine behind `wfwc` and its service:
reading and writing Windows Firewall rules,
keeping folder rules in step,
and reading what Windows recorded.
It builds for Windows only.

## Decisions

- [How a rule is recognised](doc/decision/rule-identity.md)
- [Which folder rule wins when folders nest](doc/decision/nesting-precedence.md)
- [Junctions and links](doc/decision/junctions.md)

## Tests

On Windows:

```powershell
# package/windows-firewall/core-rust/
cargo nextest run
```
