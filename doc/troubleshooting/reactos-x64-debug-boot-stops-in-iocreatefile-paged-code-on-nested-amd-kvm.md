# ReactOS 0.4.17-dev-1443-ga9f9b6b x64 debug stops in IoCreateFile's PAGED_CODE check at IRQL 12 on a nested AMD KVM runner

## Status

Written by a Pi agent on 2026-12-19 while correcting
[the CORE-20869 record](reactos-x64-nightly-crashes-on-an-ide-disk-under-qemu.md).
The owner has not reviewed or accepted it,
and this record cites no owner decision.
The coordinating session checked it on 2026-12-19 and corrected the stop addresses from the screen image of run 50490287728;
the run had copied them from OCR text that read `8` as `B` or `E`.
The stop was captured on 2026-12-19 in
[run 50490287728](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50490287728);
after QEMU was switched from KVM to TCG,
no job stopped at it in
[run 50493259632](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632)
and [run 50494220833](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833).

## Symptom

Booting the installed 64-bit debug build at 3 GiB of RAM under QEMU `pc,accel=kvm`
with `-cpu Nehalem` stops before the desktop with a `STOP 0x0000007E` screen
whose code is `0xC0000420` (`STATUS_ASSERTION_FAILURE`) and whose module is `ntoskrnl.exe`:

```text
# control-screen.ppm, artifact of GitHub Actions run 50490287728
A problem has been detected and ReactOS has been shut down to prevent damage
...
*** STOP: 0x0000007E (0xFFFFFFFFC0000420, 0xFFFFF8000047C44D, 0xFFFFF88075AE3480, 0xFFFFF88075AE2E60)
*** ntoskrnl.exe - Address FFFFF8000047C44D base at FFFFF80000400000, DateStamp
6b1d96bb
```

The stop address minus the loaded base is `0x7C44D`,
inside the installed kernel at image base `0x400000` it is preferred address `0x47C44D`.
The same workflow job booted the unmodified disk when its QEMU ran with TCG,
and the job that passed in the same failing run used KVM on an Intel runner.

The failing job's runner recorded:

```text
# lscpu and lsmod output, job log of run 50490287728
Vendor ID:                               AuthenticAMD
Model name:                              AMD EPYC 7763 64-Core Processor
kvm_amd               253952  0
kvm                  1507328  1 kvm_amd
```

The job's serial capture booted a copy of the same disk with `/DEBUG /DEBUGPORT=COM1 /KDSERIAL /FASTDETECT`
(`scripts/capture_serial.py` in the reproduction repository at commit `cb53e424`).
Its debug output ends at:

```text
# control-debug-serial.txt, artifact of run 50490287728
(ntoskrnl\mm\ARM3\sysldr.c:170) Loading: \SystemRoot\system32\drivers\mouclass.sys at FFFFF88075A5D000 with a pages
(ntoskrnl\io\pnpmgr\pnpres.c:648) Resource conflict: IRQ (0xc 0xc vs. 0xc 0xc)
(ntoskrnl\io\pnpmgr\pnpres.c:648) Resource conflict: IRQ (0xc 0xc vs. 0xc 0xc)
NTDDK: Pageable code called at IRQL > APC_LEVEL (12)
```

## Root cause

### The stop address is the PAGED_CODE check at IoCreateFile entry

Extracting `C:\ReactOS\system32\ntoskrnl.exe` from the installed disk gives a kernel
with `DateStamp 6b1d96bb` that matches the boot CD archive's `amd64/system32/ntkrnlmp.exe` (`DateStamp 6b1d96bb`);
the boot loader copy `amd64/system32/ntoskrnl.exe` has a different date stamp.
The export table of that `ntkrnlmp.exe` lists `IoCreateFile` at RVA `0x7C410`,
which gives preferred address `0x47C410`.
Disassembling around the stop address shows the PAGED_CODE check at the start of `IoCreateFile`:

