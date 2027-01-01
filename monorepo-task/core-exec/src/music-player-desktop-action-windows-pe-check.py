import sys
import pefile

pe = pefile.PE(sys.argv[1], fast_load=True)
pe.parse_data_directories(directories=[
    pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"],
    pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT"],
])
header = pe.OPTIONAL_HEADER
print("machine", hex(pe.FILE_HEADER.Machine), "subsystem", header.Subsystem)
# IMAGE_SUBSYSTEM_WINDOWS_GUI is 2; the console subsystem is 3 and opens a console window on a double-click.
# The program attaches to the console of its parent itself, so --version still prints in a terminal.
if header.Subsystem != 2:
    print(f"::error::The Subsystem field of the executable is {header.Subsystem}, expected 2 (windows GUI), so Windows would open a console window.")
    sys.exit(1)
print(f"linker version in the PE header: {header.MajorLinkerVersion}.{header.MinorLinkerVersion}")
names = sorted({entry.dll.decode().lower() for table in ("DIRECTORY_ENTRY_IMPORT", "DIRECTORY_ENTRY_DELAY_IMPORT") for entry in getattr(pe, table, [])})
print("imports:", " ".join(names))
if sys.argv[2] == "x86_64-pc-windows-gnu":
    runtime = [name for name in names if name.startswith(("libgcc_s", "libwinpthread", "libstdc++"))]
    if runtime:
        print("::error::The executable imports a MinGW runtime DLL, so it needs files next to it: " + " ".join(runtime))
        sys.exit(1)
else:
    runtime = [name for name in names if name.startswith(("vcruntime", "msvcp", "concrt", "vccorlib", "msvcr"))]
    if runtime:
        print("::error::The executable imports a Visual C++ runtime DLL, so it is not self-contained: " + " ".join(runtime))
        sys.exit(1)
