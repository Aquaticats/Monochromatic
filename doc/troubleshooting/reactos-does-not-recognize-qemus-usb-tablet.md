# ReactOS 0.4.17-dev-1443-ga9f9b6b x64 on QEMU 11.1.4 shows USB devices as USB\Vid_0000&Pid_0000 above 4 GiB of guest RAM

Status:
unapproved and non-final.
Written by a Pi agent on 2026-12-19 while documenting mvm's ReactOS work;
no second agent or owner has checked it,
and this record cites no owner decision.
Checked against ReactOS commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
QEMU 11.1.4 (tag commit `d82d183997549b1c62836a19621dad1cb48fbaf5`),
libvirt 12.10.0,
and mvm on `main` at commit `4aeba45baf51191e615e20352e74636c123ccb75`.
Done and checked:
the unknown device was reproduced live through mvm on default 8 GiB guests,
the same tablet was recognized on a 3 GiB guest,
the failing kernel debugger lines were captured from the x64 debug build,
and the source trace was read in ReactOS and QEMU.
Open:
no upstream prototype was built or booted,
and nothing was posted upstream.

## Symptom

`mvm` gives a ReactOS guest a VGA screen and no USB tablet.
`package/mvm/cli/src/domain-xml-builders.ts:423-424` returns only the video device for ReactOS,
while Windows and Linux guests get `<input type="tablet" bus="usb" />` from `screenDevices` at lines 425 to 434.
`package/mvm/cli/README.md:2474-2476` records that ReactOS does not recognize the USB tablet.

When the tablet is attached to a running mvm ReactOS guest through the libvirt session URI,
the guest's New Hardware Wizard shows `Unknown device`,
and its registry has this device entry:

```text
# mvm --backend libvirt exec reactos-us-tablet-repro8 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\USB /s'
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\USB\Vid_0000&Pid_0000
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\USB\Vid_0000&Pid_0000\5&47e5ce07&1
    HardwareID    REG_MULTI_SZ    USB\UNKNOWN
    CompatibleIDs    REG_MULTI_SZ    USB\UNKNOWN
    DeviceDesc    REG_SZ    Unknown device
    ConfigFlags    REG_DWORD    0x40
    Class    REG_SZ    Unknown
    ClassGUID    REG_SZ    {4D36E97E-E325-11CE-BFC1-08002BE10318}
```

On the same guest before either device was attached,
the only USB entry was the controller's root hub:

```text
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\USB\ROOT_HUB\4&35595dd7
    HardwareID    REG_MULTI_SZ    USB\ROOT_HUB&VID8086&PID7020&REV0001\0USB\ROOT_HUB&VID8086&PID7020\0USB\ROOT_HUB
    DeviceDesc    REG_SZ    Root hub
```

Adding a QEMU USB keyboard to the other port produces the same placeholder in `USB\Vid_0000&Pid_0000\5&47e5ce07&2`,
also with `HardwareID: USB\UNKNOWN`
and `DeviceDesc: Unknown device`.
The failure is therefore not specific to the tablet or to HID class devices.

On a 3 GiB ReactOS guest the same tablet is recognized:

```text
# mvm --backend libvirt exec reactos-us-tablet-repro3 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\USB /s'
HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Enum\USB\Vid_0627&Pid_0001\5&47e5ce07&1
    HardwareID    REG_MULTI_SZ    USB\Vid_0627&Pid_0001&Rev_0000\0USB\Vid_0627&Pid_0001
    CompatibleIDs    REG_MULTI_SZ    USB\Class_03&SubClass_00&Prot_00\0USB\Class_03&SubClass_00\0USB\Class_03
    DeviceDesc    REG_SZ    USB Human Interface Device
    Service    REG_SZ    hidusb
    Class    REG_SZ    HIDClass
```

Its child HID node is `HID\Vid_0627&Pid_0001&Col01\6&9b4dcb8c&0000`,
`DeviceDesc: HID Mouse`,
`Service: mouhid`,
`Class: Mouse`.

## Root cause

`USB\Vid_0000&Pid_0000` is not a value QEMU reports.
It is ReactOS's fallback ID for a USB port whose initialization failed,
set when the first device descriptor read does not produce a valid descriptor.
The concrete failure is an address above 4 GiB that is truncated to 32 bits
before QEMU's UHCI controller writes the descriptor into guest memory.

### USBHUB replaces a failed port's IDs with zeros

`USBH_PdoQueryId` returns the placeholder when `USBHUB_PDO_FLAG_INIT_PORT_FAILED` is set on the port PDO,
and returns `USB\UNKNOWN` for its hardware IDs:

[usbhub/pnp.c device ID][ros-pnp-1594]

