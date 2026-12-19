# ReactOS 0.4.17-dev-1443-ga9f9b6b 64-bit debug crashes on QEMU's IDE controller above 4 GiB of guest RAM

## Status

Unapproved and non-final.
On 2026-12-19 the owner answered "I will post it (Recommended)" for the CORE-20869 comment draft in the question tool,
after a summary that quoted its opening text,
its checks before posting and the risk to the poster;
the owner posts it.
Done and checked:
the `pciidex.sys` screen at 8 GiB and the `fastfat.sys` screen at 4 GiB were mapped
to instructions in the boot CD's two drivers and traced to source at commit `a9f9b6b3564265852255ed984eca1db303a785bb`;
the SATA/AHCI path was rechecked live through `mvm` at 4 GiB and 8 GiB on 2026-12-19;
the GitHub Actions reproduction repository,
run with QEMU TCG,
passed its 3 GiB control boot and failed its 8 GiB IDE assertion in two runs on 2026-12-19,
and its `patched-hal` job passed the 8 GiB IDE boot in both runs;
the earlier KVM failures of patched jobs and unpatched control boots stopped at the address of a separate `ntoskrnl.exe` assertion at `IoCreateFile`'s `PAGED_CODE` check,
identified from a serial debug log,
and no job stopped at it under TCG
([the separate record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md));
a minimal HAL patch was built as `halmp.dll` and booted in `mvm` guests at 3 and 8 GiB.
Open:
the IDE runs were not repeated through `mvm`,
whose ReactOS guests use a SATA disk;
the `fastfat.sys` catch path is inferred from source rather than from a backtrace;
the `mvm` guests use a SATA disk,
which reached the desktop at 8 GiB without the patch,
so they do not test the IDE path;
the 8 GiB `mvm` guest with the patch still has no network adapter,
and no USB tablet was present in those `mvm` runs;
and nothing was posted upstream.

## Symptom

Booting the 64-bit debug build of ReactOS on QEMU's `pc` machine (`i440fx`,
PIIX3 IDE) crashes while the disk is on the IDE controller and the guest has 4 GiB or more of RAM.
The same installed disk on QEMU's AHCI controller reaches the desktop.
Both IDE crash screens share exception code `0xC0000420` (`STATUS_ASSERTION_FAILURE`).

At 4 GiB of guest RAM with a 10 GiB disk,
the screen names `fastfat.sys`:

```text
# boot screen of case-ide-4g
*** STOP: 0x0000001E (0xFFFFFFFFC0000420,0xFFFFF88075D77AF9,0xFFFFF88075A9D0,0x0000000000000000)

***   fastfat.sys - Address FFFFF88075D77AF9 base at FFFFF88075D44000, DateStamp
6b1d966a
```

At 8 GiB of guest RAM,
with either a 10 GiB disk or a 40 GiB disk,
the screen names `pciidex.sys`:

```text
# boot screen of case-one-cpu-8g and of the 40 GiB size case
*** STOP: 0x0000007E (0xFFFFFFFFC0000420,0xFFFFF88075FF90B4,0xFFFFF88075CABE50,0xFFFFF88075CAB8B0)

***   pciidex.sys - Address FFFFF88075FF90B4 base at FFFFF88075FEC000, DateStamp
6b1d96a1
```

The existing Jira report [CORE-20869][core-20869] has the same assertion at
`drivers/storage/ide/pciidex/chipset/pata_io.c`,
line 1001,
on a QEMU `pc` boot CD at 8 GiB;
its reporter adds that an i386 build boots,
that Q35 works,
and that 6 GiB worked while 7 GiB failed.

## Root cause

### The `pciidex.sys` screen is the 32-bit PRD address assertion

The loaded base and crash address of the 8 GiB screen map onto the boot CD's
`amd64/system32/drivers/pciidex.sys` (`DateStamp 6b1d96a1`):

```asm
// boot CD: amd64/system32/drivers/pciidex.sys, preferred addresses
1d094: cmpl   $0x0, 0x14(%rcx,%rax,1)   ; SgList->Elements[i].Address.HighPart
1d099: je     0x1d0a5
; ...
1d0b4: int    $0x2c                     ; assertion failure
```

The screen address `0xFFFFF88075FF90B4` minus the loaded base `0xFFFFF88075FEC000` is `0xD0B4`;
adding the PE image base `0x10000` gives the preferred address `0x1D0B4`.
That instruction is the assert in `PciIdePreparePrdTable`:

```c
// drivers/storage/ide/pciidex/chipset/pata_io.c:995-1001
        ULONG Address = SgList->Elements[i].Address.LowPart;
        ULONG Length = SgList->Elements[i].Length;

        ASSUME(Length != 0);

        /* 32-bit DMA */
        ASSERT(SgList->Elements[i].Address.HighPart == 0);
```

Source:
[pata_io.c][pata-995].
The function runs over the scatter/gather list and writes the ATA bus-master PRD entries from `Address` alone;
a high half that is not zero is an assertion in a debug build and would silently truncate the buffer address
in a retail build.

The IDE channel asks the HAL for a 32-bit DMA adapter,
while the AHCI channel asks to use the 64-bit flag when the controller reports `AHCI_CAP_S64A`:

```c
// drivers/storage/ide/pciidex/pdo.c:39-44
    DeviceDescription.Master = TRUE;
    DeviceDescription.ScatterGather = TRUE;
    DeviceDescription.Dma32BitAddresses = !(ChanData->ChanInfo & CHANNEL_FLAG_64_BIT_DMA);
    DeviceDescription.InterfaceType = PCIBus;
    DeviceDescription.MaximumLength = ChanData->MaximumTransferLength;
```

Source:
[pdo.c][pdo-39].
The PATA channel never sets `CHANNEL_FLAG_64_BIT_DMA`;
`ahci_generic.c` sets it only when the AHCI capability has `AHCI_CAP_S64A`:

