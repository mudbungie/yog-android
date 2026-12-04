# yog-android — Agent Operating Guide

You are working in **yog-android**, a single Rust crate: the Android seat for
yog. Two authorities govern your work and they do not overlap:

- **`docs/DESIGN.md` is the architecture authority** — what this client *is*,
  its invariants, and the wire contract it mirrors. The server side's
  authority is yog's `docs/REMOTE.md`; where the two collide, REMOTE wins
  until REMOTE is amended. Never implement a deviation silently — fix the doc.
- **This file is the code-style authority** — the machine-enforced rules and
  the repo discipline around them.

The point of every gate here, stated once: **nothing publishes that should
not.** This repo is public from birth and its task store publishes beside it;
yog's 0.0.1 shipped an operator's home paths and had to be yanked, and every
rule below exists so that class of accident cannot recur.

## Code-style rules (Rust Bootstrap v3, adapted)

Contained Rust: complexity lives in function bodies, not type signatures.
Prefer clones / `Arc` / `Box<dyn Trait>` / enums over borrow-based APIs.
Machine-enforced by ast-grep (`rules/*.yml`), the manifest (`Cargo.toml
[lints]`), and cargo-deny.

1. **No named lifetimes.** `'static` and `'_` are fine. Borrow in (elided),
   owned out. Enforced: `rules/no-named-lifetimes.yml`.
2. **A `pub fn` returns an owned, concrete type** — never `&T`/`&mut T` nor
   `impl Trait`. Demote internals to `pub(crate)` rather than clone-to-own.
   Enforced: `rules/no-pub-borrow-return.yml`.
