#!/usr/bin/env python3
import base64
import json
import os
import sys
import time
import urllib.request

PORT = os.environ.get("SLINT_MCP_PORT", "9316")
URL = f"http://127.0.0.1:{PORT}/mcp"
LOG = os.environ.get("PLAYER_LOG", "")
next_id = [1]


def call_raw(method, params=None):
    body = {"jsonrpc": "2.0", "id": next_id[0], "method": method, "params": params or {}}
    next_id[0] += 1
    req = urllib.request.Request(URL, data=json.dumps(body).encode(), headers={
        "Content-Type": "application/json",
        "Accept": "application/json, text/event-stream",
    })
    with urllib.request.urlopen(req, timeout=30) as response:
        raw = response.read().decode()
    return json.loads(raw) if raw.strip() else None


def tool(name, args):
    answer = call_raw("tools/call", {"name": name, "arguments": args})
    result = answer["result"]
    if result.get("isError"):
        raise RuntimeError(result["content"][0]["text"])
    return result["content"]


def json_text(content):
    return json.loads(content[0]["text"])


def list_windows():
    try:
        content = tool("list_windows", {})
        return json_text(content).get("windowHandles") or []
    except Exception:
        return []


def window_handle():
    while True:
        handles = list_windows()
        if handles:
            return handles[0]
        time.sleep(0.2)


def visible_props(handle):
    try:
        return json_text(tool("get_element_properties", {"elementHandle": handle}))
    except Exception:
        return None


def play_elements():
    window = window_handle()
    handles = []
    try:
        parsed = json_text(tool("find_elements_by_id", {
            "windowHandle": window, "elementsId": "TransportDeck::play-touch"}))
        handles.extend(parsed.get("elementHandles") or [])
    except Exception:
        pass
    try:
        root = json_text(tool("get_window_properties", {"windowHandle": window}))["rootElementHandle"]
        parsed = json_text(tool("query_element_descendants", {
            "elementHandle": root,
            "queryStack": [{"matchDescendants": True}, {"matchElementAccessibleRole": "Button"}],
            "findAll": True,
        }))
        handles.extend(parsed.get("elementHandles") or [])
    except Exception:
        pass
    chosen = []
    seen = set()
    for handle in handles:
        key = json.dumps(handle, sort_keys=True)
        if key in seen:
            continue
        seen.add(key)
        props = visible_props(handle)
        if (props and props.get("accessibleLabel") in ("Play", "Pause")
                and props.get("accessibleEnabled", True) and props.get("computedOpacity", 1) > 0):
            size = props.get("size") or {}
            if size.get("width", 0) > 0 and size.get("height", 0) > 0:
                chosen.append(handle)
    return chosen


def play_element():
    deadline = time.time() + 30
    while time.time() < deadline:
        found = play_elements()
        if found:
            return found[0]
        time.sleep(0.2)
    raise RuntimeError("no play button found")


def state():
    props = visible_props(play_element())
    return {key: props.get(key) for key in (
        "accessibleLabel", "accessibleDescription", "accessibleEnabled", "accessibleRole", "size")}


def position():
    last = None
    with open(LOG, encoding="utf-8", errors="replace") as file:
        for line in file:
            if "ui_state " in line:
                try:
                    last = json.loads(line.split("ui_state ", 1)[1])
                except Exception:
                    pass
    if last is None:
        return {"playing": None, "position": None}
    return {"playing": last.get("playing"), "position": last.get("position")}


def main():
    command = sys.argv[1]
    if command == "wait-ready":
        deadline = time.time() + float(sys.argv[2])
        while time.time() < deadline:
            try:
                play_element()
                print(json.dumps(state()))
                return
            except Exception:
                time.sleep(0.2)
        raise SystemExit("MCP did not become ready")
    if command == "state":
        print(json.dumps(state()))
        return
    if command == "click":
        handle = play_element()
        before = state()
        tool("click_element", {"elementHandle": handle})
        time.sleep(0.2)
        print(json.dumps({"before": before, "after": state()}))
        return
    if command == "wait-state":
        wanted = sys.argv[2]
        timeout = float(sys.argv[3])
        deadline = time.time() + timeout
        while time.time() < deadline:
            current = state()
            if current["accessibleLabel"] == wanted:
                print(json.dumps(current))
                return
            time.sleep(0.1)
        raise SystemExit(f"state did not become {wanted}: {state()}")
    if command == "wait-advancing":
        start = time.time()
        first = position()
        while time.time() < start + float(sys.argv[2]):
            time.sleep(0.5)
            current = position()
            if first.get("position") is not None and current.get("position") is not None and current["position"] > first["position"] + 0.25:
                print(json.dumps({"from": first, "to": current, "waited": time.time() - start}))
                return
        raise SystemExit(f"position did not advance: {first} -> {position()}")
    if command == "position":
        print(json.dumps(position()))
        return
    if command == "shot":
        window = window_handle()
        content = tool("take_screenshot", {"windowHandle": window})
        image = next(block for block in content if block.get("type") == "image")
        with open(sys.argv[2], "wb") as output:
            output.write(base64.b64decode(image["data"]))
        print(json.dumps({"bytes": os.path.getsize(sys.argv[2])}))
        return
    raise SystemExit("unknown command " + command)


if __name__ == "__main__":
    main()
