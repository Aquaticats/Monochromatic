# windows-firewall service messages

The messages the wfwc service and the programs that talk to it exchange:
the read channel for whoever is signed in,
the changing channel for an administrator with raised rights,
their version,
size limit and framing,
and the Windows client side that connects safely.

[The commands](../command-app/README.md) and [the service](../service-app/README.md) use it.

## Channels

Both channels are local Windows named pipes and refuse clients from another computer.
`READ_PIPE_NAME` is `\\.\pipe\wfwc-read`.
`CHANGE_PIPE_NAME` is `\\.\pipe\wfwc-change`.

The read channel answers:

- `ReadState`:
  whether the service runs,
  whether refusals are recorded,
  the last change with its time,
  whether undo can still take it,
  what changed and what undo brings back (`UndoAfter`,
  defaulting to not recorded from an older service),
  and the count of rules and folders this `wfwc` left as they were for piece 7.
- `ReadTakeoverKept` reads the kept rules and folders with their reason kinds over the read channel,
  as plain message values.
- `ReadStopped`:
  today's refused programs counted per program,
  direction,
  protocol and port,
  with `left_out_count` saying how many rows the limit left out,
  and each entry keeping its distinct `ports` up to a small limit with `ports_truncated` saying when more were seen.
- `ReadAnswers`:
  the stored answers with how long they still last and how many programs a folder holds.
- `ResolveWord`:
  turns a typed word into programs,
  folders or a reason,
  using the lists the caller last saw.
- `ReadWaitingProgram`:
  returns the rows waiting on one port and protocol,
  with a row whose program Windows will not name kept as a row with no program path.
  Only the port,
  the program path when known and the Windows service names go over the channel.

The changing channel accepts:

- `PutAnswer`,
  `DeleteAnswer` and `ChangeAnswer`:
  put,
  delete or change a stored answer.
- `PutAnswerOverRules`:
  put a program allow answer and delete every seen whole-program blocking rule as one change.
- `OpenPort` and `OpenPortOverRule`:
  open a visitors port,
  with `OpenPortOverRule` removing one blocking rule in the same change.
- `DeleteOtherRule` and `ChangeOtherRule`:
  remove or change a rule made by Windows or another program.
- `Undo`:
  take back the last change within one minute,
  carrying the moment undo was typed and the change it showed.
- `ConfirmPendingQuestion`:
  submit the stored answer of one pop-up question as a person's change.
- `SwitchRecordingOn`:
  turn on recording refused connections.

Every changing request carries what the person saw
(`SeenTarget`,
a full stored `Rule`,
or a full `OtherRule`).
`OtherRule` carries `managed` when whoever manages the PC set that rule.
When that is no longer so,
nothing changes and the reply is `NotAsSeen`.

A successful change replies `Changed` with the remaining undo time and a list of conflict notices,
so a command can report a block that wins over an opened port for a blocked listening program.
A slow folder search sends `StillSearching { found }` replies before the final reply.
The client keeps reading until a reply is not `StillSearching`.
A missing pipe is reported quickly as `ClientError::NotRunning`,
a full service as `ClientError::Busy`,
and a connected service that does not answer as `ClientError::TimedOut`.
There is no `WaitUndecided` request:
the service itself will start the pop-up window,
and the question arises inside the service.

## Framing and limits

One message is a four-byte big-endian length followed by UTF-8 JSON.
Every message carries `PROTOCOL_VERSION`.
`MAX_MESSAGE_BYTES` bounds one encoded message and `MESSAGE_TIME_LIMIT_SECONDS`
bounds how long one client may take to send it or receive its reply.
Zero length,
an oversized length,
broken JSON and another version are refusals,
so one bad client neither stops the service nor another client.

## Windows client

On Windows the crate exports `connect_read`,
`connect_change`,
`PipeConnection`,
`call_read`,
`call_change` and `call_change_with_progress`.
Connecting uses identification-only security so a false server cannot act as the caller.
The client refuses a pipe whose owner is not the system account or administrators,
and connects,
sends and reads with overlapped calls bounded by the time limit.
The shared overlapped stream and pipe creation in `pipe_io` serve the service,
this client and the console's private raised pipe alike.

## Speed test

`tests/time_grows_with_message_size.rs` times `decode_server_message` over one stopped-list reply
carrying many refused entries,
at one count and at four times that count.
A reply's length is the service's,
not the caller's,
so the growth of thread processor time is measured against the helper's bound of eight.
Five runs on 2026-12-25 on a rented Google Cloud machine (4 vCPUs,
c3-standard-4,
16 GiB,
Intel Xeon Platinum 8481C CPU @ 2.70 GHz)
measured 3.97 to 4.01 times for four times the entries.

## Checks

```sh
# package/windows-firewall/service-messages-rust/
cargo nextest run
```
