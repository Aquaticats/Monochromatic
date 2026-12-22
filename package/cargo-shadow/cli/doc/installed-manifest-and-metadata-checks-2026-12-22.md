# Checking the installed Cargo shadow

## Manifest discovery and metadata at 2026-12-22T04:47:29-05:00

Codex installed [Cargo shadow 0.1.5-alpha.61][release] through the lock at `ac5f6d494d8`
after verifying the archive and its publisher.
The checks used the workspace launcher.
No owner acceptance of this implementation is recorded.

With a named pipe at `Cargo.toml` and no writer,
both `--help` and `--version` returned 0.
The output on stdout matched Cargo directly for each command.
The regular file,
symbolic link and missing manifest cases also passed.
Separate cgroup cases in the wider suite still depended on observing an empty scope before its collection.

In a disposable offline package the real Cargo file trace showed the difference in package cache use.
Codex placed a rejecting `unshare` on the path.
The installed shadow ran `cargo metadata --offline --no-deps`,
returned the expected package and a null resolution tree and exited 0.
The process trace showed no `unshare`.
With dependency resolution enabled the same probe reached the rejecting program and exited 1.

[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/51010486024
