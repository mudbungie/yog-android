.PHONY: all build release test conformance coverage lint fmt fmt-check check ci clean rules-audit cross-clippy line-cap leak-scan protocol-gate deny advisories mend-advisories alarm-selftest install-hooks apk apk-release deploy-phone screens screens-avd invoke parity natives

all: check

# The suite signs ML-DSA certificates, which needs OpenSSL 3.5. The builder
# image keeps one off PATH beside its distribution's 3.0; take it where it
# exists, and leave every other box's PATH alone.
ifneq ($(wildcard /opt/openssl-3.5/bin/openssl),)
export PATH := /opt/openssl-3.5/bin:$(PATH)
endif

build:
	cargo build

release:
	cargo build --release

# The APK, two stages: cargo-ndk cross-builds the cdylib into the Gradle
# module's jniLibs, then Gradle assembles the debug APK (debug-keystore
# signing; a release channel gets its own checklist ball before the first
# APK leaves this box — AGENTS.md).
#
# RELEASE PROFILE IS LOAD-BEARING, not an optimization: android-activity
# 0.6.1 aborts under debug-assertions on GameTextInput's pre-IME null buffer
# — instant close-on-launch on frame one (bl-014e; the one-line upstream
# null guard is tracked under bl-2958).
#
# Requires: the Android NDK + cargo-ndk (`cargo install cargo-ndk`), the
# Android targets rust-toolchain.toml pins, and a gradle 8.7+ on JDK 17.
# There is deliberately no gradle wrapper: the wrapper is a committed jar, and
# the leak gate refuses any binary it cannot read (BINARY_ALLOWED matches
# nothing) — which is correct, so the pin lives in this comment and the README
# instead of a jar.
#
# WHICH gradle is `scripts/gradle.sh`'s question and not this file's (bl-2a31):
# `GRADLE=/path/to/gradle` outright, else PATH, else the newest bin
# distribution under the gradle wrapper's own dists cache. This target used to
# default `GRADLE ?= gradle` and die with `gradle: not found` — after the long
# cargo-ndk half had run — on the very box `make deploy-phone` built on,
# because that script carried the complete rule and this target carried a
# different one. `GRADLE=` still wins, spelled the same way at both doors.

# The device matrix, and therefore the ABI list. Two members: an arm64 phone
# and the x86_64 emulator the enrollment stories are driven through (an ARM
# image under full emulation is too slow to loop on, and the host has KVM).
# ONE APK carries both libraries rather than a second emulator-only target:
# Gradle packs `jniLibs/<abi>/` and the INSTALLER picks, so "which artifact is
# on this device?" is never a question a test verdict makes you ask, and an
# arm64 phone never loads the x86_64 copy.
# A variable for `GRADLE`'s reason exactly — a box that only ever flashes the
# phone skips the cross-build with `make apk ABIS=arm64-v8a` instead of
# editing this file. Both is the default, so the honest path is the one you
# get by typing nothing.
ABIS ?= arm64-v8a x86_64

# **The packaged executables' pins** (bl-f22a, DESIGN §16.1's net rung). curl
# and busybox ride in the APK as `libcurl_bin.so` and `libbusybox_bin.so`,
# because `nativeLibraryDir` is the one directory an Android app may execute
# from and Gradle carries a file there only if it is named `lib*.so`. The
# shell tool puts them on a command line's PATH as `curl` and `busybox`;
# Android's own toybox carries neither, which is the whole reason.
#
# **Version AND sha256, and this is their one home.** `scripts/natives.sh`
# takes every pin from here, so a bump is one edit in one file, and a tarball
# that does not hash to its pin stops the build rather than being built. The
# recipe is in that script; the licences and sizes are in `NOTICE`.
BUSYBOX_VERSION := 1.36.1
BUSYBOX_SHA256  := b8cc24c9574d809e7279c3be349795c5d5ceb6fdf19ca709f80cde50e47de314
CURL_VERSION    := 8.11.1
CURL_SHA256     := c7ca7db48b0909743eaef34250da02c19bc61d4f1dcedd6603f109409536ab56
# OpenSSL is on the 3.5 LTS line and may not go below it (bl-12b7): 3.5 is the
# first release with ML-KEM, and it offers the hybrid X25519MLKEM768 key share
# by default, so the packaged curl prefers a post-quantum key exchange with no
# flag of its own. 3.4 and earlier have no post-quantum group at all.
OPENSSL_VERSION := 3.5.10
OPENSSL_SHA256  := 809c73022dfbda5dc7c6c6908cb838d59cbbace61c02f4e6b5cbf0b3c456ca03

