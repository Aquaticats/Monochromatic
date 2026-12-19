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
the source trace was read in ReactOS and QEMU,
a local mvm 8 GiB guest had no network adapter in `ipconfig` while a 3 GiB control guest had `10.0.2.15` on 2026-12-19,
and a GitHub Actions reproduction repository for the sibling IDE assertion passed its 3 GiB control
and failed its 8 GiB assertion in two runs on 2026-12-19.
Open:
a minimal HAL patch was built and booted for the sibling IDE assertion,
its CI job passed the 8 GiB IDE boot on 2026-12-19,
but it did not restore the missing network adapter in the 8 GiB `mvm` guest,
no USB tablet was present in the `mvm` runs to test the USB path,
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

### Local mvm network check on 2026-12-19

Two additional ReactOS guests were made through `mvm` on the libvirt backend from build `0.4.17-dev-1443-ga9f9b6b`,
in a throwaway `HOME` and `XDG_CACHE_HOME` with the cached template:
`reactos-core-20869-comment-1-a` with the default 3 GiB and `reactos-core-20869-comment-1-b` with `--memory 8`.
On the 3 GiB guest,
`mvm exec reactos-core-20869-comment-1-a -- ipconfig` showed an Ethernet adapter with IPv4 address `10.0.2.15` and gateway `10.0.2.2`.
On the 8 GiB guest,
`mvm exec reactos-core-20869-comment-1-b -- ipconfig` printed only `ReactOS IP Configuration` and listed no adapter.
Both screenshots showed the desktop.
Both guests were destroyed through `mvm`.
`mvm` gives ReactOS guests a SATA disk and omits the USB tablet above 3 GiB,
so this run's local reproduction could cover only the 8 GiB guest's missing network adapter;
the public reproduction repository covers the sibling IDE assertion.

### Patched HAL check on 2026-12-19

The sibling record's [patched HAL prototype](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md#patched-hal-prototype-on-2026-12-19)
was booted in throwaway `mvm` guests on 2026-12-19;
its [patched-hal CI job](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105)
succeeded at 8 GiB on 2026-12-19.
With the patched HAL at 8 GiB,
`ipconfig` still printed only `ReactOS IP Configuration` and listed no adapter;
at 3 GiB it showed `10.0.2.15` and gateway `10.0.2.2`.
The `mvm` domain had no USB tablet,
so the patched HAL's USB-tablet result was not measured;
the patched adapter declaration in `USBPORT_StartDevice` is unchanged at
`Dma32BitAddresses = TRUE` and `ScatterGather = TRUE`.
Both guests were destroyed through `mvm`.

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
- Jira `text ~ "IoMapTransfer"`:
  0 results.
