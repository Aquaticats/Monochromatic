# pCloud console client 2.0.1 aborts with `free(): invalid size` when `finalize` stops the daemon

Unapproved and non-final:
written by a Claude Code session on 2026-12-15 from its own runs on this workstation.
The owner has reviewed nothing here.

## Symptom

`echo finalize | pcloudcc --commands_only` stops the running daemon and then aborts itself:

```text
# journal of pcloud.service, 2026-12-15T15:59:18-05:00
> Finalize failed. return is 0 and message is <bytes that are no text>
free(): invalid size
pcloud.service: Control process exited, code=exited, status=134/n/a
pcloud.service: Failed with result 'exit-code'.
```

As the unit's `ExecStop=`,
it leaves the unit `failed` after every stop,
writes a core dump,
and adds a fatal signal to this machine's hardware error watch.

## Root cause

The daemon ends inside its answer to the command,
so no answer is ever sent
([`pclsync_lib.cpp` lines 232 to 235](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/pclsync_lib.cpp#L232-L235)):

```cpp
// pCloudCC/pclsync_lib.cpp
int clib::pclsync_lib::finalize (const char* path, void * rep) {
  psync_destroy();
  exit(0);
}
```

The caller reads no length and returns -6 without setting either output
([`overlay_client.c` lines 163 to 167](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/poverlay_linux/overlay_client.c#L163-L167)).
`finalize()` declared both without a value,
prints them,
and frees the pointer
([`control_tools.cpp` lines 51 to 60](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/control_tools.cpp#L51-L60)):

```cpp
// pCloudCC/control_tools.cpp
int ret;
char* errm;
if (SendCall(FINALIZE, "", &ret, &errm))
  std::cout << "Finalize failed. return is " << ret<< " and message is "<<errm << std::endl;
// ...
free(errm);
```

The daemon itself is not harmed:
its exit status read 0 each time,
and its database listed no pending upload afterwards.

## Verification

Version under test:
upstream commit `980d2cadf670` with the fork's build fixes and pull request 209.
Three stops,
at 15:59:18,
16:00:30 and 16:02:15 on 2026-12-15,
each printed `free(): invalid size`.

With the fix installed,
the stop of 2026-12-15T16:15:07-05:00 left the unit `inactive` where each earlier stop left it `failed`.

## Verified workarounds

The fork's commit `fix(control_tools): never free an unset pointer when the daemon exits without an answer`
gives both outputs a value,
counts no answer to `finalize` as success,
and returns what the functions declare.
Tradeoff:
a daemon that dies for another reason while it is being asked to finalize is also reported as `Exiting ...`.

## What does not work

Reading the message of a failed command:
the linked `SendCall()` assigns the text to its own parameter
([line 178](https://github.com/pCloud/console-client/blob/980d2cadf670f1b14642c7dbe015f95bd2306175/pCloudCC/lib/poverlay_linux/overlay_client.c#L178)),
so the caller never receives it.
The fix prints `(none)` there and does not change that function.

## Upstream filing decision

Nothing is filed.
[Upstream's issue 51](https://github.com/pCloud/console-client/issues/51),
open since 2018-04-01,
already reports the abort,
with a second report under it in the comments;
neither names the cause.
The cause and the fork's commit would be new to that thread.
Commenting there puts the owner's account in public and is the owner's decision.
