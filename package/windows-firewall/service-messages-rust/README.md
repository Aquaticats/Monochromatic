# windows-firewall service messages

The messages the wfwc service and the programs that talk to it exchange:
the read channel for whoever is signed in,
the changing channel for an administrator with raised rights,
their version,
size limit and framing,
with no Windows call inside.

This crate belongs to piece 5 of the design G build:
[the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md).

## Channels

Both channels are local Windows named pipes and refuse clients from another computer.
`READ_PIPE_NAME` is `\\.\pipe\wfwc-read`.
`CHANGE_PIPE_NAME` is `\\.\pipe\wfwc-change`.

The read channel answers:

- `ReadState`:
  whether the service runs,
  whether refusals are recorded,
  and the count of older `wfwc` rules left alone for piece 7.
- `ReadStopped`:
  today's refused programs counted per program,
  direction and port.
- `ReadAnswers`:
  the stored answers with how long they still last and how many programs a folder holds.
- `ResolveWord`:
  turns a typed word into programs,
  folders or a reason,
  using the lists the caller last saw.
- `WaitUndecided`:
  waits for a refusal that no stored answer covers.

The changing channel accepts:

- `PutAnswer`,
  `DeleteAnswer` and `ChangeAnswer`:
  put,
  delete or change a stored answer.
- `OpenPort`:
  open a visitors port.
- `DeleteOtherRule` and `ChangeOtherRule`:
  remove or change a rule made by Windows or another program.
- `Undo`:
  take back the last change within one minute.
- `SwitchRecordingOn`:
  turn on recording refused connections.

Every changing request carries what the person saw
(`SeenTarget`,
a full stored `Rule`,
or a full `OtherRule`).
When that is no longer so,
nothing changes and the reply is `NotAsSeen`.

## Framing and limits

One message is a four-byte big-endian length followed by UTF-8 JSON.
Every message carries `PROTOCOL_VERSION`.
`MAX_MESSAGE_BYTES` bounds one encoded message and `MESSAGE_TIME_LIMIT_SECONDS`
bounds how long one client may take to send it or receive its reply.
Zero length,
an oversized length,
broken JSON and another version are refusals,
so one bad client neither stops the service nor another client.

## Checks

```sh
# package/windows-firewall/service-messages-rust/
cargo nextest run
```
