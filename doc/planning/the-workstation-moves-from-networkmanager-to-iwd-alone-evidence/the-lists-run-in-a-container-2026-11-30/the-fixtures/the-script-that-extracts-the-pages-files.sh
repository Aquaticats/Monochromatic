#!/bin/sh
# Extract every fenced block of the design page whose first comment names an absolute path, and write it
# under a folder by that path's own name, so the files the containers ran can be checked against the page
# they came from, byte for byte.
#
#   sh the-script-that-extracts-the-pages-files.sh <the page> <a folder to write into>
#
# A block is named by its first line that begins with `#` and a path, which is how "Every file, with its
# whole content" and the lists are written.  The script prints each name it wrote.
set -eu

page=$1
into=$2

install -d -m 0755 "$into"

awk -v into="$into" '
	function name_of(path,   parts, n) {
		n = split(path, parts, "/")
		return parts[n]
	}
	/^```/ {
		if (inside) {
			inside = 0
			if (path != "") {
				name = name_of(path)
				printf "%s", buffer > (into "/" name)
				printf "%s\n", name
			}
			buffer = ""
			path = ""
			next
		}
		inside = 1
		buffer = ""
		path = ""
		next
	}
	inside {
		buffer = buffer $0 "\n"
		if (path == "" && $0 ~ /^#[ \t]*\/[^ \t,;]+/) {
			match($0, /^#[ \t]*\/[^ \t,;]+/)
			path = substr($0, RSTART, RLENGTH)
			sub(/^#[ \t]*/, "", path)
		}
	}
' "$page"
