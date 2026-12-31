#!/usr/bin/env python3
# A stand-in for `chromapm catalog-specifiers` used by the Git policy's tests.
# It speaks the same framed input and JSON lines as the built command,
# over the subset of manifests and workspace files the fixtures use.

import json
import os
import re
import sys

REMEDY = (
    "move the version into the `catalog:` section of pnpm-workspace.yaml and write `catalog:`, "
    "or write `workspace:*` for a package of this workspace"
)
SECTIONS = {
    "dependencies": "install",
    "devDependencies": "install",
    "optionalDependencies": "install",
    "peerDependencies": "peer",
}
UNSUPPORTED = {"package.json5", "package.yaml", "package.yml"}


class Obj:
    def __init__(self, pairs):
        self.pairs = pairs


def strip_comment(line):
    quote = None
    out = []
    i = 0
    while i < len(line):
        c = line[i]
        if quote is not None:
            out.append(c)
            if c == quote:
                if quote == "'" and i + 1 < len(line) and line[i + 1] == "'":
                    out.append(line[i + 1])
                    i += 1
                else:
                    quote = None
        elif c in ("'", '"'):
            quote = c
            out.append(c)
        elif c == "#" and (i == 0 or line[i - 1].isspace()):
            break
        else:
            out.append(c)
        i += 1
    return "".join(out).rstrip()


def split_key(text):
    quote = None
    depth = 0
    for i, c in enumerate(text):
        if quote is not None:
            if c == quote:
                quote = None
        elif c in ("'", '"'):
            quote = c
        elif c in "[{":
            depth += 1
        elif c in "]}":
            depth -= 1
        elif c == ":" and depth == 0:
            return text[:i].strip(), text[i + 1:].strip()
    return None, None


def scalar(text):
    text = text.strip()
    if text.startswith("'") and text.endswith("'") and len(text) >= 2:
        return text[1:-1].replace("''", "'")
    if text.startswith('"') and text.endswith('"') and len(text) >= 2:
        try:
            return json.loads(text)
        except Exception:
            return text[1:-1]
    if text in ("[]", "{}"):
        return [] if text == "[]" else {}
    if text in ("", "null", "~"):
        return None
    if text == "true":
        return True
    if text == "false":
        return False
    return text


def parse_block(lines, index, indent):
    if index >= len(lines):
        return None, index
    is_list = lines[index][1].startswith("- ")
    if is_list:
        items = []
        while index < len(lines) and lines[index][0] == indent and lines[index][1].startswith("- "):
            items.append(scalar(lines[index][1][2:]))
            index += 1
        return items, index
    mapping = {}
    while index < len(lines):
        line_indent, content = lines[index]
        if line_indent != indent:
            break
        key, rest = split_key(content)
        if key is None:
            raise ValueError("a line is not a key and a value")
        key = scalar(key)
        if not isinstance(key, str):
            raise ValueError("a key is not a package name")
        index += 1
        if rest == "":
            if index < len(lines) and lines[index][0] > indent:
                value, index = parse_block(lines, index, lines[index][0])
            else:
                value = None
        else:
            value = scalar(rest)
        mapping[key] = value
    return mapping, index


def parse_yaml(raw):
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as error:
        raise ValueError("is not valid UTF-8: " + str(error))
    lines = []
    for line_no, line in enumerate(text.splitlines(), 1):
        if "\t" in line[: len(line) - len(line.lstrip())]:
            raise ValueError("is not valid YAML: tab indentation")
        cleaned = strip_comment(line)
        if cleaned.strip() == "":
            continue
        indent = len(cleaned) - len(cleaned.lstrip(" "))
        content = cleaned.lstrip(" ")
        lines.append((indent, content))
    if not lines:
        return {}
    root_indent = lines[0][0]
    value, index = parse_block(lines, 0, root_indent)
    if index != len(lines):
        raise ValueError("is not valid YAML: indentation")
    if not isinstance(value, dict):
        raise ValueError("the document root is not a mapping")
    return value


def mapping_names(value, label):
    if value is None:
        return set()
    if not isinstance(value, dict):
        raise ValueError("`" + label + "` is not a mapping")
    return set(value.keys())


def override_target_name(key):
    trimmed = key.strip()
    separator = -1
    for i, c in enumerate(trimmed):
        if c == ">" and i > 0 and trimmed[i - 1] not in " |@":
            separator = i
            break
    target = trimmed[separator + 1:].strip() if separator >= 0 else trimmed
    for suffix in (":prod", ":optional", ":peer"):
        if target.endswith(suffix):
            target = target[: -len(suffix)]
            break
    start = 1 if target.startswith("@") else 0
    at = target.find("@", start)
    return target[:at].strip() if at >= 0 else target