# The executables alone, for the loop where only they matter. `apk` runs this
# first, so this target is the named hand-run and not a second recipe. It is
# cached under `target/natives`: the first run on a box builds OpenSSL, curl
# and busybox for every ABI in the list and takes minutes, and every run after
# it does nothing — until a pin above moves, which builds afresh. It needs the NDK (as `apk` does) and, on that first run,
# the network.
natives:
	@BUSYBOX_VERSION='$(BUSYBOX_VERSION)' BUSYBOX_SHA256='$(BUSYBOX_SHA256)' \
	 CURL_VERSION='$(CURL_VERSION)' CURL_SHA256='$(CURL_SHA256)' \
	 OPENSSL_VERSION='$(OPENSSL_VERSION)' OPENSSL_SHA256='$(OPENSSL_SHA256)' \
	 ABIS='$(ABIS)' scripts/natives.sh

APK_OUT := android/app/build/outputs/apk/debug/app-debug.apk
APK_UNSIGNED := android/app/build/outputs/apk/release/app-release-unsigned.apk
APK_SIGNED := android/app/build/outputs/apk/release/app-release-signed.apk

# The two stages both variants share, written once. `$(1)` is the Gradle
# variant word — a canned recipe rather than a second copy of the cross-build,
# because the ABI list, the jniLibs destination and the release profile are
# facts about THIS app and not about which key signs it.
define assemble
$(MAKE) natives
cargo ndk $(foreach abi,$(ABIS),-t $(abi)) -o android/app/src/main/jniLibs build --release
gradle=$$(GRADLE='$(GRADLE)' scripts/gradle.sh) && cd android && "$$gradle" assemble$(1)
endef

# `DIST`, when set, is where a remote run's outputs come home from
# (`bl-remote-run apk`): the APK is copied there so a box that does not build
# can still install and walk the tree it sent.
apk:
	$(call assemble,Debug)
	@python3 scripts/apk-bridges.py --self-test
	@python3 scripts/apk-bridges.py $(APK_OUT)
	@if [ -n "$(DIST)" ]; then mkdir -p "$(DIST)" && cp $(APK_OUT) "$(DIST)/"; fi
	@echo "apk: $(APK_OUT)"

# **The release-signed APK** (bl-7a68, DESIGN §20) — the artifact the channel
# publishes, and the one a phone that has ever taken an update must keep
# taking. It is `apk` with two differences and no third: Gradle assembles the
# `release` variant (unsigned, on purpose — see `android/app/build.gradle`),
# and `scripts/sign-apk.sh` attaches this app's permanent signature with
# APK Signature Scheme v3 and then verifies what it attached.
#
# **The dex pins run on the signed artifact, not on the debug one.** They are
# the gate that says every JNI name this crate resolves is carried by the dex
# in the APK, and the APK that ships is this one — running them on a different
# build would be asserting about an artifact nobody installs.
#
# It needs the key. A box without it has no business building this target, and
# the script says so and stops rather than falling back to a debug signature
# that a phone would refuse as an update.
apk-release:
	$(call assemble,Release)
	@scripts/sign-apk.sh $(APK_UNSIGNED) $(APK_SIGNED)
	@python3 scripts/apk-bridges.py --self-test
	@python3 scripts/apk-bridges.py $(APK_SIGNED)
	@echo "apk-release: $(APK_SIGNED)"

