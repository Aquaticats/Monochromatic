# ReactOS 0.4.17-dev-1443-ga9f9b6b 64-bit debug crashes on QEMU's IDE controller above 4 GiB of guest RAM

## Status

Unapproved and non-final.
Done and checked:
the `pciidex.sys` screen at 8 GiB and the `fastfat.sys` screen at 4 GiB were mapped
to instructions in the boot CD's two drivers and traced to source at commit `a9f9b6b3564265852255ed984eca1db303a785bb`;
the SATA/AHCI path was rechecked live through `mvm` at 4 GiB and 8 GiB on 2026-12-19.
Open:
the IDE runs were not repeated in this run,
the `fastfat.sys` catch path is inferred from source rather than from a backtrace,
no upstream patch was built,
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

### Existing issue and duplicate search

The Jira search on 2026-12-18 used the Jira REST search
`text ~ "pciidex HighPart"` and returned [CORE-20869][core-20869],
titled "pciidex crash when booting in QEMU amd64".
The issue was read in full,
including its comments and attached boot log:
it reports the same `SgList->Elements[i].Address.HighPart == 0` assertion at `pata_io.c`,
line 1001,
on a QEMU `pc` boot CD at 8 GiB;
i386 boots fine,
Q35 works,
and a commenter notes 6 GiB works while 7 GiB fails and suggests the heap is above 4 GiB.
It is Untriaged,
unassigned and has no fix attached.
A new issue must not be opened;
this record keeps only an additive comment draft.

The work-in-progress check on 2026-12-18 found PR #9856 merged on 2026-12-15 with
commit `58db9c19e9d399081019260ce618890601bf59e2` referencing CORE-20869,
changing only `pciidex/pdo.c`'s DMA description fields;
open PR searches for `DMA` and `pciidex` returned no PR fixing the HAL scatter/gather path.
No branch or open PR was found claiming this fix.

### 6-constraint check

1. Upstream's fault:
   **yes**.
   ReactOS's HAL `IoMapTransfer` hardware scatter/gather
   path ignores `Dma32BitAddresses` and the maximum acceptable address;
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
   the existing report and this record both boot x86_64 debug builds
   that way.
4. Would accept our contribution:
   **yes with disclosure**.
   `CONTRIBUTING.md` at the pinned commit has an "AI-generated communication" section:
   it forbids AI-written PR descriptions and commit messages,
   and requires other AI-generated text
   (issues,
   review comments,
   JIRA) to be clearly labelled in a quote block or `<details>` section,
   with the message making sense without it.
   No ban on AI-assisted reports was found;
   the draft below carries the required label.
5. Likely to fix:
   **plausible**.
   The ticket is open and untriaged,
   not declined;
   maintainers noticed it and commit `58db9c19` references it,
   but that change does not alter the PATA path and no current fix was found.
   No documented non-goal or won't-fix was found.
6. Prototype of a minimal fix:
   **not met and not run**.
   A candidate location is the HAL's `IoMapTransfer`/scatter-gather path or the PATA driver's DMA choice,
   but building and booting an x64 ReactOS image for verification needs an x64 ReactOS
   build toolchain that is not present here,
   and a boot test would need an IDE guest outside `mvm`,
   which this run forbids.
   No patch was built or tested.

Because constraint 6 is not met,
the draft below is **do not file as-is**.

### Readiness check

Checked on 2026-12-18 against commit `a9f9b6b` and current `main` source:

1. Reproduce on the latest release and every maintained line:
   **not run**.
   No packaged x64 release of this nightly line was available,
   and booting a fresh guest outside `mvm` is forbidden in this run.
   Only the pinned nightly build was examined.
2. Prior art in the code the bug touches:
   **run**.
   Read CORE-20869 in full,
   the commit histories of `pata_io.c`,
   `pdo.c` and `hal/halx86/generic/dma.c`,
   PR #9856 and its commit `58db9c19`,
   and the source excerpts quoted in Root cause.
3. Fit the target's intake:
   **partially run**.
   Read `CONTRIBUTING.md` and `.github/PULL_REQUEST_TEMPLATE.md` at the pinned commit;
   Jira is a public tracker and the existing issue is the correct thread,
   so no new issue form is involved.
   The AI disclosure wording above is the intake rule that applies.
4. Read what automation does to a new filing:
   **not run**.
   Nothing was filed;
   no issue or comment automation was exercised.
   The repository listing at `.github` has no trust or vouch workflow.