class Workspace:
    def __init__(self, raw):
        self.default_entries = set()
        self.named_entries = {}
        self.override_names = set()
        self.patterns = []
        if raw is None:
            return
        root = parse_yaml(raw)
        self.default_entries = mapping_names(root.get("catalog"), "catalog")
        catalogs = root.get("catalogs")
        if catalogs is not None:
            if not isinstance(catalogs, dict):
                raise ValueError("`catalogs` is not a mapping")
            for name, block in catalogs.items():
                if not isinstance(name, str):
                    raise ValueError("`catalogs` holds a key that is not a catalog name")
                self.named_entries[name] = mapping_names(block, "catalogs." + name)
        overrides = root.get("overrides")
        if overrides is not None:
            if not isinstance(overrides, dict):
                raise ValueError("`overrides` is not a mapping")
            for key in overrides:
                self.override_names.add(override_target_name(key))
        packages = root.get("packages")
        if packages is not None:
            if not isinstance(packages, list):
                raise ValueError("`packages` is not a list of patterns")
            for pattern in packages:
                if not isinstance(pattern, str):
                    raise ValueError("`packages` holds a pattern that is not a string")
                exclude = pattern.startswith("!")
                body = pattern[1:] if exclude else pattern
                segments = [s for s in body.split("/") if s not in ("", ".")]
                self.patterns.append((exclude, self.glob_regex("/".join(segments))))

    def glob_regex(self, pattern):
        out = []
        i = 0
        while i < len(pattern):
            c = pattern[i]
            if c == "*":
                if i + 1 < len(pattern) and pattern[i + 1] == "*":
                    out.append(".*")
                    i += 2
                    continue
                out.append("[^/]*")
            elif c == "?":
                out.append("[^/]")
            else:
                out.append(re.escape(c))
            i += 1
        return re.compile("^" + "".join(out) + "$")

    def has_entry(self, catalog, package):
        if catalog == "default":
            return package in self.default_entries
        return package in self.named_entries.get(catalog, set())

    def is_member(self, path):
        if path == "package.json":
            return True
        if not path.endswith("/package.json"):
            return False
        directory = path[: -len("/package.json")]
        member = False
        for exclude, matcher in self.patterns:
            if matcher.match(directory):
                member = not exclude
        return member


def is_catalog_reference(specifier):
    if not specifier.startswith("catalog:"):
        return False
    name = specifier[len("catalog:"):]
    allowed = set("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._-")
    return all(c in allowed for c in name)


def is_allowed(kind, specifier):
    if is_catalog_reference(specifier):
        return True
    if kind == "install":
        return specifier == "workspace:*"
    return specifier == "*"


def bare(kind, path):
    return {
        "kind": kind,
        "path": path,
        "section": None,
        "name": None,
        "specifier": None,
        "detail": None,
        "catalog": None,
        "overridden": False,
    }


def check_specifier(path, section, kind, name, value, workspace, findings):
    if not isinstance(value, str):
        f = bare("non-string-specifier", path)
        f["section"] = section
        f["name"] = name
        findings.append(f)
        return
    specifier = value
    if not is_allowed(kind, specifier):
        f = bare("disallowed-specifier", path)
        f["section"] = section
        f["name"] = name
        f["specifier"] = specifier
        findings.append(f)
        return
    catalog = None
    if specifier == "catalog:":
        catalog = "default"
    elif specifier.startswith("catalog:"):
        catalog = specifier[len("catalog:"):]
    if workspace is None or catalog is None:
        return
    if not workspace.is_member(path) or workspace.has_entry(catalog, name):
        return
    f = bare("missing-catalog-entry", path)
    f["section"] = section
    f["name"] = name
    f["specifier"] = specifier
    f["catalog"] = catalog
    f["overridden"] = name in workspace.override_names
    findings.append(f)


def check_manifest_bytes(path, raw, workspace):
    if raw.startswith(b"\xef\xbb\xbf"):
        raw = raw[3:]
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        f = bare("invalid-manifest", path)
        f["detail"] = "not valid UTF-8"
        return [f]
    try:
        root = json.loads(
            text,
            object_pairs_hook=Obj,
            parse_constant=lambda value: (_ for _ in ()).throw(ValueError(value)),
        )
    except Exception as error:
        f = bare("invalid-manifest", path)
        f["detail"] = str(error)
        return [f]
    if not isinstance(root, Obj):
        f = bare("invalid-manifest", path)
        f["detail"] = "the root value is not an object"
        return [f]
    findings = []
    seen_sections = set()
    for section, value in root.pairs:
        if section not in SECTIONS:
            continue
        if section in seen_sections:
            f = bare("duplicate-key", path)
            f["section"] = section
            findings.append(f)
        else:
            seen_sections.add(section)
        kind = SECTIONS[section]
        if not isinstance(value, Obj):
            f = bare("malformed-section", path)
            f["section"] = section
            findings.append(f)
            continue
        seen_names = set()
        for name, entry in value.pairs:
            if name in seen_names:
                f = bare("duplicate-key", path)
                f["section"] = section
                f["name"] = name
                findings.append(f)
            else:
                seen_names.add(name)
            check_specifier(path, section, kind, name, entry, workspace, findings)
    return findings