```c
// drivers/storage/ide/pciidex/chipset/ahci_generic.c:398-402
        ChanData->ChanInfo = CHANNEL_FLAG_PIO_VIA_DMA;

        if (Controller->AhciCapabilities & AHCI_CAP_S64A)
            ChanData->ChanInfo |= CHANNEL_FLAG_64_BIT_DMA;
```

Source:
[ahci_generic.c][ahci-generic-398].
The AHCI PRD builder writes both halves of the 64-bit entry and relaxes the assert only for 64-bit DMA:

```c
// drivers/storage/ide/pciidex/chipset/ahci_io.c:244-248
        ASSERT(Is64BitDma || (SgList->Elements[i].Address.HighPart == 0));
        ASSERT(i < ChanData->MaximumPhysicalPages);

        PrdTableEntry->DataBaseLow = SgList->Elements[i].Address.LowPart;
        PrdTableEntry->DataBaseHigh = SgList->Elements[i].Address.HighPart;
```

Source:
[ahci_io.c][ahci-io-244].
This is why the same high buffer address is rejected by PATA and accepted by the 64-bit AHCI path.

### How a buffer above 4 GiB reaches the PRD table

The flaw is in ReactOS's HAL scatter/gather path,
not in the PATA driver's request.
For PCI scatter/gather,
`HalGetAdapter` sets `MapRegisters = 0` even when the device declares `Dma32BitAddresses`:

```c
// hal/halx86/generic/dma.c:711-717
    MaximumLength = DeviceDescription->MaximumLength & MAXLONG;
    if ((DeviceDescription->ScatterGather) &&
        ((DeviceDescription->InterfaceType == Eisa) ||
         (DeviceDescription->InterfaceType == PCIBus)))
    {
        MapRegisters = 0;
    }
```

Source:
[dma.c][dma-711].
Because `MapRegisters` is zero,
the adapter is marked as needing no map registers and keeps the page count for later:

