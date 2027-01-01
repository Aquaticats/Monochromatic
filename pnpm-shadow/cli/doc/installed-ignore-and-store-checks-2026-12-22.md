# Checking the installed pnpm shadow

## Reading ignore files and store settings at 2026-12-22T04:47:29-05:00

Codex verified the archive and publisher of [pnpm shadow 0.1.3-alpha.14][release]
and installed it through the lock at `aea6bd4ad7c`.
The check selected the workspace launcher explicitly.
It left the ordinary shell lookup order unchanged.
This records no owner acceptance of the implementation.

With a named pipe at `.gitignore` and no writer,
`pnpm pkg get name` reported the unreadable ignore file and the independent manifest finding.
The command still printed the expected package name through pnpm `12.29.0`.
The control without the exclusion warned about the manifest.
The parent and nested ignore cases excluded it.

A recording pnpm showed no store override for a `storeDir` line containing only a comment.
An explicit workspace path reached the child even with an inherited value.
The second workspace check confirmed the same path at the child boundary.

[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/51009636446
