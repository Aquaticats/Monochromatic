import sys
import pefile
pe = pefile.PE(sys.argv[1], fast_load=True)
pe.parse_data_directories(directories=[
    pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"],
    pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT"],
])
header = pe.OPTIONAL_HEADER
print(f"linker version in the PE header: {header.MajorLinkerVersion}.{header.MinorLinkerVersion}")
# IMAGE_SUBSYSTEM_WINDOWS_GUI is 2 and IMAGE_SUBSYSTEM_WINDOWS_CUI (console) is 3; Windows opens a console
# window for a double-clicked program with 3 and none for one with 2.
subsystem = header.Subsystem
subsystem_name = pefile.SUBSYSTEM_TYPE.get(subsystem, "unknown")
print(f"Subsystem in the PE header: {subsystem} ({subsystem_name})")
names = sorted({
    entry.dll.decode().lower()
    for attribute in ("DIRECTORY_ENTRY_IMPORT", "DIRECTORY_ENTRY_DELAY_IMPORT")
    for entry in getattr(pe, attribute, [])
})
print("imported DLLs:", ", ".join(names))
crt = sorted(n for n in names if n == "msvcrt.dll" or n.startswith(("ucrtbase", "api-ms-win-crt", "vcruntime", "msvcp")))
print("C runtime imports:", ", ".join(crt) or "none")
gcc_runtime = [n for n in names if n.startswith(("libgcc_s", "libwinpthread", "libstdc++"))]
problems = []
if subsystem != 2:
    problems.append(f"the Subsystem field is {subsystem} ({subsystem_name}), expected 2 (IMAGE_SUBSYSTEM_WINDOWS_GUI)")
if gcc_runtime:
    problems.append(f"the program needs MinGW runtime DLLs next to it: {gcc_runtime}")
if problems:
    raise SystemExit("; ".join(problems))