```c
// drivers/usb/usbhub/pnp.c:1594-1603 at a9f9b6b
if (PortExtension->PortPdoFlags & USBHUB_PDO_FLAG_INIT_PORT_FAILED)
{
    DPRINT("USBH_PdoQueryId: USBHUB_PDO_FLAG_INIT_PORT_FAILED\n");
    RtlStringCbPrintfExW(Buffer,
                         Remaining,
                         NULL,
                         &Remaining,
                         0,
                         L"USB\\Vid_0000&Pid_0000");
}
```

[usbhub/pnp.c hardware IDs][ros-pnp-1632]

```c
// drivers/usb/usbhub/pnp.c:1632-1641 at a9f9b6b
if (PortExtension->PortPdoFlags & USBHUB_PDO_FLAG_INIT_PORT_FAILED)
{
    DPRINT("USBH_PdoQueryId: USBHUB_PDO_FLAG_INIT_PORT_FAILED\n");

    RtlStringCbPrintfExW(Buffer,
                         Remaining,
                         NULL,
                         &Remaining,
                         0,
                         L"USB\\UNKNOWN");
}
```

The flag is set in `USBH_CreateDevice` after `USBD_CreateDeviceEx` fails:

[usbhub/usbhub.c create call][ros-usbhub-4504]

```c
// drivers/usb/usbhub/usbhub.c:4504-4513 at a9f9b6b
Status = USBD_CreateDeviceEx(HubExtension,
                             &PortExtension->DeviceHandle,
                             UsbPortStatus,
                             Port);

if (!NT_SUCCESS(Status))
{
    DPRINT1("USBH_CreateDevice: USBD_CreateDeviceEx() failed - %lX\n", Status);
    goto ErrorExit;
}
```

[usbhub/usbhub.c ErrorExit][ros-usbhub-4601]

```c
// drivers/usb/usbhub/usbhub.c:4601-4603 at a9f9b6b
ErrorExit:

    PortExtension->PortPdoFlags |= USBHUB_PDO_FLAG_INIT_PORT_FAILED;
```

`USBD_CreateDeviceEx` calls the USB port driver's `USBHI_CreateUsbDevice`,
which calls `USBPORT_CreateDevice`:

[usbport/iface.c create call][ros-iface-47]

```c
// drivers/usb/usbport/iface.c:47-51 at a9f9b6b
Status = USBPORT_CreateDevice(&deviceHandle,
                              PdoExtension->FdoDevice,
                              (PUSBPORT_DEVICE_HANDLE)UsbdHubDeviceHandle,
                              PortStatus,
                              PortNumber);
```

### The first descriptor read reports 18 bytes but fails the descriptor checks

`USBPORT_CreateDevice` asks for the device descriptor into a 64-byte nonpaged pool buffer:

[usbport/device.c descriptor request][ros-device-1126]

```c
// drivers/usb/usbport/device.c:1126-1152 at a9f9b6b
DeviceDescriptor = ExAllocatePoolWithTag(NonPagedPool,
                                         USB_DEFAULT_MAX_PACKET,
                                         USB_PORT_TAG);
// ...
SetupPacket.bmRequestType.Dir = BMREQUEST_DEVICE_TO_HOST;
SetupPacket.bRequest = USB_REQUEST_GET_DESCRIPTOR;
SetupPacket.wValue.HiByte = USB_DEVICE_DESCRIPTOR_TYPE;
SetupPacket.wLength = USB_DEFAULT_MAX_PACKET;

TransferedLen = 0;

Status = USBPORT_SendSetupPacket(DeviceHandle,
                                 FdoDevice,
                                 &SetupPacket,
                                 DeviceDescriptor,
                                 USB_DEFAULT_MAX_PACKET,
                                 &TransferedLen,
                                 NULL);
```

`USB_DEFAULT_MAX_PACKET` is `64` at `sdk/include/psdk/usb.h:84`
([usb.h default max packet][ros-usb-h]).

The resulting descriptor is copied to the device handle and checked at `drivers/usb/usbport/device.c:1168-1196`;
a successful length check requires `bLength >= sizeof(USB_DEVICE_DESCRIPTOR)`,
`bDescriptorType == USB_DEVICE_DESCRIPTOR_TYPE`,
and `bMaxPacketSize0` in `{8, 16, 32, 64}`:

[usbport/device.c descriptor checks][ros-device-1168]

```c
// drivers/usb/usbport/device.c:1168-1196 at a9f9b6b
if (NT_SUCCESS(Status) && (TransferedLen >= DescriptorMinSize))
{
    if ((DeviceHandle->DeviceDescriptor.bLength >= sizeof(USB_DEVICE_DESCRIPTOR)) &&
        (DeviceHandle->DeviceDescriptor.bDescriptorType == USB_DEVICE_DESCRIPTOR_TYPE))
    {
        MaxPacketSize = DeviceHandle->DeviceDescriptor.bMaxPacketSize0;

        if (MaxPacketSize == 8 ||
            MaxPacketSize == 16 ||
            MaxPacketSize == 32 ||
            MaxPacketSize == 64)
        {
            // ...
            return Status;
        }
    }
}

DPRINT1("USBPORT_CreateDevice: ERROR!!! TransferedLen - %x, Status - %lx\n",
        TransferedLen,
        Status);
```

