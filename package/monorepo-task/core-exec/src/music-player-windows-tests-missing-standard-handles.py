import ctypes
import os
import re
import sys
from ctypes import wintypes

exe, expected, temp_dir, fixture = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE = (wintypes.DWORD(-10).value, wintypes.DWORD(-11).value, wintypes.DWORD(-12).value)
STARTF_USESTDHANDLES = 0x100
GENERIC_READ, GENERIC_WRITE = 0x80000000, 0x40000000
FILE_SHARE_READ, FILE_SHARE_WRITE = 1, 2
CREATE_ALWAYS, OPEN_EXISTING = 2, 3
INFINITE = 0xFFFFFFFF
WAIT_TIMEOUT = 0x102


class SecurityAttributes(ctypes.Structure):
    _fields_ = [("nLength", wintypes.DWORD), ("lpSecurityDescriptor", wintypes.LPVOID), ("bInheritHandle", wintypes.BOOL)]


class StartupInfo(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD), ("lpReserved", wintypes.LPWSTR), ("lpDesktop", wintypes.LPWSTR), ("lpTitle", wintypes.LPWSTR),
        ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD), ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD),
        ("dwXCountChars", wintypes.DWORD), ("dwYCountChars", wintypes.DWORD), ("dwFillAttribute", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD), ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD),
        ("lpReserved2", ctypes.c_void_p), ("hStdInput", wintypes.HANDLE), ("hStdOutput", wintypes.HANDLE), ("hStdError", wintypes.HANDLE),
    ]


class ProcessInformation(ctypes.Structure):
    _fields_ = [("hProcess", wintypes.HANDLE), ("hThread", wintypes.HANDLE), ("dwProcessId", wintypes.DWORD), ("dwThreadId", wintypes.DWORD)]


class Coord(ctypes.Structure):
    _fields_ = [("X", wintypes.SHORT), ("Y", wintypes.SHORT)]


class SmallRect(ctypes.Structure):
    _fields_ = [("Left", wintypes.SHORT), ("Top", wintypes.SHORT), ("Right", wintypes.SHORT), ("Bottom", wintypes.SHORT)]


class ScreenBufferInfo(ctypes.Structure):
    _fields_ = [("dwSize", Coord), ("dwCursorPosition", Coord), ("wAttributes", wintypes.WORD), ("srWindow", SmallRect), ("dwMaximumWindowSize", Coord)]


kernel32.GetStdHandle.restype = wintypes.HANDLE
kernel32.GetStdHandle.argtypes = [wintypes.DWORD]
kernel32.SetStdHandle.argtypes = [wintypes.DWORD, wintypes.HANDLE]
kernel32.CreateFileW.restype = wintypes.HANDLE
kernel32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
kernel32.CreateProcessW.argtypes = [wintypes.LPCWSTR, wintypes.LPWSTR, ctypes.c_void_p, ctypes.c_void_p, wintypes.BOOL, wintypes.DWORD, ctypes.c_void_p, wintypes.LPCWSTR, ctypes.POINTER(StartupInfo), ctypes.POINTER(ProcessInformation)]
kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
kernel32.GetConsoleScreenBufferInfo.argtypes = [wintypes.HANDLE, ctypes.POINTER(ScreenBufferInfo)]
kernel32.ReadConsoleOutputCharacterW.argtypes = [wintypes.HANDLE, wintypes.LPWSTR, wintypes.DWORD, Coord, ctypes.POINTER(wintypes.DWORD)]


def fresh_console():
    """Leaves the console of the CI step and creates an empty console of this process."""
    kernel32.FreeConsole()
    if not kernel32.AllocConsole():
        raise SystemExit(f"AllocConsole failed with error {ctypes.get_last_error()}")


