"""Temporary Windows setup UI trial: pictures and checks only; removed with the trial workflow."""

from __future__ import annotations

import ctypes
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
import winreg
from pathlib import Path

from PIL import ImageGrab
from pywinauto import Desktop
from pywinauto.keyboard import send_keys

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="backslashreplace")

ROOT = Path.cwd()
PICTURES = ROOT / "pictures"
PICTURES.mkdir(parents=True, exist_ok=True)
RUNNER_TEMP = Path(os.environ["RUNNER_TEMP"])
LOCAL_APPDATA = Path(os.environ["LOCALAPPDATA"])
ROAMING_APPDATA = Path(os.environ["APPDATA"])
INSTALL_DIR = LOCAL_APPDATA / "Programs" / "Music Player"
INSTALLED_EXE = INSTALL_DIR / "music-player.exe"
SHORTCUT = ROAMING_APPDATA / "Microsoft" / "Windows" / "Start Menu" / "Programs" / "Music Player.lnk"
SETTINGS_DIR = ROAMING_APPDATA / "monochromatic" / "musicplayer" / "config"
CACHE_DIR = LOCAL_APPDATA / "monochromatic" / "musicplayer" / "cache"
MUSIC_DIR = RUNNER_TEMP / "trial-music"
SONG = MUSIC_DIR / "Trial Song.flac"
ISCC = Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe")
VERSION = "0.1.21"
PLAIN_EXE = ROOT / "dist" / f"music-player-{VERSION}-windows-x64.exe"
SETUP_EXE = ROOT / "dist" / f"music-player-{VERSION}-windows-x64-setup.exe"
PROGID = "Monochromatic.MusicPlayer.Song"
PROGID_KEY = r"Software\Classes\Monochromatic.MusicPlayer.Song"
CAPABILITIES_KEY = r"Software\Monochromatic\MusicPlayer"
REGISTERED_APPLICATIONS_KEY = r"Software\RegisteredApplications"
FLAC_KEY = r"Software\Classes\.flac\OpenWithProgids"
UNINSTALL_KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E0C1B52-9C0B-4B7E-8B0E-2F6C1E0D9A11}_is1"
FLAC_USER_CHOICE_KEY = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.flac\UserChoice"

failures = []


def log(message):
    print(f"TRIAL: {message}", flush=True)


def check(condition, message):
    if condition:
        log(f"PASS {message}")
    else:
        log(f"FAIL {message}")
        failures.append(message)


def shot(name):
    ImageGrab.grab().save(PICTURES / name)
    log(f"picture {name}")


def reg_value(root, key, value):
    try:
        with winreg.OpenKey(root, key) as handle:
            answer, _kind = winreg.QueryValueEx(handle, value)
            return answer
    except OSError:
        return None


def key_exists(root, key):
    try:
        winreg.CloseKey(winreg.OpenKey(root, key))
        return True
    except OSError:
        return False


def windows_now():
    result = []
    try:
        for window in Desktop(backend="uia").windows():
            try:
                result.append(window)
            except Exception:
                pass
    except Exception as error:
        log(f"UI window listing failed: {error}")
    return result


def window_titles():
    return [w.window_text() for w in windows_now()]


def dump_ui(window, label, limit=120):
    seen = []
    try:
        for child in window.descendants():
            try:
                text = (child.window_text() or "").strip()
                kind = child.element_info.control_type
            except Exception:
                continue
            if text and (text, kind) not in seen:
                seen.append((text, kind))
                if len(seen) >= limit:
                    break
    except Exception as error:
        log(f"{label} UI dump failed: {error}")
    log(f"{label} UI: {json.dumps(seen, ensure_ascii=False)}")
    return seen


def window_has_text(window, text, case_insensitive=False):
    try:
        title = window.window_text() or ""
    except Exception:
        title = ""
    haystack = title.lower() if case_insensitive else title
    needle = text.lower() if case_insensitive else text
    if needle in haystack:
        return True
    try:
        for child in window.descendants():
            try:
                child_text = child.window_text() or ""
            except Exception:
                continue
            haystack = child_text.lower() if case_insensitive else child_text
            if needle in haystack:
                return True
    except Exception:
        pass
    return False