On the 8 GiB guest,
kernel debugger output captured over COM1 from the
`x64-msvc-win-dbg` build showed this pair five times for each of the two ports:

```text
(drivers\usb\usbport\device.c:1196) USBPORT_CreateDevice: ERROR!!! TransferedLen - 12, Status - 0
(drivers\usb\usbhub\usbhub.c:4511) USBH_CreateDevice: USBD_CreateDeviceEx() failed - C000009C
```

`TransferedLen` is printed in hexadecimal:
`0x12` is the 18-byte device descriptor,
and `Status` is `0`,
so the transfer completed with success and the full descriptor length.
The checks still fall through,
so the bytes read from `DeviceDescriptor` are not the descriptor QEMU sent.
The function then sets `Status = STATUS_DEVICE_DATA_ERROR` (`0xC000009C`) at `drivers/usb/usbport/device.c:1231`
([usbport/device.c data error][ros-device-1231]) and returns it to `USBH_CreateDevice`.

### QEMU's tablet sends a valid descriptor with nonzero IDs

QEMU 11.1.4's `hw/usb/dev-hid.c` declares a full-speed device with `bMaxPacketSize0 = 8` and IDs `0x0627` and `0x0001`:

[qemu dev-hid.c tablet device][qemu-device-297]

```c
// qemu/hw/usb/dev-hid.c:297-312 at v11.1.4
static const USBDescDevice desc_device_tablet = {
    .bcdUSB                        = 0x0100,
    .bMaxPacketSize0               = 8,
    .bNumConfigurations            = 1,
    // ...
};
```

[qemu dev-hid.c tablet IDs][qemu-device-398]

```c
// qemu/hw/usb/dev-hid.c:398-410 at v11.1.4
static const USBDesc desc_tablet = {
    .id = {
        .idVendor          = 0x0627,
        .idProduct         = 0x0001,
        .bcdDevice         = 0,
        // ...
    },
    .full = &desc_device_tablet,
    // ...
};
```

The 3 GiB guest's registry entry reports exactly these IDs,
so the tablet's own descriptor is not the cause.

### The physical address above 4 GiB is truncated to 32 bits

`USBPORT_StartDevice` asks the HAL for a bus-master DMA adapter that declares both scatter/gather and 32-bit addresses:

[usbport/pnp.c DMA adapter][ros-usbport-pnp-553]

```c
// drivers/usb/usbport/pnp.c:553-566 at a9f9b6b
RtlZeroMemory(&DeviceDescription, sizeof(DeviceDescription));

DeviceDescription.Version = DEVICE_DESCRIPTION_VERSION;
DeviceDescription.Master = TRUE;
DeviceDescription.ScatterGather = TRUE;
DeviceDescription.Dma32BitAddresses = TRUE;
DeviceDescription.InterfaceType = PCIBus;
DeviceDescription.DmaWidth = Width32Bits;
DeviceDescription.DmaSpeed = Compatible;
DeviceDescription.MaximumLength = MAXULONG;

DmaAdapter = IoGetDmaAdapter(FdoExtension->CommonExtension.LowerPdoDevice,
                             &DeviceDescription,
                             &FdoExtension->NumberMapRegs);
```

For a PCI scatter/gather adapter,
ReactOS's `HalGetAdapter` sets `MapRegisters` to zero,
so the adapter needs no map registers and is marked `NeedsMapRegisters = FALSE`:

[hal/halx86/generic/dma.c map registers][ros-dma-711]

```c
// hal/halx86/generic/dma.c:711-717 at a9f9b6b
MaximumLength = DeviceDescription->MaximumLength & MAXLONG;
if ((DeviceDescription->ScatterGather) &&
    ((DeviceDescription->InterfaceType == Eisa) ||
     (DeviceDescription->InterfaceType == PCIBus)))
{
    MapRegisters = 0;
}
```

[hal/halx86/generic/dma.c NeedsMapRegisters][ros-dma-771]

```c
// hal/halx86/generic/dma.c:771-781 at a9f9b6b
if (MapRegisters > 0)
{
    AdapterObject->NeedsMapRegisters = TRUE;
    AdapterObject->MapRegistersPerChannel = MapRegisters;
}
else
{
    AdapterObject->NeedsMapRegisters = FALSE;
    if (DeviceDescription->Master)
    {
        AdapterObject->MapRegistersPerChannel = BYTES_TO_PAGES(MaximumLength) + 1;
```

`HalAllocateAdapterChannel` then passes a null map-register base to the callback:

[hal/halx86/generic/dma.c null base][ros-dma-1580]