5. Re-run duplicate,
   work-in-progress and trust-system searches on the day:
   **run on 2026-12-18** for duplicate and work-in-progress searches;
   trust search found no `VOUCHED` match in the repository search and no trust workflow in `.github`.
   A repeat on a posting day was not run because posting is not authorized here.
6. Run the draft's reproduction exactly as written:
   **not run**.
   Booting the IDE QEMU harness would start a guest outside `mvm`;
   the spike ran an equivalent QEMU harness on 2026-12-18,
   and this run re-ran only the mvm SATA cases.
7. Make the reproduction runnable for others in a clean-machine repository:
   **not run**.
   Creating a public or private repository requires the owner's permission,
   and this run was told to create no repository.
8. Verdict:
   **not ready and no filing recommendation**.
   Missing:
   a rerun of the exact harness by a human and a built prototype of a minimal fix.
   Filing is the poster's decision;
   the risk is that ReactOS's contributor policy requires clear
   AI labels on Jira text and can close unlabelled AI-assisted contributions,
   and a public comment is tied to the poster's account.

### Draft additive comment for CORE-20869

The ReactOS contribution policy asks for AI-generated text to be clearly labelled;
post a human-written covering note with this draft in a quote block or `<details>` section.
Do not post it as-is while constraint 6 is unverified.

~~~md
> **AI-generated analysis, provided for the reporter's and maintainers' review.**
> I traced the assertion in CORE-20869 to ReactOS's 32-bit DMA handling. The 8 GiB
> screen at `pciidex.sys` address `0xFFFFF88075FF90B4` maps to
> `PciIdePreparePrdTable`'s `ASSERT(SgList->Elements[i].Address.HighPart == 0)` at
> [pata_io.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/pata_io.c#L995-L1001).
> The IDE channel advertises a 32-bit PCI scatter/gather DMA adapter in
> [pdo.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/pdo.c#L39-L44),
> while the AHCI channel sets the 64-bit flag when `AHCI_CAP_S64A` is present
> ([ahci_generic.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_generic.c#L398-L402))
> and writes both PRD halves
> ([ahci_io.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/storage/ide/pciidex/chipset/ahci_io.c#L244-L248)).
>
> For PCI scatter/gather, `HalGetAdapter` sets `MapRegisters = 0`
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L711-L717)),
> leaves `NeedsMapRegisters` false
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L771-L781)),
> and `HalAllocateAdapterChannel` passes a null map-register base to
> `HalpScatterGatherAdapterControl`
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1511-L1518),
> [dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L1580-L1591)).
> `IoMapTransfer` then returns the raw physical address in its
> `MapRegisterBase == NULL` fast path
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2104-L2119))
> without the `HalpGetAdapterMaximumPhysicalAddress` check that the map-register
> path uses
> ([dma.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/hal/halx86/generic/dma.c#L2174-L2178)).
> A buffer page above 4 GiB therefore reaches the 32-bit PRD assert.
>
> On a 4 GiB guest booted from an installed IDE disk, the screen can instead name
> `fastfat.sys`: the same `int 0x2c` raises `STATUS_ASSERTION_FAILURE`, which
> `FsRtlIsNtstatusExpected` accepts
> ([filter.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/fsrtl/filter.c#L61-L67)),
> so fastfat's exception filter stores it
> ([fatdata.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L288-L294))
> and `FatFsdRead` calls `FatProcessException`
> ([read.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/read.c#L251-L260))
> at `DISPATCH_LEVEL`; its `PAGED_CODE()`
> ([fatdata.c](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/drivers/filesystems/fastfat/fatdata.c#L322-L354),
> [kefuncs.h](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/kefuncs.h#L1396-L1401))
> then raises the second assertion seen in `fastfat.sys`.
>
> Switching the disk to QEMU's `ich9-ahci` SATA controller avoids the assertion in
> practice (the AHCI path uses 64-bit PRDs); I measured desktop boots at 2, 4 and
> 8 GiB. A 32-bit-only AHCI controller would still hit the same assert. The
> `Dma64BitAddresses` change in commit `58db9c19` does not change the PATA path.
>
> The fix belongs in the 32-bit HAL scatter/gather path (bounce or refuse/fallback
> above 4 GiB) or in the PATA driver's DMA decision; I have not built or tested a
> patch.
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
