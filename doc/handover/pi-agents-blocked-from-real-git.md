# Pi agents blocked from real Git

## Open

- The first check straight after an install exited with `Unknown provider "neuralwatt"`.
  Later checks through the same path passed.
  The cause was not measured.
- The guard does not detect a Git path it cannot read from the command text:
  `bash -c "$CMD commit"`,
  `G=/usr/bin/git; $G commit`,
  `eval "$G commit"`,
  and `$(command -v git) commit`.
  Closing that gap needs a shell evaluator,
  not a text rule.
- The wrapper table follows the programs an agent can put in front of a command:
  `systemd-run`,
  `find` with `-exec`,
  `-execdir`,
  `-ok`,
  or `-okdir`,
  `flock`,
  `watch`,
  `eval`,
  `busybox sh -c`,
  `taskset`,
  `chrt`,
  `ssh` with a spelled path word,
  and the wrappers it already held.
  Two forms stay unread:
  a script a shell reads from standard input
  (`bash <<< '/usr/bin/git commit'`),
  and a program that hands its command to a runtime or a host
  whose own wrapper installation the command text does not carry
  (`unshare`,
  `nsenter`,
  `chroot`,
  `systemd-cat`,
  `script`,
  `tmux`,
  the container runtimes,
  an interpreter).
  The analyzer README lists both.
- The guard's covered and undetected spellings and the plugin's setup stand in
  [`package/pi-plugin/guardrail/README.md`](../../package/pi-plugin/guardrail/README.md).
