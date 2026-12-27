#!/bin/sh
# Runs Godot for a picture or a measurement, as quietly as possible:  quiet_godot.sh GODOT ARGS...
#
# Godot cannot draw with no window (--headless has no renderer). So the window is outside of the screen, and on
# macOS the focus goes back to the program that had it. If a form is enough, use `make draw` or `make film`: they
# need no window.
set -u
godot=$1; shift
front() { lsappinfo info -only pid "$(lsappinfo front)" | tr -dc 0-9; }
if ! command -v lsappinfo >/dev/null 2>&1; then
	exec "$godot" --position 20000,20000 "$@"
fi
before=$(lsappinfo info -only bundlepath "$(lsappinfo front)" | sed 's/^[^=]*=//; s/"//g')
"$godot" --position 20000,20000 "$@" &
child=$!
trap 'kill $child 2>/dev/null' INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do
	kill -0 $child 2>/dev/null || break
	if [ -n "$before" ] && [ "$(front)" = "$child" ]; then open "$before"; break; fi
	sleep 0.1
done
wait $child
