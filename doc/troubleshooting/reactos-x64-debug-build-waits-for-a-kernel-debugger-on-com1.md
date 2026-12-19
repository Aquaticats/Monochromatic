# ReactOS 0.4.17-dev-1443-ga9f9b6b x64 debug boot CD: a present COM1 stalls setup at the debugger notice

Status:
written by a Pi agent on 2026-12-18 while documenting mvm's ReactOS work.
The owner has not reviewed or accepted it,
and this record cites no owner decision.
Checked against ReactOS commit `a9f9b6b3564265852255ed984eca1db303a785bb`
and mvm on `main` at commit `a2caef046720844173353d0bb9b647831025c889`.
The clean case was run live through mvm;
the failing case was not rerun here and rests on the source trace and the
observed trials recorded in the design document.

## Symptom

An install from ReactOS's 64-bit debug boot CD `reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg.7z`
in a QEMU/KVM machine whose domain has a serial port stops after FreeLoader hands control to the kernel.
The screen shows:

```text
You need to connect a debugger on port COM1
For more information, visit https://reactos.org/wiki/Debugging.
```

The install never reaches the text setup or graphical setup screens,
and the guest sends no debug bytes on COM1 because no debugger is attached.
The same two lines appear in a successful install when the machine has no serial port,
so seeing them is not by itself proof of the stall:
mvm's acceptance run on 2026-12-18 saved a screenshot of the same notice
about a minute before that install shut down cleanly.
The trigger is the combination of two things:
boot options that enable debugging,
and a serial port that exists at the requested debug port.
The working patterns are `/NODEBUG` in the boot options,
`/SIFOPTIONSOVERRIDE` when the setup loader would otherwise merge its own debug options,
or a machine with no serial port at all.

## Root cause

### The archive is an MSVC debug build using the KD transport

`x64-msvc-win-dbg` is a non-Release MSVC build,
so ReactOS sets both `DBG` and `_WINKD_`:

[`sdk/cmake/config.cmake:71-86` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/cmake/config.cmake#L71-L86):

```cmake
if(CMAKE_BUILD_TYPE STREQUAL "Release")
    set(DBG FALSE CACHE BOOL
"Whether to compile for debugging.")
else()
    set(DBG TRUE CACHE BOOL
"Whether to compile for debugging.")
endif()

if(MSVC)
    set(KDBG FALSE CACHE BOOL
"Whether to compile in the integrated kernel debugger.")
    if(CMAKE_BUILD_TYPE STREQUAL "Release")
        set(_WINKD_ FALSE CACHE BOOL "Whether to compile with the KD protocol.")
    else()
        set(_WINKD_ TRUE CACHE BOOL "Whether to compile with the KD protocol.")
    endif()
```

Under `_WINKD_`,
ntoskrnl's own `kdmain.c`,
`kdio.c` and `kdserial.c` are left out of the build and `-D_WINKD_` is added,
so the kernel uses the KD transport selected by that configuration:

[`ntoskrnl/ntos.cmake:400-442` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/ntos.cmake#L400-L442):

```cmake
if(NOT _WINKD_)
    ...
    list(APPEND SOURCE
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdio.c
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdmain.c
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdprompt.c
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdps2kbd.c
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdserial.c
        ${REACTOS_SOURCE_DIR}/ntoskrnl/kd/kdterminal.c)

else()
    add_definitions(-D_WINKD_)
endif()
```

### The setup loader replaces NODEBUG with the SIF debug options

The debug build's `txtsetup.sif` has both an ordinary option set with
`/NODEBUG` and a debug option set with `/DEBUG` on COM1:

[`boot/bootdata/txtsetup.sif:228-232` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/boot/bootdata/txtsetup.sif#L228-L232):

```ini
[SetupData]
DefaultPath = \ReactOS
SetupDebugOptions = "/DEBUG /KDSERIAL /DEBUGPORT=COM1 /FIRSTCHANCE"
;SetupDebugOptions = "/DEBUG /SOS /DEBUGPORT=SCREEN"
OsLoadOptions = "/FASTDETECT /NOGUIBOOT /NODEBUG"
```

`LoadReactOSSetup` in FreeLoader reads those options only when the boot menu does not pass `/SIFOPTIONSOVERRIDE`:

[`boot/freeldr/freeldr/ntldr/setupldr.c:558-572` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/boot/freeldr/freeldr/ntldr/setupldr.c#L558-L572):

```c
if (NtLdrGetOption(BootOptions, "SIFOPTIONSOVERRIDE"))
{
    PCSTR OptionsToRemove[2] = {"SIFOPTIONSOVERRIDE", NULL};

    /* Do not use any load options from TXTSETUP.SIF, but
     * use instead those passed from the command line. */
    RtlStringCbCopyA(UserBootOptions, sizeof(UserBootOptions), BootOptions);
    ...
}
```

Without that switch,
a debug build unconditionally loads `SetupDebugOptions`,
explicitly removes `NODEBUG` from the SIF options,
and prepends the debug options:

[`boot/freeldr/freeldr/ntldr/setupldr.c:588-647` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/boot/freeldr/freeldr/ntldr/setupldr.c#L588-L647):

```c
#if !DBG
        /* Non-debug mode: get the debug load options only if /DEBUG was specified
         * in the Argv command-line options (was e.g. added to the options when
         * the user selected "Debugging Mode" in the advanced boot menu). */
        if (NtLdrGetOption(BootOptions, "DEBUG") ||
            NtLdrGetOption(BootOptions, "DEBUG="))
        {
#else
        /* Debug mode: always get the debug load options */
#endif
        if (InfFindFirstLine(InfHandle, "SetupData", "SetupDebugOptions", &InfContext))
        {
            if (!InfGetDataField(&InfContext, 1, &DbgLoadOptions))
                WARN("Failed to get debug load options\n");
        }
        /* If none was found, default to enabling debugging */
        if (!DbgLoadOptions)
            DbgLoadOptions = "DEBUG";
...
            /*
             * Also always remove NODEBUG (even if the debug load options
             * do not contain explicitly the DEBUG option), since we want
             * to have debugging enabled if possible.
             */
            OptionsToRemove[0] = "NODEBUG";
...
            OptionsToAdd[0] = (PSTR)DbgLoadOptions;
            OptionsToRemove[2] = (PSTR)DbgLoadOptions;
            NtLdrUpdateOptions(UserBootOptions,
                               sizeof(UserBootOptions),
                               FALSE,
                               (PCSTR*)OptionsToAdd,
                               (PCSTR*)OptionsToRemove);
```

Thus the setup boot options end up carrying `/DEBUG` and `/DEBUGPORT=COM1`,
and adding only `/NODEBUG` to the menu is not enough:
the merge removes it again unless `/SIFOPTIONSOVERRIDE` also stops the merge.

### The WinLDR notice is printed before the kernel decides to wait

The text on the screen comes from FreeLoader's WinLDR path,
not from the kernel debugger handshake.
WinLDR prints it whenever the boot options contain `DEBUG` without `NODEBUG` or `CRASHDEBUG`,
without checking whether a serial port exists:

[`boot/freeldr/freeldr/ntldr/winldr.c:1453-1478` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/boot/freeldr/freeldr/ntldr/winldr.c#L1453-L1478):

```c
/* Show the "debug mode" notice if needed */
/* Match KdInitSystem() conditions */
if (!NtLdrGetOption(BootOptions, "CRASHDEBUG") &&
    !NtLdrGetOption(BootOptions, "NODEBUG") &&
    !!NtLdrGetOption(BootOptions, "DEBUG"))
{
    ...
    /* It is booting in debug mode, show the banner */
    TuiPrintf("You need to connect a debugger on port %.*s\n"
              "For more information, visit https://reactos.org/wiki/Debugging.\n",
              DebugPortLength, DebugPort);
}
```

This is why the same notice appears in a clean install on a machine with no serial port:
WinLDR prints it before it starts the kernel,
and the kernel's later port probe is what decides whether the boot waits.

### The kernel enables the debugger only when the port probe succeeds

The kernel checks the same `NODEBUG` and `DEBUG` options and records whether debugging is requested:

[`ntoskrnl/kd64/kdinit.c:249-263` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdinit.c#L249-L263):

```c
/* Check for CRASHDEBUG, NODEBUG and just DEBUG */
if (strstr(CommandLine, "CRASHDEBUG"))
{
    /* Don't enable KD now, but allow it to be enabled later */
    KdPitchDebugger = FALSE;
}
else if (strstr(CommandLine, "NODEBUG"))
{
    /* Don't enable KD and don't let it be enabled later */
    KdPitchDebugger = TRUE;
}
else if ((DebugLine = strstr(CommandLine, "DEBUG")))
{
    /* Enable KD */
    EnableKd = TRUE;
```

It then initializes the transport only when `EnableKd` is true:

[`ntoskrnl/kd64/kdinit.c:366-471` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdinit.c#L366-L471):

```c
if (EnableKd && (NT_SUCCESS(KdDebuggerInitialize0(LoaderBlock))))
{
    ...
    /* Set Retries */
    KdpContext.KdpDefaultRetries = 20;
    ...
    KdDebuggerEnabled = TRUE;

    /* Let user-mode know that it's enabled as well */
    SharedUserData->KdDebuggerEnabled = TRUE;

    /* Display separator + ReactOS version at the start of the debug log */
    KdpPrintBanner();
    ...
}
else
{
    /* Disable debugger */
    KdDebuggerNotPresent = TRUE;
}
```

For the `_WINKD_` build,
`KdDebuggerInitialize0` is the KD transport implementation in kdcom.
It parses `DEBUGPORT=COM1`,
takes the COM1 base address from `BaseArray`,
and initializes the port:

[`drivers/base/kdcom/kdcom.c:117-225` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/base/kdcom/kdcom.c#L117-L225):

```c
KdDebuggerInitialize0(IN PLOADER_PARAMETER_BLOCK LoaderBlock OPTIONAL)
{
    ...
    PortString = strstr(CommandLine, "DEBUGPORT");
    ...
    if (!ComPortAddress)
        ComPortAddress = UlongToPtr(BaseArray[ComPortNumber]);
    ...
    /* Initialize the port */
    return KdpPortInitialize(ComPortAddress, ComPortBaudRate);
}
```

[`drivers/base/kdcom/kdcom.c:97-109` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/base/kdcom/kdcom.c#L97-L109):

```c
KdpPortInitialize(
    _In_ PUCHAR PortAddress,
    _In_ ULONG BaudRate)
{
    NTSTATUS Status;

    Status = CpInitialize(&KdComPort, PortAddress, BaudRate);
    if (!NT_SUCCESS(Status))
        return STATUS_INVALID_PARAMETER;

    KdComPortInUse = KdComPort.Address;
    return STATUS_SUCCESS;
}
```

`CpInitialize` delegates to the 16550 UART library:

[`sdk/lib/cportlib/cport.c:57-78` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/lib/cportlib/cport.c#L57-L78):

```c
NTSTATUS
NTAPI
CpInitialize(
    _Inout_ PCPPORT Port,
    _In_ PUCHAR Address,
    _In_ ULONG BaudRate)
{
    /* Validity checks */
    if (Port == NULL || Address == NULL || BaudRate == 0)
        return STATUS_INVALID_PARAMETER;
    ...
    return Uart16550Initialize(Port, Address, BaudRate);
}
```

and `Uart16550Initialize` probes the UART before accepting it:

[`sdk/lib/cportlib/ns16550.c:187-192` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/lib/cportlib/ns16550.c#L187-L192):

```c
/* Validity checks */
if (Port == NULL || Address == NULL || BaudRate == 0)
    return STATUS_INVALID_PARAMETER;

if (!Uart16550DoesPortExist(Address))
    return STATUS_NOT_FOUND;
```

This probe is the fork between the two observed outcomes.
When the machine has no serial port,
the probe fails,
`KdDebuggerInitialize0` fails,
and `KdInitSystem` takes the `else` branch that sets `KdDebuggerNotPresent = TRUE` and continues booting.
The WinLDR notice stays on the screen only until the next boot stage,
which is the picture of the clean install.
When the machine has a serial port,
the probe succeeds and the kernel enters the debug-enabled branch.

### The debug-enabled branch polls the present UART for replies

The enabled branch prints the kernel debugger banner through `KdpPrintBanner`:

[`ntoskrnl/kd64/kdinit.c:88-105` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdinit.c#L88-L105):

```c
static
VOID
KdpPrintBanner(VOID)
{
    SIZE_T MemSizeMBs = KdpGetMemorySizeInMBs(KeLoaderBlock);

    DPRINT1("-----------------------------------------------------\n");
    DPRINT1("ReactOS " KERNEL_VERSION_STR " (Build " KERNEL_VERSION_BUILD_STR ") (Commit " KERNEL_VERSION_COMMIT_HASH ")\n");
    DPRINT1("%u System Processor [%u MB Memory]\n", KeNumberProcessors, MemSizeMBs);

    if (KeLoaderBlock)
    {
        DPRINT1("Command Line: %s\n", KeLoaderBlock->LoadOptions);
        DPRINT1("ARC Paths: %s %s %s %s\n",
```

`DPRINT1` is compiled in `DBG` builds:

[`sdk/include/reactos/debug.h:94-101` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/reactos/debug.h#L94-L101):

```c
/* Print stuff only on Debug Builds*/
#if DBG

    /* These are always printed */
    #define DPRINT1(fmt, ...) do { \
        if (DbgPrint("(%s:%d) " fmt, __RELFILE__, __LINE__, ##__VA_ARGS__))  \
            DbgPrint("(%s:%d) DbgPrint() failed!\n", __RELFILE__, __LINE__); \
    } while (0)
```

kdinit.c overrides `DbgPrint` with `KdpDprintf`:

[`ntoskrnl/kd64/kdinit.c:18-24` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdinit.c#L18-L24):

```c
/*
 * Override DbgPrint(), used by the debugger banner DPRINTs below,
 * because KdInitSystem() can be called under the debugger lock by
 * KdEnableDebugger(WithLock)().
 */
#define DbgPrint(fmt, ...) (KdpDprintf(fmt, ##__VA_ARGS__), 0)
```

`KdpDprintf` calls `KdpPrintString` directly and bypasses the `KdDebuggerNotPresent` guard in `KdpPrint`:

[`ntoskrnl/kd64/kdprint.c:498-503` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdprint.c#L498-L503):

```c
/* Check for a debugger */
if (KdDebuggerNotPresent)
{
    /* Fail */
    *Handled = TRUE;
    return STATUS_DEVICE_NOT_CONNECTED;
}
```

[`ntoskrnl/kd64/kdprint.c:528-551` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdprint.c#L528-L551):

```c
VOID
__cdecl
KdpDprintf(
    _In_ PCSTR Format,
    ...)
{
    ...
    /* Send it to the debugger directly */
    KdpPrintString(&String);
}
```

[`ntoskrnl/kd64/kdprint.c:109-145` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/kd64/kdprint.c#L109-L145):

```c
    /* Build the packet header */
    DebugIo.ApiNumber = DbgKdPrintStringApi;
    ...
    /* Send the packet */
    KdSendPacket(PACKET_TYPE_KD_DEBUG_IO, &Header, &Data, &KdpContext);

    /* Check if the user pressed CTRL+C */
    return KdpPollBreakInWithPortLock();
```

In the KD transport,
`KdSendPacket` sends the packet and waits for an acknowledgement packet:

[`drivers/base/kdcom/kddll.c:314-425` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/base/kdcom/kddll.c#L314-L425):

```c
KdSendPacket(
    IN ULONG PacketType,
    IN PSTRING MessageHeader,
    IN PSTRING MessageData,
    IN OUT PKD_CONTEXT KdContext)
{
    ...
    Retries = KdContext->KdpDefaultRetries;

    for (;;)
    {
        ...
        /* Wait for acknowledge */
        KdStatus = KdReceivePacket(PACKET_TYPE_KD_ACKNOWLEDGE,
                                   NULL,
                                   NULL,
                                   NULL,
                                   KdContext);
        ...
        else if (KdStatus == KDP_PACKET_TIMEOUT)
        {
            /* Timeout, decrement the retry count */
            if (Retries > 0)
                Retries--;
            ...
            if (Retries == 0)
            {
                ULONG MessageId = *(PULONG)MessageHeader->Buffer;
                switch (PacketType)
                {
                    case PACKET_TYPE_KD_DEBUG_IO:
                    {
                        if (MessageId != DbgKdPrintStringApi) continue;
                        break;
                    }
                    ...
                }

                /* Reset debugger state */
                KD_DEBUGGER_NOT_PRESENT = TRUE;
                ...
                return;
            }
        }
    }
}
```

The acknowledgement wait ends in a timed read of the UART:

[`drivers/base/kdcom/kdserial.c:75-148` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/base/kdcom/kdserial.c#L75-L148):

```c
KdpReceivePacketLeader(
    OUT PULONG PacketLeader)
{
    ...
    do
    {
        /* Receive a single byte */
        KdStatus = KdpReceiveByte(&Byte);
        ...
        if (KdStatus == KDP_PACKET_TIMEOUT)
        {
            ...
            return KDP_PACKET_TIMEOUT;
        }
```

[`drivers/base/kdcom/kdcom.c:274-291` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/base/kdcom/kdcom.c#L274-L291):

```c
KdpReceiveByte(OUT PUCHAR OutByte)
{
    USHORT Status;

    /* Get the byte */
    Status = CpGetByte(&KdComPort, OutByte, TRUE, FALSE);
    switch (Status)
    {
        case CP_GET_SUCCESS:
            return KDP_PACKET_RECEIVED;

        case CP_GET_NODATA:
            return KDP_PACKET_TIMEOUT;
```

`Uart16550GetByte` does not use a timer when `Wait` is true:
it spins `TIMEOUT_COUNT` times reading the line status register
(and,
when no byte is ready,
the modem status register):

[`sdk/lib/cportlib/ns16550.c:31-32` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/lib/cportlib/ns16550.c#L31-L32):

```c
/* Wait timeout value */
#define TIMEOUT_COUNT   (1024 * 200)
```

[`sdk/lib/cportlib/ns16550.c:250-298` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/lib/cportlib/ns16550.c#L250-L298):

```c
Uart16550GetByte(
    _Inout_ PCPPORT Port,
    _Out_ PUCHAR Byte,
    _In_ BOOLEAN Wait,
    _In_ BOOLEAN Poll)
{
    UCHAR Lsr;
    ULONG LimitCount = Wait ? TIMEOUT_COUNT : 1;

    /* Handle early read-before-init */
    if (!Port->Address)
        return CP_GET_NODATA;

    /* If "wait" mode enabled, spin many times, otherwise attempt just once */
    while (LimitCount--)
    {
        /* Read LSR for data ready */
        Lsr = Cp16550ReadLsr(Port, SERIAL_LSR_DR);
        if ((Lsr & SERIAL_LSR_DR) == SERIAL_LSR_DR)
        {
            ...
        }
    }

    /* Reset LSR, no data was found */
    Cp16550ReadLsr(Port, 0);
    return CP_GET_NODATA;
}
```

[`sdk/lib/cportlib/ns16550.c:224-246` at ReactOS@a9f9b6b](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/lib/cportlib/ns16550.c#L224-L246):

```c
Cp16550ReadLsr(
    _Inout_ PCPPORT Port,
    _In_ UCHAR ExpectedValue)
{
    UCHAR Lsr, Msr;

    /* Read the LSR and check if the expected value is present */
    Lsr = READ_PORT_UCHAR(Port->Address + LINE_STATUS_REGISTER);
    if (!(Lsr & ExpectedValue))
    {
        /* Check the MSR for ring indicator toggle */
        Msr = READ_PORT_UCHAR(Port->Address + MODEM_STATUS_REGISTER);
        ...
    }

    return Lsr;
}
```

With no debugger attached,
each read ends in timeout after `TIMEOUT_COUNT` polls,
and `KdSendPacket` repeats it `KdpDefaultRetries = 20` times for the acknowledgement before giving up on that packet.
Because `KdpDprintf` bypasses the not-present guard,
all five banner lines in `KdpPrintBanner` send their own packet and spend their own retry budget.
The banner is thus a long unpaced run of UART status polls on a machine
whose serial port is present but silent,
not a blocking handshake with a debugger,
and the kernel does not reach the display or setup stages while it works through those packets.
The known KVM/QEMU RTC catch-up issue [CORE-20268](https://jira.reactos.org/browse/CORE-20268)
also reports that this debugger screen can last minutes on a KVM domain with default RTC settings,
which matches the observed stall.
A debugger attached to COM1 answers the packets and lets the boot continue.

## Verification

Versions under test:

- ReactOS `0.4.17-dev-1443-ga9f9b6b`,
  commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
  archive `reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg.7z`.
- mvm on `main` at commit `a2caef046720844173353d0bb9b647831025c889`.

The source trace in the Root cause section was read from the pinned commit files,
and every cited file was fetched from GitHub at that commit.
A second check fetched the same files from ReactOS `master` at `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21`
and confirmed that the cited code is still present there.

Clean case run live through mvm on 2026-12-19:

```sh
# package/mvm/cli
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos reactos-de-a
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-de-a -- ver
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-de-a -- 'type C:\freeldr.ini'
mise run //package/mvm/cli:run -- --backend libvirt screenshot reactos-de-a reactos-de-a-desktop.png
mise run //package/mvm/cli:run -- --backend libvirt destroy reactos-de-a
```

Results:
the create took 51 seconds and reported `ReactOS build 0.4.17-dev-1443-ga9f9b6b`;
`ver` printed `Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b`;
`type C:\freeldr.ini` printed the installed menu with only `Options=/FASTDETECT /NODEBUG`;
the screenshot showed the clean desktop with no setup or debugger screen;
and destroy reported `VM reactos-de-a destroyed`.
This verifies the installed guest side of the workaround on a domain that keeps mvm's default serial port.

Catalogs of boot configurations:

- Clean:
  setup menu has `Options=/SIFOPTIONSOVERRIDE /NODEBUG ...`
  and the bake machine has no serial port.
  mvm's install and the live `reactos-de-a` guest take this path.
- Clean:
  installed menu has `Options=/FASTDETECT /NODEBUG`
  and a guest has a serial port.
  The live `reactos-de-a` guest takes this path.
- Clean:
  debug boot options on a machine with no serial port.
  WinLDR prints the COM1 notice,
  then the kernel's `Uart16550DoesPortExist` probe fails,
  `KdInitSystem` sets `KdDebuggerNotPresent = TRUE`,
  and the boot continues.
  mvm's 2026-12-18 `bake-1.png` shows the notice on this path.
- Failing:
  debug boot options on a machine with COM1 present and no debugger.
  `KdDebuggerInitialize0` succeeds and the kernel spends the retry bursts in `KdSendPacket`,
  leaving the screen on the WinLDR notice and preventing setup from progressing.

There is no tested failing harness in this run:
mvm's current `create` always patches the ISO with `/NODEBUG`,
omits the serial port from its bake machine,
and refuses to clone a ReactOS guest,
so reproducing the unpatched CD with COM1 would require a guest outside mvm's commands,
which this run's brief forbids.
The failing behavior therefore rests on the pinned source trace and
the mvm trials of 2026-12-18 that led to the workaround;
the clean behavior in this Verification section was run as written.

## Verified workarounds

1. Keep the setup loader from merging the SIF debug options.
   mvm patches the boot CD's `freeldr.ini` so its setup entry passes
   `/SIFOPTIONSOVERRIDE /NODEBUG /FASTDETECT /NOGUIBOOT`
   (`package/mvm/cli/src/reactos-boot-iso.ts:64-81`,
   applied at lines 314-325).
   Tradeoffs:
   `/SIFOPTIONSOVERRIDE` discards every option from `txtsetup.sif`,
   including the SIF's ordinary `/FASTDETECT /NOGUIBOOT`,
   so those have to be repeated in the menu,
   and debugging is off during setup unless a future caller asks for it.
2. Give the bake machine no serial port.
   mvm's install definition sets `serialConsole: false`
   (`package/mvm/cli/src/template-definition.ts:205-235`,
   and the install comment at lines 185-188),
   which omits `<serial>` and `<console>` through `package/mvm/cli/src/domain-xml.ts:226-230`
   and `package/mvm/cli/src/domain-xml-builders.ts:274`.
   Tradeoffs:
   no serial console is available for setup diagnostics,
   and this only avoids the stall while the installed menu is still setup's debug default.
3. Replace the installed system's boot menu at the first logon.
   Setup writes `C:\freeldr.ini` with a debug default entry
   (`base/setup/lib/bootsup.c:76-86`,
   `132-146`,
   `168-187`,
   called from `base/setup/usetup/usetup.c:3635-3648`);
   mvm's first-logon CD copies a menu whose only entry has `Options=/FASTDETECT /NODEBUG`
   (`package/mvm/cli/src/reactos-first-logon-cd.ts:52-71`,
   command file at lines 172-187 and CD entry at lines 251-266).
   Tradeoffs:
   the installed guest cannot be debugged through COM1 without reinstalling a debug entry,
   and if the first logon never runs,
   a guest with a serial port still hits the setup-written debug entry on its next boot.

The mvm workarounds are bounded by these cases:
a future change that gives the bake machine a serial port,
that changes the setup menu back to a merged debug menu,
or that leaves the installed menu as setup wrote it would re-expose the stall on the affected boot.

## What does not work

- Adding `/NODEBUG` alone to the setup menu entry without `/SIFOPTIONSOVERRIDE`.
  `setupldr.c` lines 588 to 647 still loads `SetupDebugOptions` in a debug
  build and explicitly removes `NODEBUG` from the merged options.
- Relying on the absence of the COM1 notice as a success check.
  WinLDR prints the notice before the kernel's port probe,
  so a machine with no serial port prints it and still boots cleanly.
- Leaving a serial port present on a machine whose installed menu still contains the setup-written debug entry.
  The kernel's port probe succeeds and re-enters the debug-enabled retry path on the installed system.
- Attaching a terminal or serial capture without a KD-compatible debugger.
  The notice names the Wiki debugging guide,
  and the transport waits for KD acknowledgements,
  not arbitrary serial output.

## Upstream filing decision

No issue,
comment or repository was posted in this run.
The default is not to file,
this run has no owner permission to post anywhere or create a repository,
and the upstream tracker already has the matching report.

The upstream tracker is ReactOS Jira,
because `reactos/reactos` has GitHub issues disabled
(`gh api repos/reactos/reactos` returned `"has_issues":false`).
Searches run on 2026-12-18:

- `text ~ "\"You need to connect a debugger\""` returned CORE-20268,
  `[HAL?]Systimer assumes RTC clock frequency is 8hz`,
  which describes the debugger screen lasting minutes under KVM default RTC
  settings and is related to duration but is not the setup-default duplicate.
- `text ~ "\"SIFOPTIONSOVERRIDE\""` returned CORE-20379,
  CORE-17863,
  CORE-16455 and CORE-8999;
  none describes this setup-default COM1 stall.
- `summary ~ "debugger" AND text ~ "COM1"` returned only CORE-20814,
  about screen debug and TAB+K;
  it does not match.
- `text ~ "COM1" AND text ~ "debug build"` returned 96 issues,
  including the exact match CORE-19960,
  `reactos-bootcd-0.4.16-dev-372-g57637a9-x86-msvc-win-dbg doesn't debug mode`.
- CORE-19960's description says it does not start when COM1 is enabled and works when COM1 is disabled.
  Its only comment,
  by Stas'M on 2025-01-02,
  says:
  `MSVC builds make use of KD binary protocol, you have to use Windbg to debug those. Not a bug.`
  It is resolved `Won't Fix`.
  The issue URL is [CORE-19960](https://jira.reactos.org/browse/CORE-19960?focusedCommentId=143966).
- CORE-10541,
  `The MSVC build will halt on boot until windbg is attached`,
  was resolved fixed in 2015 after hbelusca wrote:
  `it always happens, and the reason lies in the fact that we don't have a connect "retry" counter in our current kdcom.`
  See [CORE-10541](https://jira.reactos.org/browse/CORE-10541?focusedCommentId=74069).
  Its fix added retries,
  not a promise that an absent debugger never slows the boot.
- CORE-20268 is unresolved and its description says
  `The "You need to connect a debugger screen" lasts indefitively (minutes)`
  for KVM domains with default RTC catch-up,
  and points at the HAL stall logic's assumption that the RTC runs at 8 Hz;
  see [CORE-20268](https://jira.reactos.org/browse/CORE-20268).
  It describes a timing issue in the HAL stall logic,
  not proof that the setup-default debug menu is intended for unattended installs.

Work-in-progress search on 2026-12-18:

- `gh search prs "NODEBUG"` returned merged PR #7967,
  `[FREELDR] Show a notice message when booting in debug mode`
  ([PR #7967](https://github.com/reactos/reactos/pull/7967)).
  It added the notice and did not change the retry or setup behavior.
- `gh search prs "SetupDebugOptions"` returned merged PR #3353,
  about debug boot menu entries,
  not this stall.
- `gh search prs "kdcom"` returned merged and closed KD/KDBG PRs,
  with no open fix for the retry wait.
- `gh pr list --state all --search "setupldr"`,
  `"bootsup"`,
  `"kdcom"`,
  `"kdinit"` and `"debugger"` found open PR #9868,
  `[NTOS:KDBG][NTOS:MM] Move symbol loading and unloading out of debugger context`
  ([PR #9868](https://github.com/reactos/reactos/pull/9868)),
  and open PR #9737,
  `[KD:i386] Remove "Serial port not available"`
  ([PR #9737](https://github.com/reactos/reactos/pull/9737)).
  Neither claims the COM1 wait as its fix.
- Recent commits touching the cited paths on `master` were read:
  `setupldr.c` last changed on 2026-04-23,
  `bootsup.c` on 2026-10-16,
  `kdcom.c` on 2026-03-18,
  `kdinit.c` on 2026-04-09,
  and `kddll.c` on 2025-01-28.
  No open branch claiming a fix for this wait was found.

Readiness check for any future filing:

- Release lines:
  not run for 0.4.16 and older lines;
  `gh api repos/reactos/reactos/releases` lists 0.4.16-release with only `ReactOS-0.4.16-i386.zip`,
  and 64-bit builds are nightly-only.
  The tested line is the nightly 0.4.17-dev-1443 x64 debug build;
  the x86 build was not tested for this x64 record.
- Prior art in code and tracker:
  the searches in this section,
  including CORE-19960,
  CORE-10541,
  CORE-20268 and PR #7967.
- Intake:
  read
  [`CONTRIBUTING.md:80-88` at ReactOS@d352c31](https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/CONTRIBUTING.md#L80-L88),
  [`PULL_REQUEST_TEMPLATE.md:1-20` at ReactOS@d352c31](https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/PULL_REQUEST_TEMPLATE.md#L1-L20),
  and `PULL_REQUEST_MANAGEMENT.md`.
  GitHub has no issue forms because GitHub issues are disabled;
  the tracker is Jira.
  The AI communication policy says:
  `Write PR descriptions and commit messages yourself. Do not generate or rewrite them with AI tools ...`
  and `Clearly label any other AI-generated text ... Your message must make sense without it.`
  A fully machine-written issue or comment therefore cannot be filed as-is;
  a human must author the message and label any quoted AI text.
- Automation:
  read
  [`stale.yml:20-32` at ReactOS@d352c31](https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/stale.yml#L20-L32)
  and
  [`labeler.yml:1-12` at ReactOS@d352c31](https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/labeler.yml#L1-L12).
  Stale PRs close after 120 days plus 14 days and issues are exempt from stale handling;
  the labeler applies path labels to pull requests.
  No Vouch or similar trust/blocklist system was found in the repository root,
  `.github`,
  or `gh search code "vouch OR VOUCHED" --owner reactos`.
- Duplicate,
  work-in-progress and trust searches were re-run on 2026-12-18,
  and the cited code was confirmed on `master` at `d352c31`.
- Reproduction as a clean runner repository:
  not run,
  because the brief forbids creating any repository without owner permission.
- The draft reproduction:
  not run,
  because the brief restricts guests to mvm and mvm cannot make an unpatched boot-CD guest on demand.

The six-constraint check:

1. Upstream's fault:
   no.
   The maintainer closed the matching report CORE-19960 as `Won't Fix` and said `Not a bug`;
   an MSVC debug build intentionally uses the KD protocol
   and waits for Windbg when COM1 exists.
   The missing `/NODEBUG` in the setup default is a debug-build choice,
   not a code defect they accepted.
2. Can upstream fix it:
   yes.
   The source shows changes that are possible in the setup loader,
   boot menu,
   or KD transport;
   nothing is architecturally impossible.
3. Supporting this use case:
   no evidence.
   Debug builds are for debugging with a debugger attached;
   CORE-19960 explicitly directs MSVC users to WinDbg.
4. Welcoming our contribution:
   not as-is.
   The repository accepts PRs and patches,
   but its AI communication policy requires human-written issue text and labelled AI text;
   an agent-authored draft violates that requirement
   unless a human rewrites and labels it.
   No ban on AI-assisted filing was found in the checked policies.
5. Likely to fix:
   no.
   CORE-19960 is resolved `Won't Fix` with a maintainer `Not a bug`,
   and no open work claims this wait.
6. Prototype minimal fix:
   not made.
   Because constraints 1,
   3 and 5 fail,
   the auto-prototype trigger does not hold;
   the mvm consumer-side workarounds in Verified workarounds are the local fix.

Duplicate draft for CORE-19960,
not fileable as-is
(needs a human-written wrapper and labelled AI text per the project policy):
the existing thread already has the symptom and the maintainer's `Not a bug` verdict,
so the only additive content is the concrete root-cause trace,
the 0.4.17-dev x64 affected version,
and the mvm workaround.
Do not post it without owner permission.

~~~md
[This comment was prepared with an AI assistant and should be rewritten or
wrapped by a human before posting, with the AI text labelled as required by
CONTRIBUTING.md#ai-generated-communication.]

Additional source trace for 0.4.17-dev-1443-ga9f9b6b (x64 debug build, commit
a9f9b6b3564265852255ed984eca1db303a785bb):

- Setup's debug boot options come from txtsetup.sif (`SetupDebugOptions =
  "/DEBUG /KDSERIAL /DEBUGPORT=COM1 /FIRSTCHANCE"`); setupldr.c lines 588-647
  load them unconditionally in a debug build and remove NODEBUG unless
  `/SIFOPTIONSOVERRIDE` is passed.
- WinLDR prints the COM1 notice whenever DEBUG is present without NODEBUG or
  CRASHDEBUG (winldr.c lines 1453-1478) before the kernel probes COM1, so the
  same notice also appears on machines with no serial port, where the boot
  continues.
- When COM1 exists, KdDebuggerInitialize0 succeeds and KdInitSystem enters the
  debug branch. Its five banner DPRINT1 lines each call KdSendPacket; each
  packet waits `KdpDefaultRetries` = 20 times on a `TIMEOUT_COUNT` = 204800
  UART status-poll loop before giving up, leaving the screen on the WinLDR
  notice and blocking setup.
- A consumer-side workaround used by mvm's ReactOS bake:
  1. patch the boot CD's freeldr.ini to pass
     `/SIFOPTIONSOVERRIDE /NODEBUG /FASTDETECT /NOGUIBOOT`;
  2. give the install machine no serial port;
  3. at the first logon, replace `C:\freeldr.ini` with a menu whose options
     are `/FASTDETECT /NODEBUG`.

This matches the existing `Not a bug` verdict for MSVC debug builds; the
consumer-side fix avoids needing a debugger during unattended setup.
~~~

Risk to the poster:
ReactOS's contribution policy explicitly asks contributors to write their own text and label AI-generated text,
so posting a machine-written comment could be seen as ignoring that policy
and could harm the poster's standing with the project.
Filing is the poster's decision;
this record makes no recommendation to file.