- Jira `text ~ "pciidex" AND text ~ "QEMU"`:
  7 results,
  with [CORE-20869](https://jira.reactos.org/browse/CORE-20869) the matching high-memory assertion.
- GitHub issue search `"USB tablet"`,
  `"4 GiB"` and `"Vid_0000"`:
  empty.
- GitHub PR searches for `USBPORT_MapTransfer`,
  `HighPart`,
  `ScatterGather`,
  `Dma32BitAddresses`,
  `USB 4GB`,
  `USB high memory`,
  `IoMapTransfer` and `pciidex`:
  no fix for this path;
  the only related PR is #9856,
  merged on 2026-12-15 (merge commit `68f7531d277caba2dc08f334cbf60144a0070594`;
  commit `58db9c19e9d399081019260ce618890601bf59e2` referenced in CORE-20869),
  which changed `pciidex/pdo.c` and did not fix the HAL fast path.

The matching issue is [CORE-20869](https://jira.reactos.org/browse/CORE-20869),
"pciidex crash when booting in QEMU amd64",
opened 2026-12-01 by Jookia and still Untriaged and unassigned on 2026-12-19.
Its description shows the `SgList->Elements[i].Address.HighPart == 0` assertion
at `pciidex/chipset/pata_io.c:1001` on a QEMU amd64 guest with 8192 MiB of RAM;
its comments note that 6 GiB passes,
7 GiB fails,
and that `IoAllocateMdl` buffers are passed to DMA directly while the heap can be above 4 GiB.
Its thread is about the IDE PRD assertion,
not about USB devices,
but it traces the same HAL DMA condition;
one additive comment covering both this record and
[the sibling IDE record](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md) is kept below.

The default branch source was checked at commit `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21`:
[`drivers/usb/usbport/usbport.c:2413`][ros-master-usbport-2413] still sets `PhAddress.HighPart = 0;`,
[`drivers/usb/usbport/pnp.c:557-558`][ros-master-pnp-557] still sets
`ScatterGather = TRUE` and `Dma32BitAddresses = TRUE`,
and [`hal/halx86/generic/dma.c:2104-2119`][ros-master-dma-2104] still has the null-map-register fast path.
No open PR,
branch or assignee claims a fix for this path.

Trust-system search on 2026-12-19:
`gh search code 'VOUCHED repo:reactos/reactos'` and `gh search code 'vouch repo:reactos/reactos'` returned no matches;
`.github/workflows` holds `build.yml`,
`labeler.yml`,
`problem-matcher.json` and `stale.yml`,
with no trust-list workflow.
The filer should check the live repository again on the day of posting.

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
   or a refusal/fallback for buffers above 4 GiB in the HAL scatter/gather path
   or in `USBPORT_StartDevice` can fix it;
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
   contributions that ignore this may be closed without review;
   code contributions also require the author's real name and e-mail.
   No ban on labelled AI-assisted reports was found,
   and no VOUCHED or similar trust system was found in the repository tree or workflows.
5. Will they likely fix it?
   **plausible**.
   CORE-20869 is open and untriaged,
   not declined;
   a maintainer commented on it,
   and commit `58db9c19` referenced it without changing the HAL fast path.
   No documented won't-fix or non-goal was found.
6. Have we prototyped a minimal fix compatible with their architecture?
   **met for the IDE path;
   not met for the network path**.
   [The patch file](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.patch)
   makes `HalBuildScatterGatherList` refuse a 32-bit bus master scatter/gather
   request when any spanned page lies above its maximum physical address,
   so ATAPI can fall back to PIO;
   it built as `halmp.dll` with RosBE-Unix 2.2.1.
   The patched 8 GiB `mvm` guest reached the desktop and its agent answered `ver`,
   but `ipconfig` still listed no network adapter;
   the 3 GiB control kept `10.0.2.15`.
   The USB tablet was not tested with the patch because `mvm` omitted it.
   The public reproduction repository's `patched-hal` job succeeded on the IDE-installed nightly at 8 GiB in
   [run 50484734105](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105).

Constraint 6 is met for the IDE path and not met for the network path,
so filing is recommended for the owner's decision with that limit stated;
the draft is kept as the prepared text.

### Readiness check

Checked on 2026-12-19 against ReactOS commit `a9f9b6b` and default-branch commit `d352c31`:

1. Reproduce on the latest release and every maintained line:
   **not run on 0.4.16;
   the i386 line cannot hit this path**.
   The ReactOS download page lists 0.4.16 as the latest release,
   and the SourceForge 0.4.16 folder lists only i386 files
   (`ReactOS-0.4.16-i386.zip`,
   `ReactOS-0.4.16-RC2-i386.iso` and the source archive);
   no x64 release exists.
   The x64 nightly pinned in the workflow is the only x64 build tested.
   The i386 line cannot hit this path:
   at tag `0.4.16`,
   `ntoskrnl/ke/i386/cpu.c` initialises `Ke386Pae = FALSE`,
   `ntoskrnl/mm/ARM3/iosup.c` asserts `PhysicalAddress.HighPart == 0` for
   every non-AMD64 architecture and says there is no PAE build,
   and FreeLoader's `MempAddMemoryBlock` in `boot/freeldr/freeldr/ntldr/wlmemory.c` skips blocks at or past
   `MM_MAX_PAGE`,
   which `boot/freeldr/freeldr/include/mm.h` defines as `0xFFFFF` pages
   (4 GiB) without `_X86PAE_`;
   it also shortens a block crossing that limit.
   An i386 guest therefore keeps all RAM below 4 GiB and cannot put a DMA buffer above it;
   a separate i386 CI boot was not run.
   CORE-20869's reporter notes that an i386 build boots.
2. Prior art in the code the bug touches:
   **run** on 2026-12-19.
   Read CORE-20869 in full with its comments,
   PR #9856 and commit `58db9c19`,
   [`CONTRIBUTING.md`][ros-contributing] and [`.github/PULL_REQUEST_TEMPLATE.md`][ros-pr-template],
   the histories of `drivers/usb/usbport/usbport.c`,
   `drivers/usb/usbport/pnp.c`,
   `drivers/usb/usbhub/usbhub.c`,
   `drivers/usb/usbuhci/usbuhci.c`,
   `usbport/device.c` and `hal/halx86/generic/dma.c`,
   and the source excerpts quoted in Root cause.
3. Fit the target's intake:
   **run** on 2026-12-19.
   GitHub issues are disabled;
   the Jira comment on CORE-20869 is the intake path.
   Read the contribution rules and PR template at the checked commit.
   The fields only the poster can answer are the Jira account that posts and the
   short covering note in the poster's own words;
   the environment field can use the versions listed in Status.
4. Read what automation does to a new filing:
   **run** on 2026-12-19.
   [`.github/workflows/build.yml`][ros-build] runs on `push` and `pull_request`;
   [`.github/workflows/stale.yml`][ros-stale] runs on GitHub PRs (GitHub issues are disabled);
   [`.github/labeler.yml`][ros-labeler] labels PRs by changed path.
   No Jira bot or trust-list workflow was found.
5. Re-run duplicate,
   work-in-progress and trust-system searches on the day:
   **run on 2026-12-19** with the queries written in "Duplicate and work-in-progress search";
   CORE-20869 remains Untriaged and unassigned,
   the cited source still exists on the default branch at `d352c31`,
   and the trust search found no match.
   The owner should repeat this on the actual posting day.
6. Run the draft's reproduction exactly as written:
   **run on 2026-12-19**.
   The GitHub Actions workflow in the reproduction repository passed the 3 GiB
   control boot and failed the 8 GiB assertion step in two runs:
   [run 1](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50465721172) and [run 2](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50466237611).
   The `patched-hal` job built the patch and passed the 8 GiB IDE boot in
   [run 3](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105).
   The local mvm 3 GiB and 8 GiB `ipconfig` runs are recorded in Verification.
7. Make the reproduction runnable by others:
   **run on 2026-12-19**.
   Repository <https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction>
   was created private on 2026-12-19,
   its two red runs were checked,
   and every file,
   commit message and commit author was read before it was made public on 2026-12-19.
   The commit author is `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`.
   Later commit `bb2323ab4c3bb19456d99ba711a2e4c7bbc02e2f` added the patch and the `patched-hal` job;
   its files,
   message and author were read before pushing on 2026-12-19.
   Its README names CORE-20869 and the additive comment;
   it holds none of this repository's code,
   no local path and no token.
8. Verdict:
   **prepared for the owner to post;
   filing recommended for the IDE path** because constraint 6 is met there and not for the network path.
   Filing is the poster's decision.
   Risk to the poster:
   a public Jira comment is tied to the poster's account;
   ReactOS's contribution policy requires clear AI labels and says contributions
   that ignore it may be closed without review;
   no VOUCHED or similar trust system was found on 2026-12-19 at `d352c31`,
   but trust and blocklist systems exist elsewhere and were not surveyed,
   and a maintainer could judge an AI-generated report low-effort and denounce the poster;
   the reproduction lowers that risk but does not remove it.

### Final additive comment for CORE-20869

Outside the fence,
the fields only the poster can answer are the Jira account that posts and the
short covering note in the poster's own words.
The covering note must carry the facts listed in the bracketed placeholder,
and all AI-written text goes inside the single `{quote}` block,
labelled on its first line.
The text is Jira wiki markup,
because ReactOS Jira renders that and not Markdown:
CORE-20869 and CORE-15767 use `{code}` and `{{...}}`,
and CORE-10495 shows a single line break rendered as a forced break.
So each paragraph is one line,
code is `{{...}}`,
and blocks are `{noformat}`.
`pandoc` 3.11 converted the Markdown draft (`--from=gfm --to=jira --wrap=none`),
and its Jira reader parsed the result back as one `{quote}` block;
Jira's own renderer was not run.
The poster writes any PR description or commit message themselves
(`CONTRIBUTING.md` line 84);
code commits need the author's real legal name (`CONTRIBUTING.md` lines 66 to 67).
The prototype diff is [the patch file](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.patch)
in this repository and `reactos-hal-above-4gib.patch` in the public reproduction repository.
The source links in this draft were opened in `agent-browser` on 2026-12-19 and landed on their quoted lines.

The checks the owner should do before posting:
read the final text and the reproduction repository,
check the live repository for a trust or blocklist system and for any new comment or fix on CORE-20869,
write the covering note in their own words,
switch Jira's editor to its preview to see the text rendered,
and post from their own Jira account.

~~~text
\[OWNER MESSAGE PLACEHOLDER: replace this bracket with a short covering note in your own words. It must say that you are posting an AI-generated analysis for review, that it traces the CORE-20869 assertion and a USB-tablet/network failure to ReactOS's 32-bit DMA path, that a public reproduction repository carries two failing CI runs and a minimal HAL patch, that the patched-HAL CI job booted the IDE disk at 8 GiB while the 8 GiB mvm guest still had no network adapter, and that no upstream submission has been posted. This message must make sense without the block below.\]

{quote}
*AI-generated analysis* (written by an AI coding assistant; machine-checked by the linked CI runs and guest runs, not verified by the poster)

The same 32-bit DMA condition in ReactOS's HAL affects both the IDE assertion reported here and USB devices on QEMU amd64 guests with more than 4 GiB of RAM.

*User-visible result.* An installed ReactOS {{0.4.17-dev-1443-ga9f9b6b}} system (commit {{a9f9b6b3564265852255ed984eca1db303a785bb}}) on QEMU's PIIX3 IDE controller does not reach the desktop with 8 GiB of guest RAM: it stops on {{STATUS_ASSERTION_FAILURE}} ({{0xC0000420}}) naming {{pciidex.sys}} at address {{0xFFFFF88075FF90B4}}, which maps to {{PciIdePreparePrdTable}}'s {{ASSERT(SgList->Elements[i].Address.HighPart == 0)}} at [pata_io.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/pata_io.c#L995-L1001]. At 4 GiB the screen instead names {{fastfat.sys}}: the same {{int 0x2c}} raises {{STATUS_ASSERTION_FAILURE}}, which {{FsRtlIsNtstatusExpected}} accepts ([filter.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/fsrtl/filter.c#L61-L67]), so {{FatExceptionFilter}} stores it ([fatdata.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L288-L294]) and {{FatFsdRead}} calls {{FatProcessException}} ([read.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/read.c#L251-L260]) at {{DISPATCH_LEVEL}}; its {{PAGED_CODE()}} ([fatdata.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L322-L354], [kefuncs.h|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/kefuncs.h#L1396-L1401]) raises the second assertion seen in {{fastfat.sys}}. The 3 GiB control boot of the same installed disk reaches the desktop.

The PATA channel requests a 32-bit PCI scatter/gather DMA adapter in [pdo.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/pdo.c#L39-L44]. For PCI scatter/gather, {{HalGetAdapter}} sets {{MapRegisters = 0}} ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717]), leaves {{NeedsMapRegisters}} false ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L771-L781]), and {{HalAllocateAdapterChannel}} passes a null map-register base to the execution routine ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591]). {{HalpScatterGatherAdapterControl}} passes that null base to {{IoMapTransfer}} ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1022-L1027]), whose {{MapRegisterBase == NULL}} fast path returns the raw physical address ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119]) without the {{HalpGetAdapterMaximumPhysicalAddress}} check used by the map-register path ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178], [dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L233-L252]). A disk I/O buffer page above 4 GiB therefore reaches the 32-bit PRD assert through the ATAPI scatter/gather list ([scsi.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/atapi/scsi.c#L555-L561]).

The AHCI channel sets {{CHANNEL_FLAG_64_BIT_DMA}} only when the controller reports {{AHCI_CAP_S64A}} ([ahci_generic.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_generic.c#L398-L402]), writes both PRD halves, and relaxes the assert only for 64-bit DMA ([ahci_io.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_io.c#L244-L248]). That is why the same disk on QEMU's {{ich9-ahci}} SATA controller reaches the desktop at 2, 4 and 8 GiB, while a 32-bit-only AHCI controller would still hit the same assert (that configuration was not tried). The {{Dma64BitAddresses}} change in commit {{58db9c19}} does not alter the PATA path.

*USB devices and network.* On the same build, a QEMU USB tablet attached to an 8 GiB guest's {{piix3-uhci}} controller appears as {{USB\Vid_0000&Pid_0000}} with {{HardwareID: USB\UNKNOWN}} and {{DeviceDesc: Unknown device}}; a QEMU USB keyboard gets the same placeholder on the other port. The same tablet on a 3 GiB guest is recognized as {{USB\Vid_0627&Pid_0001}} and binds {{hidusb}} and {{mouhid}}. The x64 debug build's kernel debugger log on the 8 GiB guest shows: {{USBPORT_CreateDevice: ERROR\!\!\! TransferedLen - 12, Status - 0}}, followed by {{USBH_CreateDevice: USBD_CreateDeviceEx() failed - C000009C}}. {{TransferedLen}} is hexadecimal (18 bytes, the device descriptor length) and {{Status}} is success, so the transferred bytes never reached the allocated buffer.

{{USBH_PdoQueryId}} returns the placeholder only when {{USBHUB_PDO_FLAG_INIT_PORT_FAILED}} is set ([pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1594-L1603], [pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1632-L1641]), after {{USBD_CreateDeviceEx}} fails ([usbhub.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4504-L4513], [usbhub.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4601-L4603]). {{USBPORT_CreateDevice}} reads the descriptor into a 64-byte pool buffer ([device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1126-L1152]) and rejects it at [device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1168-L1196], returning {{STATUS_DEVICE_DATA_ERROR}} ([device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1231-L1231]). {{USBPORT_StartDevice}} requests a 32-bit PCI scatter/gather adapter ([pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/pnp.c#L553-L566]), which takes the same {{IoMapTransfer}} fast path. {{USBPORT_MapTransfer}} then sets {{PhAddress.HighPart = 0}} ([usbport.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/usbport.c#L2401-L2413]); the UHCI TD stores only the low 32 bits in its {{ULONG Buffer}} field ([usbuhci.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/usbuhci.c#L1144-L1145], [hardware.h|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/hardware.h#L202-L202]). QEMU's UHCI model defines a 32-bit {{td->buffer}} and writes incoming data there ([hcd-uhci.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L96-L101], [hcd-uhci.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L714-L715]), while the tablet descriptor itself reports {{0x0627:0x0001}} with {{bMaxPacketSize0 = 8}} ([dev-hid.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L297-L312], [dev-hid.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L398-L410]). On the 3 GiB guest the descriptor buffer lies below 4 GiB, so its address survives the 32-bit path. A USB mass-storage device was not tried; the two ports held the tablet and keyboard.

In a local mvm test with a SATA disk, an 8 GiB ReactOS guest also had no network adapter in {{ipconfig}}, while a 3 GiB guest showed {{10.0.2.15}}; the network driver was not traced separately. With the minimal HAL patch, the 8 GiB mvm guest reached the desktop and its agent answered {{ver}}, but {{ipconfig}} still listed no adapter; the 3 GiB control kept {{10.0.2.15}}.

*Reproduction.* A minimal reproduction repository is at [https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction]. Its GitHub Actions workflow pins this build by SHA-256, installs it unattended on an IDE disk, runs a 3 GiB control boot that reaches the desktop, and fails the 8 GiB boot on the assertion. Two runs on 2026-12-19 failed on that 8 GiB assertion step after the control passed: [run 1|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50465721172] and [run 2|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50466237611]. It also carries the minimal HAL patch as {{reactos-hal-above-4gib.patch}} and a {{patched-hal}} workflow job that builds {{halmp.dll}} from the same commit, writes it into the installed disk, and boots it at 8 GiB; that job passed in [run 3|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105].

*Suggested fix.* The fix belongs in the HAL's 32-bit scatter/gather path (allocate map registers and bounce buffers, or refuse or fall back for buffers above 4 GiB), or in the PATA driver's DMA decision and {{USBPORT_StartDevice}}'s DMA description. The minimal patch in the reproduction repository makes {{HalBuildScatterGatherList}} refuse a 32-bit bus master scatter/gather request when any spanned page lies above the adapter's maximum physical address, so ATAPI falls back to PIO; it booted the installed disk at 8 GiB on PIIX3 IDE, and the 3 GiB control kept working. It did not restore the 8 GiB mvm guest's network adapter.
{quote}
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