# Push this tree's APK to a phone over wireless debugging (bl-128f):
#
#   make deploy-phone ADDR=<ip:port>
#
# ADDR is an argument and is committed nowhere — the wireless-debug port
# rotates on every re-pair and reboot, so the address is per-run operator input
# by nature. That also states the honest limit: this is push-on-demand, not
# unattended CD; no scheduler can supply an address a human has to read off the
# phone. `scripts/deploy-phone.sh` carries the rest of the reasoning — the
# ANDROID_HOME default and export, the two places a gradle is found, and why
# the exit code rather than a print is what says the install happened. The
# script builds through `apk` above rather than restating it, and installs;
# it launches nothing (`screens` is the harness's own door).
deploy-phone:
	@MAKE='$(MAKE)' GRADLE='$(GRADLE)' scripts/deploy-phone.sh $(ADDR)

# The render-and-see loop (bl-243b, DESIGN §15): boot a headless emulator,
# install the APK, walk the named screens, capture a PNG and an accessibility
# dump of each, and judge the walk against what the app says it painted. Not
# part of `check` and never will be: it needs an emulator, an SDK and a built
# APK, none of which a lint gate may depend on.
#
# It builds nothing — pass an APK that exists (`make apk ABIS=x86_64` is the
# emulator's one), because a target that silently rebuilt would hide which
# tree the pictures are of. Outputs land in target/screens/ where an agent can
# read them; `--keep` leaves the emulator up for a hand-driven look.
screens:
	scripts/screens.sh $(SCREENS_ARGS)

# The invocation loop (bl-05b6, DESIGN §15.8): a server, a foot leaf, a
# device, and four captures read back over the wire. Beside `screens` rather
# than inside it — it needs a yog binary and dials a listener, where the walk
# needs neither and looks at screens this one never opens. Not part of `check`
# for `screens`' reason, doubled: an emulator AND a server.
#
#   make invoke                     # a yog on PATH
#   make invoke YOG=/path/to/yog    # or one named outright
#
# It builds no APK, for the reason `screens` does not: a target that quietly
# rebuilt would hide which tree the invocations were answered by.
invoke:
	scripts/invoke.sh $(INVOKE_ARGS)

# The one-time half of the loop: the AVD `screens` boots. Separate from
# `screens` because creating a virtual device is a change to the BOX, not a
# step of a run — and because the system-image install behind it may want an
# SDK licence accepted, which is an operator's act and not a script's.
# x86_64 with KVM: an ARM image under full emulation is too slow to loop on
# (the same reasoning the `apk` target's ABI list carries).
SCREENS_AVD ?= yog-screens
SCREENS_IMAGE ?= system-images;android-35;google_apis;x86_64
screens-avd:
	"$${ANDROID_HOME:-$$HOME/Android/Sdk}/cmdline-tools/latest/bin/sdkmanager" --install "$(SCREENS_IMAGE)"
	printf 'no\n' | "$${ANDROID_HOME:-$$HOME/Android/Sdk}/cmdline-tools/latest/bin/avdmanager" \
	  create avd -n "$(SCREENS_AVD)" -k "$(SCREENS_IMAGE)" -d pixel_6
	@echo "screens-avd: $(SCREENS_AVD) ready; run make screens"

# The interface-parity assertion alone, over a walk's output (DESIGN §15.5,
# yog docs/PARITY.md §5). `make screens` runs it as its last beat, which is
# where it belongs — the inventory is that walk's dumps. This target is the
# hand-run for the loop where only the verdict matters: after editing
# `parity.toml`, or after a re-vendor moved the roster under a walk that has
# already happened. It judges whatever dumps are there and does not boot
# anything, so a stale `target/screens` answers a stale question — re-walk
# when the APK moved.
PARITY_DUMPS ?= target/screens
parity:
	PARITY_DUMPS=$(PARITY_DUMPS) cargo test --test parity -- --ignored --nocapture

test:
	cargo test

# The wire conformance corpus, replayed (REMOTE §3). Part of `test` and so of
# `check` — this target is the named hand-run, for the loop where the corpus
# has just been re-vendored from a yog checkout and only its verdict matters.
conformance:
	cargo test --test conformance

TARPAULIN_PIN := 0.35.2