```c
// hal/halx86/generic/dma.c:1580-1591 at a9f9b6b
else
{
    AdapterObject->MapRegisterBase = NULL;
    AdapterObject->NumberOfMapRegisters = 0;
}

AdapterObject->CurrentWcb = WaitContextBlock;

Result = ExecutionRoutine(WaitContextBlock->DeviceObject,
                          WaitContextBlock->CurrentIrp,
                          AdapterObject->MapRegisterBase,
                          WaitContextBlock->DeviceContext);
```

`IoMapTransfer` takes its `MapRegisterBase == NULL` fast path
and returns the raw MDL physical address without checking the adapter's maximum address:

[hal/halx86/generic/dma.c fast path][ros-dma-2104]

```c
// hal/halx86/generic/dma.c:2104-2119 at a9f9b6b
if (MapRegisterBase == NULL)
{
    // ...
    if (TransferLength < *Length) *Length = TransferLength;

    return PhysicalAddress;
}
```

The map-register path in the same function does perform the maximum-address check
against `HalpGetAdapterMaximumPhysicalAddress`
([dma.c maximum address check][ros-dma-2174]),
which returns `0xFFFFFFFF` for a 32-bit master
([dma.c maximum physical address][ros-dma-233]).
That check is never reached on the fast path.

`USBPORT_MapTransfer` receives that physical address and zeroes its high half:

[usbport/usbport.c MapTransfer][ros-usbport-2401]

```c
// drivers/usb/usbport/usbport.c:2401-2413 at a9f9b6b
PhAddress = DmaOperations->MapTransfer(DmaAdapter,
                                       Mdl,
                                       MapRegisterBase,
                                       (PVOID)CurrentVa,
                                       &TransferLength,
                                       WriteToDevice);

// ...
PhAddress.HighPart = 0;
```

The UHCI miniport takes the low part and stores it in the 32-bit `Buffer` field of its transfer descriptor:

[usbuhci/usbuhci.c physical address][ros-uhci-1144]

```c
// drivers/usb/usbuhci/usbuhci.c:1144-1145, 1186-1187 at a9f9b6b
BytesRemaining = SgList->SgElement[ix].SgTransferLength;
PhysicalAddress = SgList->SgElement[ix].SgPhysicalAddress.LowPart;
// ...
TD->HwTD.Buffer = PhysicalAddress;
```

The field is `ULONG Buffer;` in `drivers/usb/usbuhci/hardware.h:202`
([uhci TD structure][ros-uhci-202]).
QEMU's UHCI model likewise defines the TD buffer field as `uint32_t buffer`
and writes incoming data to that guest physical address:

[qemu hcd-uhci.c TD][qemu-uhci-96]

```c
// qemu/hw/usb/hcd-uhci.c:96-101 at v11.1.4
typedef struct UHCI_TD {
    uint32_t link;
    uint32_t ctrl; /* see TD_CTRL_xxx */
    uint32_t token;
    uint32_t buffer;
} UHCI_TD;
```

[qemu hcd-uhci.c DMA write][qemu-uhci-714]

```c
// qemu/hw/usb/hcd-uhci.c:714-715 at v11.1.4
if (pid == USB_TOKEN_IN) {
    pci_dma_write(&s->dev, td->buffer, async->buf, len);
```

On the 8 GiB guest,
the nonpaged pool buffer for the descriptor is above 4 GiB.
`USBPORT_MapTransfer` drops its high 32 bits,
and QEMU's `pci_dma_write` at `td->buffer` writes the 18 descriptor bytes
to the low 32 bits of that address rather than to the buffer ReactOS reads.
The transfer still reports 18 bytes and `STATUS_SUCCESS`,
so the buffer stays zero and the descriptor checks fail with `STATUS_DEVICE_DATA_ERROR`.
On the 3 GiB guest all guest physical memory is below 4 GiB,
so the same address survives the 32-bit path and the tablet is recognized.

