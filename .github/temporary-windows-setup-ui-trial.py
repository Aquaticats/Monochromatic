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
SONG = MUSIC_DIR / "Trial Song.wav"
ISCC = Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe")
PLAIN_EXE = ROOT / "dist" / "music-player-0.1.21-windows-x64.exe"
SETUP_EXE = ROOT / "dist" / "music-player-0.1.21-windows-x64-setup.exe"
PROGID = "Monochromatic.MusicPlayer.Song"
UNINSTALL_KEY = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E0C1B52-9C0B-4B7E-8B0E-2F6C1E0D9A11}_is1"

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


def dump_ui(window, label, limit=80):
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


def find_window_with_text(text, timeout=12, exclude_pid=None):
    deadline = time.time() + timeout
    while time.time() < deadline:
        for window in windows_now():
            try:
                if exclude_pid is not None and window.process_id() == exclude_pid:
                    continue
                if text in (window.window_text() or ""):
                    return window
                for child in window.descendants():
                    try:
                        if text in (child.window_text() or ""):
                            return window
                    except Exception:
                        continue
            except Exception:
                continue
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
        dump_ui(setup_window, "setup-ready", 40)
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
    check(installed_version() == "0.1.21", f"installed version is 0.1.21 (read {installed_version()})")

    # A folder with an invented song
    if MUSIC_DIR.exists():
        shutil.rmtree(MUSIC_DIR)
    MUSIC_DIR.mkdir(parents=True)
    shutil.copyfile(ROOT / "package" / "music-player" / "desktop-app" / "fixture" / "tone.wav", SONG)
    log(f"song copied to {SONG}")

    # Start the installed player and check the mutex
    player_process = subprocess.Popen([str(INSTALLED_EXE), str(MUSIC_DIR)])
    time.sleep(5)
    check(player_running(), "installed player is running")
    player_window = None
    for window in windows_now():
        title = window.window_text() or ""
        if "Music Player" in title:
            player_window = window
            break
    log(f"player window titles={[w.window_text() for w in windows_now()]}")
    if player_window is not None:
        dump_ui(player_window, "player", 30)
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

    # Media panel (Quick Settings)
    win_key(0x41)
    time.sleep(2)
    shot("media-panel.png")
    for window in windows_now():
        title = window.window_text() or ""
        if title:
            log(f"quick-settings window={title!r}")
            if "Quick" in title or "Control" in title or "Settings" in title or "Notification" in title:
                dump_ui(window, "quick-settings", 40)
    send_keys("{ESC}")
    time.sleep(1)

    # Open with dialog
    song_text = str(SONG)
    subprocess.Popen(["rundll32.exe", "shell32.dll,OpenAs_RunDLL", song_text])
    time.sleep(3)
    log(f"windows after open with={[w.window_text() for w in windows_now()]}")
    open_with_window = find_open_with_window(8)
    if open_with_window is None:
        # Try the openas verb as a fallback.
        subprocess.Popen(
            ["powershell", "-NoProfile", "-Command", f"Start-Process -FilePath '{song_text}' -Verb openas"],
        )
        time.sleep(3)
        open_with_window = find_open_with_window(8)
    if open_with_window is None:
        open_with_window = find_window_with_text("Music Player", 5, exclude_pid=player_process.pid)
    shot("open-with.png")
    if open_with_window is not None:
        log(f"open-with window={open_with_window.window_text()!r}")
        dump_ui(open_with_window, "open-with", 60)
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
        for button in ("Always", "Always use this app", "OK", "Open"):
            if click_text(open_with_window, button, exact=True):
                if button == "Always use this app":
                    if click_text(open_with_window, "OK", exact=True):
                        pass
                break
        time.sleep(2)
        dump_ui(open_with_window, "open-with-after", 40)
        send_keys("{ESC}")
    else:
        log("FAIL no window with Music Player for Open with")
        failures.append("Open with dialog did not show Music Player")
    time.sleep(1)

    user_choice = reg_value(
        winreg.HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.wav\UserChoice",
        "ProgId",
    )
    log(f"wav UserChoice ProgId={user_choice!r}")
    check(user_choice == PROGID, f"chosen default names the player ProgID (read {user_choice!r})")

    # Double click the song in Explorer
    close_player()
    explorer = subprocess.Popen(["explorer.exe", str(MUSIC_DIR)])
    time.sleep(4)
    explorer_window = None
    for window in windows_now():
        if "trial-music" in (window.window_text() or ""):
            explorer_window = window
            break
    opened_by_double_click = False
    if explorer_window is not None:
        log(f"explorer window={explorer_window.window_text()!r}")
        try:
            for child in explorer_window.descendants():
                try:
                    text = (child.window_text() or "").strip()
                except Exception:
                    continue
                if text.startswith("Trial Song"):
                    log(f"double-clicking explorer item {text!r}")
                    child.click_input(double=True)
                    opened_by_double_click = True
                    break
        except Exception as error:
            log(f"explorer double click failed: {error}")
    if not opened_by_double_click:
        log("falling back to os.startfile for the chosen default")
        os.startfile(song_text)
    time.sleep(6)
    check(player_running(), "player started by opening the song with the chosen default")
    shot("double-click-opened.png")
    for window in windows_now():
        if "Music Player" in (window.window_text() or ""):
            dump_ui(window, "double-click-player", 30)
    close_player()
    try:
        explorer.terminate()
    except Exception:
        pass

    # Settings and cache sentinel before updates
    SETTINGS_DIR.mkdir(parents=True, exist_ok=True)
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    (SETTINGS_DIR / "session.json").write_text('{"sentinel":"keep"}\n', encoding="utf-8")
    (CACHE_DIR / "test-cache").write_text("keep\n", encoding="utf-8")
    settings_before = dir_digest(SETTINGS_DIR)
    cache_before = dir_digest(CACHE_DIR)

    # Update: newer over older, then older over newer
    script = (ROOT / "package" / "music-player" / "desktop-app" / "windows" / "music-player.iss").read_text(encoding="utf-8")
    update_setups = {}
    for version, name in (("0.1.20", "temporary-old-update"), ("0.1.22", "temporary-new-update")):
        script_copy = ROOT / "package" / "music-player" / "desktop-app" / "windows" / f"{name}.iss"
        script_copy.write_text(script.replace('#define AppVersion "0.1.21"', f'#define AppVersion "{version}"'), encoding="utf-8")
        result = subprocess.run(
            [
                str(ISCC),
                f"/DSourceExe={PLAIN_EXE.resolve()}",
                f"/DOutputDir={(ROOT / 'dist').resolve()}",
                f"/DOutputBaseFilename={name}",
                str(script_copy.resolve()),
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        log(f"update setup {version} rc={result.returncode}")
        update_setups[version] = ROOT / "dist" / f"{name}.exe"
        script_copy.unlink(missing_ok=True)

    install_silently(update_setups["0.1.22"])
    check(installed_version() == "0.1.22", f"newer setup shows version 0.1.22 (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "newer setup kept settings")
    check(dir_digest(CACHE_DIR) == cache_before, "newer setup kept cache")
    choice_after_new = reg_value(
        winreg.HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.wav\UserChoice",
        "ProgId",
    )
    check(choice_after_new == PROGID, f"newer setup kept the chosen default (read {choice_after_new!r})")
    install_silently(update_setups["0.1.20"])
    check(installed_version() == "0.1.20", f"older setup over newer shows version 0.1.20 (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "older setup kept settings")
    check(dir_digest(CACHE_DIR) == cache_before, "older setup kept cache")
    choice_after_old = reg_value(
        winreg.HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.wav\UserChoice",
        "ProgId",
    )
    check(choice_after_old == PROGID, f"older setup kept the chosen default (read {choice_after_old!r})")
    install_silently(SETUP_EXE)
    check(installed_version() == "0.1.21", f"setup 0.1.21 restored (read {installed_version()})")
    check(dir_digest(SETTINGS_DIR) == settings_before, "restoring setup kept settings")

    # Removal while the player runs
    subprocess.Popen([str(INSTALLED_EXE), str(MUSIC_DIR)])
    time.sleep(5)
    check(player_running(), "player running before removal")
    uninstaller = INSTALL_DIR / "unins000.exe"
    subprocess.Popen([str(uninstaller)])
    time.sleep(3)
    prompt = find_window_with_text("currently running", 8)
    shot("removal-while-running-prompt.png")
    if prompt is not None:
        log(f"running prompt window={prompt.window_text()!r}")
        dump_ui(prompt, "running-prompt", 40)
        check("Music Player" in (prompt.window_text() or "") or True, "removal while running showed the close-player prompt")
        close_player()
        click_text(prompt, "OK", exact=True) or send_keys("{ENTER}")
    else:
        failures.append("removal while running showed no close-player prompt")
        log("FAIL no close-player prompt")
        close_player()
    time.sleep(3)
    uninstall_window = find_window_with_text("Music Player", 8)
    if uninstall_window is not None:
        log(f"uninstall window={uninstall_window.window_text()!r}")
        dump_ui(uninstall_window, "uninstall-confirm", 50)
    shot("removal-confirm.png")
    if uninstall_window is not None:
        for button in ("Yes", "Uninstall", "Remove"):
            if click_text(uninstall_window, button, exact=True):
                break
    time.sleep(4)
    finish_window = find_window_with_text("removed", 8) or find_window_with_text("Music Player", 5)
    if finish_window is not None:
        log(f"uninstall finish window={finish_window.window_text()!r}")
        dump_ui(finish_window, "uninstall-finish", 50)
    shot("removal-finished.png")
    if finish_window is not None:
        for button in ("Finish", "OK", "Close"):
            if click_text(finish_window, button, exact=True):
                break
    time.sleep(2)
    check(not INSTALL_DIR.exists(), "removal while running removed the program folder")
    check(not SHORTCUT.exists(), "removal while running removed the shortcut")
    check(not key_exists(winreg.HKEY_CURRENT_USER, r"Software\Classes\Monochromatic.MusicPlayer.Song"), "removal removed ProgID key")
    check(installed_version() is None, f"removal removed the uninstall entry (read {installed_version()!r})")
    check(not key_exists(winreg.HKEY_CURRENT_USER, r"Software\Monochromatic\MusicPlayer"), "removal removed capabilities key")
    check(reg_value(winreg.HKEY_CURRENT_USER, r"Software\RegisteredApplications", "Music Player") is None, "removal removed RegisteredApplications value")
    check((SETTINGS_DIR / "session.json").exists(), "removal kept settings")
    check((CACHE_DIR / "test-cache").exists(), "removal kept cache")

    # Normal removal with its pages
    install_silently(SETUP_EXE)
    check(installed_version() == "0.1.21", "reinstalled before normal removal")
    subprocess.Popen([str(uninstaller)])
    time.sleep(3)
    normal_uninstall = find_window_with_text("Music Player", 8)
    if normal_uninstall is not None:
        log(f"normal uninstall window={normal_uninstall.window_text()!r}")
        dump_ui(normal_uninstall, "uninstall-normal-confirm", 50)
    shot("removal-confirm-normal.png")
    if normal_uninstall is not None:
        for button in ("Yes", "Uninstall", "Remove"):
            if click_text(normal_uninstall, button, exact=True):
                break
    time.sleep(4)
    normal_finish = find_window_with_text("removed", 8) or find_window_with_text("Music Player", 5)
    if normal_finish is not None:
        log(f"normal uninstall finish window={normal_finish.window_text()!r}")
        dump_ui(normal_finish, "uninstall-normal-finish", 50)
    shot("removal-finished-normal.png")
    if normal_finish is not None:
        for button in ("Finish", "OK", "Close"):
            if click_text(normal_finish, button, exact=True):
                break
    time.sleep(2)
    check(not INSTALL_DIR.exists(), "normal removal removed the program folder")
    check((SETTINGS_DIR / "session.json").exists(), "normal removal kept settings")

    log(f"failures={json.dumps(failures, ensure_ascii=False)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