# The engine is NOT a flag here: 0.35.2 ignores `--engine` whenever
# tarpaulin.toml exists, so it is set there (bl-b55d). See tarpaulin.toml.
coverage:
	@have=$$(cargo tarpaulin --version 2>/dev/null | awk '{print $$NF}'); \
	if [ "$$have" != "$(TARPAULIN_PIN)" ]; then \
	  echo "tarpaulin $(TARPAULIN_PIN) required (have: $${have:-none}); see tarpaulin.toml" >&2; \
	  echo "  cargo install cargo-tarpaulin --version $(TARPAULIN_PIN) --locked" >&2; \
	  exit 1; \
	fi
	cargo tarpaulin --fail-under 100 --skip-clean --out Stdout

# The complete static gate: the 300-line cap + the disclosure scan + clippy
# (reads Cargo.toml [lints]) + the ast-grep rules audit + the cargo-deny
# supply-chain audit. All are pinned so the gate is reproducible — ast-grep
# 0.44.1 (sgconfig.yml), cargo-deny 0.20.2 (deny.toml), toolchain 1.95.0
# (rust-toolchain.toml). CI runs this exact target via `make ci`; there is no
# CI-only lint step to drift from. `line-cap` goes first: it is milliseconds,
# so a structural violation fails before the minute-scale tools start.
lint:
	$(MAKE) line-cap
	$(MAKE) alarm-selftest
	$(MAKE) protocol-gate
	$(MAKE) leak-scan
	cargo clippy --all-targets -- -D warnings
	$(MAKE) cross-clippy
	$(MAKE) rules-audit
	$(MAKE) deny

# **The android-only half of the crate, linted where a landing can still be
# stopped** (bl-5a74). Everything under `src/shell` is
# `#[cfg(target_os = "android")]`, so the host `clippy` above compiles none of
# it and every lint it would deny is invisible to `make check`. The only run
# that DOES lint it is `.github/workflows/apk.yml`, and `ci.yml` has no `push`
# arm by design (bl-7a68) — so that verdict arrives on the release run, after
# `bl close` has squashed the tree onto `main`. Twice an android-only pedantic
# denial has therefore been found by the release it broke (bl-3d34, then
# bl-5a74, each holding the §20 channel until someone read a workflow log):
# the gate that decides a landing could not see the code it was landing.
#
# **This target is the one definition of that command** — `apk.yml` calls it
# rather than restating it, so the ABI and the flags cannot drift between the
# box and the runner. `--lib` is deliberately not passed and `--all-targets`
# deliberately is not either: the default target set is what the workflow has
# always linted, and widening it does not compile (the `tools/*/tests` modules
# import host-only items behind `cfg(not(target_os = "android"))`, bl-3d34).
# It is a check, not a build; against a warm target dir it is seconds.
#
# **A box without cargo-ndk says so and passes.** CI's linux leg installs no
# cargo-ndk and no pinned NDK, and neither does a checkout that only ever runs
# the host gate — failing there would gate the wrong boxes. Nothing is lost by
# the skip: `apk.yml` runs this same target on a runner that has both, and on
# that runner a missing cargo-ndk reds the APK build two steps later anyway,
# so no path can reach a green apk job without this lint having run.
CROSS_ABI ?= arm64-v8a
cross-clippy:
	@if ! command -v cargo-ndk >/dev/null 2>&1; then \
	  echo "cross-clippy: skipped — no cargo-ndk on this box, so the"; \
	  echo "  target_os=\"android\" half cannot be linted here; the apk"; \
	  echo "  workflow lints it on every push."; \
	  exit 0; \
	fi; \
	echo "cross-clippy: cargo ndk -t $(CROSS_ABI) clippy -- -D warnings"; \
	cargo ndk -t $(CROSS_ABI) clippy -- -D warnings