The 3 GiB and 8 GiB runs bracket the problem without measuring the boundary between them;
the exact RAM size at which a buffer is allocated above 4 GiB depends on allocation history.
The sibling record
[ReactOS 0.4.17-dev-1443-ga9f9b6b 64-bit debug crashes on QEMU's IDE controller above 4 GiB of guest RAM](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md)
traces the same `IoMapTransfer` fast path for the IDE PRD assertion.

Two readings of this symptom were wrong.
`USB\Vid_0000&Pid_0000` does not mean QEMU reported zero IDs;
it is the placeholder for `USBHUB_PDO_FLAG_INIT_PORT_FAILED`.
The failure is not tablet-specific;
a QEMU USB keyboard fails the same way,
and the tablet is recognized on a guest small enough to keep the buffer below 4 GiB.

## Verification

### Versions and harness

Under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
flavour `x64-msvc-win-dbg`;
QEMU 11.1.4;
libvirt 12.10.0;
mvm on `main` at commit `4aeba45baf51191e615e20352e74636c123ccb75`.
mvm's libvirt domain for the guest has machine type `pc-i440fx-11.1`
and a `piix3-uhci` USB controller added by libvirt.

The guests were created and destroyed through `mvm` with the libvirt backend.
mvm has no command for adding an input device or resetting a guest,
so the tablet and keyboard were attached live to the running mvm guest
through libvirt's session URI with a non-bare `virsh --connect qemu:///session`:

```sh
# from the repository root
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos reactos-us-tablet-repro8
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-us-tablet-repro8 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\USB /s'
printf '%s\n' "<input type='tablet' bus='usb'/>" | virsh --connect qemu:///session attach-device mvm-reactos-us-tablet-repro8 /dev/stdin --live
printf '%s\n' "<input type='keyboard' bus='usb'/>" | virsh --connect qemu:///session attach-device mvm-reactos-us-tablet-repro8 /dev/stdin --live
sleep 10
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-us-tablet-repro8 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\USB /s'
mise run //package/mvm/cli:run -- --backend libvirt destroy reactos-us-tablet-repro8
```

This run produced the two `Vid_0000&Pid_0000` instances quoted in Symptom,
with `ConfigFlags: 0x40` for the tablet port and `0x0` for the keyboard port.
The baseline query before either attach printed only the `ROOT_HUB` tree.

The control guest used the same commands with `--memory 3` and the name `reactos-us-tablet-repro3`:

```sh
# from the repository root
mise run //package/mvm/cli:run -- --backend libvirt create --image reactos --memory 3 reactos-us-tablet-repro3
printf '%s\n' "<input type='tablet' bus='usb'/>" | virsh --connect qemu:///session attach-device mvm-reactos-us-tablet-repro3 /dev/stdin --live
sleep 10
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-us-tablet-repro3 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\USB /s'
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-us-tablet-repro3 -- 'reg query HKLM\SYSTEM\CurrentControlSet\Enum\HID /s'
mise run //package/mvm/cli:run -- --backend libvirt destroy reactos-us-tablet-repro3
```

Its output contained `USB\Vid_0627&Pid_0001&Rev_0000`,
the `hidusb` service on `USB Human Interface Device`,
and the child `HID\Vid_0627&Pid_0001&Col01` node with `HID Mouse` and `mouhid`.
Moving the pointer through that node was not exercised.

### Debug log capture

The x64 debug build's kernel debugger output was captured from COM1 after writing
`Options=/FASTDETECT /DEBUG /DEBUGPORT=COM1` into `C:\freeldr.ini`
and answering KD packets on the guest's serial pty with a small responder
while the guests booted;
the guests reached the desktop and the guest agent answered.
The sibling record
[ReactOS 0.4.17-dev-1443-ga9f9b6b x64 debug boot CD: a present COM1 stalls setup at the debugger notice](reactos-x64-debug-build-waits-for-a-kernel-debugger-on-com1.md)
describes the same build's COM1 debugger transport.
The repeated `USBPORT_CreateDevice` error and `USBH_CreateDevice` failure quoted in Root cause
were the only USB error lines in that boot log.

### Working and failing cases

Working cases:

- A default 8 GiB mvm ReactOS guest with no USB device attached:
  only `ROOT_HUB` appears under `Enum\USB`;
  `mvm screenshot` saves its desktop.
- A 3 GiB mvm ReactOS guest with the tablet attached:
  `USB\Vid_0627&Pid_0001` binds `hidusb`,
  and the child HID node binds to `mouhid` as `HID Mouse`.

Failing cases:

- A default 8 GiB mvm ReactOS guest with the tablet attached:
  `USB\Vid_0000&Pid_0000\5&47e5ce07&1`,
  `HardwareID: USB\UNKNOWN`,
  `DeviceDesc: Unknown device`.
- The same 8 GiB guest with a QEMU USB keyboard on the other port:
  `USB\Vid_0000&Pid_0000\5&47e5ce07&2`,
  `HardwareID: USB\UNKNOWN`.

A USB mass-storage device was not tried;
both piix3-uhci ports were occupied by the tablet and keyboard in that run.

## Verified workarounds

### Omit the tablet for ReactOS (mvm's current workaround)

mvm's `screenDevices` returns only the VGA device for ReactOS at `package/mvm/cli/src/domain-xml-builders.ts:423-424`,
so a ReactOS guest gets no `<input type="tablet" bus="usb" />`.
The live baseline guest showed only `ROOT_HUB` under `Enum\USB`
and its screenshot worked.
Tradeoffs:
the guest still has libvirt's default PS/2 keyboard and mouse,
but its pointer cannot be positioned from outside the guest;
the picture is present and screenshots work,
while no USB device can be added to the 8 GiB guest without the same failure.

### Keep guest RAM below 4 GiB

Creating the ReactOS guest with `--memory 3` makes the same tablet appear as
`USB\Vid_0627&Pid_0001` with `hidusb` and `HID Mouse` with `mouhid`.
Tradeoffs:
this gives up 5 GiB of mvm's default 8 GiB memory,
does not fix the truncation for other 32-bit DMA paths,
and the safe RAM boundary depends on allocation;
3 GiB passed while 8 GiB failed,
and sizes between them were not measured.
The sibling IDE record measured failures at 4 GiB too.

## What does not work

- Attaching a USB tablet to a default 8 GiB ReactOS guest:
  the device becomes `USB\Vid_0000&Pid_0000` with `USB\UNKNOWN`
  and the New Hardware Wizard shows `Unknown device`.
- Attaching a QEMU USB keyboard:
  it gets the same placeholder on its port,
  so a tablet-only or HID-descriptor change is not the cause.
- Treating QEMU's tablet as reporting zero IDs:
  QEMU declares `0x0627:0x0001` and the 3 GiB guest reports those IDs.
- Using the x64 debug build without handling its debug port:
  the MSVC debug kernel's `_WINKD_` build uses the KD transport on COM1 or COM2,
  and no COM2 exists in mvm's domain;
  the kernel debug output needed `/DEBUGPORT=COM1` and a KD responder on the guest's serial pty.

## Upstream filing decision

The `.out-of-scope/` census had no ReactOS or USB-tablet exemption.
The upstream repository is `reactos/reactos`;
its default branch is `master`,
and GitHub issues are disabled (`has_issues: false`),
so bugs are tracked in Jira on `jira.reactos.org`.

### Duplicate and work-in-progress search

Searched on 2026-12-19 through Jira REST `/rest/api/2/search` and GitHub search:

- Jira `text ~ "USB\\Vid_0000&Pid_0000"`:
  0 results.
- Jira `text ~ "USBPORT_CreateDevice"`:
  1 result,
  [CORE-19510](https://jira.reactos.org/browse/CORE-19510),
  "crash with USB floppy connected at boot",
  a different symptom.
- Jira `text ~ "TransferedLen"`:
  6 results,
  none about the unknown-device placeholder on a large-RAM guest.
- Jira `text ~ "USB tablet"`:
  23 results,
  including the fixed [CORE-10116](https://jira.reactos.org/browse/CORE-10116)
  and [CORE-9221](https://jira.reactos.org/browse/CORE-9221),
  none about this 8 GiB failure.
- Jira `text ~ "ScatterGather" AND text ~ "USB"`:
  0 results.
- Jira `text ~ "4GiB" AND text ~ "USB"`:
  0 results.
- GitHub issue search `"USB tablet"`,
  `"4 GiB"` and `"Vid_0000"`:
  empty.
- GitHub PR searches for `USBPORT_MapTransfer`,
  `HighPart`,
  `ScatterGather`,
  `Dma32BitAddresses`,
  `USB 4GB` and `USB high memory`:
  no fix for this path;
  the only related PR is #9856,
  merged in commit `58db9c19e9d399081019260ce618890601bf59e2`,
  which changed `pciidex/pdo.c` and did not fix the HAL fast path.

The nearest existing issue is [CORE-20869](https://jira.reactos.org/browse/CORE-20869),
"pciidex crash when booting in QEMU amd64",
opened 2026-12-01 by Jookia and still untriaged on 2026-12-19.
Its description shows the `SgList->Elements[i].Address.HighPart == 0` assertion
at `pciidex/chipset/pata_io.c:1001` on a QEMU amd64 guest with 8192 MiB of RAM;
its comments note that 6 GiB passes,
7 GiB fails,
and that `IoAllocateMdl` buffers are passed to DMA directly while the heap can be above 4 GiB.
Its thread is about the IDE PRD assertion,
not about USB devices,
but it traces the same HAL DMA condition;
the additive comment draft for it is kept in this record.

The default branch source was checked at commit `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21`:
[`drivers/usb/usbport/usbport.c:2413`][ros-master-usbport-2413] still sets `PhAddress.HighPart = 0;`,
[`drivers/usb/usbport/pnp.c:557-558`][ros-master-pnp-557] still sets `ScatterGather = TRUE` and `Dma32BitAddresses = TRUE`,
and [`hal/halx86/generic/dma.c:2104-2119`][ros-master-dma-2104] still has the null-map-register fast path.
No open PR,
branch or assignee claims a fix for this path.

### 6-constraint check

1. Is it upstream's fault?
   **yes**.
   QEMU's `usb-tablet` reports a valid full-speed descriptor with nonzero IDs,
   and QEMU's UHCI TD buffer field is 32-bit by the UHCI format.
   ReactOS's HAL returns a raw physical address above 4 GiB from its
   `MapRegisterBase == NULL` fast path and `USBPORT_MapTransfer` truncates it.
2. Can upstream fix it?
   **yes**.
   A 32-bit DMA bounce,
   map-register use,
   or a refusal/fallback for buffers above 4 GiB in the HAL scatter/gather path or in `USBPORT_StartDevice` can fix it;
   it is not an architectural impossibility.
3. Are they supporting this use case?
   **yes**.
   ReactOS x64 supports QEMU `pc`,
   more than 4 GiB of guest RAM,
   and USB input devices;
   CORE-20869 already reports the same high-memory condition for the IDE path.
4. Would the repository welcome our contribution?
   **yes with disclosure**.
   [`CONTRIBUTING.md`][ros-contributing] at the checked default branch has an "AI-generated communication" section:
   it forbids AI-written PR descriptions and commit messages,
   and requires other AI-generated text (including Jira) to be clearly labelled
   in a quote block or `<details>` section,
   with the human message making sense without it;
   code contributions also require the author's real name and e-mail.
   No ban on AI-assisted reports was found,
   and no VOUCHED or similar trust system was found in the repository tree or workflows.
   The comment draft carries the required AI label;
   a human must write the covering message and the PR description and commit message.
5. Will they likely fix it?
   **plausible**.
   CORE-20869 is open and untriaged,
   not declined;
   a maintainer commented on it,
   and commit `58db9c19` referenced it without changing the HAL fast path.
   No documented won't-fix or non-goal was found.
6. Have we prototyped a minimal fix compatible with their architecture?
   **not met and not run**.
   Candidate changes are the HAL scatter/gather map-register path
   or `USBPORT_StartDevice`'s DMA description,
   but the required x64 ReactOS build toolchain is not present on this host:
   `configure.sh` needs a RosBE environment and `toolchain-gcc.cmake` names `x86_64-w64-mingw32-*` tools,
   and `x86_64-w64-mingw32-gcc` and `cl` are absent.
   No x64 ReactOS image was built or booted,
   so no patch was produced or verified.
   The draft for CORE-20869 is **do not file as-is**.

### Readiness check

Checked on 2026-12-19 against ReactOS commit `a9f9b6b` and default-branch commit `d352c31`:

1. Reproduce on the latest release and every maintained line:
   **not run**.
   mvm's ReactOS image builds only the newest nightly,
   so only `0.4.17-dev-1443-ga9f9b6b` was tested;
   no released 64-bit ReactOS image was built or booted.
2. Prior art in the code the bug touches:
   **run**.
   Read CORE-20869 in full with its comments,
   PR #9856 and commit `58db9c19`,
   [`CONTRIBUTING.md`][ros-contributing] and [`.github/PULL_REQUEST_TEMPLATE.md`][ros-pr-template],
   the histories of `drivers/usb/usbport/usbport.c`,
   `drivers/usb/usbport/pnp.c`,
   `drivers/usb/usbhub/usbhub.c`,
   `drivers/usb/usbuhci/usbuhci.c` and `hal/halx86/generic/dma.c`,
   and the source excerpts quoted in Root cause.
3. Fit the target's intake:
   **partially run**.
   GitHub issues are disabled;
   the Jira comment on CORE-20869 is the intake path.
   I read the contribution rules and PR template at the checked commit.
   Fields only the poster can answer are the Jira account and the human-written covering note;
   the environment field can use the versions listed in Status.
4. Read what automation does to a new filing:
   **run**.
   [`.github/workflows/build.yml`][ros-build] runs on `push` and `pull_request`;
   [`.github/workflows/stale.yml`][ros-stale] runs on GitHub PRs (GitHub issues are disabled);
   [`.github/labeler.yml`][ros-labeler] labels PRs by changed path.
   No Jira bot or trust-list workflow was found.
5. Re-run duplicate,
   work-in-progress and trust-system searches on the day:
   **run on 2026-12-19** for duplicate and work-in-progress searches;
   the trust-system search over the repository tree and `.github/workflows` found no VOUCHED or similar list.
   A repeat on a posting day was not run because posting is not authorized here.
6. Run the draft's reproduction exactly as written:
   **run on 2026-12-19** on fresh mvm guests;
   the exact commands and outputs are in Verification.
7. Make the reproduction runnable for others in a clean-machine repository:
   **not run**.
   Creating a public or private repository requires the owner's permission,
   and this run was told to create no repository.
   No workflow-backed reproduction repository exists.
8. Verdict:
   **not ready and no filing recommendation**.
   Missing:
   a built and booted minimal-fix prototype,
   a clean-machine reproduction repository with its red CI run,
   and owner authorization to post.
   Filing is the poster's decision;
   the risk is that a public comment is tied to the poster's account,
   ReactOS's contribution policy requires clear AI labels on Jira text,
   and an unlabelled AI contribution may be closed.

### Additive comment draft for CORE-20869

Post a human-written covering note with this labelled draft in a quote block or `<details>` section.
Do not post it as-is while constraint 6 is unverified.

~~~md
> **AI-generated analysis, provided for the reporter's and maintainers' review.**
> The same high-memory DMA condition also breaks USB devices on a QEMU amd64 guest.
> On a ReactOS `0.4.17-dev-1443-ga9f9b6b` (commit
> `a9f9b6b3564265852255ed984eca1db303a785bb`) guest with 8 GiB of RAM,
> a QEMU USB tablet on the `piix3-uhci` controller appears as
> `USB\Vid_0000&Pid_0000` with `HardwareID: USB\UNKNOWN` and
> `DeviceDesc: Unknown device`; a QEMU USB keyboard fails the same way.
> The same tablet on a 3 GiB guest appears as `USB\Vid_0627&Pid_0001`
> and binds `hidusb` and `mouhid`.
>
> The kernel debugger log on the 8 GiB guest shows:
> `USBPORT_CreateDevice: ERROR!!! TransferedLen - 12, Status - 0`
> followed by `USBH_CreateDevice: USBD_CreateDeviceEx() failed - C000009C`.
> `TransferedLen` is hexadecimal (18 bytes) and `Status` is success,
> so the descriptor bytes were not written to the allocated buffer.
>
> `USBH_PdoQueryId` returns `USB\Vid_0000&Pid_0000` only when
> `USBHUB_PDO_FLAG_INIT_PORT_FAILED` is set
> ([pnp.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1594-L1603)).
> `USBPORT_CreateDevice` fails the descriptor checks on the buffer it read
> ([device.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1168-L1196)).
> `USBPORT_StartDevice` requests a 32-bit PCI scatter/gather adapter
> ([pnp.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/pnp.c#L553-L566)).
> `HalGetAdapter` sets `MapRegisters = 0` for PCI scatter/gather
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717)),
> so `HalAllocateAdapterChannel` passes a null map-register base
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591)),
> and `IoMapTransfer` returns the raw physical address without the
> maximum-address check
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119),
> [dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178)).
> `USBPORT_MapTransfer` then sets `PhAddress.HighPart = 0`
> ([usbport.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/usbport.c#L2401-L2413)),
> and the UHCI TD stores only the low 32 bits in its `ULONG Buffer` field
> ([hardware.h](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/hardware.h#L202-L202)).
> QEMU's UHCI model has a 32-bit `td->buffer` and writes the IN data there
> ([hcd-uhci.c](https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L96-L101),
> [hcd-uhci.c](https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L714-L715)).
> The tablet descriptor itself reports `0x0627:0x0001` in QEMU
> ([dev-hid.c](https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L398-L410)).
>
> This is consistent with the `IoAllocateMdl` heap-above-4-GiB comment on this issue.
> A fix in the HAL fast path or a bounce fallback for 32-bit scatter/gather devices
> would cover both the IDE assertion and USB enumeration; no build or boot test was done here.
> I did not test a USB mass-storage device because both UHCI ports were occupied.
~~~

## Reference links

[ros-pnp-1594]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1594-L1603
[ros-pnp-1632]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1632-L1641
[ros-usbhub-4504]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4504-L4513
[ros-usbhub-4601]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4601-L4603
[ros-iface-47]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/iface.c#L47-L51
[ros-device-1126]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1126-L1152
[ros-device-1168]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1168-L1196
[ros-device-1231]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1231-L1231
[ros-usbport-pnp-553]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/pnp.c#L553-L566
[ros-dma-711]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717
[ros-dma-771]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L771-L785
[ros-dma-1580]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591
[ros-dma-2104]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119
[ros-dma-2174]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178
[ros-dma-233]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L233-L252
[ros-usbport-2401]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/usbport.c#L2401-L2413
[ros-uhci-1144]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/usbuhci.c#L1144-L1145
[ros-uhci-202]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/hardware.h#L202-L202
[qemu-device-297]: https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L297-L312
[qemu-device-398]: https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L398-L410
[ros-usb-h]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/psdk/usb.h#L84-L84
[ros-contributing]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/CONTRIBUTING.md?plain=1#L80-L88
[ros-pr-template]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/PULL_REQUEST_TEMPLATE.md?plain=1#L1-L1
[ros-build]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/build.yml#L2-L2
[ros-stale]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/stale.yml#L23-L28
[ros-labeler]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/labeler.yml#L1-L12
[ros-master-usbport-2413]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/drivers/usb/usbport/usbport.c#L2408-L2413
[ros-master-pnp-557]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/drivers/usb/usbport/pnp.c#L555-L562
[ros-master-dma-2104]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/hal/halx86/generic/dma.c#L2104-L2119
[qemu-uhci-96]: https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L96-L101
[qemu-uhci-714]: https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L714-L715
