# virtio-win XP vioser.sys 52.71.104.9400 crashes ReactOS 0.4.17-dev-1443-ga9f9b6b on shutdown, and qemu-ga 7.6.2 stays silent after a forced stop

## Status

Unapproved and non-final.
Done and checked:
both behaviours were reproduced under `mvm` on 2026-12-19 against
ReactOS build `0.4.17-dev-1443-ga9f9b6b` (`a9f9b6b3564265852255ed984eca1db303a785bb`),
its cached template `template-reactos-0.4.17-dev-1443-ga9f9b6b.qcow2`
(SHA-256 `9d4e5e5340dc51380927c59d75c2cdbde3e1088b50588c656d4ea40c62d543b3`),
the pinned `vioser.sys` from `virtio-win.iso`
(SHA-256 `437ba2b7eed72d2fb7a46bd3e65f9f201a33ee5942ee2acf06d5eafaaf5d7e85`),
and guest agent 7.6.2 whose binary reports `FileVersion 7.6.2`
and was built from `/builddir/build/BUILD/qemu-2.9.0/`.
The shutdown stop screen was mapped to `vioser.sys` and its source,
the silent agent was reproduced from its `qga.state` and `qemu-ga.log`,
and deleting `qga.state` was verified to recover the clone.
Every external source link in this record was opened in `agent-browser`
on 2026-12-19 and its quoted lines were read from the page.
Duplicate searches were run against ReactOS Jira,
the virtio-win GitHub issues and the QEMU GitLab issues.
Open:
no upstream patch or prototype was built or verified,
nothing was posted upstream,
no reproduction repository was created,
and other ReactOS builds and other `vioser.sys` versions were not tested.

## Symptom

### A ReactOS guest with `vioser.sys` loaded crashes when it shuts down

A ReactOS guest made from the template and answering commands through the guest agent was asked to shut down:

```sh
# host shell, from the repository root
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-vi-shutdown -- shutdown -s -t 0
```

The command never returned.
After about 15 seconds the stop screen named `vioser.sys`:

```text
# mvm screenshot of the guest after shutdown -s -t 0
*** STOP: 0x0000007E (0xFFFFFFFFC0000005,0xFFFFF88074F17907,0xFFFFF88075B36600,0xFFFFF88075B35FE0)

***   vioser.sys - Address FFFFF88074F17907 base at FFFFF88074F12000, DateStamp
546c5a08
```

The guest stayed running on that screen until it was destroyed from the host.
`mvm exec` had already reported `the guest agent in mvm-reactos-vi-shutdown did not answer a status request`
before the client was stopped at its 90 second bound.

### A clone of a forced-stopped guest reaches the desktop without a guest agent

A guest was created from the template,
ran several `mvm exec` commands,
and was stopped by force from the host.
Its disk was copied into a second guest and booted.
The clone reached the desktop and showed a `cmd.exe` window in the taskbar,
but the host never got an answer from the guest agent:

```text
# mvm create --from the forced-stopped guest
[info] ... [waitForGuestAgent] waiting for guest agent on reactos-vi-clone4...
mvm: guest agent on reactos-vi-clone4 did not respond within 300s

# mvm exec reactos-vi-clone4 -- ver
mvm: No answer to guest-file-open came back from the guest agent in mvm-reactos-vi-clone4 (libvirt waited up to 60 seconds). virsh reported: error: Guest agent is not responding: QEMU guest agent is not connected
```

The same failure appeared in the live run of 2026-12-19 on guest `ros-e`,
which timed out after 301.4 seconds with the identical `QEMU guest agent is not connected` error.
A guest made from the template answers in under a minute.
Inside the reproduced clone,
`C:\mvm\qemu-ga.log` held this pair of lines,
repeated about every two seconds:

```text
1797652049.593750: critical: error loading persistent state from path: C:\ProgramData\qemu-ga/qga.state, Key file contains line '@echo off' which is not a key-value pair, group, or comment
1797652049.593750: critical: failed to load persistent state
```

## Root cause

The two behaviours have different causes and are not one defect.
The shutdown crash is a teardown order between ReactOS's power manager and `vioser.sys`.
The silent agent is a corrupt qemu-ga persistent state file after an unclean stop.

### Shutdown crash: ReactOS powers down the parent FDO before its child PDO

The `vioser.sys` selected by `mvm` is the XP/Server 2003 amd64 driver from
`virtio-win.iso` (`package/mvm/cli/src/reactos-guest-files.ts:65-85`).
Its `vioser.inf` states `DriverVer=11/19/2014,52.71.104.9400`,
and the PE timestamp is 2014-11-19 03:51:20.
The stop screen's exception address is `0x5907` bytes into the loaded image
(`0xFFFFF88074F17907` minus base `0xFFFFF88074F12000`).
With the PE preferred image base `0x10000`,
that is preferred address `0x15907`:

```asm
; vioser.sys, .text preferred address 0x15907, RVA 0x5907
15907: 39 51 20   cmp    DWORD PTR [rcx+0x20],edx
```

That instruction is the first check of `virtqueue_detach_unused_buf(struct virtqueue *_vq)`:

```c
// VirtIO/VirtIORing.c:655-669
void *virtqueue_detach_unused_buf(struct virtqueue *_vq)
{
    struct vring_virtqueue *vq = to_vvq(_vq);
    unsigned int i;
    void *buf;

    START_USE(vq);

    for (i = 0; i < vq->vring.num; i++) {
```

Source:
[VirtIORing.c lines 655 to 669][vioser-ring-655].
The `0xC0000005` is a read at `[rcx+0x20]` with `rcx` equal to the queue pointer argument,
so the caller passed a null `struct virtqueue *`.

The parent function driver owns the control queues and the per-port queues.
On power-down its `EvtDeviceD0Exit` drains the control queue and then deletes every queue,
nulling each saved pointer:

```c
// vioserial/sys/Device.c:513-556
static void DeleteQueue(struct virtqueue **ppq)
{
    ...
        *ppq = NULL;
    ...
}

VOID VIOSerialShutDownAllQueues(IN WDFOBJECT WdfDevice)
{
    ...
    if (pContext->isHostMultiport)
    {
        DeleteQueue(&pContext->c_ivq);
        DeleteQueue(&pContext->c_ovq);
    }

    nr_ports = pContext->consoleConfig.max_nr_ports;
    for (i = 0; i < nr_ports; i++)
    {
        if (pContext->in_vqs && pContext->in_vqs[i])
        {
            DeleteQueue(&(pContext->in_vqs[i]));
        }
```

Source:
[Device.c lines 513 to 556][vioser-device-513].

```c
// vioserial/sys/Device.c:629-647
NTSTATUS
VIOSerialEvtDeviceD0Exit(
    IN WDFDEVICE Device,
    IN WDF_POWER_DEVICE_STATE TargetState
    )
{
    PPORTS_DEVICE pContext = GetPortsDevice(Device);
    ...
    while (buf = (PPORT_BUFFER)virtqueue_detach_unused_buf(pContext->c_ivq))
    {
        VIOSerialFreeBuffer(buf);
    }

    VIOSerialShutDownAllQueues(Device);
```

Source:
[Device.c lines 629 to 647][vioser-device-629].

The child raw PDO for the serial port has its own D0Exit,
which drains the port's input queue through the parent's `in_vqs` array:

```c
// vioserial/sys/Port.c:1343-1371
VIOSerialPortEvtDeviceD0Exit(
    IN WDFDEVICE Device,
    IN WDF_POWER_DEVICE_STATE TargetState
    )
{
    PVIOSERIAL_PORT Port = RawPdoSerialPortGetData(Device)->port;
    ...
    while (buf = (PPORT_BUFFER)virtqueue_detach_unused_buf(GetInQueue(Port)))
    {
        VIOSerialFreeBuffer(buf);
    }
```

Source:
[Port.c lines 1343 to 1371][vioser-port-1343].

`GetInQueue` reads the array entry that the parent's D0Exit just nulled:

```c
// vioserial/sys/vioser.h:302-315
GetInQueue (
    IN PVIOSERIAL_PORT port
)
{
    PPORTS_DEVICE    pContext = NULL;
    ASSERT (port);
    ASSERT (port->BusDevice);
    pContext = GetPortsDevice(port->BusDevice);
    ASSERT (pContext->in_vqs);
    return pContext->in_vqs[port->PortId];
};
```

Source:
[vioser.h lines 302 to 315][vioser-header-302].

ReactOS's shutdown path is what calls the parent D0Exit first.
`PopShutdownSystem` calls `PopSetSystemPowerState`:

```c
// ntoskrnl/po/poshtdwn.c:189-216
    switch (SystemAction)
    {
        case PowerActionShutdownReset:
            ...
            PopSetSystemPowerState(PowerSystemShutdown, SystemAction);
            HalReturnToFirmware(HalRebootRoutine);
            break;
        ...
        case PowerActionShutdownOff:
            ...
            PopSetSystemPowerState(PowerSystemShutdown, SystemAction);
            PopShutdownHandler();
```