# The release-ordering gate's logic, proved both ways (bl-5b19; yog bl-bca2 is
# the other direction). yog mints the wire protocol version and this app
# VENDORS a copy of the constant, so the skew is two-directional: yog must not
# publish a bump ahead of its consumers, and this repository must not RELEASE
# one ahead of the server. thrall took the second road first — 0.0.15 shipped
# PROTOCOL 16 while the newest published yog spoke 15 — and the phone's landing
# is worse, because the §20 update offer carries a released APK to every device
# that taps it.
#
# `.github/workflows/release-plz.yml`'s `merge-release-pr` job spends the
# decision and CANNOT run locally, so the decision does not live there:
# `scripts/protocol-gate.sh` holds it, reads no network, and this target runs
# its self-test. Milliseconds, so it sits at the head of `lint`.
protocol-gate:
	@scripts/protocol-gate.sh --self-test

# The unattended runs' alarm, in the gate (bl-dbce): it drives the real
# `scripts/alarm.sh` under a fake `gh`, both directions — a red streak opens
# exactly one issue, and nothing is written when there is nothing to say.
alarm-selftest:
	@scripts/alarm-selftest.sh

# The disclosure gate (yog bl-fd5a/bl-167d, adopted here from day zero): no
# credential, routable address, home path, personal address, pasted dialogue,
# agent-session artifact or unreadable blob in the tree. Both directions in
# one target — the tree must be clean, AND the scanner's own fixtures must
# still fire, per RULE and per LINE, so an edited pattern that silently
# matches nothing cannot pass. `scripts/leak-rules.sh` is the one definition
# of what counts, `leak-scan.sh` runs it, and this is the door. It reads INDEX
# BLOBS, not the worktree: the bytes scanned are the bytes committed. bl-gate
# (the pre-commit hook) also runs it LOCALLY, before the verdict cache is
# consulted — the one gate step no stored verdict may skip, and the one that
# never leaves the box unscanned.
#
# The same scanner gates the balls TASK STORE: the machine-global
# `bl-leak-gate` plugin execs `scripts/leak-scan.sh --commit <op's commit>`
# before every `bl` publish — the scanner's presence in this repo IS that
# opt-in. Ball bodies are published text; see AGENTS.md, "What may never enter
# a ball body".
leak-scan:
	@scripts/leak-scan.sh --self-test
	@scripts/leak-scan.sh

# Supply-chain audit (cargo-deny 0.20.2 — see deny.toml): licenses,
# advisories, bans (openssl-sys / native-tls — rustls-only; aws-lc-sys came
# off that list on 2026-12-03, deny.toml says why), and known-registry
# sources.
# The advisories are deliberately NOT in `deny` (ops bl-fb2c): an advisory is
# a fact about the day, not the tree, and a gate that judged trees by it
# failed every tree the hour one published (RUSTSEC-2026-0285, -0349). They
# are `mend-advisories`, run daily by `.github/workflows/advisories.yml`.
deny:
	cargo deny check bans licenses sources

# The advisory check alone: the day's question, asked of this lockfile.
advisories:
	cargo deny check advisories

# Move the lockfile past every advisory it carries, then ask again. The crate
# names come off cargo-deny's own JSON diagnostics (one line per diagnostic,
# the advised crate at the root of each graph) rather than off its prose, so a
# reworded sentence cannot silently mend nothing; `cargo update -p` moves one
# crate within its semver range and nothing else. The re-check is the proof:
# an advisory with no fixed version leaves it failing, which is the one case
# that is a hand's, and the workflow says so by failing.
mend-advisories:
	cargo deny --format json check advisories 2>&1 \
	  | jq -r 'select(.type=="diagnostic" and .fields.severity=="error") | .fields.graphs[]?.Krate.name' \
	  | sort -u | xargs -r -n1 cargo update -p
	cargo deny check advisories

# Static audit of every ast-grep rule (rules/, pinned ast-grep 0.44.1 — see
# sgconfig.yml). Both directions: `src` must be clean (exit 0), and every
# deliberate violation in rules/fixtures must fire (scan exits non-zero) so a
# silently-broken rule cannot pass unnoticed.
rules-audit:
	ast-grep scan src
	@if ast-grep scan rules/fixtures >/dev/null 2>&1; then \
	  echo "rules-audit: rules/fixtures was NOT flagged — a rule has regressed" >&2; \
	  exit 1; \
	fi
	@echo "rules-audit: src clean; fixtures flagged (all rules live)"

