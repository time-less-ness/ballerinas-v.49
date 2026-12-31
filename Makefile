# Ballerinas. `make` with no target shows this list.
#
#   make explore                             fly in space, near the core (the menu ` has more places)
#   make explore ARGS="--mode=land --world=3"        (all arguments: make explore ARGS=--help)
#   make game                                the flight through the galaxy (not written yet)
#
#   make shot ARGS="--mode=land"             a picture of that view to out/shot.png (SHOT=FILE)
#   make bench ARGS="--mode=land"           the time of one frame
#   make names ARGS="places --seed 7"        the command line program: names, lists, CPU pictures
#   make draw ITEM="ash gull"                a CPU picture to out/draw.png, no window
#   make film ITEM="heron"                   one wing beat, 8 frames, to out/film.png, no window
#
#   make build | test | check | selftest | all-checks | edit
#   make doctor                              looks for the programs that are necessary

GODOT ?= $(or $(shell command -v godot 2>/dev/null),/Applications/Godot.app/Contents/MacOS/Godot)
GODOT_LEAST := 4.7
ARGS ?=

EXT_LIST := godot/.godot/extension_list.cfg
# Fast to compile, and nearly as fast to run as `release`
PROFILE := fast
TOOL := target/release/ballerinas

.PHONY: help explore game shot bench names draw film build build-tools test check selftest all-checks edit doctor godot

help:
	@sed -n '/^#/!q; s/^# \{0,1\}//p' Makefile

# ---- programs

explore: build $(EXT_LIST)
	$(GODOT) --path godot -- $(ARGS)

game:
	@echo "The game is not written yet. It comes after the explorer: README section 17."; exit 1

# For shaders and screens. Godot cannot draw with no window: it is outside of the screen, and the focus comes back.
# For the form of a thing use draw or film: no window.
SHOT ?= out/shot.png
shot: build $(EXT_LIST)
	@mkdir -p $(dir $(SHOT))
	sh devtools/quiet_godot.sh $(GODOT) --path godot -- --shot=$(abspath $(SHOT)) $(ARGS)

# The time of one frame, for a view that stands still. A few seconds, outside of the screen: do not run many in a row.
bench: build $(EXT_LIST)
	@sh devtools/quiet_godot.sh $(GODOT) --path godot -- --bench $(ARGS) 2>&1 | grep -E '^bench|ERROR'

names: build-tools
	@$(TOOL) $(ARGS)

ITEM ?= ash gull
draw: build-tools
	@mkdir -p out
	$(TOOL) draw out/draw.png "$(ITEM)" $(ARGS)

# One beat of a movement, FRAMES pictures (5 to 10), no window
FRAMES ?= 8
film: build-tools
	@mkdir -p out
	$(TOOL) film out/film.png "$(ITEM)" --frames $(FRAMES)

edit: build $(EXT_LIST)
	$(GODOT) --path godot --editor

# ---- build

build: godot
	cargo build --profile $(PROFILE) -p ballerinas-explorer

build-tools:
	@cargo build --release -q -p ballerinas-tools

# First run: Godot must import the project once, or it does not load the Rust library.
# Godot can crash at exit after the import, so look at the file, not at the exit code.
$(EXT_LIST): godot/explorer.gdextension | build
	@echo "First run: Godot imports the project ..."
	@$(GODOT) --headless --path godot --import >/dev/null 2>&1 || true
	@grep -q explorer.gdextension $@ 2>/dev/null || { echo "The Godot import failed: $@ does not name explorer.gdextension"; exit 1; }
	@touch $@

godot:
	@command -v "$(GODOT)" >/dev/null || { echo "Godot is not here. Install it (macOS: brew install godot), or: make ... GODOT=/path/to/godot"; exit 1; }
	@v=$$("$(GODOT)" --version 2>/dev/null | head -1); \
	[ "$$(printf '%s\n%s\n' $(GODOT_LEAST) "$$v" | sort -V | head -1)" = $(GODOT_LEAST) ] || { echo "Godot $(GODOT_LEAST) or later is necessary; this is $$v"; exit 1; }

doctor: godot
	@command -v cargo >/dev/null || { echo "Rust is not here: https://rustup.rs"; exit 1; }
	@echo "Godot $$("$(GODOT)" --version | head -1), $$(cargo --version), $$(python3 --version)"

# ---- checks

test:
	cargo test --profile $(PROFILE)

clean:
	cargo clean

# The data, the names, the forms, the numbers in the documents
check: build-tools
	$(TOOL) check
	$(TOOL) forms | tail -5
	python3 -B devtools/data_tools.py check
	python3 -B devtools/check_docs.py

# Two robots use the explorer at the same time, with no window: one walks on lands and uses the menus, one flies in space.
# The time step is fixed, so nothing waits for the clock. Godot stops after SELFTEST_SECS, so a hang fails too.
SELFTEST_SECS ?= 180
selftest: build $(EXT_LIST)
	@mkdir -p out
	@for n in 1 2; do \
	perl -e 'alarm shift; exec @ARGV or die' $(SELFTEST_SECS) "$(GODOT)" --headless --fixed-fps 60 --path godot -- --self-test=$$n >out/selftest$$n.log 2>&1 & \
	done; wait; grep -h '^self-test' out/selftest1.log out/selftest2.log; \
	grep -q '^self-test: ok' out/selftest1.log && grep -q '^self-test: ok' out/selftest2.log && ! grep -hE 'ERROR|panicked' out/selftest1.log out/selftest2.log

all-checks: test check selftest