def find_window_with_text(text, timeout=12, exclude_pid=None, case_insensitive=False):
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            try:
                if exclude_pid is not None and window.process_id() == exclude_pid:
                    continue
            except Exception:
                continue
            if window_has_text(window, text, case_insensitive):
                return window
        time.sleep(0.5)
    return None


def find_window_with_texts(texts, timeout=12, exclude_pid=None):
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            try:
                if exclude_pid is not None and window.process_id() == exclude_pid:
                    continue
            except Exception:
                continue
            if any(window_has_text(window, text, True) for text in texts):
                return window
        time.sleep(0.5)
    return None


def find_prompt_window(timeout=10):
    """The Inno Setup AppMutex prompt: names Music Player and offers Retry."""
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            if window_has_text(window, "Retry") and window_has_text(window, "Music Player"):
                return window
        time.sleep(0.5)
    return None


def find_open_with_window(timeout=10):
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            try:
                title = (window.window_text() or "").lower()
                klass = (window.class_name() or "").lower()
            except Exception:
                continue
            if ("open with" in title) or ("how do you want" in title) or ("openwith" in klass):
                return window
        time.sleep(0.5)
    return None


def click_text(window, text, exact=False):
    try:
        for child in window.descendants():
            try:
                current = (child.window_text() or "").strip()
            except Exception:
                continue
            if (current == text) if exact else (text in current):
                try:
                    child.click_input()
                    log(f"clicked {text!r}")
                    return True
                except Exception as error:
                    log(f"click {text!r} failed: {error}")
    except Exception as error:
        log(f"click search failed: {error}")
    return False


def press_enter():
    send_keys("{ENTER}")


def win_key(letter):
    user32 = ctypes.windll.user32
    user32.keybd_event(0x5B, 0, 0, 0)
    user32.keybd_event(letter, 0, 0, 0)
    user32.keybd_event(letter, 0, 2, 0)
    user32.keybd_event(0x5B, 0, 2, 0)


def player_running():
    result = subprocess.run(
        ["tasklist", "/FI", "IMAGENAME eq music-player.exe", "/NH"],
        capture_output=True,
        text=True,
        check=False,
    )
    return "music-player.exe" in result.stdout


def close_player():
    if not player_running():
        return
    subprocess.run(["taskkill", "/IM", "music-player.exe"], capture_output=True, check=False)
    deadline = time.time() + 8
    while player_running() and time.time() < deadline:
        time.sleep(0.5)
    if player_running():
        subprocess.run(["taskkill", "/F", "/IM", "music-player.exe"], capture_output=True, check=False)
        time.sleep(1)
    log(f"player running after close: {player_running()}")


def dir_digest(folder):
    digest = hashlib.sha256()
    if folder.exists():
        for path in sorted(folder.rglob("*")):
            if path.is_file():
                digest.update(str(path.relative_to(folder)).encode())
                digest.update(path.read_bytes())
    return digest.hexdigest()