# The 300-line cap on source files (AGENTS.md; docs and config are exempt).
# This target is the ONE definition of the cap and of what counts as a source
# file — `make check` (the gate, wherever it runs) and CI both call it,
# neither restates it. It scans the WHOLE TREE, not the staged diff: a diff-only gate is a sampling,
# not an invariant (yog bl-12dc: a file rode at 308 lines undetected until an
# unrelated task edited it). `git ls-files` reads the INDEX, so a staged
# addition is covered before it is ever committed. Offenders are reported ALL
# AT ONCE, and the empty-set guard is the target's own negative check: a
# broken pattern must not pass silently.
#
# The cap is a variable so the same target answers the design-time question:
# `make line-cap LINE_CAP=199` lists the ≥200 pre-split band — run it before
# extending a module. Anything projected ≥200 is pre-split at design time; 300
# is the wall, never the target.
LINE_CAP := 300
LINE_CAP_EXEMPT := \.(md|txt|toml|yaml|yml|json|lock)$$|(^|/)(Makefile|LICENSE|NOTICE|\.gitignore|\.githooks/)

line-cap:
	@files=$$(git ls-files | grep -Ev '$(LINE_CAP_EXEMPT)' || true); \
	n=$$(printf '%s\n' "$$files" | grep -c . || true); \
	over=$$(printf '%s\n' "$$files" | while IFS= read -r f; do \
	    { [ -n "$$f" ] && [ -f "$$f" ]; } || continue; \
	    c=$$(wc -l < "$$f"); \
	    [ "$$c" -gt $(LINE_CAP) ] && printf '  %s: %s lines\n' "$$f" "$$c"; \
	    true; \
	  done); \
	if [ "$$n" -eq 0 ]; then \
	  echo "line-cap: enumerated 0 source files — the scan is broken, not the tree" >&2; \
	  exit 1; \
	fi; \
	if [ -n "$$over" ]; then \
	  echo "error: source files over the $(LINE_CAP)-line cap:" >&2; \
	  printf '%s\n' "$$over" >&2; \
	  echo "       split along a real seam — do not shave lines." >&2; \
	  exit 1; \
	fi; \
	echo "line-cap: $$n source files, all within $(LINE_CAP) lines"

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

# The complete gate — `fmt-check → lint → scripts/check-coverage.sh` — and the
# exact target CI runs (`ci`) and the noodlezoo builder runs on every commit's
# staged tree (.githooks/pre-commit → bl-gate → bl-remote-gate). The sequence
# lives in `scripts/check`, not here, because make speaks two exit words and
# the gate has three: a recipe exiting 75 (check-coverage.sh's "no verdict",
# yog bl-673a) leaves make at 2, and a builder reading that as a FAIL writes a
# permanent false verdict. A builder that must tell 75 from 1 runs the script;
# this target is the same script, so nothing restates the steps. `make
# coverage` stays the bare, always-verbose invocation for a hand-run.
check:
	@scripts/check

ci: check

# Arm this clone's git hooks: one symlink per file in .githooks/, seated in
# the repo's own hooks directory. Symlinks, not copies, so an updated hook is
# live without a re-run. NOT `core.hooksPath` — this machine may set that
# globally to a chain hook whose second job is to exec
# `<git-common-dir>/hooks/<name>`; seating the links where it looks keeps
# both. Refused from a linked worktree: `bl claim` deletes those.
install-hooks:
	@top=$$(git rev-parse --path-format=absolute --show-toplevel) && \
	common=$$(git rev-parse --path-format=absolute --git-common-dir) && \
	if [ "$$common" != "$$top/.git" ]; then \
	  echo "install-hooks: run this in the main checkout, not a linked worktree" >&2; \
	  exit 1; \
	fi; \
	mkdir -p "$$common/hooks"; \
	for h in .githooks/*; do \
	  ln -sfn "$$top/$$h" "$$common/hooks/$${h#.githooks/}"; \
	done; \
	echo "hooks: $$common/hooks/{$$(ls .githooks | tr '\n' ',' | sed 's/,$$//')} -> $$top/.githooks"

clean:
	cargo clean