```c
// hal/halx86/generic/dma.c:771-781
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

Source:
[dma.c][dma-771].
In `HalAllocateAdapterChannel` the map-register branch requires `AdapterObject->NeedsMapRegisters`;
otherwise it passes a null map-register base to the execution routine:

```c
// hal/halx86/generic/dma.c:1511 and 1580-1591
    if ((NumberOfMapRegisters) && (AdapterObject->NeedsMapRegisters))
    {
// ...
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

Source:
[dma.c][dma-1511],
[dma.c][dma-1580].
`HalpScatterGatherAdapterControl` then passes that null base to `IoMapTransfer`:

```c
// hal/halx86/generic/dma.c:1022-1027
        TempElements[ElementCount].Address = IoMapTransfer(AdapterObject,
                                                           AdapterControlContext->Mdl,
                                                           MapRegisterBase,
                                                           CurrentVa + (AdapterControlContext->Length - RemainingLength),
                                                           &TempElements[ElementCount].Length,
                                                           AdapterControlContext->WriteToDevice);
```

Source:
[dma.c][dma-1022].
`IoMapTransfer` takes a fast path for a null map-register
base and returns the physical address with no check against the adapter's maximum acceptable address:

```c
// hal/halx86/generic/dma.c:2104-2119
    if (MapRegisterBase == NULL)
    {
        while (TransferLength < *Length)
        {
            MdlPage1 = *MdlPagesPtr;
            MdlPage2 = *(MdlPagesPtr + 1);
            if (MdlPage1 + 1 != MdlPage2) break;
            if ((MdlPage1 ^ MdlPage2) & ~0xFFFFF) break;
            TransferLength += PAGE_SIZE;
            MdlPagesPtr++;
        }

        if (TransferLength < *Length) *Length = TransferLength;

        return PhysicalAddress;
    }
```

Source:
[dma.c][dma-2104].
The map-register path lower in the same function does check `HalpGetAdapterMaximumPhysicalAddress(AdapterObject)`,
which returns `0xFFFFFFFF` for a 32-bit master,
but that check is never reached on this fast path:

```c
// hal/halx86/generic/dma.c:2174-2178
        HighestAcceptableAddress = HalpGetAdapterMaximumPhysicalAddress(AdapterObject);
        if ((PhysicalAddress.QuadPart + TransferLength) > HighestAcceptableAddress.QuadPart)
        {
            UseMapRegisters = TRUE;
            PhysicalAddress = RealMapRegisterBase[Counter].PhysicalAddress;
```

Source:
[dma.c][dma-2174],
[dma.c][dma-233].
The ATAPI port driver obtains this scatter/gather list from the HAL while at `DISPATCH_LEVEL`,
then calls the channel's `PreparePrdTable` callback:

```c
// drivers/storage/ide/atapi/scsi.c:555-561
    ASSERT(KeGetCurrentIrql() == DISPATCH_LEVEL);

    Request->SgList = SgList;
    Request->Flags |= REQUEST_FLAG_HAS_SG_LIST;

    PortData->PreparePrdTable(PortData->ChannelContext, Request, SgList);
    AtaReqStartIo(Request);
```

Source:
[scsi.c][scsi-555].
For PATA,
that callback is `PciIdePreparePrdTable`
(`pata_generic.c:1112`).
Therefore any page of a disk I/O buffer that lies at or above 4 GiB reaches the PATA PRD assert unchanged.

### Why the 4 GiB screen names `fastfat.sys`

The 4 GiB screen's address maps onto a different instruction in the boot CD's
`amd64/system32/drivers/fastfat.sys` (`DateStamp 6b1d966a`):
`0xFFFFF88075D77AF9` minus loaded base `0xFFFFF88075D44000` is `0x33AF9`,
and adding image base `0x10000` gives preferred address `0x43AF9`.

```asm
// boot CD: amd64/system32/drivers/fastfat.sys, preferred addresses
43ad6: call   0x11010                   ; KeGetCurrentIrql
43ade: cmp    $0x1,%eax                 ; APC_LEVEL
43ae1: jle    0x43afb
43ae3: call   0x11010
43aed: lea    0x17760(%rip),%rcx        ; "NTDDK: Pageable code called at IRQL > APC_LEVEL"
43af4: call   0x16c8f                   ; DbgPrint
43af9: int    $0x2c                     ; DbgRaiseAssertionFailure
```

That is `PAGED_CODE()` at the entry of `FatProcessException`:

```c
// drivers/filesystems/fastfat/fatdata.c:322-354
NTSTATUS
FatProcessException (
    IN PIRP_CONTEXT IrpContext,
    IN PIRP Irp,
    IN NTSTATUS ExceptionCode
    )
// ...
    PAGED_CODE();
```

Source:
[fatdata.c][fatdata-322].
`PAGED_CODE()` checks that the current IRQL is not above `APC_LEVEL`,
and raises another assertion if it is:

```c
// sdk/include/xdk/kefuncs.h:1396-1401
#define PAGED_CODE() { \
  if (KeGetCurrentIrql() > APC_LEVEL) { \
    KdPrint( ("NTDDK: Pageable code called at IRQL > APC_LEVEL (%d)\n", KeGetCurrentIrql() )); \
    PAGED_ASSERT(FALSE); \
  } \
}
```

Source:
[kefuncs.h][kefuncs-1396],
[ke.h][ke-176],
[rtlfuncs.h][rtlfuncs-3243].
The saved screen has no backtrace,
so the first exception is not shown.
A source path that explains the `fastfat.sys` screen is the same PATA assertion caught by fastfat:

1. `int 0x2c` enters `KiRaiseAssertion`,
   which dispatches `STATUS_ASSERTION_FAILURE`
   as an exception ([trap.S][trap-569]).
2. `FsRtlIsNtstatusExpected` returns `TRUE` for `STATUS_ASSERTION_FAILURE`,
   since it returns `FALSE` only for misalignment,
   access violation and illegal instruction
   ([filter.c][filter-61]).
3. `FatExceptionFilter` accepts any expected status,
   stores it in `IrpContext->ExceptionStatus` and returns `EXCEPTION_EXECUTE_HANDLER`
   ([fatdata.c][fatdata-288]).
4. `FatFsdRead`'s exception handler calls `FatProcessException` with that status
   ([read.c][read-251]).
5. The PATA callback that raised the first assertion runs at `DISPATCH_LEVEL`,
   so `FatProcessException`'s `PAGED_CODE()` raises a second assertion;
   that second one is unhandled and becomes the `fastfat.sys` screen.

When the same PATA assertion runs on a path with no active fastfat exception frame,
it surfaces directly as the `pciidex.sys` screen.
The 8 GiB screen is that direct case;
the 4 GiB capture shows the fastfat-handled case.
This mechanism is read from source,
not from a debugger stack.

### Disk size, guest RAM and controllers

The values 4 GiB and 8 GiB in the measurements are guest RAM sizes,
not disk sizes.
All `case-*` overlays in the spike used a 10 GiB disk,
and the size test used a 40 GiB disk at 8 GiB of RAM.
The variable passed to QEMU was `-m`,
and both 10 GiB
and 40 GiB IDE disks crashed once RAM was 8 GiB.
The mvm template disk is 20 GiB.

The source shows why disk capacity is not the trigger:
the failing condition is
whether a disk I/O buffer has a page above 4 GiB,
which depends on the guest's physical memory and allocation,
not on how many sectors the disk has.
The exact RAM boundary can move with workload:
the spike failed at 4 GiB and 8 GiB,
while the CORE-20869 reporter saw 6 GiB pass and 7 GiB fail on a boot CD.
Of the controllers tried,
PATA/IDE fails with a 32-bit PRD;
AHCI with `AHCI_CAP_S64A` uses 64-bit PRDs
and succeeds.
An AHCI controller without `S64A` would still hit the same `HighPart == 0` assert in `ahci_io.c:244`;
that configuration was not tried.

## Verification

### Version and harness

Under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
flavour `x64-msvc-win-dbg`.
The boot CD's `pciidex.sys` and `fastfat.sys` have DateStamps `6b1d96a1` and `6b1d966a`.
QEMU machine was `pc,accel=kvm` with `-cpu host`,
`-vga std` and `-display none`.

An installed ReactOS disk can be booted through either controller with:

```sh
# overlay an installed 10 GiB disk and boot it through QEMU
qemu-img create -q -f qcow2 -b installed/disk.qcow2 -F qcow2 work/d.qcow2
# IDE, 8 GiB of RAM
qemu-system-x86_64 -nodefaults -machine pc,accel=kvm -cpu host -smp 1 -m 8192 \
  -drive file=work/d.qcow2,if=ide,index=0 \
  -nic user,model=virtio-net-pci -vga std -display none \
  -qmp unix:work/qmp.sock,server=on,wait=off
# SATA/AHCI, same disk and RAM
qemu-system-x86_64 -nodefaults -machine pc,accel=kvm -cpu host -smp 1 -m 8192 \
  -device ich9-ahci,id=ahci -drive file=work/d.qcow2,if=none,id=d0 \
  -device ide-hd,drive=d0,bus=ahci.0 \
  -nic user,model=virtio-net-pci -vga std -display none \
  -qmp unix:work/qmp.sock,server=on,wait=off
```

Take a QMP `screendump` of the guest screen to see the STOP screen;
the installed debug build has no serial output.
The spike ran this QEMU harness with `-memory` at 2,
3,
4 and 8 GiB and with 10 GiB or 40 GiB disks.

The public reproduction repository's GitHub Actions workflow installs the build on a 2 GiB IDE disk and boots the installed disk at 3 and 8 GiB.
Since commit `1a8eaf9ac3162127e3879e83b0be2ec5fa91e1b0` that workflow runs QEMU with `pc,accel=tcg` instead of KVM,
because KVM on an AMD EPYC GitHub runner stopped the build at the separate `ntoskrnl.exe` assertion recorded in
[the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md);
commit `dc67aa35bd1b7301f4d760b81294aaa15160fd5f` then dropped the workflow's `/dev/kvm` setup and device mount.

### Working configurations

- IDE,
  10 GiB disk,
  1 vCPU and 2 GiB RAM:
  reached the desktop.
- IDE,
  10 GiB disk,
  4 vCPUs and 2 GiB RAM:
  reached the desktop.
- IDE,
  10 GiB disk,
  3 GiB RAM:
  reached the desktop.
- SATA/AHCI,
  10 GiB disk,
  2 GiB RAM:
  reached the desktop.
- SATA/AHCI,
  10 GiB disk,
  4 vCPUs and 8 GiB RAM:
  reached the desktop and the agent answered in all three spike runs;
  a copy of 949 files worked and one compared file was identical.
- SATA/AHCI,
  mvm's 20 GiB template disk,
  4 vCPUs and 4 GiB RAM:
  reached the desktop
  and the agent answered (`ver` printed the build line),
  measured in this run at `2026-12-19T03:29:42+00:00`.
- SATA/AHCI,
  mvm's 20 GiB template disk,
  4 vCPUs and 8 GiB RAM:
  reached the desktop
  and the agent answered,
  measured in this run at `2026-12-19T03:31:15+00:00`.

### Failing configurations

- IDE,
  10 GiB disk,
  4 GiB RAM:
  `fastfat.sys` STOP `0x0000001E`,
  assertion `0xC0000420`,
  address `0xFFFFF88075D77AF9`.
- IDE,
  10 GiB disk,
  1 vCPU and 8 GiB RAM:
  `pciidex.sys` STOP `0x0000007E`,
  assertion `0xC0000420`,
  address `0xFFFFF88075FF90B4`.
- IDE,
  40 GiB disk,
  4 vCPUs and 8 GiB RAM:
  `pciidex.sys` STOP `0x0000007E`,
  assertion `0xC0000420`,
  address `0xFFFFF88075FF90B4`.

### Live recheck in this run

Two guests were created through `mvm` on the libvirt backend from build `0.4.17-dev-1443-ga9f9b6b`:
`reactos-cr-sata-4g` with `--memory 4 --vcpus 4`,
and `reactos-cr-sata-8g` with `--memory 8 --vcpus 4`.
Both answered `mvm exec ... -- ver` with `Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b`,
and screenshots showed the desktop.
Both were destroyed through `mvm`.
The IDE crash could not be re-run in this run because this run's rule allows guests only through `mvm`,
and `mvm` gives ReactOS guests a SATA disk
(`package/mvm/cli/src/guest-family-devices.ts:37-41`).

### Local mvm network check on 2026-12-19

Two more ReactOS guests were made through `mvm` on the libvirt backend from build `0.4.17-dev-1443-ga9f9b6b`,
in a throwaway `HOME` and `XDG_CACHE_HOME` with the cached template:
`reactos-core-20869-comment-1-a` with the default 3 GiB and `reactos-core-20869-comment-1-b` with `--memory 8`.
On the 3 GiB guest,
`mvm exec reactos-core-20869-comment-1-a -- ipconfig` showed an Ethernet adapter with IPv4 address `10.0.2.15` and gateway `10.0.2.2`,
and `ver` printed `Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b`.
On the 8 GiB guest,
`mvm exec reactos-core-20869-comment-1-b -- ipconfig` printed only `ReactOS IP Configuration` and listed no adapter.
Both screenshots showed the desktop.
Both guests were destroyed through `mvm`.
Because `mvm` gives ReactOS guests a SATA disk,
this local reproduction could show only the 8 GiB guest's missing network adapter;
the public reproduction repository covers the IDE crash.

### Patched HAL prototype on 2026-12-19

The applied patch is [the patch file](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.patch).
`git apply --check` accepted it in the unmodified `reactos` checkout at `a9f9b6b3564265852255ed984eca1db303a785bb`.
The copied source was configured with RosBE-Unix 2.2.1 (amd64),
GCC 8.4.0,
`ARCH=amd64`,
`CMAKE_BUILD_TYPE=Debug`,
`ENABLE_CCACHE=0` and Ninja;
only target `halmp` was built.
The guest's `C:\ReactOS\system32\hal.dll` is the nightly's MSVC `halmp.dll`
(324,096 bytes,
SHA-256 `3b6586188331b4dfc9a106350baadaa685484095d3f6cad5569f88a3113ee9a5`),
not the `hal.dll` target,
so `halmp` is the HAL replaced in each test.

A control `halmp.dll` built without the patch
(2,725,976 bytes,
SHA-256 `71b7ce80a95f3e66f4c94795cff000d8d8119aca4ff3b878e720f41617b0f735`) was copied into a throwaway `mvm` guest,
the guest was stopped,
and its disk was converted into a throwaway template.
A fresh 3 GiB guest booted from that template,
answered `ver` with `Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b`,
and `ipconfig` showed `10.0.2.15` and gateway `10.0.2.2`;
the template's `hal.dll` hash matched the control binary.
An additional 2.7 MB `mvm pull` after those checks bugchecked that guest in
`wdf01000.sys` with STOP `0x0000001E` and assertion `0xC0000420`;
no result in this section uses that crashed guest,
which was destroyed.

The patched `halmp.dll`
(2,730,221 bytes,
SHA-256 `1748ce189715a2ae66ea6eebd00f6bf4cae6ec29bc4b3b52f89c738f2639d227`)
was written into the pristine template's `ReactOS/system32/hal.dll` with `mcopy`
and read back with `mtype` under the same SHA-256.
The patch makes `HalBuildScatterGatherList` refuse a scatter/gather request from
a 32-bit bus master when any spanned page lies above the adapter's maximum physical address;
ATAPI then falls back to PIO.
Fresh `mvm` guests booted from that template:

- 8 GiB:
  the desktop appeared and the guest agent answered `ver`
  with `Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b`,
  but `ipconfig` printed only `ReactOS IP Configuration` and listed no adapter.
- 3 GiB:
  the desktop appeared,
  the agent answered `ver`,
  `ipconfig` showed the Ethernet adapter with `10.0.2.15` and gateway `10.0.2.2`,
  and `dir` showed `hal.dll` at `2,730,221` bytes.

Both guests were destroyed through `mvm`.
An earlier bounce-buffer variant of the patch produced `INACCESSIBLE_BOOT_DEVICE`
(`0x0000007B`,
`0xC0000034`) on the 8 GiB IDE boot;
the refusal patch replaces it.
The public repository's `patched-hal` job runs the same patch against the IDE-installed nightly and boots it at 8 GiB.
After the workflow was changed to QEMU TCG (commit `1a8eaf9ac3162127e3879e83b0be2ec5fa91e1b0`) and the `/dev/kvm` device setup was dropped (commit `dc67aa35bd1b7301f4d760b81294aaa15160fd5f`),
both jobs produced the expected result in two runs on 2026-12-19:

- [Run 50493259632](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632):
  the `reproduce` job passed its 3 GiB control and failed its 8 GiB step on the `pciidex.sys` assertion;
  the `patched-hal` job reached the desktop at 8 GiB.
- [Run 50494220833](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833):
  the `reproduce` job passed its 3 GiB control and failed its 8 GiB step on the `pciidex.sys` assertion;
  the `patched-hal` job on an AMD EPYC 9V74 runner with `kvm_amd` loaded reached the desktop at 8 GiB under TCG.

The earlier KVM runs had two `patched-hal` passes;
five job failures hit a separate `ntoskrnl.exe` assertion (two patched jobs and three unpatched controls):

- [Run 50484734105](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105)'s `patched-hal` job passed on 2026-12-19,
  and its unpatched job's 3 GiB control stopped at the same `ntoskrnl.exe` address `FFFFF8000047C44D`.
- [Run 50486320835](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50486320835):
  the patched 8 GiB boot failed all three attempts,
  and the unpatched job's 3 GiB control failed all three attempts too,
  each on STOP `0x0000007E` with `0xC0000420` in `ntoskrnl.exe` at `FFFFF8000047C44D`.
- [Run 50486330687](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50486330687):
  the patched 8 GiB boot failed all three attempts on the same `ntoskrnl.exe` stop at `FFFFF8000047C44D`;
  the unpatched job passed its 3 GiB control and failed its 8 GiB step on the `pciidex.sys` crash.
- [Run 50490287728](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50490287728),
  after commit `cb53e424d04e73645f310cb20086714da0ec54a9` added runner CPU logging and a serial debug capture:
  the unpatched job ran on an AMD EPYC 7763 with `kvm_amd` and its 3 GiB control failed at `ntoskrnl.exe` address `FFFFF8000047C44D`;
  the `patched-hal` job ran on an Intel Xeon 8370C with `kvm_intel` and passed at 8 GiB.

The serial artifact from run 50490287728,
`control-debug-serial.txt`,
ends with `NTDDK: Pageable code called at IRQL > APC_LEVEL (12)` after `Loading: ... mouclass.sys`.
The address maps to the `PAGED_CODE()` check at `IoCreateFile` entry in the installed SMP kernel,
and the assertion is absent when both jobs run with TCG.
[The nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md)
records the mapping,
the capture and the TCG workaround.
The KVM failures therefore say nothing either way about the `pciidex.sys` path;
under TCG the patch's IDE result is two passing runs in a row with both jobs showing the expected outcome.

## Verified workarounds

### Put the guest disk on SATA/AHCI with 64-bit DMA

`mvm` puts ReactOS guest disks on SATA:

```ts
// package/mvm/cli/src/guest-family-devices.ts:37-41
const DISK_BUS_OF_FAMILY: Readonly<Record<OsFamily, DiskBus>> = {
  linux: 'virtio',
  reactos: 'sata',
  windows: 'virtio',
};
```

and its ReactOS install machine keeps an IDE disk at 2 GiB RAM with one vCPU
(`package/mvm/cli/src/template-definition.ts:147`,
`225`,
`232`,
`233`).
The spike showed SATA reaching the desktop at 2 GiB and in three of three runs at 8 GiB with four vCPUs;
this run showed SATA reaching the desktop at 4 GiB and 8 GiB.
Tradeoffs:
ReactOS has no VirtIO disk driver,
so SATA is the available non-IDE bus in `mvm`;
the workaround relies on the AHCI controller offering `AHCI_CAP_S64A` (QEMU's `ich9-ahci` does;
a 32-bit-only AHCI controller would hit `ahci_io.c:244`).
The install machine still uses IDE,
so its safety rests on keeping its RAM at 2 GiB,
not on the disk being small or fresh.

### Keep guest RAM below the 4 GiB physical boundary

On the IDE controller,
2 GiB and 3 GiB of guest RAM booted the same 10 GiB disk to the desktop,
and CORE-20869 reports 6 GiB passing while 7 GiB failed on a boot CD.
Tradeoffs:
this wastes guest RAM and is not a stable boundary:
it fails as soon as an I/O buffer is placed above 4 GiB,
which depends on workload and allocation.
The observed failure at 4 GiB in the installed-system runs shows that 4 GiB is already above the
safe limit for some workloads.

## What does not work

- Keeping the IDE controller with 4 GiB or 8 GiB of guest RAM:
  both crash as shown in the Symptom section.
- Increasing the disk from 10 GiB to 40 GiB at 8 GiB of RAM:
  still the same `pciidex.sys` assertion.
  Disk capacity is not the fix.
- The `pciidex` change in PR #9856,
  commit [58db9c19e9d399081019260ce618890601bf59e2][pr-9856-commit],
  sets `Dma32BitAddresses = TRUE` and `Dma64BitAddresses` from the 64-bit flag.
  For PATA the flag is absent,
  so both fields are effectively unchanged;
  the `IoMapTransfer` fast path still ignores the maximum address.
  The Jira issue description also says testing PR #9856 did not help.
- Assuming any SATA/AHCI controller works:
  `ahci_io.c:244` still asserts when the controller lacks `S64A`;
  only QEMU's 64-bit AHCI was tried here.

## Upstream filing decision

The `.out-of-scope/` census had no ReactOS or IDE/QEMU exemption.

### Existing issue and duplicate search

The Jira search on 2026-12-18 used `text ~ "pciidex HighPart"` and returned [CORE-20869][core-20869],
titled "pciidex crash when booting in QEMU amd64".
It was read in full,
including its comments and attached boot log:
it reports the same `SgList->Elements[i].Address.HighPart == 0` assertion at `pata_io.c`,
line 1001,
on a QEMU `pc` boot CD at 8 GiB;
i386 boots fine,
Q35 works,
and a commenter notes 6 GiB works while 7 GiB fails and suggests the heap is above 4 GiB.
Rechecked on 2026-12-19:
CORE-20869 is Untriaged,
unassigned,
has no resolution,
and has three comments,
the latest noting that `IoAllocateMdl` buffers are passed to DMA directly while the heap can be above 4 GB.
A new issue must not be opened;
this record keeps one additive comment covering both this IDE assertion and the USB and network symptoms in
[the sibling record](reactos-does-not-recognize-qemus-usb-tablet.md).

The work-in-progress check on 2026-12-19 found PR #9856,
"[PCIIDEX][ATAPI] Minor improvements",
merged on 2026-12-15 (merge commit `68f7531d277caba2dc08f334cbf60144a0070594`;
commit `58db9c19e9d399081019260ce618890601bf59e2` referenced in CORE-20869)
and changing `pciidex/pdo.c`'s DMA description fields only.
Open PR searches for `IoMapTransfer`,
`USBPORT_MapTransfer`,
`ScatterGather`,
`Dma32BitAddresses`,
`USB 4GB`,
`USB high memory`,
`pciidex` and `DMA` returned no open PR fixing the HAL scatter/gather path,
and no branch or assignee claims the fix.
The default branch at commit `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21` still has the cited lines.

Trust-system search on 2026-12-19:
`gh search code 'VOUCHED repo:reactos/reactos'` and `gh search code 'vouch repo:reactos/reactos'` returned no matches;
`.github/workflows` holds `build.yml`,
`labeler.yml`,
`problem-matcher.json` and `stale.yml`,
with no trust-list workflow.
The filer should check the live repository again on the day of posting.

### 6-constraint check

1. Upstream's fault:
   **yes**.
   ReactOS's HAL `IoMapTransfer` hardware scatter/gather path ignores
   `Dma32BitAddresses` and the maximum acceptable address;
   the PIIX IDE PRD format is 32-bit by definition,
   so QEMU is behaving as specified.
2. Upstream can fix it:
   **yes**.
   The fix is a 32-bit DMA bounce or refusal/fallback in the HAL scatter/gather path,
   or in the PATA driver's decision to use DMA;
   it is not an architectural impossibility.
3. Supporting this use case:
   **yes**.
   ReactOS x64 supports QEMU `pc` and more than 4 GiB of RAM;
   CORE-20869 and this record both boot x86_64 debug builds that way.
4. Would accept our contribution:
   **yes with disclosure**.
   [`CONTRIBUTING.md`][ros-contributing] at the checked default branch has an "AI-generated communication" section:
   it forbids AI-written PR descriptions and commit messages,
   and requires other AI-generated text (issues,
   review comments,
   JIRA,
   forum,
   chat) to be clearly labelled in a quote block or `<details>` section,
   with the human message making sense without it;
   contributions that ignore this may be closed without review.
   No ban on labelled AI-assisted reports was found.
5. Likely to fix:
   **plausible**.
   The ticket is open and untriaged,
   not declined;
   maintainers noticed it and commit `58db9c19` references it,
   but that change does not alter the PATA path and no current fix was found.
   No documented non-goal or won't-fix was found.
6. Prototype of a minimal fix:
   **yes**.
   [The patch file](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.patch)
   applies at `a9f9b6b` and built as `halmp.dll` with RosBE-Unix 2.2.1.
   It makes `HalBuildScatterGatherList` refuse a scatter/gather request from a
   32-bit bus master when any spanned page lies above the adapter's maximum physical address,
   so ATAPI falls back to PIO instead of reaching the 32-bit PRD assertion.
   In the public reproduction repository's two TCG runs of 2026-12-19
   ([run 50493259632](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632) and
   [run 50494220833](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833)),
   the `patched-hal` job reached the desktop at 8 GiB,
   while the unpatched job passed its 3 GiB control and failed its 8 GiB step on the `pciidex.sys` assertion.
   The patched 8 GiB `mvm` guest reached the desktop and its agent answered `ver`;
   the 3 GiB control kept `10.0.2.15`;
   the 8 GiB `mvm` guest still had no network adapter in `ipconfig`.
   The two earlier KVM patched-job failures and the three unpatched control failures stopped at the address of the separate
   `ntoskrnl.exe` assertion at `IoCreateFile`'s `PAGED_CODE` check,
   identified from the serial capture of run 50490287728;
   no job stopped at it under TCG
   ([the separate record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md)).
   The `mvm` guests,
   on a SATA disk,
   do not test the IDE path.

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
   the histories of `pata_io.c`,
   `pdo.c` and `hal/halx86/generic/dma.c`,
   [`CONTRIBUTING.md`][ros-contributing],
   and the source excerpts quoted in Root cause.
3. Fit the target's intake:
   **run** on 2026-12-19.
   GitHub issues are disabled on `reactos/reactos`;
   the additive comment on CORE-20869 is the intake path,
   and Jira has no new-issue form for a comment.
   The fields only the poster can answer are the Jira account that posts and the
   short covering note in the poster's own words.
   The AI disclosure wording in `CONTRIBUTING.md` lines 80 to 88 is the rule that applies.
4. Read what automation does to a new filing:
   **run** on 2026-12-19.
   [`.github/workflows/build.yml`][ros-build] runs on `push` and `pull_request`;
   [`.github/workflows/stale.yml`][ros-stale] runs on GitHub PRs;
   GitHub issues are disabled;
   [`.github/labeler.yml`][ros-labeler] labels PRs by changed path.
   No Jira bot or trust-list workflow was found.
5. Re-run duplicate,
   work-in-progress and trust-system searches on the day:
   **run on 2026-12-19** with the queries written in "Existing issue and duplicate search";
   CORE-20869 remains Untriaged and unassigned,
   the cited source still exists on the default branch at `d352c31`,
   and the trust search found no match.
   The owner should repeat this on the actual posting day.
6. Run the draft's reproduction exactly as written:
   **run on 2026-12-19**.
   The GitHub Actions workflow in the reproduction repository,
   using QEMU TCG and no `/dev/kvm` mount,
   passed the 3 GiB control boot and failed the 8 GiB assertion step on the `pciidex.sys` crash in two runs:
   [run 50493259632](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632) and
   [run 50494220833](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833).
   In both runs the `patched-hal` job built the patch and passed the 8 GiB IDE boot.
   Earlier KVM runs gave the same unpatched result in
   [runs 50465721172](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50465721172) and
   [50466237611](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50466237611)
   before runner CPU logging,
   passed the patched job in [run 50484734105](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50484734105),
   and failed runs 50486320835,
   50486330687 and run 50490287728's unpatched control on the separate `ntoskrnl.exe` assertion
   recorded in [the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md).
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
   **recommended for posting as the additive comment on CORE-20869;
   filing is the poster's decision**.
   Checked on 2026-12-19:
   all six constraints hold,
   the reproduction passed its 3 GiB control and failed its 8 GiB step on `pciidex.sys` in two TCG runs,
   the `patched-hal` job passed both runs,
   and the KVM `ntoskrnl.exe` assertion was identified and did not recur in the four TCG jobs,
   only one of which ran on an AMD runner;
   a TCG job of the `cmd` reproduction on the EPYC 7763 runner model that stopped under KVM also booted this build
   ([the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md)).
   Risk to the poster:
   a public Jira comment is tied to the poster's account;
   ReactOS's contribution policy requires clear AI labels and says contributions
   that ignore it may be closed without review;
   no VOUCHED or similar trust system was found on 2026-12-19 at `d352c31`,
   but trust and blocklist systems exist elsewhere and were not surveyed,
   and a maintainer could judge an AI-generated report low-effort and denounce the poster;
   the reproduction lowers that risk but does not remove it.

### Final additive comment for CORE-20869

The comment is ready to post after the owner checks listed next.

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
\[OWNER MESSAGE PLACEHOLDER: replace this bracket with a short covering note in your own words. It must say that you are posting an AI-generated analysis for review, that it traces the CORE-20869 assertion and a USB-tablet/network failure to ReactOS's 32-bit DMA path, that a public reproduction repository reproduces the 8 GiB IDE assertion after its 3 GiB control passes in two CI runs, and that its patched-HAL job, which installs the same build on an IDE disk and replaces its HAL with the patched one, reaches the desktop at 8 GiB in both runs, that the 8 GiB mvm guest still had no network adapter, and that no upstream submission has been posted. This message must make sense without the block below.\]

{quote}
*AI-generated analysis* (written by an AI coding assistant; machine-checked by the linked CI runs and guest runs, not verified by the poster)

The same 32-bit DMA condition in ReactOS's HAL affects both the IDE assertion reported here and USB devices on QEMU amd64 guests with more than 4 GiB of RAM.

*User-visible result.* An installed ReactOS {{0.4.17-dev-1443-ga9f9b6b}} system (commit {{a9f9b6b3564265852255ed984eca1db303a785bb}}) on QEMU's PIIX3 IDE controller does not reach the desktop with 8 GiB of guest RAM: it stops on {{STATUS_ASSERTION_FAILURE}} ({{0xC0000420}}) naming {{pciidex.sys}} at address {{0xFFFFF88075FF90B4}}, which maps to {{PciIdePreparePrdTable}}'s {{ASSERT(SgList->Elements[i].Address.HighPart == 0)}} at [pata_io.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/pata_io.c#L995-L1001]. At 4 GiB the screen instead names {{fastfat.sys}}: the same {{int 0x2c}} raises {{STATUS_ASSERTION_FAILURE}}, which {{FsRtlIsNtstatusExpected}} accepts ([filter.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/fsrtl/filter.c#L61-L67]), so {{FatExceptionFilter}} stores it ([fatdata.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L288-L294]) and {{FatFsdRead}} calls {{FatProcessException}} ([read.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/read.c#L251-L260]) at {{DISPATCH_LEVEL}}; its {{PAGED_CODE()}} ([fatdata.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L322-L354], [kefuncs.h|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/kefuncs.h#L1396-L1401]) raises the second assertion seen in {{fastfat.sys}}. The 3 GiB control boot of the same installed disk reaches the desktop.

The PATA channel requests a 32-bit PCI scatter/gather DMA adapter in [pdo.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/pdo.c#L39-L44]. For PCI scatter/gather, {{HalGetAdapter}} sets {{MapRegisters = 0}} ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717]), leaves {{NeedsMapRegisters}} false ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L771-L781]), and {{HalAllocateAdapterChannel}} passes a null map-register base to the execution routine ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591]). {{HalpScatterGatherAdapterControl}} passes that null base to {{IoMapTransfer}} ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1022-L1027]), whose {{MapRegisterBase == NULL}} fast path returns the raw physical address ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119]) without the {{HalpGetAdapterMaximumPhysicalAddress}} check used by the map-register path ([dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178], [dma.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L233-L252]). A disk I/O buffer page above 4 GiB therefore reaches the 32-bit PRD assert through the ATAPI scatter/gather list ([scsi.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/atapi/scsi.c#L555-L561]).

The AHCI channel sets {{CHANNEL_FLAG_64_BIT_DMA}} only when the controller reports {{AHCI_CAP_S64A}} ([ahci_generic.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_generic.c#L398-L402]), writes both PRD halves, and relaxes the assert only for 64-bit DMA ([ahci_io.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_io.c#L244-L248]). That is why the same disk on QEMU's {{ich9-ahci}} SATA controller reaches the desktop at 2, 4 and 8 GiB, while a 32-bit-only AHCI controller would still hit the same assert (that configuration was not tried). The {{Dma64BitAddresses}} change in commit {{58db9c19}} does not alter the PATA path.

*USB devices and network.* On the same build, a QEMU USB tablet attached to an 8 GiB guest's {{piix3-uhci}} controller appears as {{USB\Vid_0000&Pid_0000}} with {{HardwareID: USB\UNKNOWN}} and {{DeviceDesc: Unknown device}}; a QEMU USB keyboard gets the same placeholder on the other port. The same tablet on a 3 GiB guest is recognized as {{USB\Vid_0627&Pid_0001}} and binds {{hidusb}} and {{mouhid}}. The x64 debug build's kernel debugger log on the 8 GiB guest shows: {{USBPORT_CreateDevice: ERROR\!\!\! TransferedLen - 12, Status - 0}}, followed by {{USBH_CreateDevice: USBD_CreateDeviceEx() failed - C000009C}}. {{TransferedLen}} is hexadecimal (18 bytes, the device descriptor length) and {{Status}} is success, so the transferred bytes never reached the allocated buffer.

{{USBH_PdoQueryId}} returns the placeholder only when {{USBHUB_PDO_FLAG_INIT_PORT_FAILED}} is set ([pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1594-L1603], [pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/pnp.c#L1632-L1641]), after {{USBD_CreateDeviceEx}} fails ([usbhub.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4504-L4513], [usbhub.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbhub/usbhub.c#L4601-L4603]). {{USBPORT_CreateDevice}} reads the descriptor into a 64-byte pool buffer ([device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1126-L1152]) and rejects it at [device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1168-L1196], returning {{STATUS_DEVICE_DATA_ERROR}} ([device.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/device.c#L1231-L1231]). {{USBPORT_StartDevice}} requests a 32-bit PCI scatter/gather adapter ([pnp.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/pnp.c#L553-L566]), which takes the same {{IoMapTransfer}} fast path. {{USBPORT_MapTransfer}} then sets {{PhAddress.HighPart = 0}} ([usbport.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbport/usbport.c#L2401-L2413]); the UHCI TD stores only the low 32 bits in its {{ULONG Buffer}} field ([usbuhci.c|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/usbuhci.c#L1144-L1145], [hardware.h|https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/usb/usbuhci/hardware.h#L202-L202]). QEMU's UHCI model defines a 32-bit {{td->buffer}} and writes incoming data there ([hcd-uhci.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L96-L101], [hcd-uhci.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/hcd-uhci.c#L714-L715]), while the tablet descriptor itself reports {{0x0627:0x0001}} with {{bMaxPacketSize0 = 8}} ([dev-hid.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L297-L312], [dev-hid.c|https://github.com/qemu/qemu/blob/d82d183997549b1c62836a19621dad1cb48fbaf5/hw/usb/dev-hid.c#L398-L410]). On the 3 GiB guest the descriptor buffer lies below 4 GiB, so its address survives the 32-bit path. A USB mass-storage device was not tried; the two ports held the tablet and keyboard.

In a local mvm test with a SATA disk, an 8 GiB ReactOS guest also had no network adapter in {{ipconfig}}, while a 3 GiB guest showed {{10.0.2.15}}; the network driver was not traced separately. With the minimal HAL patch, the 8 GiB mvm guest reached the desktop and its agent answered {{ver}}, but {{ipconfig}} still listed no adapter; the 3 GiB control kept {{10.0.2.15}}.

*Reproduction.* A minimal reproduction repository is at [https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction]. Its GitHub Actions workflow pins this build by SHA-256, installs it unattended on an IDE disk, runs a 3 GiB control boot that reaches the desktop, and fails the 8 GiB boot on the assertion. Two runs on 2026-12-19 with QEMU TCG passed the 3 GiB control and failed on that 8 GiB assertion step: [run 1|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632] and [run 2|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833]. It also carries the minimal HAL patch as {{reactos-hal-above-4gib.patch}} and a {{patched-hal}} workflow job that builds {{halmp.dll}} from the same commit, writes it into the installed disk, and boots it at 8 GiB; that job passed in both runs ([run 1|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632], [run 2|https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833]).

*Suggested fix.* The fix belongs in the HAL's 32-bit scatter/gather path (allocate map registers and bounce buffers, or refuse or fall back for buffers above 4 GiB), or in the PATA driver's DMA decision and {{USBPORT_StartDevice}}'s DMA description. The minimal patch in the reproduction repository makes {{HalBuildScatterGatherList}} refuse a 32-bit bus master scatter/gather request when any spanned page lies above the adapter's maximum physical address, so ATAPI falls back to PIO; it reached the desktop from an IDE disk at 8 GiB on PIIX3 in both CI runs, and local mvm guests on a SATA disk booted with it at 3 and 8 GiB. It did not restore the 8 GiB mvm guest's network adapter.
{quote}
~~~

[pata-995]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/pata_io.c#L995-L1001
[pdo-39]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/pdo.c#L39-L44
[ahci-generic-398]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_generic.c#L398-L402
[ahci-io-244]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_io.c#L244-L248
[dma-711]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717
[dma-771]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L771-L781
[dma-1511]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1511-L1518
[dma-1580]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591
[dma-1022]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1022-L1027
[dma-2104]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119
[dma-2174]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178
[dma-233]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L233-L252
[scsi-555]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/atapi/scsi.c#L555-L561
[fatdata-322]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L322-L354
[fatdata-288]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L288-L294
[kefuncs-1396]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/kefuncs.h#L1396-L1401
[ke-176]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/amd64/ke.h#L176-L177
[rtlfuncs-3243]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/rtlfuncs.h#L3243-L3247
[trap-569]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/ke/amd64/trap.S#L569-L578
[filter-61]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/fsrtl/filter.c#L61-L67
[read-251]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/read.c#L251-L260
[pr-9856-commit]: https://github.com/reactos/reactos/commit/58db9c19e9d399081019260ce618890601bf59e2
[core-20869]: https://jira.reactos.org/browse/CORE-20869
[ros-contributing]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/CONTRIBUTING.md?plain=1#L80-L88
[ros-build]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/build.yml#L2-L2
[ros-stale]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/stale.yml#L23-L28
[ros-labeler]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/labeler.yml#L1-L12
