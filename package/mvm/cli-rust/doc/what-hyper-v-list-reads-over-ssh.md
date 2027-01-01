# What Hyper-V `list` reads over SSH

Unapproved and non-final.
**Written by Claude** on 2027-01-01.
It records what `mvm --backend hyper-v list` and `ls` do today,
with the source lines the Rust answer must follow.

## How the host is chosen

- `--host` is stripped by `splitGlobalFlags` in `package/mvm/cli/src/index-parsers.ts:348`,
  which keeps the last value before `--` (`:377` and `:389`).
- Without `--host`,
  `hostsForBackend` reads every entry that names `hyper-v`
  (`package/mvm/cli/src/backend/hosts/config.ts:379`,
  `:416`).
- `askEveryHost` calls it with `askAll: true` for a listing
  (`package/mvm/cli/src/backend/hosts/host-list.ts:307`).
- One host is the normal case and several hosts are asked together (`host-list.ts:315`).
- The hosts file path is the trimmed `MVM_HOSTS_FILE` resolved when set,
  else `<home>/.config/mvm/hosts.jsonc`
  (`package/mvm/cli/src/backend/hosts/config.ts:292`).
- Comments are removed before JSON parsing,
  aliases allow only letters,
  digits,
  dot,
  underscore and hyphen,
  and entries are sorted with `localeCompare` (`config.ts:75`,
  `:191`,
  `:237`).
- Missing and unreadable hosts files,
  unknown aliases,
  a host not offering the backend and an empty offering set each have their own sentence
  (`config.ts:338`,
  `:343`,
  `:400`,
  `:408`,
  `:421`).

## Which words `ssh` gets and where the socket lies

- `MVM_HOST_SSH_COMMAND` is a JSON array of non-empty strings,
  default `["ssh"]`
  (`package/mvm/cli/src/backend/hosts/ssh-command.ts:19`,
  `:89`).
- Idle seconds default to 60 from `MVM_HOST_CONNECTION_IDLE_SECONDS` (`ssh-command.ts:25`,
  `:43`).
- Command deadline defaults to 15000 ms from `MVM_HOST_COMMAND_TIMEOUT_MS` (`ssh-command.ts:31`,
  `:50`).
- Probe deadline defaults to 5000 ms from `MVM_HOST_PROBE_MS` (`ssh-command.ts:37`,
  `:56`).
- A set value of those three variables must be a whole number above zero (`ssh-command.ts:135`).
- The socket folder is `<$XDG_RUNTIME_DIR>/mvm-host-ssh`
  (`package/mvm/cli/src/backend/hosts/socket.ts:38`,
  `:180`).
- It needs an absolute `XDG_RUNTIME_DIR`,
  a path of at most 107 bytes including OpenSSH's 17-byte temporary suffix,
  no character in `% \t\n"'\\`,
  mode 0700 and this account as owner (`socket.ts:44`,
  `:49`,
  `:64`,
  `:171`,
  `:191`,
  `:208`).
- The socket name is the first 12 hex digits of SHA-256 of the alias,
  a hyphen,
  then the first 12 hex digits of SHA-256 of `JSON.stringify([alias, HOME ?? '', ssh config text])`
  (`socket.ts:94`,
  `:136`,
  `:247`,
  `:254`).
- A call over a kept connection gets
  `-o ControlPath=<socket> -o ControlMaster=no -o ProxyCommand=false -o LogLevel=DEBUG1 -o BatchMode=yes`
  (`ssh-command.ts:240`).
- The opener gets `-o ControlPath=<socket> -o ControlMaster=auto -o ControlPersist=<idle> -o BatchMode=yes`,
  `-o ConnectTimeout=10 -o ServerAliveInterval=5 -o ServerAliveCountMax=3`,
  then any reach options,
  `-T`,
  the alias,
  `--` and `echo` (`ssh-command.ts:208`,
  `:61`,
  `:66`,
  `:71`;
  `package/mvm/cli/src/backend/hosts/open-host-connection.ts:200`).
- A direct call gets `-o ControlPath=none -o ControlMaster=no -o BatchMode=yes` with the same three timing options,
  then reach options,
  `-T`,
  the alias and the command words (`ssh-command.ts:265`;
  `package/mvm/cli/src/backend/hosts/ssh-command-run.ts:276`).
- Every `ssh` run except the opener gets `-E <folder>/log-<uuid>` before its own words
  (`package/mvm/cli/src/backend/hosts/ssh-client.ts:107`).
- Before connecting,
  `hostReach` runs `ssh -G <alias>`,
  uses the printed `hostname`,
  `port` and `hostkeyalias`,
  and stays as before with no hostname or a proxy
  (`package/mvm/cli/src/backend/hosts/host-address-that-answers.ts:696`).
- It probes every usable address with TCP connections,
  retrying every 500 ms until the deadline,
  and hands `-o HostName=<address> -o HostKeyAlias=<name>` to `ssh`
  (`host-address-that-answers.ts:38`,
  `:698`).