Source:
[poshtdwn.c lines 189 to 216][reactos-shutdown-189].

`PopSetSystemPowerState` traverses the device tree with the action `PopSetSystemPowerStateTraverse`:

```c
// ntoskrnl/po/power.c:362-379
    /* Query for system power change */
    IopInitDeviceTreeTraverseContext(&Context,
                                     IopRootDeviceNode,
                                     PopQuerySystemPowerStateTraverse,
                                     &PowerContext);

    Status = IopTraverseDeviceTree(&Context);
    ...
    /* Set system power change */
    IopInitDeviceTreeTraverseContext(&Context,
                                     IopRootDeviceNode,
                                     PopSetSystemPowerStateTraverse,
                                     &PowerContext);

    IopTraverseDeviceTree(&Context);
```

Source:
[power.c lines 362 to 379][reactos-power-362].

For each device node,
that action sends a synchronous `IRP_MN_SET_POWER` of type system power and waits for it to complete:

```c
// ntoskrnl/po/power.c:212-250
NTSTATUS
PopSendSetSystemPowerState(PDEVICE_OBJECT DeviceObject, SYSTEM_POWER_STATE SystemState, POWER_ACTION PowerAction)
{
    ...
    IrpSp = IoGetNextIrpStackLocation(Irp);
    IrpSp->MinorFunction = IRP_MN_SET_POWER;
    IrpSp->Parameters.Power.Type = SystemPowerState;
    IrpSp->Parameters.Power.State.SystemState = SystemState;
    IrpSp->Parameters.Power.ShutdownType = PowerAction;

    Status = PoCallDriver(DeviceObject, Irp);
    if (Status == STATUS_PENDING)
    {
        KeWaitForSingleObject(&Event,
                              Executive,
                              KernelMode,
                              FALSE,
                              NULL);
        Status = IoStatusBlock.Status;
    }

    return Status;
}
```

Source:
[power.c lines 212 to 250][reactos-power-212].

```c
// ntoskrnl/po/power.c:293-328
    Status = PopSendSetSystemPowerState(TopDeviceObject,
                                        PowerStateContext->SystemPowerState,
                                        PowerStateContext->PowerAction);
    if (!NT_SUCCESS(Status))
    {
        DPRINT1("Device '%wZ' failed IRP_MN_SET_POWER\n", &DeviceNode->InstancePath);
    }
```

Source:
[power.c lines 293 to 328][reactos-power-293].

The traversal is pre-order:
it runs the action on a device node,
then goes straight down to that node's child before any sibling:

```c
// ntoskrnl/io/pnpmgr/devnode.c:402-411
IopFindNextDeviceNodeForTraversal(
    _In_ PDEVICETREE_TRAVERSE_CONTEXT Context)
{
    /* If we have a child, simply go down the tree */
    if (Context->DeviceNode->Child != NULL)
    {
        ASSERT(Context->DeviceNode->Child->Parent == Context->DeviceNode);
        Context->DeviceNode = Context->DeviceNode->Child;
        return STATUS_SUCCESS;
    }
```

Source:
[devnode.c lines 402 to 411][reactos-devnode-402].

```c
// ntoskrnl/io/pnpmgr/devnode.c:446-473
    /* Start from the specified device node */
    Context->DeviceNode = Context->FirstDeviceNode;

    /* Traverse the device tree */
    do
    {
        DeviceNode = Context->DeviceNode;
        ...
        /* Call the action routine */
        Status = (Context->Action)(DeviceNode, Context->Context);
        if (NT_SUCCESS(Status))
        {
            /* Find next device node */
            ASSERT(Context->DeviceNode == DeviceNode);
            Status = IopFindNextDeviceNodeForTraversal(Context);
        }
```

Source:
[devnode.c lines 446 to 473][reactos-devnode-446].

A bus driver's FDO is the parent node of the raw PDOs it reports through its child list.
`VIOSerialShutDownAllQueues` therefore runs for the vioser FDO before
`VIOSerialPortEvtDeviceD0Exit` runs for the port PDO.
The parent nulls `in_vqs[port->PortId]` in `DeleteQueue`,
and the child passes that null to `virtqueue_detach_unused_buf`,
which dereferences it.
The fault is in the child D0Exit,
after the parent teardown,
not in the multiport-absent case of virtio-win issue 1704:
the guest agent answered and the child `VIOSerialPort` device was present in the guest's registry,
so the control queues had been created and used.

### Silent agent: qemu-ga exits on a corrupt `qga.state` left by the forced stop