def console_text():
    """Reads every written row of this process's console screen buffer."""
    screen = kernel32.CreateFileW("CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, 0, None)
    info = ScreenBufferInfo()
    if not kernel32.GetConsoleScreenBufferInfo(screen, ctypes.byref(info)):
        raise SystemExit(f"GetConsoleScreenBufferInfo failed with error {ctypes.get_last_error()}")
    width = info.dwSize.X
    rows = []
    for row in range(info.dwCursorPosition.Y + 1):
        buffer = ctypes.create_unicode_buffer(width)
        read = wintypes.DWORD(0)
        kernel32.ReadConsoleOutputCharacterW(screen, buffer, width, Coord(0, row), ctypes.byref(read))
        rows.append(buffer.value.rstrip())
    kernel32.CloseHandle(screen)
    return "\n".join(rows).strip()


def open_inheritable_file(path):
    attributes = SecurityAttributes(ctypes.sizeof(SecurityAttributes), None, True)
    handle = kernel32.CreateFileW(path, GENERIC_WRITE, FILE_SHARE_READ, ctypes.byref(attributes), CREATE_ALWAYS, 0, None)
    if handle in (None, wintypes.HANDLE(-1).value):
        raise SystemExit(f"CreateFileW failed for {path} with error {ctypes.get_last_error()}")
    return handle


def start(argument, inherit, use_std_handles, stdout_file, stderr_file=None, wait_ms=INFINITE):
    """Starts the program. Returns its exit code, or None when it is still running after wait_ms (it is then ended)."""
    startup = StartupInfo()
    startup.cb = ctypes.sizeof(StartupInfo)
    if use_std_handles:
        startup.dwFlags = STARTF_USESTDHANDLES
        startup.hStdOutput = stdout_file
        startup.hStdError = stderr_file
    info = ProcessInformation()
    command = ctypes.create_unicode_buffer(f'"{exe}" {argument}'.rstrip())
    if not kernel32.CreateProcessW(exe, command, None, None, inherit, 0, None, None, ctypes.byref(startup), ctypes.byref(info)):
        raise SystemExit(f"CreateProcessW failed with error {ctypes.get_last_error()}")
    waited = kernel32.WaitForSingleObject(info.hProcess, wait_ms)
    code = None
    if waited == WAIT_TIMEOUT:
        kernel32.TerminateProcess(info.hProcess, 1)
        kernel32.WaitForSingleObject(info.hProcess, INFINITE)
    else:
        exit_code = wintypes.DWORD(0)
        kernel32.GetExitCodeProcess(info.hProcess, ctypes.byref(exit_code))
        code = exit_code.value
    kernel32.CloseHandle(info.hProcess)
    kernel32.CloseHandle(info.hThread)
    return code


# clap decides between plain text, console attributes and ANSI escape sequences from these variables and the
# console; they are printed because the arm64 runner showed escape sequences on a console without VT processing.
for name in ("TERM", "COLORTERM", "CLICOLOR", "CLICOLOR_FORCE", "NO_COLOR", "ANSICON", "WT_SESSION"):
    print(f"environment {name}={os.environ.get(name)!r}", flush=True)

# The program logs what the console attach did at debug level, before it parses the arguments.
os.environ["RUST_LOG"] = "debug"

failures = []


def attach_lines(text):
    """The program's own report of the attach, taken from the console text (rows wrapped at the buffer width are joined)."""
    joined = text.replace("\n", "")
    found = re.search(r"attached to the console.*?stderr.{0,40}?StreamReport \{[^}]*\}", joined)
    return found.group(0) if found else ""


def check(name, condition, detail):
    # Escapes non-ASCII characters (an ESC byte shows as a left arrow in an OEM code page) so the print cannot fail on the
    # step's code page.
    print(f"{'ok  ' if condition else 'FAIL'} {name}: {detail.encode('ascii', 'backslashreplace').decode()}", flush=True)
    if not condition:
        failures.append(name)


# Case 1: no standard handle at all (CreateProcessW without handle inheritance), a console of the parent.
for argument, wanted_code, wanted_text in (("--version", 0, expected), ("--no-such-option", 2, "no-such-option")):
    fresh_console()
    code = start(argument, False, False, None)
    text = console_text()
    check(f"no handles, {argument}", code == wanted_code and wanted_text in text and "attached to the console" in text, f"exit code {code}, console shows {text!r}")

# Cases 2 and 3: stdout is a file, stderr and stdin are missing, with and without STARTF_USESTDHANDLES.
for label, use_std_handles in (("inherited from the parent process", False), ("STARTF_USESTDHANDLES", True)):
    for argument, wanted_code, in_file, in_console in (("--version", 0, expected, ""), ("--no-such-option", 2, "", "no-such-option")):
        fresh_console()
        path = os.path.join(temp_dir, "handle-case.txt")
        stdout_file = open_inheritable_file(path)
        kernel32.SetStdHandle(STD_INPUT_HANDLE, None)
        kernel32.SetStdHandle(STD_OUTPUT_HANDLE, stdout_file)
        kernel32.SetStdHandle(STD_ERROR_HANDLE, None)
        code = start(argument, True, use_std_handles, stdout_file)
        kernel32.CloseHandle(stdout_file)
        with open(path, encoding="utf-8") as handle:
            file_text = handle.read().strip()
        text = console_text()
        good = code == wanted_code
        good = good and (in_file in file_text if in_file else file_text == "")
        good = good and (in_console in text if in_console else expected not in text)
        good = good and "attached to the console" in text
        check(f"stdout file, stderr missing, {label}, {argument}", good, f"exit code {code}, file holds {file_text!r}, attach report {attach_lines(text)!r}")

# Double-click start: no console in the parent, no standard handle, so the attach fails with ERROR_INVALID_HANDLE.
kernel32.FreeConsole()
code = start("--no-such-option", False, False, None)
check("double-click start, bad argument", code == 2, f"exit code {code} (101 would be a panic)")
for label, argument in (("no path", ""), ("fixture folder", f'"{fixture}"')):
    code = start(argument, False, False, None, wait_ms=15000)
    check(f"double-click start, {label}, alive after 15 seconds", code is None, f"exit code {code} (None means still running)")

# The no-path start with both output handles in files, to read the startup log lines of the first-run path.
os.environ["RUST_LOG"] = "info"
out_file = open_inheritable_file(os.path.join(temp_dir, "first-run-out.txt"))
err_file = open_inheritable_file(os.path.join(temp_dir, "first-run-err.txt"))
code = start("", True, True, out_file, err_file, wait_ms=10000)
kernel32.CloseHandle(out_file)
kernel32.CloseHandle(err_file)
with open(os.path.join(temp_dir, "first-run-err.txt"), encoding="utf-8", errors="replace") as handle:
    log_lines = [line.strip() for line in handle if "music folder" in line or "folder" in line.lower()]
for line in log_lines[:6]:
    print("first-run log: " + line.encode("ascii", "backslashreplace").decode(), flush=True)
check("no-path start with output in files, alive after 10 seconds", code is None, f"exit code {code}, {len(log_lines)} folder log lines")

if failures:
    raise SystemExit("failed: " + "; ".join(failures))