def message(finding):
    path = finding["path"]
    kind = finding["kind"]
    section = finding["section"] or ""
    name = finding["name"] or ""
    specifier = finding["specifier"] or ""
    detail = finding["detail"] or ""
    catalog = finding["catalog"] or ""
    if kind == "unsupported-manifest-format":
        return path + ": this manifest format is not supported by the catalog specifier rule; use package.json"
    if kind == "invalid-manifest":
        return path + ": not a readable package.json object (" + detail + ")"
    if kind == "malformed-section":
        return path + ": `" + section + "` must be an object of dependency names to specifiers"
    if kind == "duplicate-key":
        if finding["name"] is None:
            return path + ": `" + section + "` appears more than once"
        return path + ": " + section + " lists `" + name + "` more than once"
    if kind == "non-string-specifier":
        return path + ": " + section + " `" + name + "` must be a string specifier; " + REMEDY
    if kind == "disallowed-specifier":
        return path + ": " + section + " `" + name + '` is "' + specifier + '"; ' + REMEDY
    catalog_section = "catalog:" if catalog == "default" else "catalogs." + catalog
    override_note = (
        "; an override named `" + name + "` in `overrides` is not a catalog entry"
        if finding["overridden"]
        else ""
    )
    return (
        path + ": " + section + " `" + name + '` is "' + specifier + '"; catalog \'' + catalog + "' of "
        "pnpm-workspace.yaml has no entry for `" + name + "`" + override_note + "; add `" + name
        + "` to the `" + catalog_section + "` block of pnpm-workspace.yaml or write `workspace:*` for a "
        "package of this workspace"
    )


def read_exact(stream, length, what):
    data = stream.read(length)
    if len(data) != length:
        raise ValueError("standard input ended inside the " + what)
    return data


def read_u64(stream, what):
    return int.from_bytes(read_exact(stream, 8, what + " length"), "big")


def main():
    try:
        with open(__file__ + ".started", "w") as marker:
            marker.write("started\n")
    except OSError:
        pass
    if len(sys.argv) < 4 or sys.argv[1] != "catalog-specifiers" or sys.argv[2] != "--folder":
        sys.stderr.write("error: invalid catalog-specifiers arguments\n")
        return 2
    folder_bytes = os.fsencode(sys.argv[3])
    manifest_args = [os.fsencode(arg) for arg in sys.argv[4:]]
    stream = sys.stdin.buffer
    try:
        presence = read_exact(stream, 1, "workspace presence byte")[0]
        if presence == 0:
            workspace_raw = None
        elif presence == 1:
            workspace_raw = read_exact(stream, read_u64(stream, "workspace"), "workspace")
        else:
            raise ValueError("the workspace presence byte is neither 0 nor 1")
        workspace = Workspace(workspace_raw)
        blobs = []
        for _ in manifest_args:
            blobs.append(read_exact(stream, read_u64(stream, "manifest"), "manifest"))
    except ValueError as error:
        sys.stderr.write("chromapm catalog-specifiers: " + str(error) + "\n")
        return 1
    lines = []
    for arg, blob in zip(manifest_args, blobs):
        if arg.startswith(folder_bytes + b"/") and len(arg) > len(folder_bytes) + 1:
            rel = arg[len(folder_bytes) + 1:]
        else:
            rel = arg
        path = rel.decode("utf-8", "replace")
        name = rel.rsplit(b"/", 1)[-1]
        if name == b"package.json":
            findings = check_manifest_bytes(path, blob, workspace)
        elif name.decode("utf-8", "replace") in UNSUPPORTED:
            findings = [bare("unsupported-manifest-format", path)]
        else:
            findings = []
        for finding in findings:
            finding["pathBytes"] = list(rel)
            finding["message"] = message(finding)
            lines.append(json.dumps(finding, ensure_ascii=False, separators=(",", ":")))
    if lines:
        sys.stdout.write("\n".join(lines) + "\n")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as error:
        sys.stderr.write("chromapm catalog-specifiers: " + str(error) + "\n")
        sys.exit(1)