The guest agent binary in the template is 7.6.2,
built from QEMU 2.9.0
(`qemu-ga/guest-agent-command-state.c` and the build path `/builddir/build/BUILD/qemu-2.9.0/...` are in the binary).
It saves one persistent value,
a file-descriptor counter,
in `qga.state` under its state directory:

```c
// qga/main.c:1401-1403
    s->pstate_filepath = g_strdup_printf("%s/qga.state", config->state_dir);
    s->state_filepath_isfrozen = g_strdup_printf("%s/qga.state.isfrozen",
                                                 config->state_dir);
```

Source:
[qga/main.c lines 1401 to 1403][qemu-1401].

Every `guest-file-open` allocates a handle through `ga_get_fd_handle`,
which increments `fd_counter` and rewrites the state file:

```c
// qga/commands-win32.c:102-117
static int64_t guest_file_handle_add(HANDLE fh, Error **errp)
{
    GuestFileHandle *gfh;
    int64_t handle;

    handle = ga_get_fd_handle(ga_state, errp);
    if (handle < 0) {
        return -1;
    }
```

Source:
[commands-win32.c lines 102 to 117][qemu-commands-102].

```c
// qga/commands-win32.c:153-197
int64_t qmp_guest_file_open(const char *path, bool has_mode,
                            const char *mode, Error **errp)
{
    ...
    fd = guest_file_handle_add(fh, errp);
    if (fd < 0) {
        CloseHandle(fh);
        error_setg(errp, "failed to add handle to qmp handle table");
        return -1;
    }
```

Source:
[commands-win32.c lines 153 to 197][qemu-commands-153].

```c
// qga/main.c:876-901
int64_t ga_get_fd_handle(GAState *s, Error **errp)
{
    int64_t handle;

    g_assert(s->pstate_filepath);
    ...
    handle = s->pstate.fd_counter++;
    ...
    if (!write_persistent_state(&s->pstate, s->pstate_filepath)) {
        error_setg(errp, "failed to commit persistent state to disk");
        return -1;
    }

    return handle;
}
```

Source:
[qga/main.c lines 876 to 901][qemu-876].

`write_persistent_state` serialises the keyfile and writes it with `g_file_set_contents`:

```c
// qga/main.c:767-804
static gboolean write_persistent_state(const GAPersistentState *pstate,
                                       const gchar *path)
{
    ...
    g_file_set_contents(path, data, data_len, &gerr);
    if (gerr) {
        g_critical("failed to write persistent state to %s: %s",
                    path, gerr->message);
        ret = false;
        goto out;
    }
```

Source:
[qga/main.c lines 767 to 804][qemu-767].

`mvm exec` in a ReactOS guest opens a command file through the guest agent
for every command and closes it before running it:

```ts
// package/mvm/cli/src/reactos-command-file.ts:136-153
  const file = await openGuestFile({
    domain,
    mode: 'wb',
    path,
  },);
  const written = await file.write(data,);
  ...
  await file.close();
```