3. **`unsafe` is confined, not forbidden** (relaxed from `forbid` under
   bl-c761, yog's precedent): every `unsafe` block, fn or attribute lives in
   `src/shell/sys.rs` (and its child `sys/doors.rs`, the plain `Java_*`
   exports split at the cap), where the soundness arguments are written — the
   `unsafe(no_mangle)` entry symbol, the pre-boot `WGPU_BACKEND` env fold,
   and the JNI handle conversions. The rule's `ignores` list is the one
   location authority — add a site to sys.rs rather than widening it.
   Enforced: `rules/unsafe-outside-sys.yml`.
4. **No panic paths outside tests.** unwrap/expect/panic!/todo!/
   unimplemented!/dbg! and unchecked indexing/slicing are `deny` in the
   manifest; the whole assert family — `debug_assert!` included — is banned
   in prod (`rules/no-assert-outside-tests.yml`, bl-383b: with no unsafe to
   guard and a 100% floor, a debug assertion is just a panic a test finds
   the hard way). Tests get carve-outs via `clippy.toml`.
5. **No `#[allow]` in prod.** Policy lives in `Cargo.toml [lints]`, justified,
   one line each. Test code may relax a lint. Enforced:
   `rules/no-lint-suppression.yml`.
6. **Zero new dependencies without explicit operator approval.** Registry
   pins only; no git deps, never a `path` dep. TLS is rustls-only with the
   `aws-lc-rs` provider — `deny.toml` bans `openssl-sys` and `native-tls`.
   The ban on `aws-lc-sys` was lifted 2026-12-03 (operator ruling, bl-12b7):
   `ring` has no post-quantum key exchange and `aws-lc-rs` has the hybrid
   `X25519MLKEM768`, so the C compile the ban existed to refuse is now the
   accepted price (DESIGN §2). The license allow-list is exhaustive over the committed lockfile. The
   crate is `publish = false`; making it publishable is an operator decision,
   not a chore.
7. **`Mutex`/`RwLock` only in `src/state.rs`** (create it when the first lock
   is needed); no `Rc`/`RefCell` anywhere, tests included. Enforced:
   `rules/locks-outside-state.yml`, `rules/no-rc-refcell.yml`.
8. **No async, no tokio today.** The wire is synchronous by design upstream
   (the server's listener is `std::net`). Do not add tokio to anticipate.
9. **No trait bounds on a `pub` item.** Trait object or concrete param;
   demote bounded helpers. Enforced: `rules/no-pub-generic-bounds.yml`.
10. **`thiserror` when an error enum earns it; `anyhow` never.**
11. **One crate.** The module tree plus the 300-line cap contain complexity;
    no `[workspace]`.

"pub" for rules 2 and 9 means bare `pub` — the surface `tests/` and a future
shell consume. `pub(crate)` is the honest demotion and the rules skip it.

## Repo discipline

- **Task tracking is `bl`.** Run `bl skill` before using it; session start is
  `bl prime --as YOUR_IDENTITY`, then `bl list`. Claim → work in the printed
  `work/<id>` worktree → close. Never edit `main` directly; always pass
  `--as`.
- **300-line hard cap on every source file**, inline tests included; docs and
  config exempt. `make line-cap` is the one definition; anything projected
  ≥200 is pre-split at design time (`make line-cap LINE_CAP=199` lists the
  band). Over the cap: split along a real seam, never shave lines.
- **100% test coverage**, tarpaulin pinned 0.35.2 (`tarpaulin.toml`). If it
  can't be tested, it mustn't be built. Coverage exclusions are added with
  reasoning, never to make a number.
- **The gate.** `make check` is the complete gate: `fmt-check → lint →
  coverage`, where `lint` is `line-cap → alarm-selftest → protocol-gate → leak-scan → clippy -D
  warnings → cross-clippy → rules-audit → cargo deny check bans licenses sources` and coverage is
  `scripts/check-coverage.sh` (tarpaulin, 100% floor). `check` is a door onto
  `scripts/check`, which carries the three-word exit make cannot (0 pass, 75
  no verdict, else fail — yog bl-673a). The pre-commit hook
  (`.githooks/pre-commit`) does not run them on this machine — **this laptop
  does not compile in a gate** (ops bl-3166, `~/ops/remote-builds.md` "Phase
  2"), and `cargo tarpaulin` / `cargo llvm-cov` are shimmed here to refuse.
  The hook keeps the mainline refusal and execs `bl-gate` (userconf), which
  leak-scans locally, exports `BALLS_TOOLCHAIN`, asks `bl-speculate check` for
  a verified verdict on the staged tree, and otherwise has the noodlezoo
  builder run `scripts/check` and sign one (`bl-remote-gate`,
  `~/ops/noodlezoo/docs/builder.md`): exit 0 is a pass, 1 means the builder
  failed the tree (read its log), 75 means no verdict — nothing recorded,
  commit refused, never `cargo test` instead. An agent that wants tests
  before committing runs `bl-remote-run <target>`: any make target, on the
  builder, log streamed home. `cross-clippy` is the `target_os = "android"`
  half — the whole of `src/shell` — which the host clippy never compiles; it
  runs where cargo-ndk exists and says it skipped where it does not, and
  `.github/workflows/apk.yml` calls the same target. `ci.yml` runs `make ci`;
  nobody restates a step the Makefile defines. Run `make install-hooks` once
  per clone — it seats `pre-commit` **and** `commit-msg`. Tool pins: rustc
  1.95.0, ast-grep 0.44.1, cargo-deny 0.20.2, tarpaulin 0.35.2 — bump only
  deliberately, and in lockstep with CI and the builder image.
- **A PROTOCOL bump is a four-repository act** (bl-5b19; yog bl-bca2). yog
  mints the wire protocol version. This app, the seat (`lernie`) and the foot
  (`thrall`) each **vendor** a copy of the number in a **repo-root `PROTOCOL`
  file** — one line, the integer, compiled into the `hello::PROTOCOL` constant
  by `build.rs` (bl-6fec) — and the
  wire is fail-closed on a mismatch with no negotiation (yog `docs/REMOTE.md`
  §3 — the authority, and the one place the two-direction rule is written out).
  So each direction of the skew is gated where it can be decided: **yog does
  not publish a bump ahead of its consumers** (held at its release PR until
  this repository's `main`, lernie's and thrall's carry the number), and **this
  repository does not release one ahead of the server** (`merge-release-pr`
  guard 6 holds a release whose `PROTOCOL` *exceeds* the newest published
  yog's). Strictly greater, not different: an app *behind* the server is the
  first defect and its release is the fix. **The ordering that produces, and
  the whole of what to remember: the consumers' mains carry the number first,
  then yog publishes, then the consumers publish.** Landing the constant on
  `main` is held by neither gate. `make protocol-gate` proves the decision both
  ways in `lint`, because the workflow that spends it cannot run locally.
  **A held release is re-judged by a `workflow_dispatch` of Release-plz**
  (bl-de23): guard 6 clears when the SERVER publishes, an event this repository
  never sees, so without a hand-wakeable door a held release waits for an
  unrelated landing on `main`. `merge-release-pr` therefore runs on a dispatch
  as well as on a push.
  **Bump it by editing `PROTOCOL`**: both gates read that path at the root of
  whatever tree, tag or main they judge, and no gate, workflow or roster in any
  of the four repositories names a Rust path for the number (bl-6fec). It used
  to — this repository fetched the server's constant from `src/wire/hello.rs`,
  yog split that file, and the fetch went on succeeding while the read found
  nothing, so the hold would have become permanent at the next server
  publish.
- **The disclosure gate** (`make leak-scan`) reads INDEX blobs and self-tests
  its own rules per line before every scan. `scripts/leak-rules.sh` is the one
  definition of what may not be committed: private keys, vendor tokens,
  credential assignments, routable addresses, MAC addresses, home paths
  (synthetic roots `/home/u`, `/home/op`, `/home/x` pass), personal emails
  (the maintainer's `mudbungie@gmail.com` is the one permitted identity),
  quoted dialogue, session artifacts, credential-shaped paths, unreadable
  binaries. There is no allowlist and no path exemption. Fix the rule, not
  the coverage. `.githooks/commit-msg` runs the same scanner over commit
  messages.
- **The self-test's own two promises** (`scripts/leak-selftest.sh`, sourced by
  the scanner so it proves the shipped mechanism rather than a copy). A fixture
  that does not read as **text** in this locale is reported as an
  infrastructure fault in its own sentence, never as a dead rule (bl-3627):
  `scan_rule` greps with `-I`, which reports no hits for a file grep judges
  binary and says nothing about why. And **a `grep -q` reads from a herestring,
  never from a pipe** — the self-test holds every tracked bash script under
  `scripts/` and `.githooks/` to it, a foreign `#!` skipped (the two python
  bridges) and a file with no `#!` in scope as a sourced fragment. A piped
  `grep -q` exits the moment it matches and closes the read end; the writer dies
  of SIGPIPE mid-write, and `pipefail` reports the pipeline failed *because the
  pattern matched* (`PIPESTATUS` reads `141 0`). It flaked the self-test into
  calling a live rule dead, at `scan_paths` — where the shape is `&& report` —
  it would have dropped a real finding instead, and in the device harness it
  fails a beat on exactly the runs where the platform said yes, which is why
  every `dumpsys` read holds its dump in a variable. The ban is on the shape,
  not on the option, because a sourced file cannot see whether its caller set
  `pipefail`; and enumerating **zero** scripts fails outright, because a check
  that matches nothing is broken, never a clean tree. Measured on yog bl-e33a.
- **Never credit AI or tooling** in commit messages, code, or docs.

**Advisories are not in the gate** (ops bl-fb2c; lernie bl-9c29 holds the
full reasoning). A RustSec advisory is a fact about the day, not the tree,
so `make deny` judges bans, licences and sources, and
`.github/workflows/advisories.yml` asks the day's question daily: on a
finding it runs `make mend-advisories`, proves the lockfile move with
`ci.yml` on a branch, fast-forwards `main` and re-judges the release. A
gate failure on `deny` is about the tree, never about the calendar.

**A red scheduled run tells the owner once per streak** (bl-dbce): every
scheduled workflow ends in `scripts/alarm.sh red|green`, where the open issue
titled `unattended run red: <workflow>` is the whole state — the first red run
opens it with a mention, later red runs say nothing, the next green run closes
it — and `make alarm-selftest` proves it under a fake `gh` in `lint`. The one
failure that heals itself is not red (bl-aeaf): `advisories.yml` ends green, with
nothing landed, when its fast-forward is refused because `main` moved while the
gate ran — the next run begins from the new `main`. A push refused while `main`
did not move (bl-b428) is some other fault and stays red.

## What may never enter a ball body

`bl` keeps tasks on `balls/tasks`, pushed to the SAME remote — a ball body is
published text. The machine-global `bl-leak-gate` plugin runs this repo's own
scanner over every publishing op's commit (shipping `scripts/leak-scan.sh` is
the opt-in), and `.github/workflows/store-scan.yml` re-judges the published
ref daily. The gate catches the mechanical half; the editorial half is yours:

- No third-party names, handles, or addresses. The maintainer's own
  `mudbungie` identity is permitted (already public in LICENSE and the
  manifest); every other identity is a leak.
- No verbatim transcript prose — cite the conclusion and the ball id, never
  the exchange.
- No live machine state: pids, absolute home paths, host/device names,
  workspace names off a live world. Cite the shape (`/home/u`), not the
  instance.
- No provider auth state quoted from a provider.
- No conversation or session ids.

## Before anything ships beyond the repo

The gate scans one tree at its tip. Release text, Actions logs, other refs,
and anything already published are outside it — yog's AGENTS.md carries the
full publication checklist ("Before making the repo or a crate version
public") and its lessons apply here verbatim. Two standing differences: this
repo was public from its first commit with the gate in place (no private
history to certify), and `publish = false` makes a registry release
impossible until an operator deliberately reverses it. An APK release channel
gets its own checklist ball before the first APK leaves this box.