```asm
// boot CD: amd64/system32/ntkrnlmp.exe, preferred addresses
47c42a: call   0x40f320                  ; KeGetCurrentIrql
47c42f: movzbl %al,%eax
47c432: cmp    $0x1,%eax                  ; APC_LEVEL
47c435: jle    0x47c44f
47c437: call   0x40f320
47c43c: movzbl %al,%eax
47c43f: mov    %eax,%edx
47c441: lea    0x16ecc8(%rip),%rcx        ; 0x5eb110
47c448: call   0x5ac090                  ; DbgPrint
47c44d: int    $0x2c                      ; __int2c
```

`0x40f320` is `mov %cr8,%rax; ret`,
matching `KeGetCurrentIrql` returning `__readcr8()` ([`sdk/include/xdk/amd64/ke.h:68-75`][ke-get-irql]);
`0x5eb110` holds the format string `NTDDK: Pageable code called at IRQL > APC_LEVEL (%d)`.
The matching source is `PAGED_CODE()` in `IoCreateFile`:

```c
// ntoskrnl/io/iomgr/file.c:3007-3024
NTSTATUS
NTAPI
IoCreateFile(OUT PHANDLE FileHandle,
             IN ACCESS_MASK DesiredAccess,
             ...
             IN ULONG Options)
{
    PAGED_CODE();

    return IopCreateFile(FileHandle,
```

Source:
[file.c][file-3007].
The macro prints the DbgPrint line and raises the assertion when the current IRQL is greater than `APC_LEVEL`:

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
[kefuncs.h][kefuncs-1396].
On the AMD64 SMP kernel,
`APC_LEVEL` is 1,
`IPI_LEVEL` is 14,
and `SYNCH_LEVEL` is `IPI_LEVEL - 2`,
which is 12
([`sdk/include/xdk/amd64/ke.h:4-15`][ke-levels],
[`sdk/include/ndk/amd64/ketypes.h:379-386`][ketypes-synch]).
The captured `IRQL ... (12)` is therefore `SYNCH_LEVEL`,
the level `KeAcquireSpinLockRaiseToSynch` raises before acquiring a synchronization
spinlock ([`ntoskrnl/ke/amd64/spinlock.c:20-34`][spinlock-synch]).
`IoCreateFile` is pageable and must be entered at `APC_LEVEL` or lower,
so the stop means something reached `IoCreateFile` without lowering IRQL from a synchronization lock.

### The captured log does not identify which caller left IRQL at SYNCH_LEVEL

The serial log's last loaded module message names `mouclass.sys`
at [`ntoskrnl/mm/ARM3/sysldr.c:165-170`][sysldr-loading].
The kernel loader's `MmLoadSystemImage` opens each driver image with `ZwOpenFile`
at [`ntoskrnl/mm/ARM3/sysldr.c:3189-3218`][sysldr-open],
which reaches `IoCreateFile`.
`MmLoadSystemImage` also takes `MmSystemLoadLock` and releases it before that open,
so the assertion can fire in the next driver open.
That caller is consistent with the log,
but no stack was captured,
and the serial capture stopped at the DbgPrint line,
so this record does not claim which `IoCreateFile` caller triggered the stop or which routine failed to lower IRQL.

The assertion proves the kernel saw IRQL 12 at `IoCreateFile`;
it does not by itself show whether ReactOS left IRQL raised or whether virtualized
APIC task priority state changed under the guest.

### The failure tracks the runner rather than the guest CPU model

The same installed disk and the same `-cpu Nehalem` guest CPU features
(`KF_AUTHENTICAMD` appears in the serial CPU feature list) booted under KVM
on the local Ryzen 9 7950X host to the desktop and through the `mouclass.sys` message in a debug capture.
The failing GitHub Actions runner differs in being an AMD EPYC 7763 under Hyper-V with `kvm_amd`.
The passing job in the same run used `kvm_intel` on an Intel Xeon 8370C.
Changing the QEMU accelerator to TCG removed the stop on both jobs of the subsequent runs.
Only one of those TCG jobs ran on an AMD runner,
an EPYC 9V74 rather than the EPYC 7763 that failed,
and the Intel runners had also passed under KVM,
so those runs alone show only that the stop did not come back.
Later the `cmd` reproduction's x64 nightly job ran this build under TCG on an EPYC 7763 runner and reached its test
([run 50499295123](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123)),
so TCG boots this build on the runner model that stopped under KVM;
no run has put KVM and TCG on the same runner instance.
The evidence therefore places the dependence on the runner's nested KVM setup,
not on the guest CPU model alone and not on ReactOS build alone;
which layer inside Hyper-V,
`kvm_amd` or the host changed the IRQL state was not isolated.