def install_silently(path):
    result = subprocess.run(
        [str(path), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"],
        check=False,
    )
    time.sleep(2)
    return result.returncode


def installed_version():
    return reg_value(winreg.HKEY_CURRENT_USER, UNINSTALL_KEY, "DisplayVersion")


def build_update_setup(version, base_name, output_dir):
    result = subprocess.run(
        [
            str(ISCC),
            f"/DSourceExe={PLAIN_EXE.resolve()}",
            f"/DOutputDir={output_dir.resolve()}",
            f"/DOutputBaseFilename={base_name}",
            f"/DAppVersion={version}",
            str((ROOT / "package" / "music-player" / "desktop-app" / "windows" / "music-player.iss").resolve()),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    log(f"update setup {version} rc={result.returncode}")
    return output_dir / f"{base_name}.exe"


def smtc_report():
    script = r"""
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
$managerType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType=WindowsRuntime]
$manager = Await ($managerType::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
foreach ($session in $manager.GetSessions()) {
  $source = $session.SourceAppUserModelId
  $title = ''
  try {
    $props = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
    $title = $props.Title
  } catch {
    $title = "(no media properties: $($_.Exception.Message))"
  }
  Write-Output "SMTC: source=$source title=$title"
}
Write-Output "SMTC: sessions=$($manager.GetSessions().Count)"
"""
    result = subprocess.run(
        ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="backslashreplace",
        check=False,
    )
    log(f"SMTC PowerShell rc={result.returncode}")
    if result.stdout.strip():
        for line in result.stdout.splitlines():
            log(line)
    if result.stderr.strip():
        log(f"SMTC PowerShell stderr: {result.stderr.strip()}")
    return result.stdout


def try_default_apps_page():
    log("opening Default apps settings page")
    try:
        subprocess.Popen(["cmd", "/c", "start", "ms-settings:defaultapps"])
    except Exception as error:
        log(f"Default apps start failed: {error}")
        return False
    time.sleep(6)
    log(f"windows after ms-settings: {window_titles()}")
    shot("default-apps-1-open.png")
    window = None
    for candidate in windows_now():
        title = (candidate.window_text() or "").strip()
        if title in ("Settings", "Default apps", "Apps"):
            window = candidate
            break
    if window is None:
        window = find_window_with_texts(["Default apps", "Settings"], 5)
    if window is None:
        log("Default apps page: no Settings window appeared on this runner")
        return False
    log(f"Default apps window={window.window_text()!r}")
    log(f"Default apps process={window.process_id()}")
    entries = dump_ui(window, "default-apps", 200)
    text = "\n".join(entry[0] for entry in entries)
    if "Music Player" in text:
        log("Default apps page names Music Player")
        return True
    # Some pages list apps below the fold; scroll down once and look again.
    try:
        window.set_focus()
        send_keys("{PGDN}")
        time.sleep(2)
        shot("default-apps-2-scrolled.png")
        entries = dump_ui(window, "default-apps-scrolled", 200)
        text = "\n".join(entry[0] for entry in entries)
        if "Music Player" in text:
            log("Default apps page names Music Player after scrolling")
            return True
    except Exception as error:
        log(f"Default apps scroll failed: {error}")
    log("Default apps page opened but did not list Music Player in the read text")
    return False


def open_frame(song):
    subprocess.Popen(["rundll32.exe", "shell32.dll,OpenAs_RunDLL", str(song)])
    time.sleep(3)
    window = find_open_with_window(8)
    if window is None:
        subprocess.Popen(
            ["powershell", "-NoProfile", "-Command", f"Start-Process -FilePath '{song}' -Verb openas"],
        )
        time.sleep(3)
        window = find_open_with_window(8)
    return window


def main():
    log(f"start ua={os.environ.get('SESSIONNAME')} title windows={window_titles()}")

    # Setup pages and install
    setup_process = subprocess.Popen([str(SETUP_EXE)])
    time.sleep(3)
    setup_window = None
    deadline = time.time() + 10
    while setup_window is None and time.time() < deadline:
        for window in windows_now():
            if "Setup - Music Player" in (window.window_text() or ""):
                setup_window = window
                break
        time.sleep(0.5)
    if setup_window is not None:
        log(f"setup title={setup_window.window_text()!r}")
        dump_ui(setup_window, "setup-ready", 60)
        setup_window.set_focus()
    shot("setup-1-ready.png")
    press_enter()
    time.sleep(0.25)
    shot("setup-2-installing.png")
    time.sleep(5)
    shot("setup-3-finished.png")
    press_enter()
    time.sleep(2)
    setup_process.wait(timeout=10)
    check(INSTALLED_EXE.exists(), f"installed executable at {INSTALLED_EXE}")
    check(SHORTCUT.exists(), f"Start menu shortcut at {SHORTCUT}")
    check(installed_version() == VERSION, f"installed version is {VERSION} (read {installed_version()})")

    # Registry keys the README names
    open_command = reg_value(winreg.HKEY_CURRENT_USER, PROGID_KEY + r"\shell\open\command", "")
    log(f"open command={open_command!r}")
    check(key_exists(winreg.HKEY_CURRENT_USER, PROGID_KEY), "ProgID key exists")
    check("music-player.exe" in str(open_command) and "%1" in str(open_command), "open command names the player and %1")
    check(
        reg_value(winreg.HKEY_CURRENT_USER, FLAC_KEY, PROGID) is not None,
        "OpenWithProgids for .flac names the player ProgID",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, CAPABILITIES_KEY + r"\Capabilities", "ApplicationName") == "Music Player",
        "Capabilities names Music Player",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, REGISTERED_APPLICATIONS_KEY, "Music Player")
        == CAPABILITIES_KEY + r"\Capabilities",
        "RegisteredApplications names Music Player",
    )

    # The same setup installed over itself keeps settings
    SETTINGS_DIR.mkdir(parents=True, exist_ok=True)
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    (SETTINGS_DIR / "session.json").write_text('{"sentinel":"keep"}\n', encoding="utf-8")
    (CACHE_DIR / "test-cache").write_text("keep\n", encoding="utf-8")
    settings_before = dir_digest(SETTINGS_DIR)
    cache_before = dir_digest(CACHE_DIR)
    code = install_silently(SETUP_EXE)
    check(code == 0, f"setup over itself exit code 0 (read {code})")
    check(installed_version() == VERSION, f"setup over itself kept version {VERSION} (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "setup over itself kept settings")
    check(dir_digest(CACHE_DIR) == cache_before, "setup over itself kept cache")

    # A folder with an invented song
    if MUSIC_DIR.exists():
        shutil.rmtree(MUSIC_DIR)
    MUSIC_DIR.mkdir(parents=True)
    shutil.copyfile(ROOT / "package" / "music-player" / "desktop-app" / "fixture" / "tone.flac", SONG)
    log(f"song copied to {SONG}")

    # Start the installed player: mutex, media panel name and SMTC report
    player_process = subprocess.Popen([str(INSTALLED_EXE), str(MUSIC_DIR), str(SONG)])
    time.sleep(6)
    check(player_running(), "installed player is running")
    player_window = None
    for window in windows_now():
        title = window.window_text() or ""
        if "Music Player" in title:
            player_window = window
            break
    log(f"player window titles={[w.window_text() for w in windows_now()]}")
    if player_window is not None:
        dump_ui(player_window, "player", 40)
    shot("player-window.png")
    mutex_open = False
    try:
        mutex = ctypes.windll.kernel32.OpenMutexW(0x001F0001, False, "Monochromatic.MusicPlayer.Running")
        mutex_open = bool(mutex)
        if mutex:
            ctypes.windll.kernel32.CloseHandle(mutex)
    except Exception as error:
        log(f"mutex probe failed: {error}")
    check(mutex_open, "player holds the setup mutex")

    smtc_lines = smtc_report()
    smtc_names_player = "Monochromatic.MusicPlayer" in smtc_lines or "Trial Song" in smtc_lines
    check(smtc_names_player, "SMTC reports the player's AppUserModelID or the song")

    win_key(0x41)
    time.sleep(2)
    shot("media-panel.png")
    panel_names_player = False
    for window in windows_now():
        try:
            if window.process_id() == player_process.pid:
                continue
        except Exception:
            pass
        title = window.window_text() or ""
        entries = dump_ui(window, f"panel-window-{title!r}", 60)
        if any("Music Player" in entry[0] for entry in entries):
            log(f"media panel window names Music Player: {title!r}")
            panel_names_player = True
    check(
        panel_names_player or smtc_names_player,
        "media panel names Music Player, or SMTC reports the player where the runner has no panel",
    )
    send_keys("{ESC}")
    time.sleep(1)

    # Open with dialog for the .flac
    open_with_window = open_frame(SONG)
    shot("open-with.png")
    if open_with_window is not None:
        log(f"open-with window={open_with_window.window_text()!r}")
        entries = dump_ui(open_with_window, "open-with", 80)
        check(any("Music Player" in entry[0] for entry in entries), "Open with offers Music Player for the .flac")
        clicked = click_text(open_with_window, "Music Player", exact=True) or click_text(open_with_window, "Music Player")
        if not clicked:
            for window in windows_now():
                try:
                    if window.process_id() == player_process.pid:
                        continue
                except Exception:
                    pass
                if "Music Player" in (window.window_text() or ""):
                    clicked = click_text(window, "Music Player")
                    if clicked:
                        open_with_window = window
                        break
        time.sleep(1)
        shot("open-with-selected.png")
        for button in ("Always use this app", "Always", "OK", "Open", "Just once"):
            if click_text(open_with_window, button, exact=True):
                break
        time.sleep(2)
        dump_ui(open_with_window, "open-with-after", 60)
        send_keys("{ESC}")
        time.sleep(1)
        flac_choice = reg_value(winreg.HKEY_CURRENT_USER, FLAC_USER_CHOICE_KEY, "ProgId")
        log(f"flac UserChoice ProgId={flac_choice!r}")
        check(flac_choice == PROGID, f"chosen default for .flac names the player ProgID (read {flac_choice!r})")
    else:
        log("FAIL no window with Music Player for Open with")
        failures.append("Open with dialog did not show Music Player")

    # Default apps page
    try_default_apps_page()

    # Open the .flac through the registered command
    close_player()
    command = str(open_command)
    command_line = command.replace("%1", f'"{SONG}"')
    log(f"running registered command: {command_line}")
    subprocess.Popen(command_line, shell=True)
    time.sleep(7)
    check(player_running(), "registered command started the player")
    opened_window = None
    for window in windows_now():
        if "Music Player" in (window.window_text() or ""):
            opened_window = window
            break
    shot("registered-command-player.png")
    if opened_window is not None:
        entries = dump_ui(opened_window, "registered-command-player", 80)
        text = "\n".join(entry[0] for entry in entries)
        check("Trial Song" in text, "player lists the opened song (Trial Song)")
    else:
        log("no Music Player window after the registered command")

    # Setup while the player runs: the close-player question, then it goes on
    check(player_running(), "player running before setup over it")
    setup_running = subprocess.Popen([str(SETUP_EXE)])
    prompt = find_prompt_window(12)
    shot("setup-while-running-prompt.png")
    if prompt is not None:
        log(f"setup prompt window={prompt.window_text()!r}")
        dump_ui(prompt, "setup-running-prompt", 60)
        check(True, "setup while running showed the close-player question")
        close_player()
        click_text(prompt, "Retry", exact=True) or send_keys("{ENTER}")
        deadline = time.time() + 50
        while setup_running.poll() is None and time.time() < deadline:
            time.sleep(1)
            if find_window_with_text("Setup - Music Player", 0.1) is not None:
                press_enter()
        log(f"setup over running player exit={setup_running.poll()}")
        time.sleep(3)
        shot("setup-while-running-after.png")
        check(setup_running.poll() == 0, "setup went on after the player closed")
        check(INSTALLED_EXE.exists(), "setup while running left the program installed")
        check(dir_digest(SETTINGS_DIR) == settings_before, "setup while running kept settings")
    else:
        log("FAIL no setup close-player prompt while the player ran")
        failures.append("setup while running showed no close-player question")
        close_player()
        try:
            setup_running.wait(timeout=20)
        except Exception:
            pass

    # Newer over older and older over newer keep settings and chosen defaults
    update_output = RUNNER_TEMP / "update-setups"
    update_output.mkdir(exist_ok=True)
    newer = build_update_setup("0.1.22", "temporary-new-update", update_output)
    older = build_update_setup("0.1.20", "temporary-old-update", update_output)
    install_silently(newer)
    check(installed_version() == "0.1.22", f"newer setup shows version 0.1.22 (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "newer setup kept settings")
    check(dir_digest(CACHE_DIR) == cache_before, "newer setup kept cache")
    install_silently(older)
    check(installed_version() == "0.1.20", f"older setup over newer shows version 0.1.20 (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "older setup kept settings")
    check(dir_digest(CACHE_DIR) == cache_before, "older setup kept cache")
    install_silently(SETUP_EXE)
    check(installed_version() == VERSION, f"setup {VERSION} restored (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "restoring setup kept settings")

    # Removal while the player runs: the close-player question, then it goes on
    subprocess.Popen([str(INSTALLED_EXE), str(MUSIC_DIR), str(SONG)])
    time.sleep(5)
    check(player_running(), "player running before removal")
    uninstaller = INSTALL_DIR / "unins000.exe"
    subprocess.Popen([str(uninstaller)])
    removal_prompt = find_prompt_window(12)
    shot("removal-while-running-prompt.png")
    if removal_prompt is not None:
        log(f"removal prompt window={removal_prompt.window_text()!r}")
        dump_ui(removal_prompt, "removal-running-prompt", 60)
        check(True, "removal while running showed the close-player question")
        close_player()
        click_text(removal_prompt, "Retry", exact=True) or send_keys("{ENTER}")
    else:
        log("FAIL removal while running showed no close-player prompt")
        failures.append("removal while running showed no close-player question")
        close_player()
    time.sleep(3)

    confirm_window = find_window_with_text("currently running", 1)
    if confirm_window is None:
        confirm_window = find_window_with_text("remove", 8, case_insensitive=True)
    shot("removal-confirm.png")
    if confirm_window is not None:
        log(f"uninstall window={confirm_window.window_text()!r}")
        entries = dump_ui(confirm_window, "uninstall-confirm", 60)
        text = "\n".join(entry[0] for entry in entries)
        check("settings and cache" in text.lower(), "removal confirmation says settings and cache are kept")
        for button in ("Yes", "Uninstall", "Remove", "OK"):
            if click_text(confirm_window, button, exact=True):
                break
    else:
        log("FAIL no uninstall confirmation window")
        failures.append("removal showed no confirmation window")
    time.sleep(5)

    finish_window = find_window_with_text("removed", 10, case_insensitive=True)
    if finish_window is None:
        finish_window = find_window_with_text("kept", 5, case_insensitive=True)
    shot("removal-finished.png")
    if finish_window is not None:
        log(f"uninstall finish window={finish_window.window_text()!r}")
        entries = dump_ui(finish_window, "uninstall-finish", 60)
        text = "\n".join(entry[0] for entry in entries)
        check("settings and cache" in text.lower(), "removal last page says settings and cache were kept")
        for button in ("Finish", "OK", "Close"):
            if click_text(finish_window, button, exact=True):
                break
    else:
        log("FAIL no uninstall finish window")
        failures.append("removal showed no last page naming kept settings and cache")
    time.sleep(2)

    check(not INSTALL_DIR.exists(), "removal removed the program folder")
    check(not SHORTCUT.exists(), "removal removed the shortcut")
    check(not key_exists(winreg.HKEY_CURRENT_USER, PROGID_KEY), "removal removed the ProgID key")
    check(reg_value(winreg.HKEY_CURRENT_USER, FLAC_KEY, PROGID) is None, "removal removed the .flac OpenWithProgids value")
    check(
        reg_value(winreg.HKEY_CURRENT_USER, CAPABILITIES_KEY + r"\Capabilities", "ApplicationName") is None,
        "removal removed the Capabilities key",
    )
    check(
        reg_value(winreg.HKEY_CURRENT_USER, REGISTERED_APPLICATIONS_KEY, "Music Player") is None,
        "removal removed the RegisteredApplications value",
    )
    check(installed_version() is None, f"removal removed the uninstall entry (read {installed_version()!r})")
    check((SETTINGS_DIR / "session.json").exists(), "removal kept settings")
    check((CACHE_DIR / "test-cache").exists(), "removal kept cache")

    log(f"failures={json.dumps(failures, ensure_ascii=False)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