Source:
[reactos-command-file.ts lines 136 to 153](package/mvm/cli/src/reactos-command-file.ts#L136-L153).

Each such command therefore makes qemu-ga rewrite `C:\ProgramData\qemu-ga\qga.state`,
and the command then deletes its command file.
On a guest that was stopped by force shortly after `mvm exec` commands,
the state file on disk was 25 bytes containing the beginning of a deleted command file rather than the keyfile:

```text
@echo off\r\necho mvm-exec-
```

The sibling `C:\ProgramData\QEMU-GA` directory held many deleted long-file-name entries from its state rewrites,
and the surviving `qga.state` entry pointed at a cluster holding that command-file text.
A guest stopped before those extra commands had the valid state:

```text
[global]
fd_counter=1001
```

At startup qemu-ga reads that file before it opens the virtio-serial channel.
A parse error is fatal:

```c
// qga/main.c:806-874
static gboolean read_persistent_state(GAPersistentState *pstate,
                                      const gchar *path, gboolean frozen)
{
    ...
    keyfile = g_key_file_new();
    g_key_file_load_from_file(keyfile, path, 0, &gerr);
    if (gerr) {
        g_critical("error loading persistent state from path: %s, %s",
                   path, gerr->message);
        ret = false;
        goto out;
    }
```

Source:
[qga/main.c lines 806 to 874][qemu-806].

```c
// qga/main.c:1274-1279
    /* load persistent state from disk */
    if (!read_persistent_state(&s->pstate,
                               s->pstate_filepath,
                               ga_is_frozen(s))) {
        g_critical("failed to load persistent state");
        return EXIT_FAILURE;
    }
```

Source:
[qga/main.c lines 1274 to 1279][qemu-1274].

The channel opens only after the state load succeeds:

```c
// qga/main.c:1303-1308
    s->main_loop = g_main_loop_new(NULL, false);

    if (!channel_init(ga_state, config->method, config->channel_path,
                      socket_activation ? FIRST_SOCKET_ACTIVATION_FD : -1)) {
        g_critical("failed to initialize guest agent channel");
        return EXIT_FAILURE;
    }
```

Source:
[qga/main.c lines 1303 to 1308][qemu-1303].

Thus qemu-ga exits before it ever opens `\\.\Global\org.qemu.guest_agent.0`.
The agent's log loop in the template restarts it every few seconds:

```ts
// package/mvm/cli/src/reactos-first-logon-cd.ts:128-135
export function agentLoopCommandFile(): string {
  return [
    '@echo off',
    ':again',
    `${AGENT_FOLDER}\\qemu-ga.exe -l ${AGENT_FOLDER}\\qemu-ga.log`,
    'ping -n 3 127.0.0.1 > nul',
    'goto again',
```

Source:
[reactos-first-logon-cd.ts lines 128 to 135](package/mvm/cli/src/reactos-first-logon-cd.ts#L128-L135).

The loop explains both the `cmd.exe` window in the taskbar and the repeated log lines every two seconds:
the agent process is alive only between failures,
so QEMU reports `QEMU guest agent is not connected` and the host never receives an answer.

The only file whose content was lost here is `qga.state`;
its later state rewrite was not durable when the guest was killed moments after the last `mvm exec`,
and the directory entry survived while the cluster still held the freed command file's bytes.
The clean template boot had been followed by a graceful shutdown during the bake,
which flushed files before the template was saved.
The forced stop in the live run and in this reproduction did not.

## Verification

Versions under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`
(commit `a9f9b6b3564265852255ed984eca1db303a785bb`),
`vioser.sys` and `vioser.inf` from `virtio-win.iso` with the SHA-256 values pinned in `package/mvm/cli/src/reactos-guest-files.ts`,
QEMU guest agent 7.6.2 built from QEMU 2.9.0,
host QEMU 11.1.4 and libvirt local session backend,
through `mvm` on `main`.

### Reproduce the shutdown crash

Start a guest and confirm the agent answers:

```sh
# host shell, from the repository root
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos reactos-vi-a
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-vi-a -- ver
```

Ask the guest to shut down and wait for its screen:

```sh
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-vi-a -- shutdown -s -t 0
mise run //package/mvm/cli:run -- --backend libvirt screenshot reactos-vi-a crash.png
```

The expected failure is the `0x0000007E` stop screen naming `vioser.sys`,
with the faulting address `base + 0x5907`.
This was reproduced once,
on `reactos-vi-shutdown`,
and the guest remained running on that screen until destroyed.

Patterns that work cleanly:

- A guest created from the template answers `guest-ping` and `ver` in under a minute.
- Destroying that guest from the host with `mvm destroy` ends it without guest shutdown,
  so `vioser.sys` D0Exit does not run in the guest.
- The template's install machine shuts down cleanly during baking before the next boot loads `vioser.sys`,
  so the bake completes.

Patterns that fail:

- Any guest-initiated shutdown or restart after `vioser.sys` is loaded runs this path;
  the single shutdown run here produced the stop screen.

### Reproduce the silent clone and inspect `qga.state`

The current `main` refuses `mvm create --from` a ReactOS source,
so the reproduction used a diagnostic source record whose `meta.json` had
`image: "reactos"` and a non-ReactOS `osFamily` only to pass the refusal;
the clone code still resolved the ReactOS guest config and domain XML.
The guest ran three `mvm exec` commands and was then stopped by force from the host immediately after the last command,
while a hard link saved the overlay's inode for inspection.

In the stopped source disk,
`ProgramData/QEMU-GA/qga.state` was 25 bytes:

```text
@echo off\r\necho mvm-exec-
```

A clone from that disk reached the desktop and timed out after 302 seconds with no guest agent.
Offline extraction of the clone's `C:\mvm\qemu-ga.log` gave the two
repeated critical lines quoted in the Symptom section.
A guest stopped before the extra commands had the valid
`[global]` / `fd_counter=1001` state and cloned successfully in 45 seconds.

Patterns that work cleanly:

- A clone from a guest whose `qga.state` is valid answers `guest-ping` and
  completes `mvm create --from` in about 43 to 45 seconds.
- A clone whose `qga.state` is absent also answers,
  because qemu-ga recreates defaults when `stat` returns `ENOENT` at `qga/main.c:816-852`.
- Deleting `qga.state` before booting the corrupted disk produced a working clone in 50 seconds.

Patterns that fail:

- A clone whose `qga.state` is present but unparsable restarts qemu-ga every two seconds and never opens the channel;
  `mvm exec` reports `QEMU guest agent is not connected`.

## Verified workarounds

### Shutdown crash

The working workaround is the one `mvm` already follows:
never ask a ReactOS guest with `vioser.sys` loaded to shut down or restart,
and destroy it from the host instead.
The template bake's own clean shutdown happens before `vioser.sys` binds on the next boot,
so that path is safe.
Tradeoff:
a destroyed guest's disk is not cleanly unmounted,
which is why `mvm create --from` and `mvm run --from` refuse a ReactOS source.

### Silent agent after a forced stop

Delete `C:\ProgramData\QEMU-GA\qga.state` so qemu-ga recreates it with default values on startup.
On a running guest,
make `mvm exec <guest> -- "del C:\ProgramData\QEMU-GA\qga.state"` the last command before the forceful stop.
For a disk already stopped,
remove the file offline before booting it.
This was verified by deleting the corrupt file from the forced-stop disk and cloning it:
the clone answered in 50 seconds.
Tradeoff:
`fd_counter` resets to its default,
so an old handle number could be issued again after an agent restart;
handles belong to the dead agent process anyway,
and the counter exists only to avoid reusing an old handle
for a file the same agent still holds.

## What does not work

- Waiting longer for the silent clone does not help:
  qemu-ga exits on every restart before the channel opens,
  and the log repeats every two seconds.
- Running `mvm exec` on the silent clone cannot delete `qga.state`,
  because every guest command path goes through the agent that is not connected.
- Cloning the forced-stopped ReactOS guest through `mvm create --from` is refused by `mvm` on `main`;
  the diagnostic source-record bypass was used only to reproduce the external behaviour and is not a supported route.
- A newer 2026 `vioser` change for missing multiport (issue 1704) guards the parent's null `c_ivq`;
  it does not change the child D0Exit call or the parent-first teardown order observed here.

## Upstream filing decision

`.out-of-scope/` was checked on 2026-12-19 and has no entry for ReactOS,
QEMU,
virtio-win,
GLib or guest agents.

Duplicate and prior-art searches on 2026-12-19:

- ReactOS Jira,
  project `CORE`,
  JQL `text ~ "vioser"`,
  `text ~ "vioserial"`,
  `text ~ "virtio serial"`,
  `text ~ "virtio" AND text ~ "shutdown"`,
  `text ~ "virtio" AND text ~ "power"`,
  `text ~ "qga.state"`,
  `text ~ "guest agent" AND text ~ "shutdown"`,
  and `summary ~ "virtio"`:
  no matching report.
  Hits were unrelated (`CORE-12695` is `viostor` boot,
  `CORE-10056` is VirtualBox additions,
  `CORE-14064` asks to ship VirtIO drivers).
- virtio-win GitHub issues:
  [issue 1704][virtio-1704] (closed) reports a `0x7E`/`0xC0000005` at `VIOSerialEvtDeviceD0Exit` on a device without
  `VIRTIO_CONSOLE_F_MULTIPORT`,
  where `c_ivq` itself is null;
  this is a different null queue path.
  [issue 84][virtio-84] (closed) reports a different `0x9F`/`0x50` shutdown race.
  Searches for `qemu-ga state`,
  `persistent state`,
  `ReactOS`,
  `D0Exit` and `shutdown ReactOS` found no report of the corrupt `qga.state` or the ReactOS power-order crash.
- QEMU GitLab issues,
  `qemu-project/qemu`:
  `qga.state`,
  `persistent state qemu-ga`,
  `qemu-ga statedir`,
  `qemu-ga ReactOS` returned no relevant report;
  `qemu-ga windows corrupt` and `qemu-ga state` returned unrelated results
  (PCIe livelock,
  guest-ssh privilege escalation,
  shutdown service ordering).
- Work in progress:
  the `vioserial` commits after the XP build date were read;
  the 2026 commits guard missing control queues for issue 1704 and do not touch the child D0Exit order.
   No branch,
  PR or open issue claims this ReactOS crash or the corrupt-state startup failure.

The six-constraint check:

1. Upstream's fault:
   yes for the shutdown crash on ReactOS's side,
   because ReactOS's power-down traversal sends the parent FDO power IRP before its child PDO;
   the driver also relies on child-before-parent teardown and does not guard the null `in_vqs` entry.
    For the silent agent,
   the fatal exit on a corrupt state file is qemu-ga's documented code path,
   while the corrupt bytes come from ReactOS's non-durable forced-stop flush.
2. Upstream can fix it:
   yes.
    ReactOS can traverse power-down in the child-before-parent order or make the WDF/power path hold child power
   references until the child completes;
   vioser can guard the queue pointer
   or defer `ShutDownAllQueues`;
   qemu-ga can treat a parse error like a missing state file and reset defaults instead of exiting.
3. They support the use case:
   yes.
    ReactOS accepts Windows drivers on KVM,
   virtio-win publishes the XP/2k3 serial driver,
   and QEMU's guest agent explicitly supports Windows guests.
4. Contribution policy:
   ReactOS's `CONTRIBUTING.md` on 2026-12-19 asks authors to write commit and PR text themselves and to label any
   AI-generated text in issues or JIRA;
   it does not ban filing when disclosed.
    QEMU's `CONTRIBUTING.md` and `docs/devel/submitting-a-patch.rst` at commit `359c41a` had no AI or
   tool ban in the text searched;
   no `VOUCHED` or similar blocklist file was found in `qemu/qemu`,
   `reactos/reactos` or the virtio-win repository.
5. Likely to fix:
   no contrary signal found;
   no existing issue or maintainer refusal for these two paths.
6. Prototype built and verified:
   not met.
    No ReactOS kernel build,
   Windows kernel-driver toolchain or QEMU Windows mingw build was available here,
   and this run was forbidden to create repositories or post upstream.

Readiness check on 2026-12-19:

1. Latest release and other maintained lines:
   not run beyond the one ReactOS nightly build and the XP vioser from the current `virtio-win.iso`;
   other ReactOS builds and newer vioser binaries were not tested.
2. Prior art:
   run against the Jira,
   GitHub and GitLab searches recorded in this section;
   issue 1704 and issue 84 were read in full.
3. Target intake:
   not run;
   no issue form or Jira field check was made because nothing may be posted without the owner's permission.
4. What automation does to a filing:
   not run;
   no repository or filing was created.
5. Day-of duplicate and work-in-progress check:
   duplicate searches were run on 2026-12-19;
   no work-in-progress hit was found.
6. Draft reproduction run exactly as written:
   not run as a standalone reproduction repository;
   the two behaviours were reproduced under `mvm` on the same date.
7. Runnable reproduction repository:
   not run;
   creating a repository,
   private or public,
   needs the owner's permission,
   which this run does not have.
8. Verdict:
   not ready and no recommendation to file.
    Constraint 6 is unmet,
   the poster's account risk from any public filing is real and is the poster's decision,
   and this default run posts nothing.

Drafts kept for a future session to re-evaluate are marked do not file as-is.

~~~md
# ReactOS powers down virtio-serial parent before child, crashing vioser.sys in D0Exit

## Description

ReactOS `0.4.17-dev-1443-ga9f9b6b`
(`a9f9b6b3564265852255ed984eca1db303a785bb`)
on QEMU/KVM with the `virtio-win.iso` XP/Server 2003 amd64 serial driver
`vioser.sys` `52.71.104.9400` bugchecks on every guest-initiated shutdown or
restart:

`*** STOP: 0x0000007E (0xFFFFFFFFC0000005, <vioser base + 0x5907>, ...)`

The faulting instruction is the first load of
`virtqueue_detach_unused_buf` (`cmp DWORD PTR [rcx+0x20],edx`).
`rcx` is null because the parent FDO's `VIOSerialEvtDeviceD0Exit` called
`VIOSerialShutDownAllQueues`, whose `DeleteQueue` nulled
`pContext->in_vqs[port->PortId]`, before the child PDO's
`VIOSerialPortEvtDeviceD0Exit` reached
`virtqueue_detach_unused_buf(GetInQueue(Port))`.
ReactOS's power-down traversal is pre-order:
`PopShutdownSystem` -> `PopSetSystemPowerState` -> `IopTraverseDeviceTree`
calls `PopSetSystemPowerStateTraverse` on a device node, then
`IopFindNextDeviceNodeForTraversal` descends to its child immediately.
Source:
[devnode.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/io/pnpmgr/devnode.c#L402-L432),
[power.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/power.c#L293-L379),
[poshtdwn.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/poshtdwn.c#L189-L216).

## Reproduction

1. Create a ReactOS guest with `mvm --backend libvirt create --image reactos ros`.
2. Confirm `mvm --backend libvirt exec ros -- ver` works.
3. Run `mvm --backend libvirt exec ros -- shutdown -s -t 0`.
4. Take `mvm --backend libvirt screenshot ros crash.png`; the screen names
   `vioser.sys` at `base + 0x5907`.

## Suggested fix

Walk the device tree child-first for system power-down, or hold a parent
power reference until child D0Exit callbacks finish.  In `vioser.sys`,
`VIOSerialPortEvtDeviceD0Exit` should not dereference a null `GetInQueue`
when the parent has already deleted the queues.
~~~

~~~md
# qemu-ga 7.6.2 exits forever on a corrupt `qga.state` after a forced stop

## Description

QEMU guest agent 7.6.2 built from QEMU 2.9.0 stores `fd_counter` in
`<statedir>/qga.state`.  Every `guest-file-open` calls `ga_get_fd_handle`,
which increments the counter and rewrites the file with
`g_file_set_contents` (`qga/main.c:767-901` at `359c41a`:
https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L876-L901 ).
If a forced stop leaves that file unparsable, `read_persistent_state` returns
false and `run_agent` returns `EXIT_FAILURE` before `channel_init` runs
(`qga/main.c:1274-1279` and `1303-1308`).
The guest agent then restarts in its host-provided loop forever, never opens
`\\.\Global\org.qemu.guest_agent.0`, and the host reports
`QEMU guest agent is not connected`.

Observed after a ReactOS guest ran `mvm exec` commands and was force-stopped:
`C:\ProgramData\qemu-ga\qga.state` held
`@echo off\r\necho mvm-exec-` (the beginning of a deleted command file)
instead of the `[global]` keyfile.
The log repeated
`critical: error loading persistent state from path: C:\ProgramData\qemu-ga/qga.state, Key file contains line '@echo off' which is not a key-value pair, group, or comment`
and `critical: failed to load persistent state`.

## Reproduction

1. Start a ReactOS guest and run at least one `mvm exec` command that writes
   a command file.
2. Stop it by force immediately after the command.
3. Boot a copy of its disk; the desktop appears with the agent command window
   in the taskbar, but `guest-ping` never answers and the log repeats the
   persistent-state errors.
4. Deleting `C:\ProgramData\qemu-ga\qga.state` before boot makes the agent
   recreate defaults and answer within a minute.

## Suggested fix

In `read_persistent_state`, treat a keyfile parse failure like a missing
file: log a warning, call `set_persistent_state_defaults`, rewrite the state
file, and continue instead of returning false.  The fix is small and keeps
the existing `ENOENT` recovery path.
~~~

[vioser-ring-655]: https://github.com/virtio-win/kvm-guest-drivers-windows/blob/e8e96b4efd49df4e24c18e01c1b5a34223c483c3/VirtIO/VirtIORing.c#L655-L678
[vioser-device-513]: https://github.com/virtio-win/kvm-guest-drivers-windows/blob/e8e96b4efd49df4e24c18e01c1b5a34223c483c3/vioserial/sys/Device.c#L530-L560
[vioser-device-629]: https://github.com/virtio-win/kvm-guest-drivers-windows/blob/e8e96b4efd49df4e24c18e01c1b5a34223c483c3/vioserial/sys/Device.c#L629-L647
[vioser-port-1343]: https://github.com/virtio-win/kvm-guest-drivers-windows/blob/e8e96b4efd49df4e24c18e01c1b5a34223c483c3/vioserial/sys/Port.c#L1343-L1371
[vioser-header-302]: https://github.com/virtio-win/kvm-guest-drivers-windows/blob/e8e96b4efd49df4e24c18e01c1b5a34223c483c3/vioserial/sys/vioser.h#L302-L315
[reactos-shutdown-189]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/poshtdwn.c#L189-L216
[reactos-power-362]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/power.c#L362-L379
[reactos-power-212]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/power.c#L212-L250
[reactos-power-293]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/po/power.c#L293-L328
[reactos-devnode-402]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/io/pnpmgr/devnode.c#L402-L432
[reactos-devnode-446]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/io/pnpmgr/devnode.c#L446-L473
[qemu-1401]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L1401-L1403
[qemu-commands-102]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands-win32.c#L102-L117
[qemu-commands-153]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands-win32.c#L153-L197
[qemu-876]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L876-L901
[qemu-767]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L767-L804
[qemu-806]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L806-L874
[qemu-1274]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L1274-L1279
[qemu-1303]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/main.c#L1303-L1308
[virtio-1704]: https://github.com/virtio-win/kvm-guest-drivers-windows/issues/1704
[virtio-84]: https://github.com/virtio-win/kvm-guest-drivers-windows/issues/84
