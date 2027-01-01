/**
 Running commands in, moving files in and out of, and streaming output from one
 Linux machine on a Hyper-V host, through the PowerShell TCP relay the evidence
 page describes.

 The relay is a PowerShell `TcpClient` loop on the host's loopback, held by a
 live SSH session to the host. The guest's SSH client talks to it through
 `ProxyCommand=ssh -o BatchMode=yes <alias> -W 127.0.0.1:<port>`. While a
 command runs the relay session must stay alive: when it ends in the middle of a
 command this code says so instead of answering a wrong exit code.

 @module
 */

export {
  guestAddressOf,
  machinePrivateKeyPath,
  readyNoteOf,
} from './machine-lookup.ts';
export {
  NO_RELAY_LISTENING,
  RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  parseRelayListening,
  relayScript,
  type RelayListening,
} from './relay-script.ts';
export {
  startRelay,
  type HyperVRelay,
} from './relay-session.ts';
export {
  guestCommandLine,
  guestSshCommand,
  guestSshOptions,
  HyperVRelayEndedError,
  runGuestSsh,
  sshConnectionFailedText,
  type GuestSshRunAnswer,
} from './guest-ssh.ts';
export {
  findGuestAddress,
  guestAddressLookupScript,
  parseGuestAddressLookup,
  type GuestAddressLookup,
} from './guest-address.ts';
export {
  HYPER_V_SSH_READY_MILLISECONDS,
  waitForHyperVSshReady,
} from './guest-readiness.ts';
export {
  hyperVExec,
  hyperVStreamExec,
} from './machine-command.ts';
export {
  hyperVPullFile,
  hyperVPushFile,
} from './machine-files.ts';