## Verification

### Version and harness

Under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
flavour `x64-msvc-win-dbg`.
The reproduction repository
<https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction>
installs this build unattended on a 2 GiB IDE disk and boots it with QEMU 11.1.4 in an Arch Linux container.
Harness source:
`scripts/harness.py`,
`scripts/capture_serial.py` and `.github/workflows/reproduce.yml` in that repository.

### Failing configuration

[Run 50490287728](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50490287728),
job `reproduce`,
runner `AuthenticAMD` `AMD EPYC 7763 64-Core Processor` with `kvm_amd`,
QEMU `pc,accel=kvm` and `-cpu Nehalem`:

- 3 GiB control boot failed with the `ntoskrnl.exe` stop at address `0xFFFFF8000047C44D`;
- the serial capture ended at `NTDDK: Pageable code called at IRQL > APC_LEVEL (12)`;
- the `patched-hal` job on the Intel Xeon 8370C runner with `kvm_intel` passed.

### Working configurations

- [Run 50493259632](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50493259632),
  both jobs on Intel Xeon runners with `kvm_intel` and QEMU TCG:
  the `reproduce` job's 3 GiB control reached the desktop and its 8 GiB step
  failed on the `pciidex.sys` assertion this record is not about;
  the `patched-hal` job reached the desktop at 8 GiB.
- [Run 50494220833](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50494220833),
  both jobs with QEMU TCG and no `/dev/kvm` device passed to Docker:
  the `reproduce` job on an Intel Xeon 6975P-C runner with `kvm_intel` loaded passed its 3 GiB control and failed its 8 GiB step on the `pciidex.sys` assertion;
  the `patched-hal` job on an AMD EPYC 9V74 runner with `kvm_amd` loaded reached the desktop at 8 GiB.
- Local KVM on a Ryzen 9 7950X host with `kvm_amd`,
  QEMU `pc,accel=kvm` and `-cpu Nehalem`:
  the same installed disk reached the desktop at 3 GiB,
  and a debug capture with the same CPU feature list passed the `mouclass.sys` load line.

## Verified workarounds

### Run QEMU with TCG instead of KVM

The reproduction repository's `scripts/harness.py` and `scripts/capture_serial.py`
pass `-machine pc,accel=tcg` instead of `pc,accel=kvm`,
and the workflow no longer sets up or mounts `/dev/kvm`.
The change is commit `1a8eaf9ac3162127e3879e83b0be2ec5fa91e1b0` for the TCG
switch and commit `dc67aa35bd1b7301f4d760b81294aaa15160fd5f` for dropping the KVM device setup.
Tradeoffs:
TCG is slower,
so the harness boot timeout was raised from 90 to 180 seconds and the serial capture timeout from 75 to 180 seconds;
each job in run 50493259632 took about eight minutes,
within the workflow's 40-minute job timeout;
the reproduction still detects the `pciidex.sys` bug on the 8 GiB boot;
one TCG job on an EPYC 7763 runner,
in the `cmd` reproduction's run 50499295123,
is the only TCG run on the runner model that failed under KVM.

### Keep KVM on an Intel runner