- The opener runs in its own session and in a `systemd-run --user --scope` unit when one can be made
  (`open-host-connection.ts:139`,
  `:193`;
  `package/mvm/cli/src/backend/kept-ssh-connection-scope.ts:39`,
  `:133`).

## How a PowerShell text is encoded

- A command-line PowerShell script is UTF-16LE encoded and then base64 encoded
  as the word after `powershell -NoProfile -NonInteractive -EncodedCommand`
  (`package/mvm/cli/src/backend/hosts/host-files.ts:245`,
  `:266`;
  `package/mvm/cli/src/backend/hosts/host-powershell.ts:78`).
- `hostPowerShellCall` without input puts `STDIN_SCRIPT_BOOTSTRAP` on the command line,
  puts the real script as base64 UTF-8 on standard input followed by two newlines,
  and the bootstrap reads one line,
  decodes it and runs it with `exit [int](-not $?)` (`host-powershell.ts:31`,
  `:86`,
  `:93`,
  `:94`).
- A script handed input puts that one input line on standard input and the script itself in `-EncodedCommand`
  (`host-powershell.ts:67`,
  `:79`,
  `:93`).

## What the answer looks like and how it is read

- Notes are read in one host command that prints `F<TAB>name<TAB>base64` per `*.json` file
  and `L<TAB>base64` for the old `notes.json`
  (`package/mvm/cli/src/backend/hosts/host-note-files.ts:294`,
  `:300`).
- A failed read names the host,
  status and only the masked,
  end-quoted standard error
  (`host-note-files.ts:303`;
  `package/mvm/cli/src/backend/hosts/host-command-failure-detail.ts:53`).
- Every file line is base64 decoded as UTF-8 text,
  parsed as JSON,
  checked with `isHostNote`,
  warned and skipped when damaged,
  and required to be named `<attempt>.json`
  (`package/mvm/cli/src/backend/hosts/host-note.ts:138`;
  `package/mvm/cli/src/backend/hosts/host-note-damaged.ts:97`;
  `package/mvm/cli/src/backend/hosts/host-note-json.ts:105`).
- An old `notes.json` is read,
  each missing note is created in its own file exclusively,
  and the old file is removed when all moves succeeded (`host-note.ts:175`,
  `:213`,
  `:234`).
- States are asked in one PowerShell script built from the notes:
  ready notes look up `Get-VM -Id <machineId>`,
  making notes by their attempt folder,
  and each prints `STATE <attempt> <state>`
  (`package/mvm/cli/src/backend/hyper-v/operations.ts:237`).
- A failed state read prints
  `asking the state of the machines on host <alias> failed with status <n>: <trimmed stderr>`
  (`operations.ts:357`).
- States are parsed line by line:
  `ended` and `running` lower-case,
  every other word is `stopped` (`operations.ts:276`).
- A ready note whose state is `ended` is cleaned up with the cut-off clean-up script
  and its note is removed only when the clean-up proves it gone
  (`package/mvm/cli/src/backend/hosts/host-list.ts:62`,
  `:80`;
  `operations.ts:385`).
- Each remaining note becomes a row with the note name,
  state from the answer or `recorded`/`making`,
  provider `hyper-v`,
  region the alias and owner the note's computer
  (`host-list.ts:180`;
  `package/mvm/cli/src/list-command.ts:170`).
- A per-host failure is wrapped as `no host answered: host <alias>: <why>`
  (`host-list.ts:349`,
  `:352`).

## Deadlines and repeats

- Every host call has `MVM_HOST_COMMAND_TIMEOUT_MS` (15000 ms by default),
  except clean-up's 120000 ms (`operations.ts:399`) and connection drop's probe deadline
  (`ssh-command-run.ts:139`).
- A command that runs past its deadline ends with `HostNoAnswerError`:
  `host <alias> did not answer within <ms> ms; it may be asleep, off the network, or have its lid closed`,
  or,
  when an address answered during reach,
  `host <alias> answered at <address> but did not answer the command within <ms> ms`
  (`package/mvm/cli/src/backend/hosts/host-command-errors.ts:12`).
- A kept connection whose call was never sent
  (`session request failed`,
  `Control socket connect(`,
  `" does not exist`) is dropped and opened once more;
  a second failure after it was sent ends with
  `the kept SSH connection to host <alias> broke before the command answered; the command may still be running there, and its result is unknown`
  (`ssh-client.ts:176`,
  `:203`;
  `host-command-errors.ts:33`;
  `ssh-command-run.ts:415`).
- A connection that breaks after sending drops its socket and names the same broke sentence
  (`ssh-command-run.ts:456`).
- When the opener left no socket,
  the call runs directly in the same call (`ssh-command-run.ts:400`).
- When the socket folder cannot be used,
  the call ends with `no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path`
  (`ssh-command-run.ts:213`).
