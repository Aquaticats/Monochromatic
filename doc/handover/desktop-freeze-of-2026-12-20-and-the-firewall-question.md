# OpenSnitch process cache fix awaiting upstream review

Codex verified [pull request #1730][pr] at head `e524a9d`.
The [upstream build][build] needs a maintainer's approval before it runs.
There is no standing authorization for follow-up messages.

The workstation runs the [local package][record].
Keep the patched package and its rollback archive available until the installed package carries a verified upstream fix.
On an upstream change,
compare the patch and rerun the regression in a guest before removing it from the local build.

[pr]: https://github.com/evilsocket/opensnitch/pull/1730
[build]: https://github.com/evilsocket/opensnitch/actions/runs/50702646410
[record]: ../troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