[Run 50490287728](https://github.com/Aquaticat/reactos-ide-crash-above-4gib-reproduction/actions/runs/50490287728)'s
`patched-hal` job ran on an Intel Xeon 8370C with `kvm_intel` and passed its 8 GiB boot under KVM.
Tradeoffs:
GitHub assigns the runner CPU,
so a workflow cannot select Intel KVM hosts;
only one KVM pass with logged CPU is recorded,
and the run does not prove every Intel KVM runner avoids the stop.

## What does not work

- Running QEMU with KVM on the AMD EPYC 7763 GitHub runner:
  the 3 GiB control stops in `IoCreateFile`'s `PAGED_CODE` check before the desktop,
  as recorded with the runner CPU logged in run 50490287728;
  the earlier runs 50484734105,
  50486320835 and 50486330687 stopped at the same address before CPU logging was added,
  so their runner CPU is unknown.
- Treating the stop as a property of the guest CPU model alone:
  the local Ryzen 9 7950X KVM host presented the same `KF_AUTHENTICAMD` guest feature list and booted cleanly,
  so the guest CPU model and vendor bit alone do not explain it.
- Treating the stop as the `pciidex.sys` bug:
  it fires at 3 GiB before the 4 GiB IDE boundary,
  names `ntoskrnl.exe` rather than `pciidex.sys`,
  and disappears with TCG while the 8 GiB `pciidex.sys` stop remains.

## Upstream filing decision

No upstream filing is proposed.
The one failing job that logged its runner CPU ran on a nested AMD KVM GitHub runner,
the earlier failing jobs logged none,
and local AMD KVM booted cleanly;
no stack or source path identifies a ReactOS defect that a ReactOS fix could target.
The reproduction repository records the runner workaround instead.

### Existing issue and duplicate search

Checked on 2026-12-19:
the working directory had no `.out-of-scope/` entry for ReactOS,
QEMU or KVM;
`gh search prs --repo reactos/reactos` and `gh search issues --repo reactos/reactos`
for `Pageable code called at IRQL`,
`IoCreateFile IRQL`,
`APC_LEVEL assertion` and `nested KVM AMD` returned no matching entries
(ReactOS disables GitHub issues and tracks bugs in Jira).

### 6-constraint check

1. Upstream's fault:
   **not established**.
   The assertion is inside ReactOS's `IoCreateFile`,
   but the guest reached `SYNCH_LEVEL` only on the nested AMD KVM runner,
   and the captured evidence does not separate a ReactOS IRQL leak from virtualized KVM APIC state.
2. Upstream can fix it:
   **unclear**.
   If ReactOS leaves IRQL raised during a pageable call it could be fixed there,
   but no failing ReactOS source path was identified;
   a KVM-host problem is outside ReactOS.
3. Supporting this use case:
   **yes for QEMU x64 with more than 4 GiB of RAM**,
   as the CORE-20869 record shows;
   nested AMD KVM under Hyper-V is a CI runner configuration,
   not a documented ReactOS test target.
4. Would accept our contribution:
   **yes with disclosure**.
   The checked `CONTRIBUTING.md` at the ReactOS default branch requires clear AI labels on issues,
   comments and other written contributions,
   and allows labelled reports;
   no separate ban on this class of report was found.
5. Likely to fix:
   **unknown**.
   No matching ReactOS issue or pull request was found by the searches under "Existing issue and duplicate search",
   and there is no identified ReactOS-only cause to fix.
6. Prototype of a minimal fix:
   **not attempted**.
   The only verified change is the CI harness boundary workaround,
   switching QEMU to TCG,
   not a ReactOS source patch;
   without a ReactOS defect trace there is no candidate ReactOS fix to prototype.

No upstream draft or filing artifact is kept because constraints 1 and 6 do not
hold and the failure was avoided at the harness boundary;
no readiness check
for an upstream posting applies.

[ke-get-irql]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/amd64/ke.h#L68-L75
[file-3007]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/io/iomgr/file.c#L3007-L3024
[kefuncs-1396]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/kefuncs.h#L1396-L1401
[ke-levels]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/xdk/amd64/ke.h#L4-L15
[ketypes-synch]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/sdk/include/ndk/amd64/ketypes.h#L379-L386
[spinlock-synch]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/ke/amd64/spinlock.c#L20-L34
[sysldr-loading]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/mm/ARM3/sysldr.c#L165-L170
[sysldr-open]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/ntoskrnl/mm/ARM3/sysldr.c#L3189-L3218
