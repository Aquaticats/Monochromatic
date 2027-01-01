# monochromatic-installing-a-user-unit

What `cargo-shadow` and `podman-shadow lean` both need to install a unit of the user's systemd manager
**without ever reloading that manager**:
a reload of this workstation's manager once ended the graphical session
(`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).

- `manager_commands`:
  `systemctl --user` calls,
  the question which units the manager holds,
  and the steps that make it let go of them.
- `older_words`:
  whether the account lingers,
  and the sentence a person reads when the manager keeps the older copy of a unit.

The crate starts no program itself:
each caller hands in how it runs one within a bound (`RunProgram`),
so each keeps its own way of bounding a child.
It writes no unit file either;
each program renders and writes its own.

What a manager does with a unit it holds is measured in
`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
No release of this crate is out.
