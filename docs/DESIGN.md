# yog-android — Design

Status: founding stub (bl-c747). This file is the client's architecture
authority. The **server side's** authority is yog's `docs/REMOTE.md`, which
governs the wire, the trust model, and what a client may be — where this file
and REMOTE collide, REMOTE wins until REMOTE is amended. Amendments here
replace prose and cite the ball id; the path to a ruling is not narrated.

## 1. What this is

**The app is lernie** (operator ruling 2026-10-08, bl-5331, reversing the
naming half of yog bl-15bd: the program an operator runs is the user interface,
that is the seat, and the seat is lernie wherever it runs — yog names the
server), and it ships all three of REMOTE §12's runnable components — the
seat, the foot and the server — **each gated behind an explicit bootstrap rather than auto-started**. The
default path is mTLS client enrollment; running the server on the phone is
allowed but is the deliberate, non-default choice. §9 is that ruling made
structural.

The **phone seat** is still the scene REMOTE §1 opens with, and still the
default: a home box runs the yog server and keeps every log; this client
talks to conversations from a phone. In REMOTE's nouns it is a **client** (a
machine holding an operator-issued certificate) acting as a **seat** (asks
queries, paints replies, dispatches gestures) — and, by the bl-ae9d ruling, a
**tool host** in direction: remote administration of the phone is a stated
goal, with tools invoked from the laptop running ON the phone and vice versa.
Since REMOTE §4.2 minted the foot grade, hosting is not merely a second act —
it is a component with a certificate of its own (§9).

What follows from that, and is invariant:

- **The server owns the world.** This client holds no durable model state.
  Per-seat UI state (REMOTE §7) lives server-side in the seat's own
  `ui.json`/`pane.json` documents; what the phone durably holds is its key
  material and **one cache** (§14, bl-de96), which is cache in the strict
  sense: reconstructible, deletable, never authoritative, and replaced by the
  next answer off the wire.
- **The wire adds nothing to the boundary** (REMOTE §3). The protocol is
  `Act(Action) | Ask(Query)` in, `Reply` out, in the server codec's JSON
  serialization. A capability this client needs and the boundary lacks is
  added to the boundary, upstream in yog — never invented here.
- **The client is always the asker** (REMOTE §3, the routing ruling). No
  listening socket on the phone at all — the punch port that was the one
  exception is deleted with the rendezvous (§21). The seat still polls.
- **A new device gets in by an offer, and makes its own key** (yog REMOTE
  §15, which reversed §1.4; §5). An operator on a connected seat mints a
  one-time registration URL; this device claims it over HTTPS with the public
  half of a key it generated, and is refused everything on the wire until
  the operator approves the row whose confirmation word matches. No private
  key travels, in either direction, ever.

## 2. The wire, mirrored

The framing is REMOTE §3's, byte-for-byte with the server's `src/wire/frame.rs`:
a big-endian `u32` length, then that many bytes of JSON; a request is one
frame; an answer is N ≥ 1 reply frames then a zero-length terminator frame;
16 MiB bound, refused on the header. Landed here as `src/frame.rs` (bytes
only — the JSON layer is the codec's, not the framing's).

The channel is mTLS, both ends authenticating with certificates. The client
side is rustls with `default-features = false` and the `aws-lc-rs` provider;
`deny.toml` bans `openssl-sys` and `native-tls`.

**The key exchange is post-quantum, and that is why the provider is
`aws-lc-rs`** (operator ruling 2026-12-03, bl-12b7). Every connection this
seat opens offers and prefers the hybrid group `X25519MLKEM768` — X25519 and
ML-KEM-768 run together, secret if either holds — and still offers plain
`X25519`, so it lands against a server that has not moved yet; the server
and its clients roll out separately and both orders must work. `src/tls.rs`
names no group: the list is the provider's default under rustls'
`prefer-post-quantum` feature, and `src/tls/tests.rs` proves both halves
against a peer offering only the one group and only the other.

This reverses the first ruling, which was `ring` with `aws-lc-sys` on
`deny.toml`'s ban list. That ban had one reason — `aws-lc-sys` builds C, and
a manifest edit that dropped `default-features = false` would have re-acquired
a C toolchain silently. `ring` has no post-quantum key exchange in any
version, so the choice became a C toolchain or a channel a recorded
handshake can be decrypted from later; the ban was lifted. What it costs,
measured: a C compiler for every target (the host's `cc`; the NDK's clang for
both APK ABIs, which `cargo ndk` already supplies) and nothing else — no
cmake, no NASM, no bindgen, because `aws-lc-sys` builds through the `cc` crate
and carries its own bindings for these targets. The `ring` crate itself stays
in the manifest for what spends it directly (§5: the registration key).

**What is NOT post-quantum, so nobody reads the paragraph above as more than
it is:** the certificates. Authentication is still classical signatures —
the operator CA and every leaf — and so is the P-256 registration key (§5)
and the APK's own signature (§20). A post-quantum key exchange protects
today's traffic from a later decryption; it does not stop a future forger.
There is no deployable fix for that half yet. The packaged `curl` (§16.1)
gets the same key exchange from its own OpenSSL, pinned on the 3.5 line for
that reason (`Makefile`).

The reply codec is hand-written strict decode, mirroring the server's
hand-codec discipline (`src/boundary/codec.rs` there). `serde_json` enters as
the parse substrate when that ball lands, matching the server's own framing
dependency; serde *derive* stays a non-dependency, as upstream.

**The corpus and the spoken version move together, and the version is the
only thing that breaks an installed seat** (bl-e837). An unknown FIELD is
tolerated — this codec is strict about the fields it spells and says nothing
about extra ones, which `codec::conv`'s own test pins — so a server that
grows a column does not break a seat that predates it. The §3 preface is what
breaks it, fail-closed and on purpose. So a protocol bump upstream is a
**re-vendor and a rebuild here**, not a compatibility shim: re-vendor
`corpus/` from a yog checkout at the new number, raise the repo-root
`PROTOCOL` file to match, decode whatever the moved shapes gained, and let the §14 cache's own
version stamp discard what the previous build stored.

**But a bump is now RARE, and §2.1 is what changed** (REMOTE §3.2, bl-e598,
landed here bl-93cd). `PROTOCOL` is a major-compatibility number: it moves only
on a breaking change, and every addition inside one ships with no bump at all.
The paragraph above is still the whole procedure *for a major* — it is simply
no longer the answer to "the server grew a field".

**Every connection opens with a version preface (bl-93e3).** REMOTE §3 is the
authority and this file cites rather than restates it: each end writes one
frame, `{"protocol": <integer>}`, before it reads the peer's; a mismatch is
fail-closed and the refusal names both versions and the remedy; a peer that
states no version is refused exactly as a peer of the wrong one. Landed here
as `src/hello.rs`, the mirror of the server's preface (its number read, like this one, out of the repo-root `PROTOCOL` file — bl-6fec), with the
same sentence word for word — one rule said two ways is two rules. This seat
writes its preface and its request in one breath and confirms the server's on
the way to the answer, so the check costs no round trip.

**The vocabulary is judged by the conformance corpus, not by fixtures written
here (bl-93e3).** REMOTE §3 ships `corpus/` — generated from the server's own
codec, never authored — and states what a client owes it: decode every frame
in both directories, round-trip what it emits, and record every skip as a
decision. The directory is **vendored** into this repo (there is no published
artifact and no endpoint that serves it) and replayed by
`tests/conformance/`. Three consequences are structural here:

- **The gesture codec gained a decode side** (`src/codec/request.rs`), which
  nothing in the app calls at runtime — this client is always the asker. It
  exists because an encoder alone can only be proved against a fixture
  somebody here wrote, while an encoder with an inverse is proved against the
  server's own bytes. That is what catches a field dropped on the way out.
- **A skip is a row with a reason**, exhaustive over the corpus in both
  directions: a shape with no row and a row with no shape are each a red test,
  so a vocabulary that grows upstream arrives as a question rather than as
  silence. A skipped shape must still be refused **naming itself**.
- **Rule 3 reaches inside an envelope, not only across shapes — and it reaches
  REQUESTS only** (amended bl-93cd). This codec spells one staging rung and
  predicts no conversation name (§8), so a request frame stating another rung
  or a real seed is refused rather than flattened into the shape this codec
  has — the same misread the rule forbids, one level down. `enroll`'s optional
  `address` (REMOTE §8.4) is the same refusal for a different reason: the route
  the enrolled device will dial is a fact about a box this seat cannot see, so
  the bare form is the only honest gesture and a frame stating a route is
  refused by name. **A REPLY is never refused for what is inside it**: §2.1's
  grows-only rule replaced every such refusal with a catch-all. What a client
  does not paint is a parity fact, not an unreadability, and the ledger that
  records it is `parity.toml`.

The corpus caught one live defect on its first replay: firing a conversation
answers `{"kind": "started"}`, which this client had no arm for, so the one
gesture that makes a conversation reported a failure over a conversation that
was in fact running.

**The number lives in two files and the suite asserts they agree**
(bl-8553): the repo-root `PROTOCOL` file (bl-6fec) and `corpus/shapes.json`. So a corpus vendored from
a yog that has moved on, and a preface bumped without re-vendoring, are each a
red test rather than a skew discovered on a handshake. **What the standing
number IS is `hello::PROTOCOL`'s own changelog and is not restated here** —
this paragraph carried the integer once and it went stale across four bumps
while every sentence around it stayed true.

Two kinds of move stand behind it, and only one of them is mechanical:

- **The ledger catches a signature.** A field gained or withdrawn used to move
  a shape's `since` and the drift check refused it at the standing version —
  which is what forced 2 (the worktree lane's `subject_cwd`/`cwd`), 3 and 4
  (the roster's `failure`, the queue's `flag`), 5 (`reply/governing`'s
  rewrite) and 6 (the tuning pair and the providers row's capability
  booleans). **`since` is gone** (bl-e598): the ledger now stamps every field
  PATH with the EDITION it appeared at, a gain takes the next edition and no
  bump, and only a loss or a re-type still demands the major. A field this
  codec did not carry would be one dropped on the way out, which is what the
  request round trip is for.
- **The ledger cannot see a meaning.** REMOTE §5.5 made the follow lane's
  frame an **append** — *"absorb every frame of a read, in order, onto an
  empty fold"* — under a wire spelling that did not change. A signature ledger
  records field paths and types, so nothing forced a bump and no fixture can
  fail. A client of that lane must read the section rather than re-vendor the
  fixtures and call it consumed (§14.1 — this seat holds the lane and folds
  with the server's own `absorb`).

### 2.1 The major, the edition, and the grows-only reader (bl-93cd)

**Two numbers now, and they answer different questions** (yog REMOTE §3.2 is
the authority; this section is the consumer's half). `PROTOCOL` is a
**major**: it moves only on a breaking change — a field removed or re-typed, a
meaning changed under a spelling still in use, a field the server newly
*requires* on a request — and the §3 preface is unchanged, strict equality,
fail-closed, no negotiation. The **edition** is the additive line inside one
major: a field, a word, an op or a reply kind ships with no bump and is stamped
in `corpus/shapes.json` with the edition it appeared at. `floor` is the edition
the current major was cut at (18 for major 19; 33 for major 20).

**Major 20 (yog bl-42c7; landed here bl-d560): the `held` keys are removed.**
The server's capability control has two verdicts, pass and refuse, and no tool
call parks for an operator: a model that needs a decision asks in prose and is
answered by a typed reply. What this reader stopped reading, per yog REMOTE
§3.2's migration note: `held` on the agent row, on the attention and
acknowledged rows (its `scopes` with it) and on a follow lane's `tools[]`
entry; the signal word and the mark word `held`; the reply kind `answered`;
and `released` on the prices reply. What this sender stopped sending: the op
`answer`. The vendored corpus is the server's at floor 33, and **a retirement
is a stamp**: `build.rs` computes `EDITION` over field paths and retirements
alike, as the server does, so a re-vendor that only took things away still
states the edition it was cut at. One consequence is recorded rather than
spent: `request/invocations/holding` (edition 32, §18's pushing read) is now
under the floor, so every server of this major pushes and the serial tool host
is unreachable from one — bl-407f deletes it, and until then the host suite
states an edition under the floor explicitly to keep it judged.

**So a newer server of this major is one this seat must go on talking to**, and
that is the whole reason the reader changed. Four obligations, each landed:

1. **An unknown key is ignored** — structural, and it must stay so. Every
   decoder here indexes by key and none enumerates an object.
2. **An absent post-floor key reads as its DEFAULT**, and the default is the
   fact before the field existed. Such a key is optional to read
   (`fields::opt`/`opt_val`). The first post-floor SHAPE is `catalog`
   (edition 24, bl-892e) — a whole reply born after the floor rather than a
   key inside one, so it is bound by the replay's birth rule below and not by
   this one.
3. **An unknown WORD becomes that vocabulary's named catch-all**, carrying the
   word, rendered as *unknown `<noun>`: `<word>`* in the theme's resting ink —
   never the nearest known word, never a refusal of the row it sits in. Every
   reply vocabulary took an `Unknown(String)` arm: `conv`'s state, flight and
   tone; `records::steps`' orphan and framing; `trail`'s standing; `ws`' kind;
   `transcript`'s entry and block kinds; `files`' preview class; `search`'s
   address and tier; `hold`'s verdict and scope; and `leaf::Grade`.
   `workdiff`'s state needed no type at all — it already rode as the server's
   own word, and an unknown one reads no ref exactly as `unreadable` does.
   `fields::pick` is where the rule lives and `fields::unknown` is the one home
   for the sentence, so no vocabulary can invent a second phrasing of
   *unknown*.
4. **The reply `kind` and the request `op` stay strict**, refusing by name, in
   band. *The server refuses what it cannot act on; a reader tolerates what it
   cannot render.*

**Two deliberate exceptions, both request-side, both recorded here rather than
left to be re-derived.** `codec::proposals`' verdict is read out of a REQUEST
envelope only — nothing answers it — so it keeps its refusal and its compile
gate. And `crate::envelope::read`, the QR payload, refuses a third grade word
outright: it is not a wire read at all but a photograph with no provenance,
and the very next act is installing the material it carries, so a word this
build cannot check against a leaf is material it must not install (REMOTE §4.2
makes the certificate the authority, and `envelope::agrees` is the check).
The `enrolled` REPLY reads the same word grows-only, and writes it back
verbatim — the catch-all says *unknown* on a glass, never on a wire.

**The hello states the edition** (`src/hello.rs`): `{"protocol": …, "edition":
…}`, the edition computed by `build.rs` as the newest stamp in the vendored
`corpus/shapes.json`. It is never matched and can never refuse a connection. A
peer that states none is read as the floor, which is exactly what every server
older than the field is. `hello::confirm` hands the peer's edition back and
`transport::Open::edition` keeps it on the connection — not in a process-wide
slot, because a capability question must not depend on what else has been
dialled since.

**`src/ledger.rs` is the reading a control spends**: `spells(shape, path,
server)` — is this path stamped at or below the server's edition? — over a
table `build.rs` compiles from the vendored corpus, holding the **post-floor
paths only**. That table is EMPTY at a major's own cut and is empty today: a
path at or below the floor is on every server of this major and can never
answer anything but yes. The first field a server adds inside the major is its
first row, and the control that would have shown that field greys itself
instead of rendering the reassuring default.

**What is deliberately NOT built: the hop from the connection to the
`Snapshot`.** A control paints off a snapshot, and the edition today stops at
`transport::Open`. That is not an oversight — with the stamp table empty,
`spells` answers *yes* for every path this seat reads, so a snapshot field
would be an integer nothing could ever branch on, threaded through the pass,
the standing and the publish. The first post-floor field is what pulls it up,
and it is the ball that adds that field's control that should carry it: it
will know which screen greys, which is the only thing that decides where the
number has to arrive.

**Two conformance replays hold all of it** (`tests/conformance/editions.rs`).
Projection: every reply shape, at every edition from the floor to the corpus's
own, with every post-`e` key deleted — nothing refuses. **A shape is projected
back only as far as it exists** (bl-892e, lernie's bl-9111 ruling): `reply/catalog`
was born whole at edition 24, and a server older than a shape's birth never
writes it at all, so the loop for a shape starts at its earliest stamp rather
than at the floor — stripping it to `{}` would judge a frame no server sends. An
server of that age answers the ask with the kind-less refusal instead, which
is a read. Mutation: every
string-typed path in a reply other than `kind`, replaced with a token no build
has heard of — nothing refuses; free text passes trivially and a vocabulary
passes only through its catch-all. The projection loop is vacuous at a
freshly cut major (floor == edition, so nothing is deleted), which is stated in
the module and answered by a test of the projector itself against a ledger that
HAS grown — a replay that can only pass proves nothing.

## 3. The stack ruling

**Rust, one crate** (this repo), same contained-Rust standard as yog. The
core — framing, codec, transport, the seat's view model — is plain host-
testable Rust under the 100% floor. That much is ruled.

**O1 (ruled, bl-8d03): egui via `android-activity`'s NativeActivity backend,
no Gradle.** Spiked on real glass (a current-generation Pixel, Android 16-era
SDK 35) with a typing-heavy screen; the kill criterion — the soft keyboard —
did not kill it: the keyboard appears on field focus, IME-committed text
lands, Enter submits and dismisses, and the chat shape (a composer anchored
above the keyboard) works. The thin-Kotlin candidate loses on its own costs
(a second language, an FFI boundary, a Gradle toolchain) now that nothing
remains only Kotlin could buy. **No egui fork is needed**: every problem the
spike hit was dodged in app-side glue, none in egui itself.

Four findings the shell module must carry, each learned the hard way:

1. **Vulkan is not usable on Imagination-GPU Pixels.** The vendor driver
   segfaults inside `vkCreateGraphicsPipelines` while egui-wgpu builds its
   pipeline (tombstoned, reproducible). Force wgpu's GLES backend
   (`WGPU_BACKEND=gles` or the explicit `InstanceDescriptor`); revisit only
   with a device matrix in hand.
2. **SDK 35 is forced edge-to-edge, and the IME inset must be fetched by
   JNI.** `windowSoftInputMode=adjustResize` is ignored, and NativeActivity's
   `content_rect()` never tracks the keyboard — the working answer is
   `decorView.getRootWindowInsets().getInsets(WindowInsets.Type.ime()).bottom`
   over JNI (~60 lines). Two traps inside those lines:
   `AndroidApp::activity_as_ptr()` IS the Activity jobject (the
   `ndk_context` context is the Application — its `getWindow()` lookup
   throws), and every failed JNI lookup must `exception_clear()` or the next
   call is a CheckJNI abort.
3. **All insets are the shell's job, on all four sides**: content otherwise
   draws under the status bar, a flush-bottom widget sits in the gesture-nav
   zone where taps never reach the app, and in landscape a three-button
   navigation bar is a strip down one SIDE of the window with the display
   cutout on the other (bl-f557, §13.2).
4. **The upstream era moved**: eframe 0.36 replaced `App::update(ctx)` with
   `App::ui(&mut Ui)`; yog sits on 0.29. The client tracks current eframe and
   does not wait for yog to catch up.
5. **An app's private storage is not executable** (API 29 onward, bl-7f12).
   A file this process writes cannot be `exec`'d at all, and the one exception
   is the app's own native library directory — whose contents are placed there
   at install time and therefore cannot be generated. It is recorded here
   rather than only where it bites (§10, where it is one of the two stops on
   running a server on this device) because it bounds **anything** this app
   might ever write and then run, and the failure it produces reads as a
   permission problem an operator could grant. There is none to grant.

**The composer is no longer one of the mirror's fields (bl-8bbb).** Everything
in the two paragraphs below still stands, and still governs the search field,
the enroll envelope and the five single-purpose fields that borrow the
composer's widget id — but the MESSAGE field is a platform `EditText` overlaid
at the rectangle egui lays out for it (§13.2), because the mirror's one
mechanism is the defect an operator reported: it adopts the IME's committed
buffer *wholesale*, which is what makes a suggestion tap work and is also
exactly why a letter typed with the cursor mid-draft arrived at the end. There
was no cursor to place, nothing to select and no paste menu, and none of the
three is something a mirror over a buffer can grow.

**The input mechanism is settled (bl-014e, closed with the spike's full
trap ledger in its comments).** The shell is GameActivity behind a minimal
Gradle shell, with a **two-way mirror bridge**: the GameTextInput buffer is
adopted into the focused field, the field is pushed back when they drift
(`set_text_input_state` is asynchronous — guard the echo window or a focus
change blanks a field), and `set_ime_editor_info` is set per field, because
the default `inputType` is TYPE_NULL and that alone puts the IME in degraded
key-event mode. Latency is wake-driven, not polled: game-activity's own
`onTextInputEvent` already wakes the looper on every commit — winit merely
declines to make a frame of it, and a three-line `TextEvent` arm (vendored
in the spike, upstreamable as-is) closes the gap. Measured on glass: ~80 ms
tap-to-glyph dominated by the injection harness, backspace repeat at ~52 ms
per char. Two upstream defects are carried until fixed there (both, plus the
null-buffer abort, tracked as bl-2958): winit's missing wake arm, and
games-activity 4.4.0 calling `restartInput()` on every key — which destroys
the connection Gboard's delete-repeat runs against — shimmed by a ~40-line
Java OnKeyListener in the Gradle shell. An IME action key is a known residual:
GameActivity writes the action where the enter key does not read it, so an
action declared on a field cannot fire. **No field declares one** (bl-6850):
the composer is `TYPE_TEXT_FLAG_MULTI_LINE` with `TextInputAction::None`, so
Android shows a return key rather than an action key and the enter key breaks
the line, which is what §8 says it does. The flag is load-bearing in both
halves — an IME not told a field is multi-line commits no newline into the
editor buffer the mirror adopts, so before it the key was inert rather than
merely un-sending.

**The null-buffer abort has no in-app workaround, and the release profile
stays load-bearing (bl-a71e).** A reviewer on the upstream guard reports one:
push a single empty `TextInputState` before the first poll, because once
`setStateInner` has run the buffer pointer is never null again. It cannot
work in this shape, and the reason is structural rather than a race —
`GameTextInput::setState` returns early while `inputConnection_` is null,
which is exactly the pre-IME state the abort lives in, so a push made before
any editor has ever been connected writes nothing and `setStateInner` never
runs. Measured on the emulator against a debug APK: **10 of 10 cold launches
aborted before the push and 12 of 12 after it**, every one at
android-activity 0.6.1's `slice::from_raw_parts` over that null pointer
(sound in release, a debug-assertion panic with them on), and an instrumented
build logged the push 1 ms before the poll that then aborted. Deferring the
first poll a bounded number of frames is not a second answer: nothing makes
the buffer non-null until an `InputConnection` exists, so a delay moves the
abort rather than removing it. The shape the workaround does hold in is one
that polls only while a dialog with a connected editor is open. The exit is
still the one-line upstream guard (bl-2958), and until it lands the `apk`
target's release profile is a requirement, not an optimization.

**The input-wake question is ruled (bl-c761): focus-gated fast repaint, no
vendored winit.** This repo is registry-only with no exception standing, so
the wake arm cannot ship here until a winit release carries it. The shell
polls the GameTextInput buffer each frame and paces itself: 16 ms repaints
while a field holds focus, 250 ms idle, 8 ms only inside a push's echo
window (a push the shell made itself generates no wake). The one trap,
recorded because it silently reverted the fix once: the focus flag is read
AT the repaint decision from egui's settled memory, never remembered from
earlier in the frame. A winit release with the wake arm dissolves this poll;
consuming it is bl-2958's exit.

**The activity's teardown is this process's end, and it has to be (bl-be13).**
`GameActivity.onDestroy` calls `terminateNativeCode_native`, whose
`NativeCode::~NativeCode` waits on a condition variable for the app thread to
return from `android_main`. **This app's app thread never returns**, and the
reason is one match arm upstream — winit 0.30.13's android backend, in full:

    MainEvent::Destroy => {
        // XXX: maybe exit mainloop to drop things before being killed by the OS?
        warn!("TODO: forward onDestroy notification to application");
    },

so the destroy is dropped and the loop runs on. **Nothing in this crate can
take it from there**, which is the finding that decides the shape of the fix:
winit dispatches `RedrawRequested` only while its own `running` flag is set,
that flag is cleared by the `MainEvent::Pause` which always precedes a destroy,
and eframe's only doors to `event_loop.exit()` are a paint that asks to close
and a window event arriving after the window is gone. So after the pause no
frame is painted and **no line of this crate is entered again**. What the app
thread does instead is spin on `android_app_input_available_wake_up`, logging
three lines an iteration ("…after GameActivity was destroyed") at ~57 ms
forever — 793,484 of them in one measured wedge.

That was the state the ball found and it is worse than an ANR. A main thread
parked in `__futex_wait_ex <- pthread_cond_wait <- onDestroy <-
NativeCode::~NativeCode <- terminateNativeCode_native <- GameActivity.onDestroy
<- Activity.performDestroy` answers **nothing** the platform sends it: the
activity cannot be created again, so the app is permanently unopenable, and
the first thing that does need the main thread ANRs the process and the
platform SIGKILLs it. bl-05b6 met it after an install; the everyday way in is
the back gesture, which is `shell::back::leave` calling `Activity.finish()`.

**Two halves, and neither is a special case.**

- **The manifest absorbs every configuration change this app can redraw** —
  the whole flag list the platform offers, not the three the shell started
  with. An owner-drawn egui surface loads no resource a configuration selects:
  a locale, a night mode, a font scale, a density is a number the next frame
  reads. Every flag left off is a relaunch, and a relaunch is a destroy. The
  one that cannot be declared is `assetsPaths` — the platform's
  `configChanges` attribute has no flag for it — which is why installing over
  a running copy still relaunches, and why the second half has to be right as
  well as rare.
- **`MainActivity.onDestroy` ends the process**, rather than leaving a wedge
  for the platform to kill later and worse. The reasoning is written there
  beside the call.

**Measured on the emulator, mid-dial throughout** — the seat's address pointed
at a listener that accepts and never speaks, so a wire read is always in
flight: **20/20 destroys ended the process with no ANR and no spin line, and
20/20 rotations were absorbed with no relaunch, no ANR and no spin line.**
Against the same build with these two changes reverted, the FIRST destroy
wedged and the app never painted again.

**What it costs, stated rather than buried.** A foot this process was holding
for §18 ends with the window; the operator's remedy is the one §18 already
names — open the app, whose resume arms the service. That is not a loss
against what stood before it: a wedged process cannot start an activity, so
the foot it kept was one nothing could ever get back to. The exit is the one
upstream line (`MainEvent::Destroy` calling the event loop's own `exit()`),
which belongs on the ledger of upstream defects this client shims (bl-2958);
consuming it turns the kill back into a return.

The shell is a thin paint-and-input layer over the tested core (bl-c761):
`src/shell/{sys,inset,bridge,app}.rs` are `cfg(target_os = "android")`,
excluded from coverage with their reasoning in `tarpaulin.toml`, and CI's
android leg is their compile check; the UTF-16 span math
(`src/shell/span.rs`) is host-tested under the 100% floor. `unsafe` is
confined to `src/shell/sys.rs` (`rules/unsafe-outside-sys.yml`), where the
soundness arguments are written. The Gradle shell lives in `android/` — no
wrapper jar (the leak gate refuses binaries, correctly), and **which gradle a
build spends is `scripts/gradle.sh`'s one rule** (bl-2a31): `GRADLE=` outright,
else `PATH`, else the newest bin distribution under the wrapper's own dists
cache. `make apk` and `scripts/deploy-phone.sh` both call it; they carried two
spellings of it once, and the one in the target a fresh checkout runs first was
the incomplete one.

## 4. Module map

One row per module, the same discipline as yog DESIGN §12: anything projected
≥200 lines is pre-split at design time.

| module | role | status |
|---|---|---|
| `src/frame.rs` | REMOTE §3 framing, bytes only | landed (bl-c747) |
| `src/hello.rs` | REMOTE §3's version preface: state, confirm, and the one fail-closed sentence | landed (bl-93e3) |
| `src/hello/version.rs` | the ledger of every bump, and the re-export of the constant `build.rs` compiles out of the repo-root `PROTOCOL` file — split off (bl-5070) because the preface exchange and the changelog of what moved the number are edited for unrelated reasons and together sit in the ≥200 band | landed (bl-5070) |
| `src/codec/request.rs` | the gesture codec's decode side — the inverse the corpus is replayed through | landed (bl-93e3) |
| `src/ledger.rs` | §2.1's edition ledger: the floor, this build's edition and the post-floor stamps `build.rs` compiles out of the vendored corpus, and the one reading a control spends — *could this server have said that field at all* | landed (bl-93cd) |
| `tests/conformance/ledger.rs` + `conformance/editions.rs` | the same ledger read as data, and REMOTE §3.2's two replays over it: projection to every edition of this major, and word mutation over every string a reply carries | landed (bl-93cd) |
| `corpus/` + `tests/conformance/` | the vendored wire conformance corpus and its replay: the decision table over every shape, in both directions | landed (bl-93e3) |
| `src/codec/start.rs` | the §8.1 start family: stage a conversation, fire it, and the prepared body carried whole between them | landed (bl-b64e) |
| `src/codec/follow.rs` | REMOTE §5.5's frame — what landed since the frame before — and the server's own fold that reassembles a held read from them | landed (bl-4822, the fold bl-8e3c) |
| `src/seat/lane.rs` | the two held reads beside the pass (§14.1): a reader parked per lane handing frames down the worker's own channel, tended by every pass, hung up by a socket shutdown | landed (bl-8e3c) |
| `src/seat/pass/adopt.rs` | what a lane's frame means to the standing: the attention fold that replaces, the follow fold that appends, and the end of a stream | landed (bl-8e3c) |
| `src/seat/pass/publish.rs` | the one builder every published snapshot goes through, whether a pass or a frame publishes it | landed (bl-8e3c, out of `pass.rs`) |
| `src/rows/wounded.rs` | the settled-failure notice as a row (REMOTE §9.16): the class, the remedy on the refusal arm, and no row for `none` | landed (bl-8e3c) |
| `src/codec/follow/window.rs` | the follow lane's tool window (REMOTE §5.5): one type for a transition and a call, the merge by `tool_use` that folds one into the other, and the two statuses that are a field's presence rather than a verdict — the capture's exit code, and the hold (bl-5070) | landed (bl-ee21) |
| `src/codec/proposals.rs` | the learning loop's veto (REMOTE §9.22): a staged config patch as a row, the reading beside the listing, and the two-word verdict read strictly | landed (bl-5070) |
| `src/live.rs` + `src/rows/windowed.rs` | where the lane meets the record: the prose gated on the flight that opens it, and a window row minted only for a call no committed block names yet | landed (bl-e3d1, the window bl-ee21) |
| `src/codec/pick.rs` | the provider/model family: the two per-workspace reads and the pick that states an assignment whole | landed (bl-0267) |
| `src/codec/pick/face.rs` | what each control on the row SAYS: the pick, then the workspace's assignment, then the control's own name — pure, host-tested | landed (bl-809d) |
| `src/codec/pick/machine.rs` | the machine level: each provider row's machine read off the row's own `client` and `row` keys — never off its name — the two menus that makes, and what the selectors are aimed at — pure, host-tested | landed (bl-5e0b, §25; the keys bl-7df4) |
| `src/codec/pick/knob.rs` | what the selected provider's row will TAKE, and the sentence a dark knob answers a tap with — three reasons, three instructions, none of them derived from a model name — pure, host-tested | landed (bl-0691, out of `pick.rs`) |
| `src/seat/options.rs` | what the selectors offer AND what the workspace is set to, held as the server's own envelopes and painted under the workspace they were read for | landed (bl-0267, bl-e9f9) |
| `src/shell/controls.rs` | android-only: the controls row under the composer — where it sits, what it drops when the focus moves, and the one listing read it asks for | landed (bl-0267, one row bl-0691) |
| `src/shell/controls/chip.rs` | android-only: which controls the row has, what each is showing, and how wide it would like to be — the row's vocabulary, split from the row itself | landed (bl-0691) |
| `src/shell/controls/stops.rs` | android-only: the three acts on a turn already running, each shown by the server's own gate on the row | landed (bl-0691, out of `controls.rs`) |
| `src/codec.rs` + `codec/{fields,ws,conv,transcript,reply}` | the chat-loop slice: encode message/workspaces/conversations/transcript, strict decode of their replies; spellings pinned to the server byte for byte | landed (bl-fe33) |
| `src/help.rs` | the op table, vendored and compiled in (§13.14): one reader, two consumers — the parity roster folds over it and the help screen paints it | landed (bl-3685) |
| `src/update.rs` | the release channel's decision (§20): is a published release newer than this build, and which asset under it is the APK | landed (bl-7a68) |
| `src/shell/update.rs` | android-only: three statics into `dev.yog.Update` and the roster's one update row | landed (bl-7a68) |
| `src/codec/clients.rs` + `src/codec/lineages.rs` | which machines may execute for a workspace, with the two lifetimes one row carries, and the config lineages its `governing` half names | landed (bl-3685) |
| `src/shell/screens/world/clients.rs` + `world/help.rs` | android-only: the machines roster (§13.14), the one surface with no control at all, and the op table beside it | landed (bl-3685) |
| `src/codec/fleet.rs` | the two armings (§13.13): the four spellings, the word each takes, and what the one shared receipt MEANS read against the op that earned it | landed (bl-477e) |
| `src/seat/acts/fleet.rs` | the arming posted, and the one place in this crate where a SUCCESS earns a sentence because no read here would show it | landed (bl-477e) |
| `src/shell/screens/world/fleet.rs` | android-only: the fleet screen (§13.13) — four controls in two bands, a cap stepper, and no read at all | landed (bl-477e) |
| `src/codec/candidates.rs` + `candidates/act.rs` | the n-candidate path (§13.12): the science row whose `handle` says which act it earns, the two handle acts, and the fan that carries a prepared body | landed (bl-2f17) |
| `src/seat/acts/candidate.rs` | the two handle gestures and the fan's three-leg chain — stage, spread, fire each — with the two receipts worth a sentence on success | landed (bl-2f17) |
| `src/seat/worker/spend.rs` | what one command does, split from the loop that spends it | landed (bl-2f17, out of `worker.rs`) |
| `src/seat/worker/after.rs` | the re-reads that make an act's effect visible, every one of them swallowing its failure — split from the read folds on the seam `fold.rs` stated in its own words | landed (bl-99fd, out of `fold.rs`) |
| `src/shell/screens/world/candidates.rs` + `candidates/acts.rs` | android-only: the candidates listing (§13.12) — the pick, the three acts on its foot, and the stepper the fan takes | landed (bl-2f17) |
| `src/codec/files.rs` | the worktree read (§13.15): the listing whose `worktree` flag is the discriminant, and the bounded-file preview both work-review answers carry | landed (bl-5a56) |
| `src/codec/workdiff.rs` + `workdiff/file.rs` | one diff row, read wherever it arrives — its own answer or a science row's `diff` column — with the state token read because it decides the fields; and the `file` parameter that asks for one patch | landed (bl-5a56) |
| `src/seat/asks/review.rs` | the two work-review reads, each carrying the parameter it was asked with into the value, because neither answer echoes it | landed (bl-5a56) |
| `src/seat/model/reads.rs` + `model/acts.rs` | the handles the frame sends, split on the boundary's own grammar: what it asks for, and what it says | landed (bl-5a56, out of `model.rs`) |
| `src/shell/screens/files.rs` + `screens/preview.rs` + `screens/world/work.rs` | android-only: the worktree listing one depth behind the transcript, the churn listing on the aimed band, and the one painter for the bounded file both of them show | landed (bl-5a56) |
| `src/shell/app/fields.rs` | the three ids that are an egui widget id and the IME bridge's address for one field | landed (bl-5a56, out of `app.rs`) |
| `src/codec/records.rs` + `records/{agent,steps,step,spine,inbox}.rs` | the conversation's machinery (§13.11): six shapes read as ONE value carrying the conversation it is about, and the four fields that ride through unread with a reason apiece | landed (bl-146b) |
| `src/codec/ask.rs` | the ask half of the boundary's grammar, on the seam `codec::request` already reads the wire by | landed (bl-146b, out of `codec.rs`) |
| `src/codec/reply/decode.rs` | how one reply body is READ, split from the vocabulary it builds | landed (bl-146b, out of `reply.rs`) |
| `src/seat/asks/records.rs` | the records screen's reads: the five an opening asks, the one a picked row posts, and the first failure standing for all of them | landed (bl-146b) |
| `src/shell/screens/records.rs` + `records/parts.rs` | android-only: the records screen (§13.11) — the picks, and what each of the six halves says | landed (bl-146b) |
| `src/symbol.rs` | the QR symbol this seat draws (§13.18): a registration URL's module matrix at level M, and the whole-device-pixel pitch rule — pure, and proved by a round trip through the decoder this app already links | landed (bl-2ee8; the URL, bl-f51c) |
| `src/codec/offer.rs` + `src/seat/acts/offer.rs` | §13.18, REMOTE §15.1: the four ops — `offer`, `offers`, `approve`, `decline` — what a pending row says and whether it may be approved, the surface's one value (`Pending`), and the acts with the re-read behind each | landed (bl-f51c, in place of `codec/enroll.rs` and `seat/acts/enroll.rs`) |
| `src/shell/screens/world/admin/offers.rs` | android-only: the offers surface — the minted URL as text and as one mesh, the pending rows re-read while it stands, and approve (dark until proved) and decline under each | landed (bl-f51c, in place of `admin/minted.rs`) |
| `src/codec/login.rs` | the sign-in family (§13.19): the act's spelling, the held read's, and the fold a frame is absorbed onto — lines append, `authorize` is replaced by every frame, and the frame carrying an `outcome` is the last | landed (bl-5a41; `authorize` bl-ee2d) |
| `src/codec/reply/kind.rs` | the word each answer is spelled with, split from the vocabulary it names | landed (bl-5a41, out of `reply.rs`) |
| `src/seat/pass/login.rs` | the third held lane's whole state (§13.19, §14.1): which run the glass watches, the fold keyed on the LANE that fed it, and the stop condition — a run that settled | landed (bl-5a41) |
| `src/seat/acts/login.rs` | the sign-in posted, and the second act in this crate whose ANSWER is a value: the receipt IS the tail's first frame | landed (bl-5a41) |
| `src/shell/screens/world/signin.rs` | android-only: the sign-in screen (§13.19) — the provider rows, the act on each, and the held tail under the one being followed | landed (bl-5a41) |
| `src/shell/screens/world/signin/finish.rs` | android-only: under the tail of a run waiting for a code (§13.19), the door that opens its address in the phone's browser and the paste field whose send is `login` with `code` | landed (bl-ee2d) |
| `src/codec/admin.rs` + `admin/act.rs` | the admin family (§13.17): the three config destinations this seat spells and the refusal the other two earn, the two halves of `marks`, and the five acts whose address is inside the choice | landed (bl-f645) |
| `src/seat/asks/admin.rs` + `src/seat/acts/admin.rs` | the two reads, each carrying the subject it was asked about because neither answer echoes one; and the five acts in the three receipt shapes they earn | landed (bl-f645) |
| `src/shell/screens/world/admin.rs` + `admin/acts.rs` | android-only: the admin screen (§13.17) — the destinations as controls, the editor a read seeds once, and the unmaking on a band of its own | landed (bl-f645) |
| `src/shell/app/running.rs` | android-only: what this launch IS — the reboot that re-reads the derivation, the material directory, the seat model and the identity line, split off (bl-5070) where `app/fields.rs` drew the same seam | landed (bl-5070) |
| `src/shell/screens/world/admin/proposals.rs` | android-only: what a reviewer has staged (§13.17) — the listing under the destinations, the whole diff under the listing, and the settle band whose reject half is armed | landed (bl-5070) |
| `src/codec/fork.rs` | the attempt's envelope (§13.16): its own shape rather than a `RowAct`, and the two narrowings inside it — no pinned skill, and a ref that is never empty | landed (bl-99fd) |
| `src/seat/acts/fork.rs` | the attempt posted, and the read that settles a lost one: the spine the gesture was fired from | landed (bl-99fd) |
| `src/shell/screens/records/points.rs` + `records/acts.rs` | android-only: the fork points as controls — the operable notches and the `config/<name>` heads — and the foot's two acts over the two picks | landed (bl-99fd) |
| `src/codec/row.rs` | the row acts' three spellings and the `flagged` receipt (§13.5), plus the three readings the menu is built from — one roster, one home, shared by the codec, the seat and the paint | landed (bl-f97c) |
| `src/material.rs` | the seat's key material: three answers (off / half-provisioned named in full / provisioned), and `address` as a list in dial order (§21) | landed (bl-48d9; the list, bl-eb8e) |
| `src/tls.rs` | rustls client config, the provider (aws-lc-rs, §2) named never defaulted | landed (bl-48d9; provider bl-12b7) |
| `src/transport.rs` | the Seat: one connection per ask, the address list dialled in order with the endpoint that worked first (§21), each server name off the endpoint dialled | landed (bl-48d9; the list, bl-eb8e) |
| `src/transport/wire.rs` | `Wire`, the four-class failure and its two predicates: which end failed, and whether the act was written and never answered (§19.1) | landed (bl-8641, third class bl-8bd0, fourth bl-07b1, split out bl-07b1) |
| `src/test_support.rs` + `test_support/serve.rs` | tests only: openssl-minted PKI; the one-shot and scripted multi-connection mTLS answering servers | landed (bl-48d9, split bl-5a98) |
| `src/rows.rs` + `rows/{build,compacted,project,project/blocks}.rs` | the transcript's one-line row projection: the row vocabulary (class, tone, role, fold), the per-entry match and its labels, the preview/body split, and a call's whole input (`rows/call.rs`, bl-4faf) — pure, no paint | landed (bl-0ed6) |
| `src/rows/doing.rs` | the one live line a running turn with nothing in flight stands at the transcript's foot (§23 item 6), read off the focused row's `flight` and the lane's last delta — pure | landed (bl-4faf) |
| `src/rows/turns.rs` + `turns/{steps,counts}.rs` | the turn rollup: where a turn is, when its machinery folds to one aggregate line, and the census that line says | landed (bl-0ed6) |
| `src/tools.rs` + `tools/{shell,files}.rs` | what this machine can run: the built-in table, its advertisement, and the dispatch | landed (bl-d366) |
| `src/tools/bridged.rs` | the two-line answer protocol every Java bridge speaks, and the one parser that reads it — pure | landed (bl-f34f, out of `tools/ui.rs`) |
| `src/foot.rs` | REMOTE §4.2's foot set as a type: the three gestures, and no way to reach a fourth | landed (bl-2040) |
| `src/host/job.rs` | one job: run it (or refuse its `cwd`), count it, post it on its own connection; the set of ids a pushing host holds, and a swallowed post posted again rather than re-run | landed (bl-1782) |
| `src/host.rs` | the tool host's handle: what the frame holds, the standing it paints, the three-state health, and whether it is still a host | landed (bl-d366, split bl-8641, `alive` bl-8bd0) |
| `src/host/serve.rs` | the loop the worker runs: advertise, then — on a server at edition 32 or above — one pushing read held open with `holding`, every frame's job started at once (§6 *Push, not poll*), or below it the serial read, run, complete, re-assert the set — refuse a carried `cwd` (§6), and the redial matrix (§18.5): the wire always, this device's own predecessor after one hold's width, every other refusal never; and a read answered `superseded` ends the host with no dial (bl-83d3) | landed (bl-0ac8, bl-8641, bl-cc54, matrix bl-8bd0, superseded bl-83d3) |
| `src/state.rs` | the process's one live tool host (§18.1) and the endpoint that worked per identity this run (§21) — the crate's only locks | landed (bl-8bd0; `worked`, bl-eb8e) |
| `src/pocket.rs` | the pocketed foot's whole decision (§18): which devices hold their lane, and what the shade says in every state — pure, host-tested | landed (bl-8bd0) |
| `src/shell/boot.rs` (`take`) | android-only: what a host is MADE of, in the one place that makes one — reached by the activity's boot and by the service's door alike (§18.8). The DECISION beside it is `crate::pocket`, under the floor; this is glue, and the nap it hands the ladder is a line no host test takes | landed (bl-d22d, seam corrected bl-996b) |
| `src/attention/held.rs` | the held attention lane (§17.6): one lane life — dial, hold, and the first rise the server writes — folded onto rung 1's own memory through rung 1's own rule | landed (bl-b82d) |
| `android/…/Boot.java` | the device came back (§18.8): one receiver, one call, and every gate behind it is `Pocket.arm`'s | landed (bl-d22d) |
| `android/…/Lane.java` | that lane's platform half: the three gates each kept by somebody else, and the reader that turns a frame into a wake | landed (bl-b82d) |
| `android/…/Pocket.java` | the foreground service that holds the process: the `specialUse` grant, the standing notification it is required to carry, and the two acts that end it | landed (bl-8bd0) |
| `src/tools/ui.rs` | the interface tools: their advertised elements and argument reading — pure | landed (bl-1511, protocol out bl-f34f) |
| `src/tools/ui/bridge.rs` | android-only: the JNI into the accessibility service, class resolved through this app's own loader | landed (bl-1511) |
| `android/…/{InterfaceService,UiTree,Gestures,Screens}.java` | the platform service: read the node tree, dispatch a tap, type, press a system control, screenshot | landed (bl-1511) |
| `src/tools/paper.rs` | the paper tools (§16.1 rung 1): `device`, `clipboard_set`, `notify`, `open` — their advertised elements, the price each states, and the argument reading | landed (bl-f34f) |
| `src/tools/paper/bridge.rs` | android-only: the JNI into `dev.yog.Paper`, one signature built per argument count | landed (bl-f34f) |
| `android/…/{Paper,Device,Notify,Open}.java` | the paper tools' platform half: the door, the three device reads, the notification grant and post, the typed intent | landed (bl-f34f) |
| `src/tools/sighted.rs` | the sighted pair (§16.1 rung 1b): `camera` and `location` — their advertised elements, the price each states, the lens reading and where a still lands | landed (bl-b0a9) |
| `src/tools/bridged/door.rs` | android-only: the call every bridge makes — a class of this app's resolved once, a static reached by name, the descriptor built from the argument count | landed (bl-b0a9, out of `tools/paper/bridge.rs`) |
| `src/tools/sighted/bridge.rs` | android-only: the two static calls into `dev.yog.Sighted` | landed (bl-b0a9) |
| `android/…/{Sighted,Still,Shot,Lens,Jpeg}.java` | the still's platform half: the door, the three gates (grant, foreground, the scanner holding the same camera), the camera2 burst, which lens and how big, and the frame on disk | landed (bl-b0a9) |
| `android/…/{Fix,Position}.java` | the fix's platform half: the two grants and the device switch, a bounded wait over every live provider — and what one fix says, age always included | landed (bl-b0a9) |
| `src/tools/shade.rs` | the shade read (§16.1 rung 2): `notifications` — its advertised element, the enable and the retention ruling it states, and the cap reading | landed (bl-5cbd) |
| `src/tools/shade/bridge.rs` | android-only: the one static call into `dev.yog.Shade` | landed (bl-5cbd) |
| `android/…/{Shade,ShadeService,Notice}.java` | the listener's platform half: the door, the service the operator enables, the two refusals it tells apart, and one notification as the lines a model reads | landed (bl-5cbd) |
| `android/…/Span.java` | how long ago, in the unit a reader acts on — one ladder, shared by a fix's age and a notification's | landed (bl-5cbd, out of `Position.java`) |
| `src/tools/net.rs` | the `http` tool (§16.1, the net rung): its advertised element, the method and header reading, the containment rule on a saved path, and the elision that bounds an answer — pure | landed (bl-fc4e) |
| `src/tools/net/bridge.rs` | android-only: the one static call into `dev.yog.Net`, five strings wide | landed (bl-fc4e) |
| `android/…/{Net,Fetch}.java` | the request's platform half: the door, `HttpURLConnection` under the device's own TLS and trust store, the two bounds (what is held, what is streamed to a file) and a sentence for every failure | landed (bl-fc4e) |
| `src/tools/shell/kit.rs` | what a command line's environment gains when this APK packages executables (§16.1's net rung): the directory at the front of `PATH`, the device's own trust store beside it, and the empty set a build that packages nothing earns — pure | landed (bl-f22a) |
| `src/tools/shell/bridge.rs` | android-only: the one static call into `dev.yog.Kit`, asking where the links are | landed (bl-f22a) |
| `android/…/Kit.java` | the links themselves: one symlink per packaged executable, made once per process in the app's own storage, pointing into `nativeLibraryDir` — the one directory this uid may execute from | landed (bl-f22a) |
| `scripts/natives.sh`, `scripts/busybox-applets.conf` | the build recipe: pinned tarballs, an NDK cross-build of OpenSSL, curl and busybox per ABI, and the applet set busybox is configured to | landed (bl-f22a) |
| `android/…/App.java` | the two handles a tool-host thread cannot get for itself: this app's context, and whether it is in front | landed (bl-f34f) |
| `src/seat.rs` + `seat/model.rs` + `seat/tests/{reads,deposit,start,grace}.rs` | the view model's handle: the commands the frame sends and the `Snapshot` it reads back | landed (bl-5a98, split bl-dfbb) |
| `src/seat/worker.rs` | the loop that spends them: one pass, one wait, and the lanes' frames adopted inside it | landed (bl-dfbb, out of `model.rs`; the tick replaced by the lanes bl-8e3c) |
| `src/seat/pass.rs` | one pass of that loop: the standing questions, and what survives a pass the server did not answer (§13.2's grace) | landed (bl-3202, out of `model.rs`) |
| `src/seat/pass/ask.rs` | the single standing question underneath a pass — the ask, the envelope beside its rows, the CLASS a failure keeps, and the sentence a reply of the wrong kind earns | landed (bl-eec1, out of `pass.rs` at the cap) |
| `src/seat/acts.rs` | the acts the seat posts: the message deposit, the §8.1 start pair, the turn's stop and nudge, and the worker's tuning — none of them ever sent twice (§19.2) | landed (bl-de96, out of `pass.rs`) |
| `src/seat/acts/row.rs` | the three acts addressed to a conversation ROW rather than to the focus (§13.5), and the read that settles each in doubt — including the one that says out loud that none does | landed (bl-f97c) |
| `src/seat/asks.rs` | the reads a gesture asks for — the selectors' three, the search and the trail (§13.8); the two follow-class reads are the lanes' (§14.1). Split from `acts.rs` on the contract's own line: an ask re-asks freely (§19.1) | landed (bl-0267, bl-e9f9, split out bl-07b1, world reads bl-35bd) |
| `src/codec/trail.rs` | the ops trail's row: what the server did, read as its own words (`failed`, `exit_label`, `standing` since protocol 11) and classified nowhere | landed (bl-35bd, the words bl-8e3c) |
| `src/seat/acts/trail.rs` | the two acts over the server's record rather than over a place: the acknowledgement and the truncation, neither naming a row | landed (bl-35bd) |
| `src/shell/screens/world.rs` + `world/{waiting,trail}.rs` | android-only: the two surfaces that sit over the depths rather than inside them (§13.8) — the queue as a queue, the trail with its acts, and the one armed control this app has | landed (bl-35bd) |
| `src/shell/screens/world/aimed.rs` | android-only: the way in to the seven surfaces that name one workspace — one bar, seven equal chips, a short noun over each op token | landed (bl-6e8a, out of `world.rs`) |
| `src/seat/posted.rs` | what became of an act — took, refused, or in doubt — and the one wording of the lost-reply contract (§19.2) | landed (bl-07b1) |
| `src/shell.rs` + `shell/span.rs` | shell root + UTF-16 span math (the host-tested sliver) | landed (bl-c761) |
| `src/shell/place.rs` | the second host-tested sliver: which side of a control its list opens on and how tall it may be, so an opened popup lands inside the tappable area — pure, and the only half of §13.2's geometry a test can reach | landed (bl-78c2) |
| `src/shell/place/row.rs` | the third host-tested sliver: how one row of controls divides its width, max-min fair over what each control asked for — so the words that fit keep their width and the selectors are what elides | landed (bl-0691) |
| `src/shell/place/safe.rs` | the fourth: the platform's four insets in device pixels, turned into the points egui takes as its safe area — the one rectangle the whole interface is laid out in, whichever edge a system bar or a cutout takes | landed (bl-f557) |
| `src/shell/controls/drop.rs` | android-only: the drop-down that spends it — `Popup` over a button, because `ComboBox` places its list against the display | landed (bl-78c2) |
| `src/shell/{sys,inset,bridge}.rs` + `shell/app.rs` + `app/pass.rs` | android-only glue: the confined `unsafe` + entry, the JNI inset probe, the two-way IME mirror, what the shell IS and what one frame does with it | landed (bl-c761, split bl-dd7b) |
| `src/shell/screens.rs` | android-only: the screens by focus depth over the model's snapshot — the dispatch, the roster, the foot's standing, and the one list-row helper every navigation list paints through | landed (bl-5a98) |
| `src/shell/screens/banner.rs` | android-only: the one sentence that is about the WIRE rather than the screen it interrupts — the re-dial in the working accent, the failure in the error one | landed (bl-eec1, out of `screens.rs` at the cap bl-7781) |
| `src/shell/clip.rs` | android-only: the long press that copies a prose surface, and the one seam every copy in this app leaves by | landed (bl-7781) |
| `src/shell/screens/rows.rs` | android-only: the conversation list (§13.5) — its rows at their own depth under their root, their words, and the field that starts one | landed (bl-f97c, out of `screens.rs`; menu split out bl-06d3) |
| `src/shell/screens/rows/menu.rs` | android-only: the long press a row carries — the act roster, its items and the composer they spend, placed by `shell::place` like every other popup | landed (bl-06d3, out of `rows.rs` at the cap) |
| `src/shell/app/probe.rs` | android-only: the render-and-see probe (§15) — the screen this pass painted and where each control the harness must reach was painted, one named rectangle apiece, said to logcat once per change | landed (bl-243b, named controls bl-35bd) |
| `scripts/screens.sh` + `screens-walk.sh` + `screens-seed.sh` + `screens-capture.sh` | the headless emulator loop (§15): boot, install and the two gates that judge a run, beside the WALK — where to go and what each beat proves — the INSTRUMENTS that read the app and write a row about it, and the two seeds (a minted leaf of either grade, a corpus-fed cache) that put the device on a screen without a server | landed (bl-243b, the grade bl-8bd0, the instruments split bl-35bd on bl-46e6's seam, the walk split bl-477e) |
| `scripts/screens-platform.sh` + `screens-background.sh` + `screens-attention.sh` | what the platform granted and bound, and — split from it because these beats MOVE the device — the lanes that run while nobody is looking: the pocketed foot (§18), and beside it REMOTE §14's two attention rungs, the scheduled fetch and the held lane (§17) | landed (bl-b0a9, bl-fcc5, bl-5cbd, split bl-8bd0, split again bl-b82d on the subject) |
| `src/shell/back.rs` | android-only: the platform back gesture — the read, and the leave when no depth took it | landed (bl-550e) |
| `src/shell/mark.rs` | android-only: the yog mark control — the walk said in egui's primitives, toggling the configuration surface | landed (bl-387f, drawn mark bl-ff27) |
| `src/icon.rs` + `icon/arc.rs` | the application mark's generation walk, ported from the yog crate: compass-work arcs, the flat shape list, the hue drive — pure, host-tested | landed (bl-ff27) |
| `src/icon/drawable.rs` | the same walk emitted as Android `VectorDrawable` XML — the launcher icon as a derivation, pinned byte-for-byte against the committed assets | landed (bl-0b31) |
| `android/…/res/drawable/ic_launcher_{foreground,background}.xml` + `res/mipmap-anydpi-v26/ic_launcher.xml` | the generated layers and the five lines of adaptive-icon wiring that name them | landed (bl-0b31) |
| `src/shell/chat.rs` | android-only: painting one projected row — the stripe, the toggle, the two-line speaking shape, and the live fold under them | landed (bl-0ed6, bl-4822) |
| `src/shell/composer.rs` | android-only: the composer ROW — where the field stands, how tall it may grow, and the send that is THE send. The field itself is the platform's (bl-8bbb) | landed (bl-9196, split bl-4822) |
| `src/draft.rs` | the native composer field's two pure decisions: how its answer reads, and which side of the mirror moved — the field's text is the one home of the draft, and this is the rule that agrees the two — pure, host-tested | landed (bl-8bbb) |
| `src/shell/field.rs` + `android/…/dev/yog/{Field,Face}.java` | android-only: the composer's native `EditText` overlaid at the rectangle egui lays out — the three static calls that place, read and hand it a draft, and the visual language applied to a platform view | landed (bl-8bbb) |
| `src/roster.rs` | what the conversation list makes of the row fields the server carries: newest-**subtree**-first order with the server's descent kept inside each, how far a row hangs under its root, and how long ago each says it is — pure, host-tested | landed (bl-e837, subtree order + indent bl-06d3) |
| `src/roster/thread.rs` | which indent columns a row's connector carries a rule through, read off §2.3's descent because the wire carries no parent id — pure, host-tested | landed (bl-4d17) |
| `src/roster/words.rs` | what one row SAYS: the three lines, each folded to one line so a provider's clause cannot take four of them — pure, host-tested | landed (bl-4d17, out of `roster.rs`) |
| `src/shell/screens/rows/thread.rs` | android-only: one row's ink — the rails, the elbow, the box at the row's own indent, and each line elided against that box | landed (bl-4d17, out of `rows.rs`) |
| `src/live.rs` | the streaming tail's one rule: the lane's fold replaces the transcript's own tail, and at rest there is none — pure, host-tested | landed (bl-e3d1) |
| `src/outbox.rs` | the local echo and every decision about it: has this message come back in a transcript read yet, and which of the three fates it stands in (§19.2) — pure, host-tested | landed (bl-66fb, the echo itself bl-07b1) |
| `src/cache.rs` | the paint-first cache (§14): the last answered pass, stored as the server's own envelopes and re-decoded by the one decoder | landed (bl-de96) |
| `src/bootstrap.rs` | which component this device is, derived from the leaf on disk | landed (bl-7714) |
| `src/bootstrap/offer.rs` | the three bootstraps as branded choices — Lernie / Thrall / Yog — each saying what an offer of its grade makes this device | landed (bl-0d3c; the offer's prose, bl-1701) |
| `src/leaf.rs` | the DER walk over this device's own leaf: its client name and its REMOTE §4.2 grade | landed (bl-7714) |
| `src/shell/boot.rs` | android-only: the bootstrap gate — read the standing, start exactly that component, start nothing otherwise | landed (bl-7714) |
| `src/shell/enroll.rs` | android-only: the configuration surface — the three branded choices, this device's confirmation word where it has one, and the screen behind each tap | landed (bl-0d3c, generalized bl-387f; the door, bl-1701) |
| `src/shell/enroll/door.rs` + `door/work.rs` | android-only: the registration door (§5) — the URL field, `register`, `scan QR`, the outcome with its word and its wait, the carried leaf's file list and re-read; and the worker thread behind it with the one call into `dev.yog.Register` | landed (bl-1701, in place of `enroll/material.rs`) |
| `src/register.rs` + `src/register/{url,key,entry}.rs` | §5, pure and host-tested: the registration URL read strictly, the P-256 key made here and its PEM, the confirmation word (yog's vector pinned), the door's answer read and filed as `material`'s four files, the claim over a caller-supplied request, the word read back off the files, and the watch that reads approval as the answer changing | landed (bl-1701) |
| `android/…/Register.java` | the one HTTPS POST, against the platform's public web roots: no redirect, a stated length out, either framing in, 64 KiB at most | landed (bl-1701) |
| `src/scan.rs` | the QR decoder: a camera luminance frame in, the text a symbol carries out — a registration URL now (§5, §12) — plus the camera bridge's four-word vocabulary — pure, host-tested | landed (bl-d815) |
| `tests/fixtures/enroll-v33m-{symbol.txt,payload.json}` | one foreign-encoded symbol at REMOTE §8.4's own bar (1567 bytes, version 33, level M, 149×149) and the bytes it carries | landed (bl-d815) |
| `src/shell/jvm.rs` | android-only: the crate's ONE JNI plumbing — attach, this app's class loader, the pending-exception discipline | landed (bl-d815, out of `tools/ui/bridge.rs`) |
| `src/shell/camera.rs` | android-only: the five static calls into `dev.yog.Camera`, activity passed in | landed (bl-d815) |
| `src/shell/enroll/scan.rs` | android-only: the scan screen — ask, preview, throttle, decode, and the way back to the URL field | landed (bl-d815) |
| `android/…/{Camera,Session,Frames}.java` | the camera2 half: the permission, the device session, and the Y plane as bytes | landed (bl-d815) |
| `src/drawer.rs` | the drawer gesture (§23 item 1): whether a drag began within the edge and travelled far enough to open the switcher — pure, host-tested; `shell::back` reads it | planned (bl-d489) |
| `src/tabs.rs` | the open set (§23 item 2): which conversations the operator focused this run, per workspace, in the order first focused; what a focus, a close and a listing do to it — pure | planned (bl-d489) |
| `src/shell/tabs.rs` | android-only: the strip over the transcript, sideways-scrolling, standing from the second tab | planned (bl-d489) |
| `src/settings.rs` | the knob table (§23 item 11): every device-local setting as one row — key, label, sentence, kind, default — the typed `Settings`, and the two projections from and to `settings.json`, writing only what is off its default | planned (bl-d489) |
| `src/shell/settings.rs` | android-only: the settings overlay, one row per knob over its sentence, `defaults` at the foot | planned (bl-d489) |
| `src/theme.rs` | the visual language's one home in code (`docs/STYLE.md`, bl-549b): the ground and its elevation tints, the ink scale, the six state accents and the brand, the spacing, type and touch scales — pure, host-tested, and the only place a colour is spelled | landed (bl-549b) |
| `src/shell/theme.rs` | android-only: the one adapter from the language to egui — the tokens installed as `Visuals` at app start, and a `Color32` by a state's name at a paint site | landed (bl-549b) |
| `src/transport/open.rs` | a connection with its request on it — the frames left, the edition, the hang-up handle (split from `transport.rs`) | landed (bl-3d62; the punched stream's hand-back deleted, bl-eb8e) |
| `src/shell/theme/anatomy.rs` | android-only: the shapes STYLE.md §5 spells — the outline-free list row every navigation list paints through, the multi-ink line, and the chip, live or dark, laid to the width the row gave it | landed (bl-0691, out of `theme.rs` at the cap) |
| `rules/no-literal-colour.yml` | the rule that keeps it one home: no paint file constructs a `Color32` or names a palette constant of its own | landed (bl-549b) |
| `android/` | the minimal Gradle shell: manifest (INTERNET, CAMERA, ACCESS_NETWORK_STATE, POST_NOTIFICATIONS, ACCESS_FINE/COARSE_LOCATION, RECEIVE_BOOT_COMPLETED, FOREGROUND_SERVICE + FOREGROUND_SERVICE_SPECIAL_USE), games-activity trio, the OnKeyListener backspace shim, the permission-result hook routed on four request codes, the lifecycle hand-off to `App`, and the two lanes armed on resume | landed (bl-c761, bl-d815, bl-f34f, bl-b0a9, bl-fcc5, bl-8bd0) |

## 5. The trust model, and how a new device gets in: the offer (bl-ae9d; rewritten bl-1701 for yog REMOTE §15)

**The device mesh is a very-high-trust execution environment**, by explicit
operator ruling 2026-08-23. Every certificate is operator-grade within its
registrations (REMOTE §2's own words: "v1 has one human, and every
certificate is operator-grade"), and the consequence is stated rather than
implied: **one trusted device can admit another.** Workspace registration
(REMOTE §1.5) remains the only partition inside the mesh.

**This section used to say the new device never enrolls over its own
connection, and listed three channels that carried a minted leaf AND ITS
PRIVATE KEY to it** — a cable, an already-trusted device's tools, and a QR
symbol read by the camera (§11, §12). REMOTE §15 reversed the rule it rested
on (§1.4) on 2026-11-11: the carried envelope put a private key in a symbol
and on a clipboard, and a copy of it was the device. The envelope's import is
deleted from this app in the act that lands the offer, not kept beside it.

**A new device registers itself, by an offer.** In the order it happens
(REMOTE §15.1; `src/register.rs` is the whole of this end):

1. An operator on a seat that is already connected mints an offer for a
   workspace, a name and a grade. The server answers a **registration URL**,
   `https://<host>/yog/register/<code>`, good once and for ten minutes. That
   string is all that travels to the new device — by eye, by paste, or as a
   QR symbol — and it carries no key and no certificate.
2. **This device makes its own P-256 key pair** (`register::key`, `ring`) and
   POSTs the public half, as PEM, in the one JSON field `public_key`. The
   private half is written beside the leaf and goes nowhere else.
3. The door answers the workspace, the name, the grade, the address list
   (§21), the operator CA and the leaf it just signed. `register::entry`
   files them as `material`'s four files, replacing what was there — one
   device holds one leaf (§9) — each written whole under a second name and
   renamed into place only when all four are written.
4. **Both ends show one confirmation word**: six characters of SHA-256 over
   this device's public key (DER `SubjectPublicKeyInfo`) followed by the
   operator CA (DER), read five bits at a time in the alphabet
   `ABCDEFGHJKLMNPQRSTUVWXYZ23456789`. yog's vector is pinned in
   `register::key::tests` — `2LFTUR` — and the word is computable again from
   the files alone (`register::word`), so no screen has to remember it: the
   outcome screen says it, and so does the configuration surface of any
   device whose key this app made.
5. This device dials the wire with its new leaf. The server refuses a
   certificate nobody has approved, in band — and being heard at all is what
   marks the offer **proved**. `register::Watcher` makes that dial and keeps
   making it every three seconds.
6. The operator approves the row whose word matches. **This end reads
   approval as the answer changing, never as a sentence matched**: an
   operator-grade device is answered; a foot, which may never ask the
   question the watcher asks, is refused *differently*. Either ends the wait
   and re-runs the boot derivation (§9).

**The request is HTTPS against the PUBLIC web's roots, and the platform makes
it.** The device holds no operator CA yet — that is what it is registering to
get — so the door is verified the way any `https` URL is. Android keeps those
roots and its own client reads them, so the one request is `dev.yog.Register`
(`HttpsURLConnection`: no redirect followed, a `Content-Length` sent, an
answer read under either framing a reverse proxy may give it, 64 KiB at
most), and **the Rust core links no root store**: `webpki-roots`, which the
desktop seat and the foot took for this act, is not a dependency here.
`register::claim` takes the request as a parameter, which is also what puts
every line of it under the host suite. **Open, and named rather than papered
over:** a deployment with no public-certificate edge states the wire port in
its URL, and the platform's client refuses the operator CA it meets there.
REMOTE §15.2 lets the confirmation word carry the whole of the server's
authentication on such a deployment; this client — like the desktop seat —
offers no way to accept that, and the remedy there is the carried leaf below.

**Every status but 200 is one sentence.** The door answers a bare `404` for a
code that is unknown, expired or already used and does not say which, so
neither does this app: *this offer cannot be claimed … a registration URL
works once. Ask for a new offer.* A request that reached nothing spent
nothing and says that instead.

**What a stolen URL buys** is REMOTE §15.1's own paragraph: claimed first by
somebody else, this device's claim answers `404` and the operator sees a row
whose word matches nothing in front of them.

**The one route that still carries a leaf by hand**: `yog wire-certs
WIRE_LEAF` on the server's own box, and a cable (REMOTE §15.4 keeps it for a
box with no route to the door). The door's screen lists the four files and
where they go, and *check for material* re-reads them.

**What the phone durably holds** stays exactly §1's list: its key material,
and nothing else. A lost phone costs one certificate distrust at the CA
(REMOTE §4), never a history — the logs live on the server.

## 6. Tool hosting, and the one deviation from REMOTE §5.2 (bl-d366)

The phone is a **tool host** as well as a seat: it presents what it can run,
rides the `invocations` follow-class read for its next work, runs it, and
posts the capture with `complete` (REMOTE §5, §5.3). The loop is the server's
own `src/wire/host.rs` mirrored — one loop, three gestures, all of them
ordinary boundary verbs, the server never speaking first — and it rides its
own connection beside the seat model's, on the same material and therefore
the same certificate common name, which §5's refcounted presence map already
expects of one client.

**The capture is posted once, whole** (bl-3085; REMOTE §5.7, corpus edition
28). Since that edition a `complete` may carry `partial` — text appended to a
run that is not over — and a foot that posts once, with `capture`, is by
REMOTE's own sentence *"today's foot unchanged"*. This host is that foot: its
tools are short acts on the device, not a model call somebody is reading as
it arrives. The codec therefore does not spell `partial`, and the conformance
replay records it as a decision (`tests/conformance/expect.rs`,
`POSTS_ONCE`): the `capture` frame round-trips and the `partial` frame is
refused by name. What it costs is REMOTE's own bound for a foot that does
not stream — a run is held to the box's fixed limit rather than living for
as long as its asker listens.

**The surface is a type, not a convention (bl-2040).** REMOTE §4.2 minted the
foot grade after this loop landed, and states it as a closed set: *"the
tool-host gestures and **nothing else**: `advertise`, `invocations` and
`complete`. No other `Query`, no other `Action`."* `src/foot.rs` is that
sentence in the type system — it owns the transport and never hands it out, so
the general encode-any-gesture door is not reachable from the host loop and a
fourth verb is a compile error rather than a refusal at the far end. It is not
*enforcement*: the server enforces the grade with one raise at its chokepoint,
in band, naming it. What the narrowing buys is that a foot-graded phone cannot
accidentally spend a gesture its own certificate refuses.

**A seat's tool host rides the same surface**, and that is not a
contradiction: the tool-host gestures are the tool-host gestures whatever
grade the leaf carries. One code path, so the seat-with-a-host case and the
foot-only case are the same case.

**The host redials a broken channel and stops on a refusal** (bl-8641,
reversing the founding ruling). The first ruling was that a channel which
fails stops the host with the sentence that stopped it, on the argument that
reconnect policy is a statement about how a device is supervised and a thread
that silently redialled forever would hide a broken seat from the operator
holding the phone. That argument was written for a box that sits still. This
is a phone: it changes networks hourly, and one `receive: Software caused
connection abort` on a wifi transition left the host dead until the app was
restarted — the tool host of a device whose whole point is being carried
around. **What made silent redialling wrong was the silence, not the redial.**
So the standing line is a three-state fact — serving, reconnecting, stopped —
and a host climbing back says `tools: reconnecting…` with the sentence that
broke the channel, for as long as it is climbing.

The ladder doubles from one second to thirty and stays there, forever, with no
attempt count: a device that changes networks hourly has no number of failures
after which giving up is the right answer, and thirty seconds is both fast
enough to be back before the operator looks and slow enough not to be a spin.
A channel that got as far as being accepted starts the ladder over, because
the dial that just worked is not history the next one answers for. The
presentation goes with the connection that carried it, so a redial presents
again — which is why `advertised` is a fact about the channel that is up now.

**The set is re-asserted at the end of every hand-off, and a re-assertion
that WROTE is said out loud** (bl-cc54, following thrall bl-2d78 and yog
bl-66d4). Both of REMOTE §5.1's guards over the advertised set stand on this
client holding a *parked read* — a second follow-class read under one identity
is refused, and an advertisement that would change the set in force is refused
while a read is parked. Below edition 32 this loop is serial, so for the
whole runtime of a tool the device holds no read at all and neither guard covers it: a second
connection bearing this device's certificate may replace the set in that
window. Presenting again after each completion bounds the exposure to one
tool's runtime instead of forever, and it costs an idle host nothing — no
hand-off, no gesture.

**Knowing is the other half, and it is what PROTOCOL 8 bought.** The receipt
carries `wrote` — false when the server found the stored set identical and
compared, true when it changed the document — so a re-assertion that wrote is
this device being told the set it offers was not the set in force. The
restoration is automatic; being told is not. It is counted onto the standing
(`restored`) and painted beside the tools line in the words of
`host::RESTORED`, which name both readings an operator can act on — another
connection bearing this device's identity, or a server that lost the set —
because the device cannot tell them apart and guessing would be worse than
saying so. **A `true` on a channel's FIRST presentation says nothing** and is
discarded: every fresh channel, a redial's included, presents into whatever
the server happens to hold, and the ordinary first presentation writes. Only a
presentation made after work this device just did can tell a rival from a
beginning. The count does not clear on a redial — unlike `advertised` it is
not a fact about the connection that is up, it is something that happened to
this device.

**What is NOT redialled is everything the wire refused.** `crate::transport::Wire`
draws the line where the code already knows it, at the socket: a connection
that would not open, a write that did not land, a read that died are the
channel; the server declining the advertisement, a completion posted into no
slot, an answer of the wrong kind, a reply that will not decode and a version
that cannot be spoken to are answers, and none of them changes for being asked
again. A host that redialled a refusal would earn one refusal per pass forever
and put a wall of sentences where a stop belongs. **One window is on the wrong
side of that line and stays there**: REMOTE §3 rules that a peer which hung up
mid-preface is refused exactly as a peer of the wrong version, so a channel
that dies inside the preface's own round trip stops the host rather than
redialling. Narrowing it would be a client amending REMOTE, which §1 forbids;
the window is one connect away from a dial that just succeeded, and the ladder
covers everything after it.

**Push, not poll** (bl-1782; REMOTE §5.8, edition 32). The serial loop
above makes a working phone deaf: it reads, is handed everything queued, and
does not read again until every job is done. Against a server whose hello
states edition 32 or above — read off the channel's own advertisement, which
every channel opens with — the host instead, in this order:

1. presents its set, as every channel does;
2. opens **one pushing read**, `{"op": "invocations", "holding": [...]}`,
   naming every job it has taken whose final `complete` the server has not
   answered (empty on a fresh host), and keeps it open;
3. starts each pushed job **the moment its frame lands, on its own thread,
   with no limit**, skipping an id it already holds; it holds no backlog;
4. posts each result **on its own connection**, from the job's thread; a
   post that lands or is refused frees the id, and a post the wire swallowed
   hands its capture back to the loop, which posts it again (never re-runs
   it) at its next frame or next channel (REMOTE §5.6 Ruling 1);
5. ignores a heartbeat (a frame with no rows), and treats two minutes with no
   frame at all as a dead connection;
6. when the read ends on its own, opens it again with no presentation
   between — an accepted advertisement would end the read as superseded;
   when it dies, climbs the ladder, presents, and opens it again with the
   current `holding`;
7. on `superseded`, stops for good, as below 32 (bl-83d3). Jobs already
   running finish and post.

It does **not** re-assert the set after each hand-off: the read is never
closed while it works, so the window the re-assertion bounded does not exist,
and the restored notice is a serial host's alone. Below edition 32 nothing
changes, byte for byte. One loop, one predicate (`host::serve`).

What each phone hazard meets. *The network switching, or the app being
backgrounded, mid-job*: the read dies (or goes quiet for two minutes) while the
jobs, on their own threads, keep running; the ladder reconnects and the next
read's `holding` names them, so the server neither hands them out again nor
answers them in doubt; a post that failed in the same gap is posted again on
the next channel. *Android killing the process*: every thread dies with it,
and REMOTE §5.8.2's restarted host applies — the next read lists nothing,
work nothing was posted for goes out again, and the lane is at-least-once.
*The UI thread*: it only ever drains a channel without blocking
(`Host::standing`); jobs count themselves onto it from their own threads. *The
seat's poster thread for acts* (bl-2cad) shares nothing with this: the host
has its own foot connections, one per gesture.

**The deviation, and why it is lawful.** REMOTE §5.2 derives a host's
advertisement from an operator-authored `<yog-data-root>/tools.json` naming an
argv per tool, and spawns that argv. This client's deliverable is an APK:
there is no operator-authored argv on a phone and nowhere to install one, and
a config file naming executables that do not exist on the device would be a
fiction the advertisement then published. So **the table is built into the
app** (`src/tools.rs`) — the same three advertised facts per tool
(REMOTE §5.1: name, description, and the JSON Schema verbatim), projected from
that table, and dispatch to a Rust function rather than a spawn. Nothing the
wire sees changes, which is the test of whether a deviation is lawful; the
capture stays REMOTE §5.3's three facts, so every tool answers in stdout,
stderr and an exit code and nothing downstream carries a second shape.

**What is offered is bounded by what an app uid can actually do**, established
by probe on a current device rather than assumed: a shell (`sh -c`, under this
machine's own 60-second bound, terminated and reported as the shell's own
`timeout` verdict), and file read / write / list.

**The paper tools are the same sentence answered four more times** (§16.1,
bl-f34f): `device`, `clipboard_set`, `notify` and `open` need no platform
service at all, so what bounds each is one OS rule, and each rule was read
before the tool was advertised rather than after. The clipboard WRITE is
allowed with no focus and no permission — AOSP's own
`ClipboardService.clipboardAccessAllowed` reaches its focused-window and
default-IME tests only under `OP_READ_CLIPBOARD`, while its
`OP_WRITE_CLIPBOARD` arm is *"Writing is allowed without focus"*, unchanged in
every branch from android10 to main — which is why there is a
`clipboard_set` and no clipboard read (§16.1's refused shapes). `notify` meets
the API 33+ runtime grant and `open` meets the API 29+ background-launch
refusal, and both ask BEFORE they act rather than reporting success for a call
the platform silently dropped: a background `startActivity` throws nothing and
logs one line, which is exactly the shape that would make a tool a decoy.

**The sighted pair is the same sentence answered twice more, one rung up**
(§16.1, bl-b0a9): `camera` and `location` cost a runtime grant, so what bounds
each is an OS permission the operator holds and can revoke, plus a foreground
fact the platform enforces itself. Each asks before it acts and refuses in band
naming the one act that lifts the refusal, and each states that price in the
description a model reads. `camera` answers a **path** for `screenshot`'s
reason, and `location` answers a fix's **age** beside its accuracy, because a
position with no age is the one shape of this pair that could mislead while
looking like an answer.

**The shade read costs a service the operator enables, and keeps nothing**
(§16.1 rung 2, bl-5cbd): `notifications` reads what this phone is currently
showing — app, age, title, text — through a `NotificationListenerService`
whose enable is a settings act rather than a permission an app may ask for.
That shape is the point: it answers the read want `READ_SMS` would otherwise
be asked for, at one act the operator can revoke, where the SMS pair is
hard-restricted and its send half has no undo. Three rulings ride with it and
each is written where it is met. **The grant is all-or-nothing** — a listener
sees every notification on the device or none — so there is no per-app filter
in this app, which would advertise a narrowing the OS does not enforce and be
§16.1's refused per-tool toggle screen wearing another hat. **Nothing is
retained**: the service overrides neither the posted nor the removed callback,
holds no history, writes no file and logs nothing (logcat is device-wide), so
every answer is the platform's own `getActiveNotifications` at the moment of
the call — and the cost of that, a dismissed notification being gone and an
unwatched moment being unanswerable, is stated in the description rather than
papered over with a buffer. And **it is read-only**: a bound listener may also
dismiss a notification and fire its buttons, and neither is built at this rung.

**The net rung costs no platform service either, and buys the one thing this
device could not do at all** (§16.1, bl-fc4e). Until it landed a model on this
phone could drive the glass, take a still and read the shade, and could not
fetch a URL: Android's `toybox` carries no `wget` and no `curl`, so the shell
tool had a network and nothing to spend it with. `http` is the direct verb —
one request through `HttpURLConnection`, which on Android is the platform's
own client, so **TLS is the device's**: its trust store, its roots, whatever
CA the operator installed. Nothing here ships a certificate bundle that could
go stale, and the honest other half is stated in the description a model
reads — this tool can never be more permissive than the phone, so a host
Android will not trust is a refusal carrying the platform's own sentence.
**The answer is bounded and the file is not**: the capture is cut to a stated
cap with its head and tail kept and the middle named, `read_file`'s shape for
`read_file`'s reason, while `save_to` streams the WHOLE body into this app's
own storage and answers the path. That path is what makes the rung reach
further than a read — `open` hands it to Android, which is how a downloaded
APK reaches the installer for the operator's own tap, and it is why `save_to`
is contained to the app's storage in this crate rather than left to the
platform's `EACCES`: a refusal that teaches is the corpus's rule.

**The interface tools need a platform service, and enabling it is the
operator's act** (bl-1511, and §5's trust model unchanged): an app uid cannot
screenshot — `screencap` wants a signature-level permission — and cannot see
another app's views at all. An `AccessibilityService` carries reading, gesture
dispatch and screenshots in one place, and the app never grants itself
anything: the operator turns it on in system settings, or a trusted device
does it over the physically attached debug bridge, the same channel that
carries this seat's key material. **Sideloaded apps meet a second gate** —
Android's restricted-settings block silently reverts the enable — and lifting
it is one more act on that same cable (`appops set … ACCESS_RESTRICTED_SETTINGS
allow`), recorded here because the failure presents as a setting that will not
stick rather than as a refusal.

**An operator who upgrades rather than installs fresh meets both again**
(bl-7f12): the service is enabled per class name, and the class moved with the
rename (§9). Today that is moot — the `applicationId` moved too, so every
install is a fresh one — which is exactly why it is written down now, before it
stops being moot.

The five are `ui_read` (the node tree in front, as text — the form a model can
act on), `ui_tap` (a coordinate, or the first clickable node matching text),
`ui_type`, `ui_key` (back / home / recents / notifications / quick-settings)
and `screenshot`. **A screenshot answers with a path, never the image**: a
capture is text (REMOTE §5.3), and encoding one would be this client adding a
shape to the boundary. They are advertised whether or not the service is on,
because an advertisement is a fact about what this machine offers and being
able to act is a fact about right now — two tables would put a right-now fact
into a durable document, which is the defect §5 was amended to remove; a
disabled service refuses in band with the sentence that names the fix.

**One JNI trap, paid for once:** a thread the JVM did not create resolves
class names against the SYSTEM class loader, which knows nothing an APK
shipped — so `FindClass` from the tool-host worker throws
`ClassNotFoundException` for this app's own class. The application object's
own loader is what resolves it, and one global reference to the result
outlives the attach that found it (`src/tools/ui/bridge.rs`). The honest limits are written into the descriptions a model
reads — REMOTE §5's containment paragraph in this client's own terms: what
runs here runs as this app's user, and the design does not claim otherwise.

**The worktree lane ends here, in a refusal (bl-0ac8).** PROTOCOL 2 added
REMOTE §5.4's lane: an advertised entry may carry `"subject_cwd": true`, and
the server then routes a bare granted name to the one client of the workspace
that both advertises it and consents, putting the conversation's resolved
working directory on the invocation as `cwd`. §5.1 puts enforcement on the
advertiser in as many words — *"it stays checkable because the box that stated
it is the box that enforces it (thrall refuses a carried cwd against an
unconsenting entry, in band, naming the key)"*.

**This device consents to nothing, and cannot.** The deviation above is why:
dispatch is a call into a Rust function, not a spawn, so there is no directory
to run *at* — `tools::tool` has no consent parameter, and every advertised
element rides without the key (which is what "absent reads false" is for). The
subject reason stands behind the mechanical one: a phone rarely holds a
conversation's worktree, and the box that does is the co-located thrall §5.4
already names as the normal install.

So `crate::host` refuses **every** invocation carrying a `cwd`, in band, with
the capture's three facts: exit code `tools::UNCONSENTED`, empty stdout, and a
sentence naming the key, the tool, the directory that was not entered, the fact
that nothing ran, and the two ways to get the work done. Its own exit code
rather than `BAD_INPUT`'s, because the arguments were read perfectly and
nothing the model wrote is wrong — the two failures have different fixers.

A blanket refusal is lawful only while nothing can consent, so that is an
**invariant with a test** (`tools::tests`), not an assumption: no advertised
tool may state `subject_cwd`. The day a dispatch here can honour a directory,
that test fails and names the check to change — one fact, and the check is its
consequence rather than a second copy of it. Refusing rather than dropping the
field, because a `cwd` silently ignored leaves both ends believing a tool ran
in the conversation's worktree when it ran wherever this app's uid happened to
be, which is the quiet miss the whole lane exists to exclude.

**The table is host-testable and is tested.** It is ordinary Rust over the
standard library, so the same code the device runs is the code the suite runs;
a tool whose behaviour only the phone could witness would be a tool nothing
verifies.

## 7. The chat screen, and where its mechanics live (bl-0ed6)

**Superseded in part by §22** (bl-bf74): the gutter, the trail, the knob row and the panel (§22 items 1, 4). Where they disagree, §22 wins; this section stays as the record.

The transcript is painted the way the window paints it — collapsing
included — because a tool-heavy conversation is unreadable at a phone's width
without it, and because two clients of one server showing the same
conversation two different ways is two readings of one fact.

**The projection is pure and the paint is thin, and that seam is the point.**
`src/rows/*` turns decoded entries into rows — the label, the collapsed
one-line preview, the expanded body, whether the row folds at all, and the
turn rollup that replaces a finished turn's machinery with a single census
line. It is ordinary Rust with no egui in it, so all of it sits under the
100% floor and the mechanics are verified without a device;
`src/shell/chat.rs` maps a row's `Tone` and `Role` to hues and draws it. A
row is a **block**, not an entry: a model message that says something and
then calls two tools is three rows.

**The knobs say what they do, and they sit away from the way out**
(bl-f165). They are *show full response* and *show intermediate steps* — the
operator's words for the two classes, not the projection's — right-aligned in
a row of their own under the bar. Left-aligned they sat a thumb's width from
the back control, which is the one gesture on that screen that throws away
where you are; the gap IS the feature. §13.2's touch floor applies to a
checkbox exactly as to a row: the floor is spent as the row's own height and
as the minimum interact size inside it, so each knob is a target rather than
a glyph. Both fit one right-aligned row down to a 320-point display
(measured: 295 points of controls in 300 of content).

**Expansion is derived, never stored** (the desktop's own rule): a row is
expanded when `(in-flight OR its class's knob) XOR the operator flipped it`.
So the override set holds *flips* rather than states, a row that appears
mid-frame is already in its configured state, and a tool call that completes
returns to it with nothing to invalidate. The two knobs are policy and the
flips are viewport ephemera — durable per-seat state belongs on the server
(REMOTE §7) and is a later ball, so the phone keeps neither.

**The spellings are the desktop's, byte for byte** — the glyphs, the
`· N chars` size hint on a folded tool result, the compaction sentence built
client-side from the counters that crossed the wire, the 160-character
preview cap. They are asserted in this crate's own tests, so a divergence is
a red test here rather than two clients that disagree in front of an
operator.

**A delivered row is headed by the sender's NAME where it wears one**
(PROTOCOL 17, yog bl-6661, bl-ee21). The framing sender is the filename's
origin token — the addressing key litany's inbox scan derives from — so every
message a child sent was headed by sixty characters of timestamped hex, which
on a phone is the entire width the header has. `sender_name` rides beside it,
present exactly when the sender is an agent wearing a name, and the header
takes the name while the ROLE keeps reading the id: `user` is a reserved sender
token and a display name is not one. The same pair arrives on the records
screen's undelivered mail as `from_name`, read back through `Mail::speaker` —
a reading in the codec rather than a fallback chain inside a paint file.

**The chat shows the tool window, and only what the record is behind on**
(REMOTE §5.5, PROTOCOL 15, bl-ee21). The follow lane gained `tools` beside the
prose — two transitions per call, `input.json` landed and `output.json`
returned — because a conversation administering a MACHINE says almost nothing
in prose while it runs eight commands on two boxes, and the box is precisely
the thing an operator cannot inspect afterwards. On this seat the transcript
read already carries every committed call, so the lane is not a second source
for them: `crate::live` paints a window row only for a call no committed block
names yet, which is the same structural dedupe the tail has (replace what the
record carries, add only what it does not) keyed on the `tool_use` id both
sides share. The row wears the committed block's own words — `⚙ <tool> —
running` — so one call reads one way on either side of the commit, and a
closed one states `exit <n>` and claims nothing about it: §5.5 puts no verdict
on this lane, and a hue read off the number would be this seat deciding what
an exit code means. The name carries the machine already (§5.1 presents a
routed tool as `<client>_<tool>`), so *where* a command ran needs no join.

*(The three paragraphs below, on the held transition, are retired with it at
PROTOCOL 20, bl-d560: the lane's entry carries no `held`, `codec::Tone` is
back to the wire's six and the catch-all, and no row or band answers a call.
§13.7's note; kept as the record.)*

**And the one call the window exists for was the one it could not carry**
(PROTOCOL 18, yog bl-58bb). The window's two entries come off the pair of files
litany lands — `input.json` as a call is dispatched, `output.json` when the
capture returns — and a call the capability control PARKS is parked before the
executor is entered, so it lands neither. The lane therefore reported the
conversation at rest and ended the stream at the exact moment the operator was
the thing it was waiting for; on a foot lane every call to a non-shell tool is
held, so that was most of the conversation. `held` is the control's own
sentence about the call, and its **presence** is the status — the discipline
`exit_code` already carries on the same entry.

**A held row wears the attention accent, and it is the only tone this
projection asks for that the wire never spells** (STYLE.md §3: *a parked call
held for an answer*). `codec::Tone` gains a seventh variant no token maps to,
rather than a second enum beside it: the wire's table is what a frame is read
against and it still has six entries, so a frame cannot produce it, and one
type is what keeps a locally derived hue and a decoded one meaning the same
thing to the shell. The row reads `⚙ <tool> — held for you`, its payload is the
control's sentence — carried unrewritten, REMOTE §8.1 — and the command it is
about opens under the fold, one tap away. It auto-expands like a step in
flight, because a row that is asking for you, folded shut, asks for an answer
to something the operator cannot see.

**The band answers it and this row accounts for it, and that is not two
readings of one fact.** The capability band under the composer (§13.7) is the
ACT, addressed at the focused conversation and painted off the QUEUE read; this
row is the transcript's record of the same call, in the timeline, off the
follow lane. One is where an operator decides; the other is where they were
already looking.

**And the prose half is gated on the flight that opens it, not on the step.**
The lane's subject moved with the same bump: a follow read follows a STEP, so
it stays open through the tool phase — with the settled call's words still in
the seat's fold, while the server's own tail stops at exactly that moment
(`live_tail` is gated on `InFlight`). Painting the fold on any flight would
therefore put the committed answer on the glass a second time for as long as
the commands run, which is bl-e3d1's defect returning through a widened lane.
So the two liveness readings §5.5 tells apart are read off the row's own
`flight`: `Inference` opens the prose, any flight at all opens the window,
and at rest there is neither.

**One deliberate difference, and its reason:** the desktop pulses an
in-flight row's colour. A phone repaints on a budget it is also spending on
the IME mirror, so the label says `running` and the hue holds still.

**The conversation list takes its ink from the same map (bl-ef9a), and that is
how a provider refusal becomes visible here at all.** yog bl-b43b named a wound
with no badge of its own: a conversation refused at the provider rung comes to
rest `stopped` — the badge set is frozen at four (REMOTE §5.1 #9), so it wears
the word an operator's own `/stop` owns — with an empty transcript and an
empty-stderr trail row. Upstream's answer was to say **which way** the rest came
about at every passive surface, and the half that reaches this seat is the
roster row's `tone`: `bad` for a refusal, `weak` for a start whose driver has
written no branch yet. The `refused` boolean itself rides `reply/agent`, and
`reply/attention` carries the signal word; both are shapes this codec does not
read, so `tone` is the whole of what the phone can see and it was being decoded
and dropped one function short of the screen. It now colours the row's label
through `shell::chat::tone_hue` — one map, two surfaces, because a hue meaning
one thing in a list and another in a transcript would be two colour
vocabularies inside one app. Upstream's own words for why a list is the place
this matters: *"the roster is the operator's one passive sighting of it — a
list where the two read identically is a list that cannot be scanned."*

*Amended by §23 item 15: the tail says the model id (`<model id>`, `<model
id> (thinking)`), not the conversation's name.* **The growing answer is the
speaking agent's own row, and there is exactly
one of it** (operator ruling, bl-e3d1). The server writes the tail into the
transcript itself as a streaming entry, so a cadence read already carries
one; the follow lane below then carries the same answer as it is written.
Painting the lane's fold *beside* the transcript put the same words on the
glass twice, and the projection labelled its row `live:` — a word that is not
a speaker, in the speaker's seat, which §13.3 does not allow. So: the tail
wears `<speaker>:`, exactly as the settled turn it becomes will, and the lane
**replaces** the transcript's own streaming entry rather than adding
anything (`crate::live`). That makes the dedupe structural instead of a
content match — when the read stops carrying a tail there is nothing to
replace and nothing to dissolve — and it gives the flight-end half of the
same defect one answer: **at rest there is no tail at all**, whatever the
response file still holds, because the row's own `flight` is the gate the
lane already obeys.

**The world is re-read at cadence; the answer being WRITTEN is held open
(bl-4822, amending bl-2842; held since bl-8e3c, §14.1).** `seat::pass::fill`
still asks `workspaces` → `conversations` → `transcript` on every pass of the
worker's own clock, and a gesture still wakes it immediately. While the
focused conversation's row states a `flight`, the pass keeps a `follow` lane
standing beside it and the worker folds each frame onto the tail as it
lands, so arriving text appears at the server's write cadence. The turn's end
drops the fold — the finished answer arrives as an ordinary transcript row,
and a fold left standing under it would be the same words twice.

**The lane is held, and the section that used to say otherwise is §14.1.**
Until bl-8e3c this paragraph read the lane one shot at a time on REMOTE
§5.5's words about a read that starts holding nothing, and priced holding at
three things — a second socket, a second thread, the real append fold. The
premise was wrong about the intake rather than the ask: the wire holds a
follow-class read for thirty seconds, so the one-shot read was blocking a
step at a time and decoding the final append alone. §14.1 records the
ruling, and pays or dissolves each of the three.

**Two things were measured before choosing, and both narrowed it.** Reading
the *transcript* faster is what the lane exists to prevent: upstream measured
the whole-text frame at 20x amplification, quadratic in the answer's length,
and a transcript re-read is that cost with the whole conversation attached —
a follow read is bounded by the answer in flight. And smoothing the SCROLL
alone buys nothing, because the jump is the chunk rather than the mechanic:
egui's `stick_to_bottom` already follows content exactly, already unsticks
the moment a hand scrolls up and re-sticks when the handle returns to the
bottom (its own documented contract), which is precisely the behaviour this
section asks for. So the arrival rate was the thing to fix.

**The hazard the corpus cannot see, kept because it is still true.** What
changed upstream is not the lane's spelling but its meaning: a follow frame
carries *what landed since that read's previous frame*, and the rule is one
line —

> *"Absorb every frame of a read, in order, onto an empty fold. What you hold
> after the last frame you have received is what you paint."*

The frame body is byte for byte what it was, so **nothing mechanical here can
notice**: the corpus ledger records field paths and types, no version bump was
forced, and a green conformance run says nothing about it. That is why the
decision lives in a place a person reads — the `follow` note in
`tests/conformance/expect.rs` carries it, and `transport::Seat::answered`
carries the trap at the line that would spring it, because it decodes
`stream.last()` and the last frame of an append stream is the final delta
alone. Since bl-8e3c this seat implements the rule (`Stream::absorb`, the
server's own fold) and holds the door: `Seat::hold` is what a lane parks on,
and `answered` is for the one-frame answers only.

The tool host's `invocations` read (§6) is follow-**class** and is not this
lane: it holds a connection open, but its answer is one frame of rows rather
than a text fold, so §5.5's rule does not reach it.

## 8. Starting a conversation (bl-b64e)

**Superseded in part by §22** (bl-bf74): the send control and where the start's field stands (§22 items 3, 7). Where they disagree, §22 wins; this section stays as the record.

A client that can read every conversation and speak into one, and cannot make
one, is a chat app whose first screen is a list you can only watch. The
boundary already has the act and the wire adds nothing (REMOTE §3): §8.1's
start family is `prepare` — everything a new conversation needs before it is
prompted — answering a **prepared body**, then `prompt`, which carries that
body back with the goal and fires it.

**The prepared body rides through this client whole.** Every field is carried
rather than re-derived: it is the server's own statement about what was
staged, and a client that recomputed one would be inventing world state it
does not own and would drift the first time the server's policy moved.
`binding`, `lineage` and `role` cross as **real nulls** — the field is present
and its absence is the value — so what came off the wire goes back on it
unchanged.

**`role` is the one field of that body a SEAT is meant to write** (PROTOCOL
18, yog bl-9ced): `prepare` answers null — litany's `worker`, spelled as an
absence exactly as `lineage`'s default is — and a seat that wants a planning
conversation deposits the same body back with `"role": "planner"`. This client
carries the null and writes none, and the reason is not scope: **the honest
list of roles a workspace declares is not a read on this wire.** `reply/roles`
answers which roles are ASSIGNED a provider and a model, which is a different
set from the ones the governing commit declares, so a chooser built from it
would silently omit exactly the role somebody came here for — and a control
that cannot name its options is worse than none. bl-045b is the exit and names
what it needs first.

**One rung, and the other two are not omissions.** The bare rung is the whole
slice: a phone is not where a work directory is chosen or a ball is bound. The
richer rungs grow here when a surface on this device needs them, which is the
rule the codec has kept since it landed. (Narrowed by §16.2 under the
full-seat ruling: the ball pane, bl-d587, is the first surface named as
needing the ball rung — the growth rule stands, and it now has a customer.)

**Two gestures on the wire, one act at the glass.** The staging and the firing
are one thing to the operator — a sentence typed into the field at the bottom
of the conversation list — so the seat model runs both and the composer knows
nothing about the pair. That field shares the chat composer's widget id
deliberately: only one of the two is ever on screen, and the IME mirror
addresses exactly one field by that id (bl-014e).

**The field carries a send control (bl-9196).** Enter is not a control a
phone can be promised — the IME's action key is the keyboard's to interpret,
and a message that can be typed but not sent is a chat app that does not
chat. The composer row pairs the field with a button on both screens (one
shared helper, `shell::chat::composer`), and since bl-56d6 the field is
multiline — enter is a newline because the field is DECLARED multi-line to
the IME (§3, bl-6850: the flag is what turns the action key into a return
key, and without it the IME committed no newline at all), which is also what
a phone composer does with enter — the field grows to a cap and scrolls
inside it, and the button is the one send.

**The FIELD's own resting height is the touch floor** (bl-01a6). A `TextEdit`
at rest is one text row inside a two-point margin — nineteen points of box,
which at the bottom of a forty-four point band read as a thin line pressed
into a corner, and is not a target a thumb can hit. The operator's word for
it was *super tiny*. So the field carries padding derived rather than chosen:
half the difference between §13.2's touch floor and one line of body text,
above and below, which makes the resting field exactly the floor and centres
the hint in it instead of sitting it on a baseline. Derived, because the line
height is the platform's — a device with larger text gets a larger field, and
the floor is never the thing that gives. The text was always the transcript's
own size (a `TextEdit` resolves to `TextStyle::Body`, which is what a row's
body label uses); what was missing was the box around it.

**The row is allocated its own height, never the screen's remainder**
(bl-193c). Both callers paint bottom-up, so a row that asks for what is left
is handed the entire rest of the screen, and its two children then resolve
that rect at opposite extremes: a scroller anchors to the TOP of whatever it
is given — the cross alignment is not a thing it reads — while the
bottom-aligned button anchors to the floor. The field painted under the
transcript header and the send button a full screen beneath it, which is one
row seen twice. So the helper allocates a band first: the field's own
last-painted content height, floored at the touch target (§13.2) and capped at
the growth limit, with the cap living there and nowhere else. Last frame's
measurement is the honest input — a widget's height is not knowable before it
is laid out — and it is the CONTENT height that is cached, which depends on
the text and the width but never on the band, so the measurement converges
rather than pinning the field at whatever height it was first handed.

## 9. One app, three components, three bootstraps (bl-15bd, landed bl-7714)

**The ruling** (operator, 2026-08-30; the NAME amended 2026-10-08, bl-5331):
the Android app ships all three runnable components, each gated behind an
explicit bootstrap rather than auto-started. The default bootstrap is mTLS client enrollment — the
seat or the foot dialing a host server, on material this device claims by an
operator's offer (§5; REMOTE §15, which replaced §1.4's out-of-channel
provisioning). Running the yog server locally on the phone is allowed but is
the deliberate, non-default choice. The old development client is superseded:
its landed foundations are the starting material, not discarded work.

**The identity moved with it.** The launcher label was already `yog`; the
`applicationId` and Java package were `dev.yog.seat`, which names one
component out of three. They are now `dev.yog`, and the accessibility service
is `dev.yog.InterfaceService` rather than a class whose name repeated the
app's. The app has never left the box that builds it and has no upgrade path
to preserve, which is exactly why the id moved now: an install channel makes
it a one-way door.

**The 2026-10-08 rename moved the label and not the id** (bl-5331). The app is
named **lernie**: what an operator runs on a desk or a phone is the user
interface, that is the seat, and the seat is lernie wherever it runs — so the
launcher label, the window name and every sentence the app says about itself
name lernie, while **Yog** stays the brand of the server bootstrap because the
server is yog. By then §20's release channel existed, the door the paragraph
above foresaw had closed, and a phone on the channel keeps its update path only
under the id it was installed with: `applicationId`, the Java package, the JNI
class names, the notification-channel ids and the crate stay `dev.yog` /
`yog_android`, and the wire tags stay yog's because they are the protocol's.

**The component is derived, never stored.** This is the design's whole shape
and it dissolves the first-run special case rather than answering it:

- **No material — nothing runs.** That is the gate. An unbootstrapped yog is
  inert by construction, not by a check, and the first screen is the three
  offers rather than a component that started itself. It is REMOTE §12's
  *"ship inert"* posture one machine over.
- **A leaf — the leaf says which component.** REMOTE §4.2 puts the grade *on
  the certificate*: `CN=<client>, OU=foot` is a foot and a subject with no
  `OU=foot` is operator grade. So enrolling a phone as a tool host is minting
  it a foot-grade leaf, which is the friction §4.2 wants, rather than tapping
  a setting on the phone.

A stored choice would have been a second authority for one fact, and the two
would disagree the first time an operator replaced a seat's leaf with a
foot's. `src/bootstrap.rs` is the derivation and it is host-tested; reading
the grade is `src/leaf.rs`, a DER walk because this crate links no certificate
library — structural rather than a byte scan, because the **issuer** carries a
common name too and comes first.

**A foot paints no chat screen**, and that is the component working. §4.2: *"A
foot cannot ask about the world: not the workspaces, not the board, not the
trail, not a transcript."* A phone on a foot-grade leaf running the seat's
standing-question loop would earn a refusal per question, per pass, forever —
the operator would read a wall of sentences where a component boundary
belongs. So the foot arm starts the tool host and nothing else, and its screen
is what this machine offers and what it has run. The **structural** narrowing
landed with it (bl-2040, §6): `src/foot.rs` is the three gestures and there is
no path from the host loop to a fourth.

**The first-run surface is three branded, tappable choices** (bl-0d3c,
amending this section). It shipped with *no button, deliberately*, reasoning
from REMOTE §1.4 — and the operator, opening the app, found "no buttons or
anything to do either of the activities". **The reading was too strong.** §1.4
stands and says what it says:

> *"there is no pairing protocol in the wire, no token exchange a stranger on
> the network could initiate. Bootstrap is always an act performed through
> existing trust."*

What that forbids is the app **dialling unauthenticated**. It never forbade a
control. An operator who opens the app is entitled to be told what each
bootstrap is and taken to the screen that explains it, and no widget on this
surface opens a socket. So: **the buttons choose and inform; the material
still arrives out of channel.**

Each choice wears the name of the component it makes this device — **Lernie**
the seat (*operate your conversations*), **Thrall** the foot (*let
conversations use this device's tools*), **Yog** the server (*run yog
here*) — because a screen listing "seat / tool host / server" is a taxonomy
rather than a choice. A tap opens a real screen: for the two enrollments, what
material is needed, the directory it lands in, and DESIGN §5's three delivery
channels; for the server, §10's recorded blockers.

**Component-derived-from-material is untouched, and that is the load-bearing
half.** A tap stores nothing. It opens the flow that acquires the matching
material, and the component that comes up is still read off the leaf on disk
by `standing()` at every boot. There is no chosen-mode field and there must
never be one — the paragraph above this one is the reason. What the screen
carries is navigation, no more durable than a scroll position.

**One control acts, and it acts on this app's own storage:** *check for
material* re-runs the derivation, so a leaf pushed over a cable comes up
without killing and relaunching the process. Re-reading a directory this uid
owns is not a bootstrap and reaches no network.

**The server offer states its dependency chain and starts nothing** (bl-d6c6).
A button that started a server which refuses every act would be worse than a
sentence saying what is missing, and §12's ship-inert ruling is the precedent.

**The surface is standing, not first-run (bl-387f).** It shipped reachable
only while nothing was provisioned, and the operator hit the wall the same
day: a device enrolled as a seat had no path back, so the second act —
enrolling the tooling side — could not be reached at the glass. The way in is
now the **yog mark**, a control at the top-left of every screen, whatever
component is running; it toggles the configuration surface open and closed,
and the chooser also states its own exit — a `< back` control whenever a
component is running (bl-e192), because a toggle nobody can see is not an
affordance. Breadcrumbs were considered and rejected — a trail requires every path worked
out, and the paths are not; one standing control asks nothing of the screens
beneath it. The cold device is the same surface forced open, not a separate
first-run screen, and the chooser's standing line says what is running
rather than pretending nothing is. Nothing else moved: a tap still stores
nothing, material still arrives out of channel, and *check for material*
still exits by re-running the derivation.

**What this does not yet do: REMOTE §8.2 entries.** §8.2 rules that a client
can be a client of many servers, each named by its own directory under
`wire/workspaces/<leaf>/` with its own material, address and optional
`workspace` rename. This device reads the **flat** directory, which §8.2 says
*"remains what it has always been, the box's own root"* — so today's shape is
lawful and is the zero-entry case, not a deviation. Multi-entry is a ball of
its own, because it is N models and N host channels rather than a file format.

## 10. Running the server on this device: the chain, walked (bl-d6c6)

The third component §9 offers is the yog **server** — holder of the world, the
balls, the conversations. This section is the honest evaluation the offer's
sentence is a summary of. **It is not landable, and the reasons are structural
rather than effort.**

**Rung 1 — the crate cross-compiles, and this is measured, not assumed.** The
server's library and its binaries both build for `aarch64-linux-android`
against the pinned NDK, with `balls`, `brazen`, `litany`, `ureq`, `rustls` and
`ring` in the graph and no C toolchain acquired: `ring` is the crypto provider
on both ends already, for the reason this repo's own manifest gives. (That
was the graph on the day of the measurement. Both ends have since moved to
`aws-lc-rs` for the post-quantum key exchange — §2 — which adds a C compile
the NDK's clang does; it changes nothing below.) The
release link produces a ~13 MB PIE executable for `/system/bin/linker64`, min
API 21. So *"does the Rust cross-compile"* — the question that usually decides
this kind of question — is answered yes and is not the obstacle.

**Rung 2 — the server must be a child process, not a library.** This app is a
`.so` loaded into a zygote-forked process, so `current_exe()` here reports the
system's app runtime, not yog. That matters because yog's spawn resolution is
**self-multiplex**: `bl`, `litany` and `bz` all resolve to yog's own
`current_exe()` under a leading namespace word. In-process, every one of those
would exec the wrong program. Launched as a **child** from the app's native
library directory the resolution is correct again, because that child's
`/proc/self/exe` is the server.

That directory is also the only place an APK-shipped executable may be
executed: since API 29 the platform refuses to execute a file in an app's
private storage, and the native library directory is the documented exception.
So the shape, if this is ever built, is a binary shipped inside the APK's
native library set and spawned — never a linked-in server.

**Rung 3 — the world's agent-tool shims cannot be executed, and this is the
first hard stop.** yog's world seeds `<world>/tools/{bl,litany,bz,…}`: small
`/bin/sh` re-execs of yog under a namespace, written at runtime so *an agent's
bash* resolves `bl` to the embedded balls rather than to whatever is on the
ambient `PATH`. They are generated files in the app's private storage, which is
exactly what rung 2's platform rule refuses to execute. Nothing this repo can
write changes that: the shims are yog's mechanism, and the fix — resolving the
agent's tools to the shipped binary directly rather than through a written file
— is an upstream change to yog's own resolution.

**Rung 4 — git is absent, and this is the second hard stop.** The server founds
its world by committing, `litany new` commits every workspace, the task store
is a git repository on two branches, and the whole workspace read surface is
`git`. Android ships no git and nothing in yog's dependency graph substitutes
for one. Shipping a cross-compiled git beside the server is conceivable and is
a project of its own, not a step in this one.

**Two smaller ones, recorded so the list is complete.** The server's boot mints
its wire certificates by shelling to `openssl`, which is also absent — though a
phone's material is provisioned out of channel anyway (§5), so the mint is the
wrong act here regardless. And a listening server needs to survive the
platform's background limits, which means a foreground service and a
notification, not a thread.

**What the offer therefore says.** The first-run surface states rungs 3 and 4
in the operator's own terms and starts nothing. That is the whole deliverable
of this evaluation, and it is deliberate: REMOTE §12's *"ship inert"* ruling
says a server that cannot serve refuses in band, and a button that started one
which refuses every act would be strictly worse than a sentence that says why.

## 11. The enroll envelope, and why pasting it is not a pairing protocol (bl-dd7b) — RETIRED as a way in (bl-1701)

> **This section describes a door that is closed.** yog REMOTE §15.4 retired
> the envelope in all three takings — the QR, the pasted line, `--into` —
> because it put a private key in a symbol and on a clipboard. This app no
> longer reads one: `envelope::read`, `envelope::land`, `envelope::hint`, the
> paste field and the grade-versus-certificate check that guarded them are
> deleted, and §5 is how a device gets in. What follows is kept as the record
> of what was built and why. The last half of it — the minting seat's WRITING
> of an envelope — went with `enroll` itself (bl-f51c, §13.18), and
> `src/envelope.rs` no longer exists.

yog's `enroll` act (yog bl-f4e3) mints a client leaf on the server's own
recipe and answers a reply carrying `{grade, name, address, ca, cert, key}`,
shredding the leaf key server-side. The operator's seat renders that as a QR;
this device reads it. The envelope is that payload with a version tag in
front, and `src/envelope.rs` is this end of it:

```text
{"yog-enroll":1,"grade":…,"name":…,"address":…,"ca":…,"cert":…,"key":…}
```

**That line is a field list and not a byte order** (bl-1f21). §8.4 fixes which
keys ride and fixes none of their order; a minting seat that builds the object
through `serde_json`'s map prints them sorted, which puts `yog-enroll` LAST.
The reader is a JSON reader and never cared, but the paste screen's hint said
the line *begins* with the marker — so an operator holding a correct envelope
was told it was the wrong shape. `crate::envelope::hint` is that sentence now,
built from the field list beside the reader that spends it, and it promises no
order.

**REMOTE §8.4's payload-contract paragraph is the authority, and it says so in
those words** — *"The payload contract — this section is its authority"*. This
file records what this device does with the envelope; the envelope's own shape
is quoted from there and settled there. Two facts from it that this end has to
meet and could not derive:

- **PEM rides verbatim, at error-correction level M or lower.** A real mint —
  P-256 keys, 825-day leaves — measures **1567 bytes** of compact JSON. A
  version-40 QR in byte mode carries 2953 bytes at L, 2331 at M, 1663 at Q and
  1273 at H, so the envelope fits at L, M and Q and overflows at H.
  DER-plus-base64 was weighed and refused: it buys ~13% and costs the property
  worth keeping, a field an operator can paste into `openssl x509 -text`. **So
  the decoder's bar is 1567 bytes at level M**, which is the version-33 symbol
  §12's fixture pins (the module map's `enroll-v33m-*` row) — one number, read
  from one place, and the fixture is what proves the decoder meets it.
- **The two keys that do not travel.** `ok` and `kind` say what a *wire answer*
  is and a photograph is not one, so they are absent from the envelope by
  contract rather than by omission. `yog-enroll` is the marker a scanner
  recognizes it by, and the version it will be told about if the fields move.

`request/enroll` and `reply/enrolled` are additions to the wire vocabulary and
took no protocol bump of their own (strict decode already refuses an unknown op
in band). **This client is now on BOTH sides of them** (§13.18, bl-2ee8): it is
the enrolled side above, and it is the minting side — an operator-grade seat
that fires the act and displays the answering envelope as a symbol. The clause
that stood here said it "sends neither" and recorded that in
`tests/conformance/expect.rs` as `NOT_THE_MINTER`; the full-seat ruling (§16.2)
reversed it, both shapes read, and the constant is gone. What did NOT change is
the paragraph above it: the enrolled side is untouched, and REMOTE §1.4 still
holds at both ends, because the acting machine is an already-trusted seat and
the new device performs no channel act either way.

The corpus's `reply/enrolled` fixture was checked field for field against
`src/envelope.rs` when it was vendored — they agree, and since bl-2ee8 that
agreement is structural rather than checked: the mint decodes into that very
type.

**REMOTE §1.4 is untouched, and the reason is which machine acts.** The new
device performs no channel act at all: an already-trusted **operator-grade**
seat performs the mint over *its own* authenticated channel, and the material
travels out of channel — a screen, and an operator's eyes. That is §5's third
delivery channel arriving, not a token exchange a stranger could initiate.
Nothing in this module dials.

**The tag names the envelope and states its version in one field.** A payload
carrying a version but not a name would be read out of whatever JSON a camera
happened to see. The version is checked first and refuses naming both — the
fail-closed shape `src/hello.rs` gives the wire preface, one channel over.

**The grade is not taken on the envelope's word.** REMOTE §4.2 puts the grade
on the certificate and §9 derives the component from it; an envelope field
that disagreed would be a second authority for one fact, and landing it would
enroll this device as something its own leaf is not. So the stated grade and
name must AGREE with the leaf's own, and a disagreement refuses naming both —
it is a defect in whatever minted the envelope, caught at the one moment the
material can still be refused. The envelope's `grade` field is good for
exactly that check and for nothing else.

**Paste is the QR's degraded path, and it is the same sink.** A camera that
will not focus, a denied permission, an operator reading a laptop screen: the
text field has to work regardless, so it was built first. The decoder
(§12, bl-d815) is only a producer of the same string, feeding a path already
proven end to end on real glass — every refusal above is reached by one path
however the text arrived.

**The field holds a private key while it is full**, and is emptied the moment
it lands and on the way back out of the screen (`Shell::forget_envelope`).
Nothing logs it. It is the one place this app holds key material it was not
handed a file for.

**Landing over a provisioned device states what it destroys** (bl-f12d). One
device holds one leaf (§9, §13.3), so landing is not addition: `envelope::land`
overwrites the four `material::WANTED` files in place, and the private key that
was there is gone — the server shredded its copy at the mint (above), so
nothing on either side can hand it back and the only recovery is a fresh mint.
The operator hit this live: a device running as a seat took a Thrall envelope,
derived Foot on the next boot, and every chat screen lawfully vanished, which
reads at the glass as an app that lost the way back to the conversations. The
land was correct; it was silent. So the enrollment screen paints the running
identity and that consequence **beside the control that acts** — above the
enroll and scan buttons, in the words §13.3 rules (`<name> · Lernie`, the
brand and not the grade). **Not a confirmation**: §13.2 says nothing in this
app is modal except the camera, and a dialog dismissed on the way to a button
is read less than a sentence standing under one. A cold device is told
nothing, because there is nothing to lose and a warning about an identity that
does not exist is noise.

## 12. Scanning the symbol: the decoder and the capture route (bl-d815)

> **What is scanned changed, and nothing else here did** (bl-1701). The
> symbol an operator's offer shows carries a registration URL — some sixty
> characters, a small symbol at any error level — where it used to carry an
> envelope of about 1.6 kB. The decoder, the capture route and the rule that
> a scan is only a producer of the string a paste produces are unchanged;
> the string's one reader is now `register::url` (§5), and a decoded symbol
> is claimed by the same path a pasted URL is. Read "envelope" below as "the
> text the symbol carries".

§11 built the paste field first and called a decoder "only a producer of the
same string". This section is that producer, and the two decisions it took.

### 12.1 The decoder is `rxing`, and the alternatives were refused

**The ruling is the operator's** (2026-08-30) and it is a rule 6 dependency
decision, because the honest finding was that **the platform ships no decoder
this app can reach**: AOSP has no barcode API in any public surface, and there
is no intent a stranger app may rely on. The three real routes and what each
costs the *shape* of the app:

- **ML Kit barcode scanning — REFUSED.** It is not "the platform route": it is
  Google Play Services, a Gradle dependency tree this repo has never had,
  several MB of bundled model in the APK, absent on a device without Play
  Services, and it brings CameraX or a camera2 pipeline with it.
- **From scratch — REFUSED.** A Reed–Solomon decode behind a binarizer, a
  finder-pattern locate and a perspective unwarp: buildable, and then
  maintained forever under the 100% floor, for a format with three mature
  implementations.
- **`rxing`, the Rust port of ZXing — TAKEN.** It puts the decoder in the Rust
  core, which is **the one place this repo's gate can judge a dependency**:
  `cargo-deny` reads its licenses, advisories, sources and bans, and the Gradle
  side has no equivalent gate at all. It added no new license (Apache-2.0 was
  already allowed), no advisory and no C toolchain. The feature set and the
  reason each flag is load-bearing are recorded at the manifest line, which is
  where the cost lands.

`src/scan.rs` is the whole Rust surface: a frame in, `Option<String>` out. It
knows nothing about envelopes — **the sink is unchanged**, so the version
check, the grade-versus-certificate law and every refusal sentence in §11 are
reached by one path whether the operator pasted or scanned.

### 12.2 The capture route is camera2 in the Java shell, and there is no preview surface

The app is Rust/egui over `GameActivity` with a thin Java shell. Two routes
were live: the NDK camera API called from Rust, or camera2 in the Java shell
handing frames across. **The Java shell wins on the machinery already
present**: this repo has a proven JNI bridge with the class-loader trap already
solved (`src/tools/ui/bridge.rs`, now over the shared `src/shell/jvm.rs`),
while the NDK route needs either a new dependency or raw FFI — and rule 3
confines every `unsafe` to `src/shell/sys.rs`, so a camera's worth of FFI would
be pressure on the one file whose whole value is being small.

**The session has exactly one output and it is an `ImageReader`.** No
`SurfaceView`, no `SurfaceTexture` handed to wgpu, no CameraX: the Rust side
paints the preview from the very buffer it decodes, so the egui frame loop
keeps the one surface it already owns and the class of defects where the
preview works but the decoder sees something else cannot arise.

Three consequences are structural, and two of them were learned on the
emulator rather than reasoned:

- **Rust pulls; Java never calls in.** A Java→Rust callback needs a
  `#[unsafe(no_mangle)]` entry point, which is rule 3 pressure again. The frame
  loop is already a loop, so it polls: one state call and one frame call per
  pass, both through the shared plumbing.
- **A frame is packed only when the reader has taken the last one, into one of
  two buffers that alternate.** A fresh ~900 KB array per frame killed the app
  outright — `OutOfMemoryError` on the camera's `HandlerThread`, whose death is
  the process's. Steady-state allocation is now zero, and the packer catches
  even `OutOfMemoryError`, because a sentence beats a stack trace only logcat
  sees.
- **The permission is asked per tap, not per process.** The platform's own
  `checkSelfPermission` cannot tell "the dialog is up" from "the operator said
  no", so `MainActivity.onRequestPermissionsResult` records the answer and
  `dev.yog.Camera` answers one of four words. A denial closes the scan screen
  and writes its sentence into the enrollment screen's own refusal line: what
  the operator lands on is the paste field with an explanation, never a preview
  that will not fill.

## 13. The app, whole: workflows, chrome, vocabulary, parity (bl-a246)

The screens above grew one operator sighting at a time — a way in (bl-387f),
a way out (bl-e192), a send control (bl-9196) — and each fix was right and
none of them was a design. This section is the design: what an operator does
with this app end to end, the chrome every screen answers to, the words the
app speaks, and the ledger separating parity this wire can already carry from
what is an upstream ask. **The bar is ordinary**: this is a phone chat app,
and it should hold up beside any of the LLM apps on the same shelf. Novelty
here is a defect.

### 13.1 The workflows, end to end

- **W1 — first run.** Open the app cold: the configuration surface is the
  whole screen. Three branded offers; tapping **Lernie** opens the
  registration door (§5): scan the symbol an operator's offer shows, or
  paste its URL, and *register*. The screen then shows the confirmation word,
  large, with where to approve it, and *waiting for approval* under it; the
  moment the server stops refusing this device the boot derivation re-runs
  and the seat comes up. No restart, no choice stored. The word stays
  readable afterwards on the configuration surface, off the files.
- **W2 — daily chat.** Roster → conversations → transcript, each one tap;
  attention marks and tone ink say where to look before anything is opened.
  Speak through the composer; start a conversation through the same row on
  the list screen. Reads refresh at cadence and a gesture wakes the worker
  immediately (§7).
- **W3 — this device's tools, for a seat.** **There is nothing to do**, and
  the app must say so where the operator would otherwise go looking: a
  Lernie seat already runs the tool host beside the asker, one identity on
  two connections (REMOTE §5). The roster's `tools:` line is the running
  proof. The Thrall screen carries the sentence (§13.3), because the one
  operator who opens it while a seat runs is the one about to enroll a
  second name this device does not need.
- **W4 — a dedicated tool box.** Thrall is for a device that should offer
  ONLY tools — no chat surface, no questions about the world (REMOTE §4.2).
  Enrollment is W1 with a foot-grade offer under that device's own name.
- **W5 — re-provisioning.** The mark, from any screen, opens the same
  surface W1 used; the chooser states what is running and offers the way
  back (bl-e192). Claiming a new offer is the exit that changes what runs —
  and the door says so before it is taken: the running identity and the
  fact that registering replaces it and destroys the old key stand beside
  the control that acts (§5, bl-f12d), because the act is one tap and its
  remedy is another offer under another name.
- **W6 — the server on this phone.** The Yog offer explains the recorded
  blockers and starts nothing (§10). It is the deliberate, non-default
  choice and reads like one.

### 13.2 The chrome contract

**Superseded in part by §22** (bl-bf74): the standing bar, the back rule on the chat, the send, the controls row and the banner (§22 items 1–3, 7, 10). Where they disagree, §22 wins; this section stays as the record.

- **One standing bar**, painted before every screen: the mark (the drawn
  application mark, not a wordmark — the walk ported from the yog crate),
  then the screen's back control when it has a parent, then the screen's
  title. A screen paints no heading and no back control of its own; the bar
  is the one place depth is spelled. The mark toggles the configuration
  surface; back walks one focus depth.
- **The platform's own back control means exactly that** (bl-550e). The
  gesture-nav back is the control every Android thumb reaches first, and it
  was inert: `GameActivity.onKeyDown` answers `KEYCODE_BACK` true — spending
  the platform's default before it can run — and hands the key to the native
  glue, which enqueues it, so it arrived at this app as an ordinary
  `BrowserBack` key that nothing read (`shell/back.rs` records the chain).
  It is now read once per frame and **taken by whatever has a depth to
  walk**: the bar wherever it paints a back control, and the scan screen,
  which paints no bar because it is a camera and for which closing the camera
  IS one depth up. A press nothing took means there was no depth left, and
  that is where leaving the app belongs — performed by hand, because step one
  already spent the platform's own. No screen is enumerated: the rule is the
  same one sentence at every depth, and a new screen inherits it by painting
  a bar.
- **The composer is one shared row** at two depths (§8): a multiline field
  that grows to a cap and scrolls inside it, beside a send button that is
  THE send. **It grows only while it holds the caret** (bl-0691): the height
  it takes is the transcript's, on the screen the transcript is the point of,
  and a draft nobody is typing does not need to be read four lines at a time
  — an unfocused composer rests at the touch floor and scrolls inside it,
  with every word of the draft still there the moment it is tapped. **And the
  send's word is centred in its own box**, which is not a taste: a `Button`
  positions its text with the ENCLOSING ui's layout
  (`Layout::align_size_within_rect`), so the row's `BOTTOM` cross-align laid
  `send` on the floor of its box while the field's hint beside it was centred
  in its own. The row is centred; nothing else about it moves. The platform residual makes this the only honest shape: the
  IME's enter key is a newline on this stack (§3 — the field is declared
  multi-line and declares no action, because GameActivity writes an action
  where the enter key does not read it), which is also what every phone chat
  app does with enter anyway.
- **And the field in it is the platform's own** (bl-8bbb, operator report
  2026-09-09: *typing with the cursor mid-text still goes to the end, and
  nothing is selectable — just make it a normal text field*). It is a native
  `EditText` in the activity's view hierarchy, overlaid at the rectangle this
  row lays out for it and synced through the JNI bridge each frame; **its text
  and cursor are the one home of the draft**, `send` is its contents, and egui
  paints nothing underneath it. Cursor placement, selection handles, the
  copy/paste menu, autocorrect and the IME's own behaviour then come from the
  platform rather than from a mirror over a committed buffer — which is what
  the complaint was, and what closes the standing paste question (bl-0df9) at
  the same time: an `EditText` has the long-press menu every Android field
  has. Four consequences are structural and each is written where it bites:

  * **The band is a measurement, not a guess.** The row is still allocated its
    own height (bl-193c) between the touch floor and the cap, but the number
    is the field's own laid-out content height read back through the bridge —
    the platform lays the text out now, so only the platform knows how tall it
    came out. Last frame's, for the reason the egui version's was: a height is
    not knowable before it is laid out.
  * **A platform view is drawn over the GL surface by the window compositor**,
    so it knows nothing of egui's areas and would paint OVER an opened list —
    and the controls band's selectors open upward, directly across the
    composer (the §13.2 rule above). The field steps off the glass for any
    frame in which a popup is open, which is the one arrangement where the
    topmost thing on the screen is the thing the operator opened.
  * **It has to be told to leave.** A screen that stops painting a composer
    does not paint the view out of existence, so the placement is frame-scoped
    like `Shell::back` and a field nothing placed is hidden at the end of the
    pass — keeping its text, because the draft outlives a screen change.
  * **A native view's edits wake no egui frame**, so the read-back rides the
    same focus-gated fast repaint §3 rules for the IME bridge, for the same
    reason and at the same cadence.

  The five single-purpose fields that borrow the composer's widget id — the
  fleet's name, the ball title, the admin editor, the fork goal, the
  candidate subject — are still egui `TextEdit`s served by the mirror, and so
  is the search field and the enroll envelope. They are one-line parameters an
  operator types once, not prose an operator edits, and widening this to them
  is a separate question with a separate cost (a second overlaid view, or one
  view that has to be told which of six things it currently is).
- **What is anchored to the floor claims its space first** (bl-192c). A
  bound rect is not a clip: `app::pass` bounds what a screen is GIVEN, and a
  screen whose content exceeds it simply paints past it — with the keyboard
  up and a tuning band shown, the controls, the composer and the knobs all
  went through the floor and under the gesture-nav bar. So the two screens
  that anchor controls to the floor are laid out in the floor's own order:
  the acts and the composer are painted FIRST, bottom-up from the floor, and
  the chrome (the bar, the banner, the knobs) and the list or transcript take
  what is left above them. **The transcript is what gives way**, down to
  nothing — which needs saying to egui, since a `ScrollArea` refuses to be
  shorter than its `min_scrolled_height` however little room it is given
  (the composer's own defect, bl-9cfd, one level up). Measured at 320 and 400
  points, keyboard up and down, tuning band shown: nothing paints past the
  floor. **That measurement was a throwaway rig and no harness of it was ever
  committed** (recorded here by bl-78c2, which went looking for one): the
  claim is a reading somebody took, not an assertion anything re-runs, which
  is exactly how the same class reached a third site. `shell/place.rs` is the
  first committed geometry assertion in this tree.
- **The platform's insets are the interface's edges, on all four sides, and
  they are spent once** (bl-f557). The shell asks the platform for ONE
  rectangle — the union of the keyboard, the system bars and the display
  cutout, four numbers (`shell/inset.rs`) — and hands it to egui as its
  **safe area** before each pass begins (`app::pass`'s `raw_input_hook`;
  `shell::place::safe` is the pixel-to-point half, pure and host-tested).
  egui derives everything from that: its content rect, which is the rect
  `app::pass` paints every screen into (the root `Ui` itself stays the whole
  glass), the rect an `Area` is constrained to, where a popup may open. So every
  edge is structural rather than a discipline each screen has to remember: a
  bottom-up layout anchors to the floor, a top-down scroller ends at it, a
  right-anchored control stops short of a bar standing on that side, and no
  screen spends an inset of its own. **Nothing in the shell says *top* or
  *bottom* about the platform**: which edge a bar takes is the orientation's
  to say.

  It was a hand-subtraction first, and the defect that ended it is the reason
  for the rule. The probe kept `top` and `bottom` and `app::pass` padded one
  and shrank the rect by the other, because `egui-winit` fills the safe area
  in on iOS only and on this platform it was zero. That is a special case of
  the general path, and it held exactly as long as the phone was upright: held
  flat with three-button navigation, the bar is a strip down the right-hand
  side, nothing subtracted it, and the composer's `send` and the tab strip's
  `+` — each the last thing on its row — were painted under it, where a tap is
  the platform's. A message could be sent only through a sliver.

  The floor had become a fact rather than a habit the hard way before that
  (bl-9cfd) — the composer's field painted under the gesture-nav bar with its
  send button correctly above it, because a `ScrollArea` will not go below its
  `min_scrolled_height` however little room it is given, and the 20 points it
  took by force inherited the row's bottom alignment and landed in the nav
  bar. Two rules came out of it and both stand: the inset is spent in one
  place, and a widget that cannot fit inside the band it was handed is a
  widget deciding the layout — say the smaller minimum, do not pad around it.

  **What paints outside the safe area is ground, never a control.** The
  drawer's panel and scrim run on under the bars so it does not stand in a
  frame of the chat; everything in it that takes a tap is laid out inside.

  **The floor is the safe area's bottom LESS this interface's own gutter, and
  that is one constant in one place** (`shell::place::GUTTER`, bl-0691). It
  used to be `inset.max(GUTTER)`, which reads as *a device with no gesture bar
  still gets clearance* — true, and it also said that a device WITH one gets
  no clearance at all, so the lowest control in the bottom-up stack was
  painted with its own edge on the system bar's. The two numbers answer
  different questions: the inset is the platform's, and the gutter is the
  margin this interface keeps from whatever the platform put there. One is
  never a floor for the other. The side gutter is the same kind of number,
  kept from the safe area's left and right.
- **An opened list is inside the tappable area, and that is asserted rather
  than remembered** (bl-78c2). The two rules above make the floor structural
  for everything a screen LAYS OUT. A popup is not laid out: egui gives it an
  `Area` of its own, positioned by `RectAlign::find_best_align` against
  `Context::content_rect` and constrained to the same — the viewport minus
  egui's **safe area**. When this was written that was zero on Android, so
  `content_rect` was the whole display, gesture-nav zone included, and the
  selectors sit on the floor by design (the controls row is the last thing
  the bottom-up stack adds): a list opening downward from one painted where
  taps never reach the app. Since bl-f557 the safe area is filled in and egui
  holds a popup off the system bars by itself — but not off the gutter, not
  inside the band a screen was actually handed, and it will cover its own
  control to fit, so the rule below still decides.
  The rule: **a list opens into the room the tappable area actually has** —
  below its control when it fits there, above when that side is roomier,
  capped to the room either way and scrolling inside the cap; when neither
  side has room, nothing opens, because a list an operator cannot tap is worse
  than a control that did not respond.

  Two things about how it is built are the point rather than detail. **It is
  not a `ComboBox`**: the combo exposes neither its popup's alignment nor a
  constraint rect, so there is no setter to reach for, and `controls/drop.rs`
  assembles the same `Popup::menu`-over-a-button one layer down. And **the
  rule is not in the paint**. `shell/place.rs` decides and states the band
  egui will then paint; it is pure, host-tested, and stays out of
  `tarpaulin.toml`'s exclusions. That seam exists because this class had been
  fixed twice — bl-9cfd's floor, bl-192c's floor-first order — with nothing
  but prose to hold it, and came back a third time at the one site neither
  reached. The composition *fit → list ⊆ tappable area* is asserted over a
  sweep of screen shapes, control positions and list heights: the first
  geometry assertion in this tree, and the reason there need not be a fourth
  fix.
- **The launcher icon is the mark, and it is a derivation** (bl-0b31). The
  app's face outside the app is the same walk `shell/mark.rs` paints inside
  it — emitted as an adaptive icon's two `VectorDrawable` layers by
  `icon::drawable` and pinned byte-for-byte against the committed assets by
  its own test, so a constant moved in the walk fails a test naming the file
  to regenerate rather than leaving two pictures of one mark. **XML, and
  never a PNG**: the disclosure gate refuses any binary it cannot read, which
  is correct, and an icon is one of the two things a project usually commits
  a binary for. There is no density fallback because minSdk 28 means there is
  no device that needs one. The safe-zone geometry is Android's: a 108-unit
  viewport whose central 72 is the unit square the walk works in, which puts
  the mark's furthest ink at 64.2 units — inside the 66-unit circle every
  launcher mask keeps.
- **One controls row, under the composer, inside the same floor** (bl-0267).
  The composer is what you are SAYING; the row beneath it is what you are
  saying it WITH — the worker's provider and model, and (as they land) the
  acts on a turn already running. It is added to the bottom-up layout before
  the composer, so it sits between the composer and the platform's floor and
  rides the keyboard with it; its height is the touch floor, spent both as
  the row's own height and as the minimum interact size inside it. One row
  owns every conversation-level act, so a new one is an entry here rather
  than a new place to look.

  **And it is ONE row, literally, since bl-0691** (operator ruling, reversing
  the second band below). Every control in it is a chip in one band of chips
  (`docs/STYLE.md`) and the width is divided by `shell::place::row`, which is
  max-min fair over what each control asked for: a control that names a verb
  wants the width of its own words and gets it; the two selectors want
  everything and split what is left, eliding inside it. So *fixed* and
  *flexible* are not two kinds of control with a branch between them — a
  selector is a control whose want is `INFINITY` — and six controls fit a
  phone's row without any of the short words being truncated to feed a long
  one. The rule is pure and asserted; only the spending is in the paint.
- **The tuning pair rides a second band, and only when the provider will
  take it** (REMOTE §9.4, bl-dfbb). *Effort* is how much reasoning the
  worker's model calls request (`low`/`medium`/`high`/`off`, a closed
  vocabulary no wire read backs — `off` is the absence of a level carried as
  a real null, not a fourth word); *priority* asks the provider's priority
  lane, a toggle rather than a tri-state because asking for the STANDARD lane
  is a different intent no config key expresses. Both act on the worker role
  at the next step, so they take mid-conversation like the model pick, and
  both are **shown only when the selected provider's own row states the
  capability** — the widened `reply/providers` carries `effort` and
  `priority` booleans, and reading them is the same discipline the greyed
  credential fact keeps: the server states it, this seat never derives it
  (§8). The gate is answered in covered code (`codec::pick::tunable`), not in
  the paint.

  **Amended (bl-809d): they are always painted, and dark where the provider
  will not take them.** *Shown only where* made the capability invisible — an
  operator on a provider with no priority lane saw no control and no
  sentence, which is indistinguishable from a seat that never built one. A
  control that vanishes teaches nothing; the greyed provider row has said so
  since bl-0267, and this is that rule applied one control along. Nothing
  about WHO decides moves: `codec::pick::knob::tunable` still answers it off
  the server's own row, and the answer now picks the control's *state*
  instead of its existence. It also stops the walk needing a provider that
  takes both before the parity gate can see either.

  **Amended again (bl-0691): a dark control CARRIES ITS REASON, and the row
  asks for the answer it is gated on.** Grey by itself taught nothing either.
  Two defects, one root and one consequence, both seen by an operator on a
  provider that takes both knobs.

  - **The row asks for what it is gated on, once per workspace, and it asks
    for both halves.** The `options` read (`seat::model::read_options`) is one
    gesture carrying two: the §9.14 assignments, which say which provider the
    worker is on, and the §9.13 provider rows, which carry the two capability
    columns. Each half closed a hole of its own. The columns ride nothing else
    on the wire, so a gate read off `snap.providers` was answered by an EMPTY
    listing until somebody opened the provider selector — which is what an
    operator saw: `effort` dark and `priority` inert on `openai-chatgpt`,
    whose row states both. And the assignments were read only on a focus MOVE,
    so a seat that RESUMED onto a workspace (§14's cache restores the focus
    without a gesture) never read them at all and painted a row of
    placeholders over a workspace with a model assigned. The trigger is now
    the reads' own rule — *the surface that needs an answer asks for it* —
    fired the first time the row paints under a workspace: once per workspace,
    not once per frame and not once per act, with the selectors' own gestures
    still refreshing the listing and the tuning acts still re-reading the
    assignments.
  - **The tap on a dark knob is spent on a sentence.** There is no hover on a
    phone, and there are exactly three reasons a knob is dark, each a
    different instruction: no provider is set (set one), the server has not
    listed this provider (nothing has answered yet), or the row states it
    does not take this knob (nothing to do). One grey could never carry
    three, so `codec::pick::knob` makes the sentence — under the coverage
    floor, never in the paint — and the control stays tappable to say it,
    above the row, in the annotation accent. **Never derived from the model
    name**: `gpt-5.6` on one row and on another are the same three tokens and
    different capabilities, and §8's rule is that the seat re-derives no world
    state.

  **Every control on the row wears its VALUE, not its verb** (bl-809d).
  *Which model is this conversation on* is the question an operator glances
  at the row to answer, and `model` is not an answer to it — the face carried
  only what THIS device had just picked, so the settling read that drops the
  optimistic pick (bl-e9f9) put the placeholder back over a workspace that
  had a model assigned. `codec::pick::face` is the one home for those words
  and it is under the coverage floor: an optimistic pick first, the
  workspace's own assignment next, and the control's own NAME where neither
  exists. That third arm is §8 — a server that predates the assignments read
  answers nothing, and a seat painting `effort off` there would be inventing
  the assignment to keep its face tidy. Two readings fall out of the same
  rule: the model face shows the workspace's model only under the workspace's
  own PROVIDER, because a model belongs to the provider that serves it and
  the pair would otherwise name something that does not exist; and an
  assignment with no level reads `effort off`, because the absence carried
  as a real null IS the value, while no assignment at all reads `effort`.

  **The effort face carries its own name** (bl-b191). Every other control in
  the block is named where it is read: a provider selector shows a provider,
  a model selector a model, the priority toggle the word *priority*. A
  magnitude names nothing — `medium` alone is a level of something the
  operator must guess, and the guess on record guessed *context size* — so
  the face reads `effort: <level>` once one is standing, keeping the empty
  state's word instead of replacing it.

  They rode a **second band** under the first until bl-0691, for a measured
  reason: three selectors and a toggle beside the conversation acts leave a
  model selector too narrow to read a model name in at a 320-point width, and
  egui's own wrapping layout does not answer it — the `ComboBox` these
  selectors were did not declare its width to the wrap check, so it overflowed
  the column instead of moving down (measured: 418 points in a 390-point
  column), and the drop-down that replaced it truncates at its width rather
  than wrapping (bl-78c2).

  **The operator's ruling is that the second band cost more than it bought,
  and the reasoning is a scale the measurement above did not weigh**: forty-
  eight points is nothing next to a model name, and it is a great deal next to
  a transcript that had four lines on it. The measurement was right about a
  model selector at a THIRD of the row; the answer is that the selectors take
  what the verbs do not, which is most of the row whenever no turn is running,
  and elide when it is. A model name half-read is a control an operator taps
  to see whole; a conversation four lines tall is the screen itself gone.
- **Tap is the act, and the controls load what the workspace actually has**
  (operator ruling, bl-e9f9 — this replaces the *shows only what this device
  set* rule the row shipped with). Nothing in the row holds a draft: picking
  a model IS the assignment, and a server that refuses one says so in the
  same banner every other refusal uses. What a selector DISPLAYS is now the
  workspace's own assignment, read from the lineage tip the tuning gestures
  write to, so a seat reads its own write back and a fresh install shows what
  is set rather than a row of placeholders. The old rule was not wrong when
  it was written — no shape on the wire stated the assignment, and §8 forbids
  re-deriving one — it was a gap in the wire, and REMOTE §9.4's read closed
  it.

  **An act is optimistic and the read is truth.** A tap paints immediately,
  because the round trip is seconds; the assignments are re-read straight
  after the act, and when that lands the optimistic value goes. A refusal is
  covered by the same motion — the server never took it, so the read never
  carries it, so the control snaps back to what IS set and the banner says
  why. Nothing needs a second mechanism for the refused case.

  **The provider pick is not one of those values, and that is a distinction
  and not an exception** (bl-0691). Picking a provider POSTS NOTHING — the act
  is the model pick, which names provider and model together — so there is no
  write for the read to confirm or refuse. Dropping it with the three that
  were written turned *set an effort level* into *lose the provider you were
  picking a model under*, and took the tuning knobs dark in the same frame,
  their gate being that provider's own row. It is a path through the
  selectors rather than an assignment, so it goes when the FOCUS goes, like
  every other viewport fact here.

  **The effort word is the file's, not this codec's vocabulary.** The config
  may hold a level the four-word gesture set does not spell; it is shown as
  itself, unselectable but never dropped, because flattening it to *nothing
  set* would be this app lying about the workspace to keep its own
  vocabulary tidy.

  **A server that predates the read says nothing.** The deployed build
  refuses the op in band by name, and that means *no preload* — silently. A
  banner there would be this app telling an operator off for running the
  server they have; the controls simply start empty, exactly as they did
  before the read existed. The same silence covers the listing read the row
  now asks for: a refusal leaves the knobs dark, and what they say when tapped
  is *the server has not listed this provider*, which is exactly true.

  The selection belongs to the workspace it was made in and goes when the
  focus leaves it. A provider row is greyed **by the credential fact it
  states about itself** and stays tappable: the operator may be about to sign
  it in, and a control that vanishes teaches nothing.
- **The outbox: a sent message paints at once** (bl-66fb). A deposit is a
  round trip and a chat app that shows nothing for the length of one is a
  chat app you press twice, so the composer's text appears the instant it is
  sent, in muted ink, where its row will be. Three states and three signals
  the app already has: **sent** is local (muted); **landed** is the server's
  receipt (ordinary ink, with a rule under it — the rule is the *not yet in
  the transcript* mark); **taken** is the message coming back in a transcript
  read, at which point the echo dissolves into the row it became. A refusal
  gives the text back to the composer and the banner carries the server's own
  sentence.
  The echo is the composer's own state and lives beside it in the shell —
  `crate::rows` is pure over what the server has written down, and this is a
  message it has not written down yet — while the *rule* for when it stops
  being an echo is `crate::outbox`, host-tested under the floor. **The known
  weakness, named rather than hidden:** a deposit's receipt carries no id
  this codec reads, so the match is on content within the transcript's tail,
  and two identical consecutive messages are indistinguishable — the honest
  fix is upstream (a receipt naming the entry it wrote), not a cleverer
  guess here.
- **Wide content: prose wraps, a fenced block scrolls** (bl-b62b). Anything
  a person reads as text wraps at the width it actually has and never
  scrolls sideways — a horizontal scroller under a paragraph is a paragraph
  nobody finishes. The one exception is content whose lines mean something:
  a code fence, where a wrapped line is a changed line, gets a horizontal
  scroller of its OWN and the surrounding prose keeps wrapping around it.
  The trap that made this a rule: a bare label inside a horizontal layout
  does not wrap in egui — a non-wrapping row reads as *extend* — so an
  expanded row body ran off the glass and was clipped mid-word (measured:
  1017 points of label in a 400-point display). A row that lays out
  horizontally for a stripe or a toggle has to ASK for the wrap.

  **And it has to be every one of them, which is why fixing the body alone
  did not hold** (bl-e86c). egui expands the enclosing `Ui`'s `max_rect` to
  include whatever a child painted, so a single widget that overflows widens
  the whole column and every correctly-wrapped label under it then wraps at
  the widened width — measured: one extending prefix took a 390-point column
  to 495, and the body fixed by bl-b62b wrapped at 474 and still ran off the
  glass. So the invariant is *nothing in a horizontal row extends*, and it is
  machine-checked (`rules/unbounded-label-in-row.yml`): inside a horizontal
  layout, text states its wrap mode — `Label::new(..).wrap()` or
  `.truncate()` — and never rides the `ui.label`/`colored_label`/`weak`
  shorthands, whose mode is the ui's. In a VERTICAL layout those shorthands
  are correct (the ui's mode is `Wrap` there) and are what every screen's
  prose uses, so the rule does not touch them.
- **Touch targets:** every navigation row and action control stands at
  least 48 points tall, full width where it lists — `crate::theme::TOUCH`
  is the one constant (raised from 44 under bl-549b, the ball's floor being
  48dp), `shell/mark.rs` re-exports it by the name every paint site spends,
  and `shell::theme::row` is the row helper. In-content affordances (a
  transcript row's fold toggle) read at text size; a row an adult thumb
  misses is a defect, not a style.
- **One visual language, and `docs/STYLE.md` is its home** (bl-549b). Colour
  means state — six states, six soft-neon accents, no seventh — nothing on
  the glass is outlined, and hierarchy is spacing, type and alignment. The
  tokens are `src/theme.rs`, installed into egui once at app start by
  `src/shell/theme.rs`, which is the only file that constructs a colour
  (`rules/no-literal-colour.yml`). A screen that wants a colour names the
  state it is painting. What each token is, what each state covers and what
  a row, a block, a control and a banner are made of is STYLE.md's and is
  not restated here.
- **Status where it happened:** a connection error is a banner under the
  bar; an enrollment refusal paints on the enrollment screen, verbatim from
  the one place the sentence is made. No toast, no dialog — nothing in this
  app is modal except the scan screen, which is a camera.
- **Prose is copyable, and the unit is the block** (bl-7781, operator request
  2026-09-08). A long press on anything this app paints as prose puts the
  whole of what it says on the Android clipboard: a transcript row and its
  payload, a tool's output, a records line, a file preview, a machine's id, a
  banner's sentence.

  **There is no selection, and pretending otherwise would be the defect.**
  This app paints into one GPU surface, so there is no platform text view
  under a transcript row and therefore no platform selection handles to have.
  egui does not synthesize them either: it disables drag-to-select on a touch
  screen outright, because a drag over prose inside a `ScrollArea` is how a
  phone SCROLLS — and a transcript that could not be scrolled by dragging its
  own text would be a worse app than one that cannot select a range inside
  it. So the gesture is the one §13.5's row menu already uses (the secondary
  click egui synthesizes from a held touch), it senses CLICK and never drag,
  and the unit it copies is the block rather than a hand-adjusted range.

  **One door out.** A surface asks egui to copy and `shell::clip::copied`
  hands what egui collected to the platform, so a copy this app never wrote —
  one of egui's own, out of a `TextEdit` — reaches the clipboard the same
  way; eframe's own clipboard is a desktop one and does nothing here. The
  write is `tools::paper`'s existing door (`dev.yog.Paper.clipboardSet`), so
  there is one clipboard in this app and not two. **The confirmation is the
  platform's**: Android 13 and later show a preview of the clip whenever an
  app writes one, and a second sentence from this app would be the same fact
  said twice.
- **A failure is not an error until it persists** (bl-3202). Swapping back
  into the app raced the network coming back: the first refresh after a
  resume failed on a name lookup and the frame painted a red banner over
  three emptied lists, for about a second. Both halves of that were one pass
  discarding what it already had, so both are answered in the model, where
  there is one clock — the frame renders what it is handed and carries no
  timer of its own. A failed pass **republishes the last answer the server
  gave**, under the focus it was asked at (a moved focus gets the empty lists
  it honestly has — pairing one focus's rows with another's is the one thing
  a snapshot promises never to do), and its **sentence waits**: the cadence
  is the clock, so counting consecutive failures is counting rests. A pass
  that answers clears the banner at once, because a standing success is never
  in doubt. **A gesture's own answer never waits** — a refused deposit, a
  start the server would not run — since the operator just acted, and silence
  there is a message that vanished.
- **And the wait is SAID, in the working accent** (bl-eec1). One rest was not
  enough: the operator went on seeing a red name-lookup banner that cleared
  itself every time the app came back from a pocket, because a radio takes
  longer than four seconds to wake and the model had no way to say so. It
  could not simply wait longer while the wait was silence — an app that says
  nothing for ten seconds is an app that has hung. So a pass whose CHANNEL
  failed and is still inside the grace publishes `reconnecting`, which the
  banner paints as *reconnecting…* in the `Working` accent (STYLE.md §3:
  re-dialling is work, not failure), and a wait that is honest can afford to
  be long — five rests, ten seconds and change. The error accent arrives only
  when the redial has spent that, and the sentence names what failed: the
  address and the reason the socket gave.

  **The grace is the channel's alone.** A reply of a kind this build cannot
  use is the server ANSWERING, not the radio — the sixth ask gets the same
  answer as the first — so it paints on the pass that met it and never reads
  as a reconnection. That is why the failure a pass carries keeps its
  `transport::Wire` class instead of being flattened to a sentence
  (`seat/pass/ask.rs`), and why the two banner fields cannot both be about
  the wire: one reading decides both.

### 13.3 The vocabulary rule

**Brands where an operator reads; grades only beside the certificate facts
they name.** The words are Lernie, Thrall, Yog — the components an operator
can say out loud — and each surface's first mention carries a clause saying
what it means (*Lernie, the seat — operate your conversations*; *Thrall, the
tool host — this device's hands, and nothing else*). `foot` and
`operator-grade` appear only where the leaf itself is the subject,
parenthesized after the brand, because they name what the certificate may
say, not what the operator chose. The identity line reads
`<name> · Lernie` / `<name> · Thrall`. **One device, one name, one leaf**:
the grade is what a leaf may say, never a second registration — the Thrall
screen says so while a seat runs (W3), and the server's own enrollment
refusal for a taken name is upstream's half of the same sentence.

### 13.4 The parity ledger is a file, not this section (bl-fe4c)

This section used to carry the ledger itself: a paragraph of what a phone LLM
app has and where this seat stood, kept by hand, in three groups — in-wire and
built, in-wire and unbuilt, upstream ask. **It is now `parity.toml`**, one line
per absent op with a citation, machine-checked on every walk against the
server's own roster (§15.5). One home, and a loud one.

**The fold was not bookkeeping — the prose had rotted and only a machine
noticed.** The ledger filed *conversation search* under upstream asks, "the
wire does not carry the fact; a ball on the server's board, not a shim here".
The server's help table carries `search`, classed `control`, summarised by
upstream as *find the text anywhere: balls, workspaces, conversations,
transcripts*. It was an unbuilt surface wearing an upstream ask's clothes, and
the board had already corrected itself (bl-4c2b) while this paragraph went on
asserting the opposite — which is the case for the fold in one sentence: prose
stays green until a person happens to reread it. A second
sighting came out of the same fold: this seat paints an attention mark on two
screens and fires no `seen`, so the queue it shows can only grow (bl-2889).

What stays here is the shape of the ledger and nothing that can go stale in it:

- **In-wire and built** is not a list any more — it is the set of `act:` tags a
  walk observes, which is derived rather than asserted (§15.5). The balls that
  built each control remain in the log; the state of the tree is a question for
  the gate.
- **In-wire and unbuilt** is a `parity.toml` line whose citation is the ball
  that will build it. Deleting the line re-reddens the gate, which is the
  severability test. Since the full-seat re-scope (§16.2, bl-eac2) this class
  is the whole of the fenced forty-three: the chat-loop-slice group reason is
  retired and no line may cite DESIGN §2 as an absence's reason again.
- **An upstream ask** — the wire does not carry the fact at all — is the one
  class the roster cannot see, because an op that does not exist is in no help
  table. Entries — one device as a client of many servers — is the standing
  example (REMOTE §8.2, bl-d0d2).

  **Push notifications used to be the other, and are not one any more**
  (bl-fcc5). The line read: *"the server dials nothing, so a channel is a
  REMOTE design act rather than an app feature."* The first half is still
  true and is now a ruling rather than a gap — REMOTE §14.3 refuses
  server-initiated contact on physics before posture, and refuses the vendor
  relay on what it costs. The second half was the error: the want behind
  "push" is *attention reaches a pocketed phone*, and §17 answers it entirely
  app-side, with no wire change and nothing asked of anyone. An absence
  whose remedy is in this repository was never an upstream ask, which is the
  §13.4 lesson a second time: this paragraph asserted a dependency the board
  had already dissolved.
  **Anything an upstream ask claims must be checked against the roster before
  it is written here**, which is exactly the check that had never been run.

### 13.5 The conversation row's acts, and the menu that carries them (bl-f97c)

**Superseded in part by §22** (bl-bf74): where the row stands — the switcher (§22 items 5, 7); the menu itself is kept. Where they disagree, §22 wins; this section stays as the record.

`src/codec/row.rs`, `src/seat/acts/row.rs`, `src/shell/screens/rows.rs`.
**The first surface in this app that is opened by a gesture rather than by a
tap**, and the first act that addresses something other than the focus. The
operator's ruling (2026-09-03) is the shape: *the surface for the conversation
acts is a long-press context menu on the conversation row*, and the desktop
seat lands the same design on the same day off the same fact — egui
synthesizes a secondary click from a touch long-press, so one design serves
both platforms and each gets its native trigger for free.

**The gesture is egui's, and it was verified before it was built on.** A touch
held past `max_click_duration` (0.8 s) marks the widget under it `LONG_TOUCHED`,
which `Response::secondary_clicked` reports alongside a real right-click. The
two triggers are exclusive rather than layered: `could_any_button_be_click`
goes false the moment a press outruns that duration, so the release of a long
press is not also a click and opening the menu never navigates into the
conversation as well. egui also wakes itself to check a held press, which is
the half a harness depends on — no event arrives while a finger rests. All of
that is read out of egui 0.36.1; **the walk is what proves it on a device**
(§15.4's `row-menu` beat), and if it ever stops holding, the parity gate goes
red naming all three ops rather than the app going quietly inert.

**The roster is three, and the fourth is a missing READ.** `interrupt` cuts the
conversation off mid-work and sends it the composer's text; `retarget` settles
it onto this workspace's config lineage; `flag` raises a human look with a
reason. `fork` is the group's fourth act and is not offered: its `from` is a
fork point, a commit of the conversation's own history or a `config/<name>`
head, and the server's own `fork::Attempt` says *"Empty is not a value — the
composer refuses to fire without one, because a fork with no ref is a different
gesture."* Nothing this seat reads names one — the marks and the tip ride the
`agent` read (bl-146b) and the lineage names ride `lineages` (bl-3685), both
unbuilt. A free-text field where an operator types a commit sha on a phone is
not a surface; it is this app asking the operator to be the read §8 forbids it
to derive. So the item is absent rather than dead, `fork` keeps its
`parity.toml` line re-cited to bl-99fd, and the conformance table goes on
refusing its frame by name.

**The composer is the parameter, and that is the whole of the staging.** Two of
the three need text, and this app has exactly one place text is typed (§13.2's
one shared row at two depths). So an item that needs text spends what is in the
composer at the moment it fires, and is **disabled with the reason stated
beside it** when there is none — `interrupt — type the text first`. Disabled
rather than absent, and the reason spelled rather than left to the grey: a
greyed control says a thing is not live and nothing about what would make it
live (the desktop's §4.20 reading, which transfers). Only an act that takes a
parameter spends the field; a retarget that emptied it would eat a draft it
never read.

**Nothing is armed, and stating why is the point.** The desktop's §4.20 makes a
destructive act a PLACE with an arming, and none of these three is one: an
interrupt keeps everything already committed (its cut tool call is reported to
the model in band as having produced no result), a retarget discards nothing
and kills nothing, and a flag *"changes nothing else"*. That is a reading of
the three ops rather than a policy this seat adopts — and it is consistent with
the tree, where `stop` has been a bare button on the controls row since bl-48fa
and an interrupt is a stop with a message after it. **The first row act whose
product is that its subject is gone is where this app earns an arming**
(`delete-agent`, bl-f645), and it should follow §4.20 rather than invent a
second idiom. §13.2's *tap is the act; there is no apply* still governs
everything here.

**The subject is the row, not the focus** — the one structural difference from
every other act this seat posts, and the reason they have a file of their own.
A long press names its own conversation; nothing has to be opened first, and
the operator's current depth may not reach the wire. So the workspace comes
from the focus (a row is only ever painted under one) and the agent is carried
in beside it. The seat's test fires all three at a conversation it has never
focused, which is what a regression reaching for `focus.agent` would fail.

**The menu is a popup, so it obeys `shell::place`** — the same rule at a fourth
site (§13.2's last bullet). egui's own `Popup::context_menu` opens at the
pointer and falls back against `Context::content_rect`, which is the safe area
(§13.2, bl-f557) and not the band the list was handed; a menu opened from a
row near the floor would cover the foot under it. It is assembled instead from
`Popup::menu`'s pieces with the side and the cap `place::fit` decided, exactly
as `controls/drop.rs` does, and **anchored to the ROW rather than to the
finger** — which is what makes it the same geometry as a selector's list and
lets one assertion cover both. The assertion gained one axis rather than a
second copy: a row is two or three lines where a selector is always one touch
target, so the sweep now runs every anchor HEIGHT as well as every position,
including a zero-height anchor (what a pointer-anchored popup would hand in)
and one taller than the band itself.

**Three fates, and one of them has no read.** Every row act is `seat::posted`'s
three-way outcome and none is idempotent, so a lost reply is never re-sent
(§19). Two can name the read that settles them — an interrupt's text appears in
the conversation's transcript, a flag's mark on the conversation's own row.
**A retarget cannot**, because what it writes is a mark the `agent` read
carries and this seat does not make that read. Its sentence says so outright
rather than naming a read that would not show it: a recovery this app has not
got must not be claimed, and §19's contract is satisfied by an honest *no read
here says which* — the gap is bl-146b's, and it is cited.

### 13.6 Search: one field at the top depth, and the screen its answer opens (bl-4c2b)

`src/codec/search.rs`, `src/seat/asks.rs`, `src/shell/screens/search.rs`.

The wire has answered `search` all along — §13.4's own rot lesson is about
this very op, filed as an upstream ask while the server's help table classed
it `control`. Upstream's bl-764a is what made it usable from off the box: a
hit's address now crosses as **wire names** (the §5.1 project name, the §3.1
workspace leaf, the agent id) rather than server-local paths, so a hit is an
address this seat already focuses instead of a path it would have to derive a
name from — which §8 forbids it to do.

**The field's depth states the query's scope.** `search` names no workspace
and no conversation; it is the one read this seat makes that asks the server
*where to look*. So the field sits at the top depth, where the whole world is
already what is on the glass. A field on the conversation list would have
implied a search scoped to that workspace — a promise the wire does not carry,
and the same class of claim §8 rules out everywhere else.

**The answer is a screen, and gets one for free.** It paints its own bar
(§13.2) and therefore inherits the back rule unchanged: the platform's back
gesture walks out of a search exactly as it walks out of a conversation, with
no screen enumerated anywhere and no second mechanism. The probe names it
`search`, which is what lets a walk say it went there.

**An empty needle is no search, on both sides of the wire, and that is one
rule rather than two special cases.** Before the wire: a cleared field is
answered in `seat::asks::search` and crosses nothing, because the answer being
dropped is this seat's own copy and an operator must be able to leave a search
with the server unreachable — a clear that needed a round trip would be a
screen a broken channel could trap someone on. After it: the server's own
spelling of *no search* is an answer whose needle is empty (upstream's `/search`
clear), and it means the same thing. Nothing downstream tells a cleared search
from a search that was never made.

**The answer carries its own question, so "nothing matched" is a sentence.**
Upstream's bl-648a put the needle on the reply for exactly this: without it,
*was a search asked?* and *did anything match?* are the same value precisely
when a search found nothing. `Snapshot::search` is therefore `Option<Found>`
where `None` is *no search was made* and an empty `hits` under a needle is
*this question came back empty* — two different screens, and the wire already
tells them apart.

**It rides the snapshot and never the §14 cache.** The cache is the world the
server wrote down; a search is a question this operator asked a moment ago, and
reviving one on the next boot would open the app on a search nobody just made.
The answer is held by `Standing` like the deposit counters — a gesture's
answer, not a pass's — so a pass that re-reads the world does not drop the hits
the operator is reading, and a failed search does not drop them either: losing
an answer the server gave over one it did not is the same defect the §13.2
grace exists to prevent.

**A ball hit paints and does not tap.** There is no ball surface on this device
yet (bl-d587), and a row that navigates nowhere is worse than a row that
plainly does not. The hit is still shown, because *the server found it* is part
of the answer, and hiding a third of a reply to keep the list uniformly
tappable would be this app editing what came back. The matched field's own word
(`name`/`summary`/`text`) rides beside every excerpt for a related reason: a
name matching a name would otherwise read as the same string twice with nothing
saying why the row is there.

**What the walk can reach, and what it cannot** (§15.6). The field paints on
the roster, which the walk visits, so `act:search` is observed and the
`parity.toml` line is deleted. The hits screen is NOT walked: reaching it means
typing a needle and a server answering it, and this walk dials nothing by
design. That is the honest state — the gate proves the affordance is reachable,
and what the answer looks like is asserted in host tests over the codec and the
seat instead.

### 13.7 The parked tool call, and the two ways to answer one (bl-b39d) — RETIRED (bl-d560)

**Retired at PROTOCOL 20** (operator ruling 2026-12-06; yog bl-42c7; §2.1's
major-20 paragraph). Tool approvals are removed: the server parks no call, so
there is nothing to answer by a verdict. Deleted with it, and not replaced:
`src/codec/hold.rs` (the verdict and scope vocabulary, the `answer` op and its
`answered` receipt), `src/codec/queue/sentence.rs` (the split of the control's
sentence), `src/seat/acts/held.rs`, `src/rows/held.rs` and the seventh row
tone, `held` on the queue row and on the follow window's call, and the ask box
(`src/ask.rs`, `src/shell/ask.rs`, §22 item 8). **What stands:** the queue is
still read whole (`src/codec/queue.rs`) and painted as the attention list
(§13.8), whose rows are asking and flagged conversations — a row is answered
by a typed reply in the conversation it opens, and cleared by `seen`; while
the focused conversation has a row in the queue the empty field's hint says it
is waiting on the operator. The floor pair (`revoke` / `restore`) stays on the
row menu, and reads as the server now spells it: a revoked conversation's
calls other than reads are refused in band, never parked. Everything below is
the record of what was built, kept as written.

**Superseded in part by §22** (bl-bf74): the band's shape and the scope chooser (§22 item 8); the reading of the queue is kept. Where they disagree, §22 wins; this section stays as the record.

`src/codec/queue.rs`, `src/codec/hold.rs`, `src/seat/acts/held.rs`,
`src/ask.rs` and `src/shell/ask.rs` (§22 item 8, bl-289f; the band's
`src/shell/controls/held.rs` is deleted).

The capability boundary parks a tool call before it runs and waits for a
person. That is the one thing on this wire an operator must **answer** rather
than notice, and answering it from a pocket is the workflow §17's notification
exists to start.

**Whether a call is parked is the server's statement, never a reading taken
here.** The transcript already shows a tool call with no result and this seat
already labels one *running* — but *unresolved* is not *held*: a driver that
died leaves exactly the same tail. Guessing would put an approval in front of
an operator on a coincidence, which is §8's rule at the one site where getting
it wrong means authorizing an action. So the fact comes from the decision
queue (`attention`), whose row carries the tool, the call's id and **the
control's own sentence about it** — REMOTE §8.1 says that sentence must cross
unrewritten, because rewriting it *"would put a different call in front of the
operator"*.

**The queue is asked at the depth that spends it.** It names no workspace and
no conversation — it is the whole world's queue — but it joins the standing
set only under an open conversation, which is the only screen that paints it. A
phone's radio is not free, and a read nothing shows is a cost with no
answer. Its rows address themselves (workspace and agent, in the words the
gestures take), so nothing about being read under one focus binds it to that
focus: it rides the §14 cache beside the depths rather than inside them, and
pairs with nothing.

**The band paints only where a call is parked**, as a third band in the
controls block (§13.2) — one line about the hold with the scope chips and the
three verdicts under it, directly beneath the composer where what it says is
read before what it offers is tapped. `pass` releases the call, `refuse`
declines it in band and `hold` keeps it parked; none is armed, because the
destructive thing is the call itself and the operator is reading it as they
decide. Nothing here stops an agent: yog's own note is that a stop
mid-tool-window wedges the branch permanently, so declining is in-band and
parking is a park.

**The band is three rows and the sentence is folded** (bl-8c94, operator
screenshot 2026-09-08). It printed the control's sentence entire, and the
server writes that sentence as `<tool> <the call's JSON input, clipped to 160
chars> classified <class> (<the evidence>)` — so what stood between the
message field and the answers was ten wrapped lines of
`{"execution":"parallel","invocations":[…`. The composer's floor is where an
operator types; it is not where a call is read.

So the sentence is SPLIT at the server's own clause
(`codec::queue::folded`), never rewritten — the same seam yog reads its own
class back out of (`control::reason::class_of`), which is why no new field was
asked for. The line says `held: <tool> · <class>`; a `why` control opens the
decision paragraph above it; and **the call's input is not in this band at
all**, because the transcript row that carries the call already holds it whole
(below), one screen-length up and on the glass. A sentence carrying no clause
of the server's is kept entire behind the fold: this seat cannot tell a call
from prose in a sentence it does not recognise, and dropping the server's
words is worse than a fold onto an input.

The verdicts are a band of chips like the scopes above them (STYLE.md §5),
rather than three buttons at their natural widths: a row whose count of
controls the layout cannot lose is the same rule both rows already answer to.

**How far the answer stands is a chooser above the verdicts** (PROTOCOL 18,
yog bl-94a5). `scope` rides beside the verdict in both directions over `call |
conversation | workspace`: the held call alone, the class of that call for this
conversation and its descent, or that class for every conversation here. An
operator holding a conversation otherwise answers the same question for every
call of a kind they had already decided about — the upstream ball measured
eleven holds and eleven releases of one narrow routed tool in a single run.

It is a chooser and not a fourth verdict because it is orthogonal to all three:
a wide `refuse` is as real a decision as a wide `pass`. It sits **above** the
verdicts, because reach is read before the verdict is tapped, which is the same
ordering the server's sentence above them already has. Three chips of a band
(STYLE.md), narrowest first, the picked one in the brand — the one ink that
says *the operator's own act* — exactly as the admin screen tells its picked
destination.

**The default is `call`, and it is reset whenever the parked call changes.**
The band remembers which `tool_use` the reach was chosen for and drops it the
moment the server says a different call is held: a width carried from one call
to the next would widen an answer nobody widened. That is the same use this
seat already had for the id it never sends (`codec::hold`).

**Nothing here decides whether a wide answer is allowed.** A destructive or
credential-reaching call takes the bare scope only, and that refusal is the
SERVER's — it arrives in band, which is where every capability decision this
seat does not own arrives. The class the wide scopes stand over is derived at
the server too, out of the sentence it wrote into the hold mark, so this seat
spells a decision and never a key.

**And the chat says a call is held, in the one hue that means *asking for
you*** (PROTOCOL 18, yog bl-58bb; §7). The band is the ACT; the transcript's
row for the same call is its account, in the place the operator is already
reading — see §7 for why the follow lane could not say it before.

**The committed row says it too, and it is the SAME row** (bl-8c94). The
follow window's held row was the only one that did: a call the record had
already committed went on reading `⚙ <tool> — running` in the working accent
while the band under the composer asked for an answer about it, so one call
wore two readings and the one an operator was looking at was the wrong one.
The projection now takes the parked call as a parameter — the queue's
statement, threaded in, never a reading taken from an unresolved call — and
MARKS the row that block already became (`rows::held`): the label, the accent
and the payload of the follow window's row, spelled once and spent on both
sides of the commit (§13.3). The decision leads the payload because it is what
decides an answer; the call's own input opens under the fold beneath it. The
mark lands before the turn rollup, so a turn holding a parked call is the show
and keeps its steps on screen.

**The one success that still owes a sentence.** A releasing verdict that did
not advance the branch left the answer recorded and the conversation exactly
where it was — nothing moves until something advances it — and that is the one
outcome the screen cannot show. Everything else is silent, because the queue
read is the answer: a call that was answered is a call the next read no longer
carries, which is also the recovery for a lost reply and the reason none of
this is ever re-sent (§19).

**The floor pair rides the row menu, not the band** (§13.5). Revoking a
conversation's tool auto-approval is standing policy on a conversation — it
needs nothing typed and nothing read, it kills nothing and discards nothing —
which is that menu's exact class, and it must be reachable when NOTHING is
parked, which is when an operator decides that this conversation should stop
acting alone. Answering is the opposite: it is about one call, and the call has
to be read first, so it lives where the transcript is.

**Their receipt is what STANDS, not what was asked for.** The server
re-derives the floor after the write, and the case it refuses to lie about is
restoring a conversation whose ancestor is still revoked: the floor stays, and
the receipt says so. So this seat reads the receipt against what the act asked
for — agreement is silence, disagreement is the sentence — because no read
here shows the standing floor at all (it rides the `agent` machinery read,
bl-146b). Silence on a disagreement would be this app telling an operator they
got their auto-approval back when they did not.

**What the walk reaches.** The `make screens` cache seed carries the server's
own queue answer with its one held row re-addressed at the conversation the
seed opens, so the band paints on the transcript screens and `act:answer` is
observed; `act:revoke` and `act:restore` ride the row menu the walk already
long-presses. All three `parity.toml` lines are deleted. The `attention` line
stayed one ball longer, re-cited — no gesture asked for that read — and went
with the queue surface below.

### 13.8 The trail and the queue: two surfaces over the depths (bl-35bd), and the act that answers a mark (bl-2889)

**Superseded in part by §22** (bl-bf74): the roster's two entries — they are verbs (§22 item 5); the surfaces are kept as overlays. Where they disagree, §22 wins; this section stays as the record.

`src/codec/trail.rs`, `src/seat/asks.rs`, `src/seat/acts/trail.rs`,
`src/seat/acts/seen.rs`, `src/shell/screens/world.rs`.

Two reads of this server name no place at all: the decision queue is every
workspace's, and the ops trail is the server's own record of what it did. Both
were readable nowhere on this device — the queue only as a band under one open
conversation (§13.7), the trail not at all, which left the read every recovery
sentence in this client points at (*"the world is the durable record"*, REMOTE
§9.8) the one read a phone could not make.

**They live at the top depth, and that is the search's rule applied again**
(§13.6). A surface reached from a workspace's conversation list would say its
answer was that workspace's, which is a scope the wire does not carry and §8
forbids this app to imply. So the roster carries two entries above its
workspaces, and each opens a screen that paints its own bar — which is the
whole of the back rule, inherited rather than written.

**The trail does not join the standing set; opening it IS the ask.** It is
read by nothing standing, so a surface nobody has opened costs this device no
radio at all — REMOTE §14.1's own argument for the attention lane, applied at
the seat rather than at the server. The queue is the other way round since
bl-8e3c: it is that lane's, standing for the seat's whole life (§14.1), and
opening its screen asks nothing.

**The queue has one home and, since bl-8e3c, one asker.** The rows are held
by `Standing`, not by a depth's pass, and written by the attention lane's
frames alone — the pass that used to ask them under a conversation and the
screen's own gesture are both gone, because a held read is asked once and
answered as it changes. That is the queue's own nature rather than plumbing —
its rows address themselves, so nothing about the focus binds the answer to
that focus, which §13.7 already said and this is the shape of.

**A trail row names the client that made the act** (REMOTE §9.20, PROTOCOL 16,
bl-ee21). A shared workspace is several seats depositing into one conversation,
and until that field two of them within the same second left two rows spelling
`argv`, `cwd`, `origin` and `exit` with nothing that told them apart — on the
one surface a person reads afterwards to reconstruct what happened. It is a
leaf's common name, or `local` for yog's own acts (§3's reserved in-world
identity), read strictly like `standing` and carried no further: this seat
classifies it exactly as little as it classifies an exit number. It rides the
first line beside the origin, because who acted and which surface owes the row
a reading are the same kind of provenance and are read in one glance.

**A queue row navigates; a trail row does not.** A queue row carries the
workspace and the agent in the words every gesture takes, so tapping one opens
that conversation exactly as a search hit does. A trail row addresses nothing —
it is a line about an action that has already happened, and nothing this device
could open would be *that action* — so it paints and does not tap, which is the
answer a ball hit gets on the search screen for the same reason.

**A queue row can be ANSWERED, and until bl-2889 no mark on this device
could be.** The attention mark painted on two screens — the roster's rollup
and the conversation row's — and nothing in the app fired the server's `seen`,
so the one thing an operator could do about a mark was watch it accumulate.
Three decisions make it one control rather than three:

- **The act goes on the queue row, not on either mark.** `seen` names one
  conversation; the roster's mark is a *workspace's* rollup and cannot address
  it, and the conversation row's mark could but would put the answer on a
  screen whose subject is a workspace rather than the queue. The way from
  either mark to the answer is the roster's own queue entry, which is the way
  to this screen — so the mark leads to the place the mark is cleared.
- **The row is the whole address.** This is the one act this seat sends whose
  workspace comes from the row instead of the focus, because the queue spans
  every workspace it can see. A row act (§13.5) may take its workspace from
  the focus — a conversation list is only ever painted under one — and a queue
  row may not.
- **Nothing is read after it, and that is the lane's doing** (§14.1). The two
  trail acts below are each followed by a re-read because nothing stands over
  the trail. The queue has a held lane whose contract is *a frame whenever
  what needs the operator changes*, so the acknowledgement's effect arrives as
  the next frame, from the queue's one writer. The receipt's own remainder is
  decoded and adopted by nothing: a second writer could overwrite a newer
  frame with an older receipt, and the shape is read anyway because a `rows`
  array skipped is a shape this codec could misread (REMOTE §3).

It is a plain tap and not an armed one: `seen` discards nothing, and
`clear-trail` below stays this app's one exception to *tap is the act*.

**Nothing here reads a verdict out of an exit number.** yog derives what a
failed action IS four ways (the sentinel table, the `128 + n` signal reading,
the retirement key, the ack watermark) and REMOTE §9.17 put all four on the
wire as `failed`, `exit_label` and `standing` precisely so no seat
re-implements them — *"a seat that wanted the banner had to re-implement …
five derivations this document names one home for apiece, and whose failure
mode is a seat quietly disagreeing rather than failing to build."* Since the
protocol-13 re-vendor (bl-8e3c) the row reads all three: the line paints the
server's `exit_label` where it painted a number, and a `failed` row says so
and says its `standing` word, so the alarm (`live`) is told from a row a newer
clean run retired or the ack covered. What is not built is the banner over
them — §7.3's *rows standing `live`, grouped by `origin`* — which is a
surface of its own and waits for a ball that wants it; the words it is made of
now cross.

**`clear-trail` is the first armed control this app has**, and it is the
exception §13.2's *tap is the act* was waiting for. Every gesture the seat had
until now kept what it acted on: an interrupt keeps what is committed, a stop
leaves the transcript where it is, a refused call stays parked. This one
DISCARDS a durable record. The arm is two taps on one control, stated in the
control's own label — not a dialog, because a phone's back gesture must dismiss
anything modal and a confirmation a back press can answer is a confirmation
nobody read. It is cleared by leaving the screen, by firing, and by the ack
beside it: an arm nobody is looking at must not survive.

**Both acts are followed by the read that shows what they did**, which is also
the read that settles a lost one (§19.2). A watermark and a truncation are
invisible until the trail is read again — unlike a deposit, whose effect
arrives in the standing set on its own — so the re-read is what makes either
act visible at all, and it is made straight away rather than waited for. The
acknowledgement's effect is what the re-read shows: the rows that stood
`live` come back `acked`.

**What the walk reaches.** Both entries paint on the roster, so `act:attention`
and `act:ops` are observed there; the walk taps each in turn — from a fresh
launch rather than by backing out, because the way back is a bar control that
carries no rectangle — and the trail screen's own two controls give `act:ack`
and `act:clear-trail`. The queue screen has rows because the roster seed now
carries the server's own queue answer, which the §14 cache allows at any depth:
the queue pairs with nothing — and since bl-2889 each of those rows carries
its own `act:seen`, observed on the same `waiting` capture. All five
`parity.toml` lines are deleted.

**The probe's second fact grew a name** (§15.2). It reported the mark and the
first conversation row; it now reports one rectangle per NAMED control, because
these two entries are the only way to two screens and carry no accessibility
node either. The line the channel draws is unchanged and is what keeps it
bounded: the app names controls IT has, never one per thing in the world.

### 13.9 The ball pane: three reads at two widths (bl-d587)

`src/codec/balls.rs`, `src/seat/asks.rs`, `src/shell/screens/world/balls.rs`.
The phone's twin of lernie's §4.31, and it answers what this seat carried the
wire for and painted nowhere: **the task store the conversations are working**.
Until it landed an operator could watch work happen from a phone and could not
see the ball it was happening on.

**Three reads, and the wire is what splits them.** `balls` and `board` name no
workspace — they are about everything this seat can see — and
`workspace-balls` names one. That is the same predicate §13.8 already sorts the
world surfaces by, so the answer is the same: the two that name no place are
the roster's entries beside the queue and the trail, and the one that names a
place is offered on that place's own conversation list. There is nowhere else
either could go without inventing an aim.

**One control per read, and no switcher inside the pane.** A view switcher
would have offered the aimed read from a screen with nothing aimed — the wrong
claim wearing a control — and it would have made one widget carry three tokens
where three controls carry one apiece. The pane is one screen with three names,
each written at the arm that chose it (§15.2), and `View::screen` is the one
home of that word: it is the screen's name, the op's token and the harness's
tap target at once, because they are one thing.

**A view paints only its own answer**, which is §14's pairing law one surface
along. The pane holds one answer tagged with the read that produced it
(`Pane::view`), so opening the board under a held ball list paints the board's
own emptiness rather than the list under the board's name — the same refusal
`cache::read` makes of rows that disagree with their focus. Two emptinesses,
two sentences: *nothing read yet* is nobody asked, and *no balls here* is the
server answering with none. One sentence over both would say *there are no
balls* about a question nobody put.

**Opening is the ask, and nothing standing carries it.** The trail's rule
exactly (§13.8): a pane nobody has opened costs this device no radio, which is
§14.1's argument for the lane applied at the seat. A failure keeps what the
pane already had, which is `searched`'s rule and is here for its reason.

**Nothing here computes money and nothing re-derives a fleet's sentence**
(lernie §4.31, whose rulings transfer whole). `usd` was rendered on the box
that holds the price table, and a seat multiplying tokens by a rate of its own
would disagree with it quietly; a fleet's `label` is upstream's own sentence
about the cap, the tick and the lease. Both cross as strings and are painted as
they came, and **an absent figure is a fact rather than a zero** — it paints as
nothing. The counters, the micro-dollars and the attribution clauses ride in
the same answers and are decoded by nobody here: a phone that read them would
be holding a ledger it has no width to show, which is the codec's standing
grow-per-consumer rule saying no.

**The five acts landed in bl-f36e** and §13.10 is what they are. Both of
lernie bl-f7ae's rulings transferred: the `--as` stamp is the workspace's own
name and not an operator's, and `close` is armed because nothing reverses it.
The pane's whole vocabulary is off the ledger now — `parity.toml` carries none
of the eight.

**What the walk reaches.** Three new steps: `balls` and `board` from the
roster's own entries, each from a fresh launch, and `workspace-balls` from a
workspace's conversation list, walked before the row menu because a menu left
open would be over the entry. The server is not dialled, so what the pane
paints there is a read that failed and said so — which is what the parity gate
asks of these three anyway, the control being on the roster either way.

### 13.10 The ball pane's five acts (bl-f36e)

`src/codec/balls/act.rs`, `src/seat/acts/ball.rs`, `src/seat/worker/fold.rs`,
`src/shell/screens/world/balls/acts.rs`. The act half of §13.9: `assign`,
`release`, `close`, `create` and `update` are what CHANGE the store, and until
they landed an operator could watch a board from a phone and could not touch
it.

**The `--as` stamp is the WORKSPACE's, so this seat needs no identity**
(lernie DESIGN §4.35, whose ruling transfers whole). yog spells the field as
*"the ball's bound workspace name, never the operator `$USER`"*, and binding a
ball to a workspace IS that equality — so a seat that invented an operator
name would break the binding it was making. There is no box, no setting and no
derivation: the stamp is the focused workspace's name, read where the focus
lives (the worker), and the frame never sees it.

**They hang on the AIMED view and nowhere else, which is a departure from the
ball's own sketch and is argued rather than assumed.** `workspace-balls` is the
one of the three reads that names a workspace, so on that screen the stamp is
the pane's own subject. bl-f36e proposed offering `assign` on a board row too,
with the stamp being *the row's own claimant-to-be*; that is the desktop's
placement, and the reason it works there is stated in its own section — *"the
workspace it would be claimed for is the aim"*. On this seat the board is opened
from the ROSTER, where nothing is aimed, so there is no claimant-to-be to read
and the stamp would be a name this app invented. One rule with no holes beats
two placements with one.

**Every act is addressed at the row it hangs on, `create` included.** The
project is the one fact these five need that only a ROW carries — a workspace
row states no project (`codec::ws`; the wire's `workspaces` answer has no such
field) and this seat reads nothing else that does. So filing a new ball is
filing one *in the project of the ball under the thumb*. That is the ball's own
transferable rule — *an act is addressed at the row it hangs on, never at an
aim taken separately* — rather than an exception to it, and it is why there is
no project box: a picker for a project this seat cannot enumerate would be this
app asking the operator to be a read it does not have.

**A row is a control now, and a pick is navigation.** Tapping a `workspace-
balls` row makes it the pane's subject and tapping it again puts it down; the
mark is a glyph rather than a tint, because a tint is the one distinction a
monochrome screen and a colour-blind reader both lose. The pick carries no
`act:` tag, because it fires no op, and it is no more durable than a scroll
position.

**The title is the composer's** (§13.2's one shared row, and §13.5's rule at a
second site). Two of the five need text, this app types text in one place, and
a control that needs it is DISABLED with the reason stated beside it when there
is none — a greyed control says a thing is not live and nothing about what
would make it live. Nothing else is composed: a ball's body and an update's
note are prose, and a phone types a title.

**`close` is armed and the other four are not.** The test is lernie §4.20's and
it transfers: *undone by doing the other thing*. A filing is undone by
releasing or closing it, an amendment by writing the old words back, a release
by an assign. A close folds the trunk into the worktree, squashes the work onto
it and removes the worktree, and no verb reverses it — so it takes the arming
this app already has exactly one of (§13.8's truncation): two taps on one
control, spelled in the label, cleared by leaving the screen, by picking
another row and by the acts beside it. `Shell::armed` is still one bool rather
than a mechanism, because the two armed controls are never on screen together
— what an arm IS here is *this screen's irreversible control has been tapped
once*.

**Nothing new is decoded and no receipt is invented.** All five answer with a
captured run, which the deposit already reads the same way: a refusal arrives
in the server's own words on the banner, and a success says nothing. The
silence is paid for by a re-read — the pane is not a standing read, so a
filing, a claim or a close would be invisible until the view it happened in is
asked again, and `worker::fold::balled` asks it. That is `reread`'s rule on the
trail, at a second site.

**And never a resend**, like every act in this crate: a repeated `close` is a
second close, a repeated `create` is a second ball. The read that settles a
doubted one is the pane's own, and the sentence says so.

**The scheduling fields are NOT spelled, and that is recorded rather than
half-built.** A `create` or an `update` may carry `fields`: an ordered array of
priority, tag, parent and needs applications, each of which is a picker this
pane does not have. The desktop refused the same. Here the frame carrying one
is **refused by name** rather than read as the frame without it, because
answering a reprioritisation with a bare amendment is exactly the silent
misread REMOTE §3's third rule forbids —
`tests/conformance/requests.rs` records both by count and reason
(`create` and `update` are `Partial { reads: 2 }`).

**What the walk reaches.** No new step: the five controls paint on the
`workspace-balls` screen the walk already visits, and a disabled control's
rectangle is on the glass, which is what the parity inventory records (§15.5,
PARITY §4). The server is not dialled there, so what an operator would see is a
pane that could not read and five controls saying which ball to tap first —
which is what the gate asks of them.

### 13.11 The records screen: the conversation's machinery, one depth behind the transcript (bl-146b)

`src/codec/records.rs` + `records/{agent,steps,step,spine,inbox}.rs`,
`src/seat/asks/records.rs`, `src/shell/screens/records.rs` +
`records/parts.rs`. The phone's twin of lernie's §4.29 and §4.32, and the
group `parity.toml` cited for six ops at once: what the conversation IS and
may be done to (`agent`), its step census and one step's records (`steps`,
`step`), the spine it is anchored to and the config commit governing it
(`rail`, `governing`), and the mail nothing has taken (`inbox`).

**One screen and not six, because the subject is one noun.** Six covering
surfaces over one conversation would be six places to look for one thing. The
same argument one layer down makes the answers **one value and not six
fields** (`codec::Records`, lernie DESIGN §4.32's ruling transferred whole):
they are six questions about one conversation, retired together the moment
that conversation moves, and six fields would be six places to remember —
forgetting one paints one conversation's records under another's name. So
`Records` carries the workspace and the agent it was asked at, and
`Records::about` is the one reading of that pair: §14's pairing law over rows
and their focus, one surface along, exactly as `Pane::view` is.

**It is a depth of the transcript, not a surface over the roster.** The two
world screens (§13.8) and the ball pane's two unaimed views (§13.9) sit over
the depths because their reads name no place; these five name a
CONVERSATION, which is the deepest focus this app has. So the screen opens
over the transcript, backs out into it, and the focus underneath never moves
— which is the same predicate §13.8 sorts by, answered the other way.

**Opening is the ask, and nothing standing carries it** — the trail's rule
and the ball pane's (§13.8, §13.9): a screen nobody has opened costs this
device no radio, which is §14.1's argument for the held lane applied at the
seat. Six questions per opening and none between (the sixth, `lineages`,
arrived with §13.14). A failure keeps what the
screen already had, which is `searched`'s rule at a sixth site.

**They answer as one value or as one sentence.** The first read that fails is
the whole gesture's answer, because a partial fold would put one
conversation's spine under another's steps the first time one read failed on
its own. The cost is stated rather than hidden: a server that answers four
of the five and refuses the fifth by name gives this screen nothing. That is
the same trade `Records` was chosen for, and the remedy if it ever bites is a
protocol bump, not five fields.

**`step` is posted off a row, and the row is a control.** It is the one read
of the six that is about ONE STEP rather than about the conversation, and a
standing read of it would have to invent a selection and then hold it — a
second authority for a row somebody tapped (lernie §4.32). The desktop puts
its control ON each steps row; here a census row is already a full-width
control that PICKS, and the single act hangs on the foot addressed at what is
picked. That is §13.10's arrangement, and the reason it differs from the
desktop's is width: a phone row has no room for a second rectangle beside the
text it exists to show. The control is DISABLED with the reason stated beside
it while nothing is picked, which is §13.10's rule verbatim.

**A census row's ink is its framing** (STYLE.md §1: colour means state,
PROTOCOL 18, yog bl-ab53). The census is where a person looks to see what a
conversation has been DOING, and until `in_flight` the step being written right
now was spelled `killed` — the one word that makes a real interrupt legible —
so watching a working conversation showed a false interrupt on every step. The
word stays the server's; what the seat adds is the hue, read off one table
(`theme::framing`): `complete` is `Rest`, `failed` is `Error`, `killed` is
`Annotation` (STYLE.md's own *an interrupt*) and `in_flight` is `Working`
(its own *a step in flight*).

**And `framing` is now PICKED rather than carried as a string.** It rode as a
bare token while this screen only printed it, and this module's own rule is
that a token nothing branches on gets no table. A screen branches on it now, so
an unknown word must refuse at the decode by name rather than paint as the
nearest colour at a paint site — which would report a live step as a killed
one, the exact defect the bump exists to end. `wound` keeps riding as a string,
because nothing branches on that one.

**The line a census row is labelled with lives beside the decode**
(`StepRow::line`), not in the paint file that spends it — `roster::spoke`'s
rule (§13.14): a derivation inside a paint file is one no host test can reach,
and this one joins four fields and two optional ones. What the screen adds is
the picked mark and the ink, which are facts about the screen and not about the
step.

**The answer says which row it belongs to, so nothing here remembers one.**
`reply/step` echoes back the `seq` it was asked by, and the paint puts the
drill-in under exactly that census row. Two things follow and both are the
point: a drill-in that lands after the operator tapped another row cannot
paint under the wrong one, and there is no second name for *which step is
open* to drift from the answer. `worker::fold::drilled` folds it INTO the
records it belongs to, so a drill-in whose five were retired is dropped rather
than held.

**Nothing here recomputes a figure the server rendered** (§13.9's rule at a
second site). The flight strip's characteristics are prose one derivation
assembles with per-segment omission rules; the money is the server's spelling
of the integer beside it; the context percent is its own rounding,
deliberately **unclamped**, so a context that has outgrown its window reads as
`140%`. A seat that divided the two figures itself would be re-taking a
decision upstream took on purpose.

**Three things ride through unread and each is a decision, not an oversight**
(`codec::records`' own doc is where they are written; this is the summary; a
fourth, the `agent` answer's `held` object, left the wire at PROTOCOL 20 —
§13.7's note).
The `agent` answer's `nudgeable`/`stoppable`/
`stop_children` are the same gates the conversation ROW carries, which is
where `shell::controls` reads them; a `step` record's `value` is its `raw`
read again by a parser, and this seat paints the bytes; and a step row's
`auth_row` is the §8.3 sign-in affordance, whose act is unbuilt and cited in
`parity.toml`. Each is one fact with one home.

**`governing`'s `oid` is the first field this seat reads whose MEANING moved
under an unchanged spelling** (REMOTE §9.12, lernie §4.29). It named the fork
commit at PROTOCOL 4 and names the followed lineage's HEAD at 5, and no
mechanical check this repository owns can see the difference — §2 says so out
loud: *"a signature ledger records field paths and types, so it cannot see a
change of meaning under an unchanged signature."* So the trap is restated at
the decoder (`codec::records::spine`), where whoever paints the number is
reading.

**`governing` asked ABOUT a commit is the picking surface's read** (§13.16).
The server also answers *which config governed this conversation at commit X*;
`at` is a fork point, and until bl-99fd built the surface that names one the
anchored frame was refused by name rather than answered as the standing read —
the silent misread REMOTE §3's third rule forbids. It is now the read a picked
notch earns, and `governing` reads whole.

**The server's tokens are carried whole here, and picked on the conversation
row.** `agent` states the §5.1 state and the §11 flight class, which
`codec::conv` reads against tables because the row's controls BRANCH on them.
Nothing on this screen branches on either — it paints them — so they cross as
the server's own words, exactly as a step's `framing`, its `wound` and a child
card's `state` do. That is the difference between the two readings rather than
an inconsistency between them, and it is recorded as `codec.rs`'s third
narrowing. The alternative was a reverse lookup over the same table, which
buys a strictness no control here spends and costs an unreachable fallback.

**What the walk reaches.** One new step: `records`, tapped from the transcript
screen's knob row — the row that already says how much of this conversation is
on the glass — where the entry control carries the `act:` tags of every read
opening it asks (six since §13.14) (PARITY §2, *"the owed interactable for a read is the
affordance that reaches the view it populates"*) and its own rectangle, which
is the only way a harness reaches a control this app paints (§15.2). The
server is not dialled there, so what it captures is a screen that opened and
said nothing was read — and `step`, disabled, saying which row to tap first,
which is what the parity gate asks of it either way.

### 13.12 The candidates screen: one obligation spread, one accepted, the rest released (bl-2f17)

`src/codec/candidates.rs` + `candidates/act.rs`, `src/seat/acts/candidate.rs`,
`src/shell/screens/world/candidates.rs` + `candidates/acts.rs`. The phone's
twin of lernie's §4.36, over yog VISION §4.10's n-candidate path: spread one
ball's delivery obligation over n attempts, watch what each cost, accept one
and release the rest.

**The row says which acts it earns, and upstream's encoder is what decides**
(lernie DESIGN §4.36, whose ruling transfers whole). A science row's `diff` is
a work-diff row, and a work-diff row carries a `handle` or it does not: with
one it is a **candidate** on `attempt/<handle>` waiting to be accepted or
released, without one it is the ball's **own claim**, whose delivery
obligation is the thing a fan spreads. So the three controls are not a mode
this screen holds; they are what the row IS, and every value the acts take —
the project, the ball, the handle — is already on it. A typed handle box would
have been a chance to name a candidate that is not on the glass.

**`science` is where the candidate rows come from, and `work-diff` is not
consumed.** Upstream encodes both with one encoder *"so an attempt's identity
has one spelling anywhere"*, so this seat reads that object where it arrives —
inside a science row — and the work-review surface (bl-5a56) still owns the
`work-diff` read itself. One shape, one reader, and no op is spelled before a
consumer wants it.

**It is the ball pane's aimed view one noun along** (§13.9's placement rule at
a second site): `science` names a workspace and nothing else, so its control
sits on that workspace's own conversation list, beside `workspace-balls`.
Opening it is the ask — and here that is sharper than the trail's version of
the same rule, because `science` is **derived when it is asked** and nothing
behind it is stored: the same row a minute later is a statement about the
world a minute later, so a posted-once read would paint a moment that had
passed.

**A fan is the start with n in the middle, not a second start path** — which
is why it is `Act::Fan` beside `Act::Prepare` and `Act::Prompt` rather than a
third arm of the handle-act enum: it carries a prepared body the other two
have no use for. And it is a **chain rather than a gesture**: stage, spread,
then one ordinary firing per candidate. **The seat fires them**, because a
candidate prepared and never fired is a worktree balls made for nothing, so
firing is the completion of the act rather than a convenience offered
afterwards.

**What that forfeits is stated rather than hidden.** Upstream's terminal fires
each candidate itself *"with whatever variation you want between them"*, and
this seat fires n with one goal. Per-candidate variation is a surface — n
fields, or one edited n times — and it arrives with the ball that builds it;
what it is not is a reason to leave n worktrees empty. The first failure in
the chain is the whole gesture's sentence, and the listing is what says what
actually exists.

**The ball is always named.** All three take an optional `ball` upstream, and
omitting it is the bare project-repo gesture aimed at the integration branch —
a subject no row here names. Every gesture is composed off a science row that
names one, so a ball-less frame is refused **by name**:
`tests/conformance/requests.rs` records `fan` as `Partial { reads: 3 }` and
`deliver` and `retire` as `Partial { reads: 1 }`, each with that reason.

**The count is a stepper floored at two, and the floor is the CONTROL's.**
Upstream reads 1 and 0 as *materialize nothing and hand back the ordinary
claim binding*, which is a start and this app already has one (§13.2's
starter). So two is the smallest thing the control can mean — and the codec
still reads a frame stating either, because an encoder's inverse that refused
a number it can spell would be refusing a shape it understands. That is the
same split §13.8 draws for an arming: a floor is a property of the glass.

**Nothing here is armed** (lernie §4.36, transferring §13.8's test): an arming
is for an act whose product is that its subject is gone. `deliver` advances a
ref by the ordinary recursive delivery — git holds what it moved, the ball is
not closed. `retire` releases a worktree and changes no delivery target. What
they get instead is the unmaking's ORDER: accept above release.

**Two receipts are worth a sentence on success**, which is `acts::held`'s rule
at a second site — the banner says the one thing an operator cannot see by
looking at the screen they are on. Whether a retirement's source ref went with
its worktree is this project's own declared retention acting, invisible on
this listing, and the server states it; the seat PAINTS that answer rather
than predicting a policy it has not read. And a delivery that landed **no
commit** moved nothing — a silent success there would report a delivery that
did not happen.

**Three columns ride through unread and each is a decision** (`codec::candidates`
carries them): `usage`'s four counters, which is the ledger `codec::balls`
already declines to hold and which states no total to carry instead; `pins`
and `base`/`governing`, what an attempt was frozen against, which is the config
surface's question and unbuilt here; and `conversation`, an address this screen
offers no way to open. The diff's `files` list and its `source`/`target` refs
were a fourth and are not: the work screen paints them off the SAME value
(§13.15), because a science row's `diff` and a work-diff row are one shape with
one reader (`codec::workdiff`).

**What the walk reaches.** One new step: `science`, tapped from the workspace's
conversation list. The server is not dialled, so what it captures is a screen
that opened and said nothing was read — and the four controls, three of them
disabled with the reason beside them, which is what the parity gate asks of
them either way.

### 13.13 The fleet screen: two armings, one receipt, and no read at all (bl-477e)

`src/codec/fleet.rs`, `src/seat/acts/fleet.rs`,
`src/shell/screens/world/fleet.rs`. The phone's twin of lernie's §4.33: the
drone loop that runs a workspace's ready balls, and the alignment monitor that
reads what they commit.

**The naming trap is the first fact about this family, and it costs an
afternoon to rediscover** (lernie DESIGN §4.33, whose ruling transfers whole).
`fleet` and `disband` are the **loop** — claim this project's top ready ball
and start a drone on it, up to a cap. `arm` and `disarm` are the **alignment
monitor** — a cheap model reads each commit against its goal and records a
verdict on the trail. Two families, two settings, two carriers, and **one
shared reply kind**: all four answer `{"kind": "armed", "armed": BOOL}`, so no
reader can tell which family an answer belongs to by looking at it. **Every
reader here reads the OP back instead** — `FleetAct::said` composes the
sentence from the answer and the gesture together, and a seat that classified
off the reply would be guessing between two settings.

**There is no `fleet` READ and the screen reads nothing at all.** Whether a
loop is armed, how full it is and what it holds are on the `board` answer,
which the ball pane already paints (§13.9) — one fact, one home. So opening
this screen asks the server nothing, and the screen says where the answer
lives (*"what a loop is doing is on the board"*) rather than asking for a
second copy of it. It is the first surface in this app that is acts and
nothing else, and that is the ledger being honest rather than a gap.

**A success says something here, and that is `acts::held`'s exception earning
its keep.** Everywhere else in this crate a success is silent because a read
straight after shows what it did (§13.10's rule); this screen has no read, and
the state it changed is on a screen reached from another depth — so silence
would leave an operator with no confirmation at all. The sentence is the
server's boolean read against the op that earned it, which is the same
composition the naming trap forces.

**It holds the workspace it was opened on**, which is what this app does with
every aimed screen: these acts start drones and spend money in ONE workspace,
so a gesture composed against whatever the focus happened to be at the moment
of the tap would be a control that moved under the operator.

**Neither stopping act is armed, and that is an argument rather than an
omission** — the one lernie's ball asked for by name. §13.8's arming is for the
**unmaking**: an act whose product is that its subject is gone. Neither of
these is that. `disband` stops nothing that is running — everything already
started is untouched and keeps its ball — and `disarm` leaves every verdict
already recorded on the trail. Each is undone by doing the other thing, and an
arming on an act a tap reverses teaches an operator to tap through armings,
which is the one thing that would make the unmaking's arming worthless. What
they get instead is the unmaking's ORDER: the two that start something in the
first band, the two that stop them in the second.

**Two controls want DIFFERENT words out of one field, and the LABEL is what
says which.** This app types text in one place (§13.2). On the candidates
screen the picked row disambiguates two text-taking acts (§13.12); here a
project and a monitor's model are both wanted at once and there is no row. So
each control that needs a word states it in its own label while it is dark —
*"fleet — name the project to run"*, *"arm — name the monitor's model"* — which
is §13.10's enablement rule doing the disambiguating for free, and the field's
hint names both because both controls above say which of them they take.

**The cap is a stepper floored at one**, for the candidates screen's reason
one number along: a cap of zero is a loop that spawns nothing and still reaps,
which upstream refuses to spell as a cap at all, so it is not a value this
control can send. The floor is the control's and not the codec's — §13.12's
split, at a second site.

**What the walk reaches.** One new step: `fleet`, tapped from the workspace's
conversation list beside the other two aimed entries. What it captures is a
screen with no answer to show and four controls, two of them dark and saying
which word would light them — which is what the parity gate asks of them
either way.

### 13.14 Roster and discovery: which machines, which lineages, and what every op does (bl-3685)

**Superseded in part by §22** (bl-bf74): the aimed bar — its chips are verbs (§22 item 5). Where they disagree, §22 wins; this section stays as the record.

`src/codec/clients.rs`, `src/codec/lineages.rs`, `src/help.rs`,
`src/shell/screens/world/clients.rs`, `world/help.rs`. The phone's twin of
lernie's §4.28 and half of its §4.30, plus the surface neither seat had: the
op table itself.

**`clients` gets a screen, and the screen carries no control** (lernie DESIGN
§4.28, whose rulings transfer whole). **Two lifetimes on one row and it says
both**: `present` is an OBSERVATION — true at the instant the server answered,
recorded nowhere on either end — and the advertised set is a STATEMENT the
machine last made, which stands whether or not it is connected. A tool host
holds its connection only while it is waiting for work, so a busy machine and
an absent one are indistinguishable from here, and the row says so rather than
leaving an operator to read *absent* as *broken*. **The consent is stated on
every tool, present or absent**: `subject_cwd` is what yog's worktree lane
routes on, and a line that appeared only when true would make its absence
ambiguous. And there is nothing here to fire, because every other op in REMOTE
§5 is a MACHINE's — `invocations` above all, which a seat must never ask
because asking it DRAINS the foot's queue. What an operator *does* about a
tool call happens on the conversation making it (§13.7).

**A third fact since PROTOCOL 14, and it is the one that answers "is that
machine real"** (REMOTE §5, bl-ee21). `present` reads false for a box that
spoke ten seconds ago and for one that has never once connected, and on a
terminal seat it reads false for everything — every CLI verb opens and closes
its own connection. `last_seen` is durable where presence is deliberately not,
so a row with **no stamp at all** has never dialled: the enrolment was minted
and abandoned, and it is the row an operator can safely remove. The absence is
therefore said in words rather than left as a missing line, and the age is
spelled by `roster::spoke` in the units the conversation list already speaks —
the derivation lives there rather than in the screen, because a reading inside
a paint file is one no host test can reach.

**An advertised element has one reader wherever it is said.** A client row's
tools are the same facts this device presents in its own `advertise`, so
`codec::tools::tool_of` reads both — including the `input_schema`, which rides
through as the `Value` it always has and is painted by nobody. lernie declined
to DECODE it; here the decision is one layer along, at the paint, because one
shape with two readers is the drift this codec exists to prevent.

**`lineages` rides the records screen's read rather than taking a surface**
(§13.11 grows from five reads to six). It is the one of that set that names a
WORKSPACE rather than the conversation, and it is there because what it lists
is what the spine half's `governing.follows` is one of — a list with no home of
its own would be a screen about a word. Everything §13.11 says about the group
holds: they answer as one value or as one sentence, and the first failure is
the whole gesture's answer.

**`help` is answered from the table this repository already vendors, and that
is a reading rather than a shortcut.** §2 rules that the corpus and the spoken
version move together — *"a protocol bump upstream is a re-vendor and a
rebuild here"* — and a peer of another version is refused fail-closed at the
§3 preface. So for any server this build can talk to, the vendored table IS
that server's table, and asking for it would be a radio spend for an answer
already compiled in, on the device §14.1 exists to keep asleep. The screen
therefore works with nothing dialled, which is the right shape for the surface
an operator opens when they do not know what a control does.
`tests/conformance/requests.rs` records the wire shape as one this codec never
sends, and the `act:help` tag rides the entry that opens the screen — PARITY
§2's *"the owed interactable for a read is the affordance that reaches the
view it populates"*.

**One reader, two consumers.** `crate::parity` judges this app against the
table's `surface` column and the help screen paints the other three, so
`parity::roster::read` is now a fold over `help::rows` rather than a second
parse of the same file. Two readers of one file drift within a week.

**The aimed entries move into bands, and that is the growth this ball
forced.** A workspace's conversation list now reaches four surfaces of its own
— its balls (§13.9), what its attempts cost (§13.12), its two armings (§13.13)
and its machines — and four full-width rows over a list is most of a phone
screen, with the list itself being what gives way for them. So they share two
bands of two. TWO bands rather than one, because `workspace-balls` is the
longest screen name this app paints and a row of four would put the last of
them off the glass, which is bl-f36e's finding: a control off the glass is one
the parity inventory cannot record and a thumb cannot reach.

#### And the bands became one bar, because they were never a shape (bl-6e8a)

The paragraph above is the record of a ledger growing, not of a surface
anybody designed. Three more entries arrived (§13.15, §13.17, §13.19), the
chunking put them two to a band, and what an operator got was **seven buttons
of seven different widths wrapped over four rows**, a third of a phone screen
above the list they are supposed to be secondary to. The complaint was
*incoherent*, and the widths were the tell: a layout whose only rule is *fill
until the row ends* says the labels are the point.

**The shape is one row of seven equal chips** (`screens/world/aimed.rs`), and
the ball offered two — this, horizontally scrollable, or a bottom tab bar with
an overflow menu. Both offered shapes were refused for the same measured
reason, and it is bl-f36e's finding turned into a layout rule:
`shell::act::act` returns without recording when `is_rect_visible` is false,
so **a control off the glass records no `act:` tag** and the parity gate reads
it as unproven, which is red (PARITY §5). A scroller would therefore trade the
gate's meaning for a few points of width, and an overflow menu would hide four
of the seven behind a gesture no walk performs. Equal division is the one
shape in which the COUNT of controls is a fact the layout cannot lose: seven
shares of the width, all seven laid out, all seven on the glass, and a label
too long for its share elides against that share instead of pushing its
neighbour off. The bottom is not available to a tab bar anyway — bl-192c gave
the floor to the controls row and the starter, and *what claims it first is
what may never be pushed off it*.

**The label and the op token are two names on purpose.** The token stays the
one name the wire, the `act:` tag, the harness's rectangle and the screen name
all share; the chip shows a short noun, so `workspace-balls` reads as *balls*
on a surface where every entry is already this workspace's and the prefix says
nothing. The order is what the workspace is DOING first — balls, science, diff
— then the machinery that runs it — fleet, clients — then the wiring
underneath — config, login.

**Two things the ball asked for are not built, and neither is an omission.**
*Marking the active surface* would mark nothing: this bar is painted on the
conversation list and every chip opens a screen that REPLACES that list, so
the bar and the surface it names are never on the glass together. It is a way
in, not a tab strip, and a tab strip is the shape that was refused. And
*greying where the server does not offer the op for this workspace* has no
fact to read: the help table classes these seven `control` world-wide (§15.5)
and no answer this seat holds narrows one to a workspace. Inventing the
narrowing here would be §8's forbidden re-derivation of world state; if the
server ever carries a per-workspace offer set, it goes on the wire first and
this bar reads it — the same order the tuning pair's capability took
(§9.4, bl-dfbb).

**What the walk reaches.** Two new steps: `clients`, tapped from the aimed
band, and `help`, tapped from the roster beside the queue and the trail. The
help screen is the only one in this app that needs neither a server nor a
seed — the table is compiled in — so its picture is the vocabulary itself.

### 13.15 Work review from the glass: what an agent wrote, and what it changed (bl-5a56)

`src/codec/files.rs`, `src/codec/workdiff.rs` + `workdiff/file.rs`,
`src/seat/asks/review.rs`, `src/shell/screens/files.rs`,
`src/shell/screens/world/work.rs`, `src/shell/screens/preview.rs`. Reviewing
what an agent changed, away from the desk, is the phone's own workflow — and
the two ops that answer it name two different subjects, so they are two
screens.

**`files` names a CONVERSATION, `work-diff` names a WORKSPACE, and the
placement follows from that** and from nothing else (§13.11's rule and
§13.12's, each at another site). The worktree listing opens over the
transcript, backs out into it, and the focus underneath never moves; the churn
listing is an entry on the workspace's aimed band, beside the three that were
already there. Nothing here is a mode, and neither screen holds a subject the
other could contradict.

**Each is one question asked at two depths, and the deeper answer carries the
shallower one whole.** Upstream says it out loud — *"a listing and one entry's
bytes are one question asked at two depths"* — so `path` and `file` are
parameters rather than second ops, and an ask that names one answers the
listing again beside the bytes. That is what lets the fold REPLACE what it
holds rather than merge into it: nothing pairs a late preview with a listing it
was not read beside, and `paned`'s rule needs nothing added to it.

**The answer does not echo what was asked for, so the FOLD names it.** A
`files` reply carries a preview and no path; a `work-diff` reply carries a
patch and no address. §13.11's drill-in is the opposite case — `reply/step`
echoes its `seq`, and the paint asks the answer which row it is under — and the
guarantee here has to be bought somewhere else, so it is bought at
`seat::asks::review`, which is the one place the parameter is known. A preview
that lands after the operator tapped another row paints under the row it was
asked for, which is the whole of what the echo was for.

**The patch is bytes, and that is a decision at a different altitude from the
desktop's.** lernie composes the bare listing of both reads and never asks for
a patch at all, so its ledger records the field as one that *"can never arrive
here"* (§4.33). This seat asks — a phone is where a review happens when the
desk is elsewhere — and what it does with the answer is paint it. Nothing
parses a unified diff into hunks: the server bounded the bytes, and a second
reading of them here would be this app deriving what §8 says it may not. It is
the one shape in this app that gets §13.2's horizontal scroller, because every
line of a patch MEANS something and a wrapped line is a changed line.

**One diff row, two answers, one reader** (§13.14's rule, and the reason this
ball touched the candidates screen at all). A science row's `diff` object IS a
work-diff row — upstream encodes both with one encoder *"so an attempt's
identity has one spelling anywhere"* — so `codec::workdiff` reads it and
`codec::candidates` composes the value rather than restating four of its
fields. The two screens then differ in the QUESTION and not in the shape: what
an attempt cost is §13.12's, what it changed is this one's.

**The state token is READ here, and it is the counter-example to the rule
beside it.** `codec::records` carries the server's state and flight words
because nothing branches on them; a diff row's `state` decides which fields the
row HAS — `unreadable` states no refs, `absent` states no oids — so a decoder
that carried it whole would be guessing at every field under it. An unknown
state refuses naming itself.

**`at` is not spelled, and the citation is the pin.** `files` also answers
*this worktree as of commit X*; `at` names a TREE, which is VISION V1.2's pin —
an assertion about the world, not an arrangement of one screen — and the
controls that would make one (`pin`, `unpin`) are `parity.toml` lines. So the
anchored frame is refused by name, exactly as `governing`'s is (§13.11), and
`tests/conformance/requests.rs` records `files` as `Partial { reads: 2 }` with
that reason.

**A directory paints and does not tap**, which is the trail row's rule (§13.8)
at another site: it has no bytes, and upstream resolves `path` against the
listing it just built, so a tap on one would be a gesture with no answer.
**Every attempt's churn paints**, with no pick at all: the churn IS the work
diff's answer, and a listing that hid it behind a pick would be a screen about
a word.

**What the walk reaches.** Two new steps: `files`, tapped from the transcript's
entry band — where `records` now shares a band with it rather than taking a
full-width row of its own — and `work-diff`, tapped from the aimed band, which
is five entries and therefore chunked rather than written out in pairs. The
server is not dialled, so each captures a screen that opened and said nothing
was read, which is what the parity gate asks of them either way.

### 13.16 The fork point: the picking surface, and the act that hangs on it (bl-99fd)

`src/codec/fork.rs`, `src/codec/records/spine.rs`,
`src/seat/acts/fork.rs`, `src/seat/asks/records.rs`,
`src/shell/screens/records/points.rs` + `records/acts.rs`. The fourth act of
§13.5's roster, held back on a read rather than on a surface, and the phone's
twin of lernie §4.29.

**`fork` is not a `RowAct`, and that was attacked before it was built.** The
ball asked the question outright and the answer is no: the other three address
the conversation — the same two facts, one parameter apiece, one long-press
opening one menu — and this one names `parent` rather than `agent`, carries a
role and a skill list, and its SUBJECT is a point in a history rather than the
history. The grouping's own argument (`codec::row`: *"they arrive together,
differing only in the one parameter"*) refuses it, so it is `Act::Fork` with a
module of its own.

**And it is not on a transcript row either**, which was the other half of the
question. The refs a fork can take are the operable notches of the spine and
the workspace's `config/<name>` heads — `rail` and `lineages`, both already
read by the records screen (§13.11, §13.14). The picking surface is therefore a
PLACEMENT and not a new question: the two lists become controls where they
already paint, and the act hangs on that screen's foot.

**Two picks, two lists, and neither moves the other.** `step` addresses a
census row and `fork` addresses a fork point; they are different lists, so a
second pick is not a second authority for one thing. What tells them apart on
the glass is §13.13's rule — a dark control states in its own label what would
light it (*"fork — tap a notch or a lineage"*, then *"fork — say what the child
should do"*).

**A notch with no commit is not a control.** Upstream states the commit exactly
where the notch is reachable, so *unpinnable* is the server's answer rather
than this app's reading, and an unreachable notch paints as a label — the trail
row's rule (§13.8) at another site.

**What crosses is the whole commit; what paints is the clipped one.** `rail`
answers both and this seat now reads both — `spine.rs`'s own doc anticipated
the day the pinning gesture existed. A gesture naming the short form would be
asking the server to resolve a prefix this app chose the length of.

**Picking a commit asks what governs THERE, and that is what lifts the
anchored refusal.** `governing`'s `at` was refused by name while no surface
could name a commit (§13.11); the pick is that surface, and what the read buys
is the one fact a child's role resolves against that the standing read cannot
state — the policy at the child's own fork point. Picking a LINEAGE asks
nothing: a `config/<name>` head IS a policy, so the answer would be itself.

**The answer says which notch it belongs under, because the ask names it.** A
`governing` reply carries no commit — it is the same shape either question
earns — so the fold carries in the point it was asked at, exactly as §13.15's
two reads do, and a policy that lands after another notch was tapped has no row
to paint under.

**`skills` is empty and a frame pinning any refuses by name.** A skill set is a
choice off the same config a role is, and no read on this wire lists one, so a
control offering names would be inventing them (lernie §4.29 reaches the same
place from the role's side). `tests/conformance/requests.rs` records `fork` as
`Partial { reads: 1 }` with that reason. `role` is `worker`, this seat's one
role, and the goal is the foot's own field — the candidates screen's shape
(§13.12) at a second site.

**Nothing here is armed** (§13.8's test): an arming is for an act whose product
is that its subject is gone. A fork's product is a child.

**What the walk reaches.** No new screen: the records step already walks, and
what it now captures is two controls on that foot — both dark, each saying
which tap would light it — plus the fork points as controls. `act:fork` and
`act:governing` are on the glass there, so `parity.toml` loses its last
conversation-act line.

### 13.17 The admin surface, and which arming each deletion takes (bl-f645)

`src/codec/admin.rs` + `admin/act.rs`, `src/seat/asks/admin.rs`,
`src/seat/acts/admin.rs`, `src/shell/screens/world/admin.rs` + `admin/acts.rs`,
`src/shell/screens/records/acts.rs`. The config files a world's policy is
written in, the task branch a workspace is marked with, its inbox flush, and
the two deletions — the phone's twin of lernie §4.30 and §4.20.

**The screen is aimed, and it matters most here.** It holds the workspace it
was opened on (§13.13's rule) because one of its acts deletes that workspace: a
gesture composed against whatever the focus happened to be at the moment of the
tap would be a control that moved under the operator.

**Two of the three config destinations name no workspace, and they are on that
screen anyway.** `config` is ONE op with a destination parameter, so splitting
its destinations across two screens would be two homes for one op. What the
screen holds is the workspace; what a destination names is the destination's
own business, and the label says which.

**Three destinations of five, and the other two are refused by name.** A
`litany-workflow` names a workflow and a `branch` names a lineage, an origin and
a PATH inside a config tree — choices off reads this app does not make. Reading
one of those frames as one of the three this seat spells is the silent misread
REMOTE §3's third rule forbids, so `tests/conformance/requests.rs` records
`config` as `Partial { reads: 6 }` with that reason.

**`settings` rides through unread, and that is the fifth ride-through.** The
server answers a config read as a typed control per setting — a provider row, a
text box, a list, a bounded number — beside the file's own bytes. A form built
out of them is a surface this seat does not have; what it has is the composer,
which edits the FILE. Painting both would be two renderings of one file, and
only one of them can be written back.

**The composer is the editor, and a read is what seeds it.** Tapping a
destination reads that file and loads its bytes into the field, so the flow is
read, edit, write. It seeds **once per destination**: a re-read of the file
being edited keeps the draft — a tap that discarded work is a tap nobody dares
make — and switching destinations loads the new file, which is also how a bad
draft is thrown away. A write KEEPS the draft too, because the server may refuse
it and clearing the editor would charge a retype for the server's *no* (lernie
§4.20's toll).

**Which arming each deletion takes, and the wire is what decides** — the ruling
this ball was asked for. Deletions are the one place a dialog-free arming must
be more than one tap (§13.2 has no modals: a phone's back gesture must dismiss
anything modal, and a confirmation a back press can answer is one nobody read).
This app has two idioms, and each deletion takes the one its own op's grammar
implies:

- **`delete-workspace` takes bl-f36e's typed box, as an ENABLEMENT.** The server
  refuses unless `typed` matches the workspace's own name, so the box IS the
  arming and the seat invents nothing: the control is dark until the field holds
  that name, and **dark rather than absent**, because the parameter is missing
  and not the subject (lernie §4.20). It sits on a band of its own above the
  three acts that are not unmakings — the fleet screen's ORDER (§13.13) at the
  one site where the act really is one.
- **`delete-agent` takes bl-35bd's two taps on one label.** Its `typed` is a
  PARAMETER and not an arming: an empty box deletes the one conversation and its
  name typed back takes the descendants with it, so both values are gestures
  somebody meant and the box can arm nothing. The arming therefore has to come
  from the glass, and two taps is what this app already has. The label says
  which of the two gestures the field has composed, since nothing else on the
  glass can.

**And `delete-agent` is not on the admin screen at all**, because its subject is
a CONVERSATION: it lives on the records screen's foot, one band above `step` and
`fork`, where the conversation it unmakes is what the screen is about. That is
the same placement rule every surface here follows and the reason the admin
screen's own unmaking is the workspace's.

**`marks` is a read and a write under one op token**, exactly as `config` is: a
frame with no `branch` asks what the workspace is marked with, one with a branch
sets it, and the write's receipt is the branch the server RE-READ — so nothing
asks again after it. `codec::request` splits its ask and act tables on exactly
that field.

**The learning loop's veto is here too** (`proposals` / `proposal`, REMOTE
§9.22, bl-5070). litany's reviewer stages what it learned as a real config
patch on a branch of its own, and the whole loop turns on a person reading it
and saying yes or no; before the two ops there was nothing on this wire that
could, so the veto lived at a command on the server's own box — an `ssh` and a
container `exec` on a server install, which is the thing this boundary exists
to make unnecessary. They are **new shapes, so `PROTOCOL` did not move for
them**; what a client owes them is a re-vendor to gain them.

**They are on THIS screen and not one of their own**, because a proposal is a
candidate CONFIG commit: the same subject this screen reads and writes, one
branch along. A surface of its own would be a second home for one subject, and
the operator about to accept a config patch is the operator who wants the
config it patches in front of them.

**The listing is asked when the screen opens, beside the mark** — a read that
needs no pick, which is the rule this screen already applies to `marks` and
withholds from `config`. Tapping a row asks for that proposal WHOLE, which is
the same op at its second depth (`files`' shape at a third site); tapping it
again puts it down and re-reads the bare listing, because a reading of a
proposal nobody has picked is a reading under no row. The whole diff paints
under the LISTING rather than under its row: it is the tallest thing on this
screen, and a row that grew by forty lines would move every row under it out
from beneath the thumb that tapped.

**`fresh` is read and never inferred.** An empty `lineages` would imply it, but
the wire states the derivation so a seat need not own one (REMOTE §9.4) — only
the server can be sure the two were read in one pass, and this is the site where
getting it wrong means accepting a patch written against a config that no
longer governs anything. It paints as its own state: `fresh` at rest, `stale`
in the annotation accent.

**Which arming each verdict takes, and the rule is the one already drawn.**
`accept` TAKES what the operator has just read, which is the `pass` case
(§13.7) — the thing being read before the tap is the whole reason the control
is there — so it is a plain tap. `reject` DISCARDS a durable record somebody
else made, which is `clear-trail`'s case (§13.8), so it takes two taps on one
label rather than a dialog a back gesture could answer. Neither is dark for
want of a typed word and both are dark without a pick: the settle's parameter
is a proposal, and a proposal is chosen from the listing rather than typed.

**A settle is followed by the listing read again** — the trail acts' rule, one
surface along. Accepting fast-forwards the lineage and deletes the staging
branch and rejecting deletes it, so either way the row is gone and a screen
standing on the old listing would still be offering it. A refusal is litany's
own sentence, painted verbatim: a stale proposal, an ambiguous one and an
unknown id come back in the server's words, and this seat has no second opinion
about any of them.

**`scan` unmakes nothing** and is not armed: it delivers the mail that is there.

**What the walk reaches.** One new step: `config`, tapped from the aimed band,
which is six entries now. The server is not dialled, so it captures a screen
that opened and said nothing was read, and four controls — three dark, each
saying which word would light it. `act:delete-agent` rides the records screen,
which the walk already visits.

**The settle band rides that same step** (bl-5070), and the walk sees it for
the reason the deletions are seen: both verdicts are painted whether or not a
proposal is picked, dark and saying what would light them, so `act:proposal` is
observed on a screen with no server behind it. `act:proposals` rides the
listing's rows, which a corpus-seeded walk carries; a walk that opened this
screen against a dialled server with nothing staged sees the read's own
sentence and no rows, which is why the settle band and not the listing is what
the parity inventory rests on.

### 13.18 The offering seat: the URL, the pending rows, and the two acts that settle one (bl-f51c; yog REMOTE §15.1 steps 1 and 5)

`src/codec/offer.rs`, `src/seat/acts/offer.rs`, `src/seat/worker/after.rs`
(`offered`, `settled`, `pending`), `src/symbol.rs`,
`src/shell/screens/world/admin/offers.rs`.

**This section replaced the minting seat** (bl-2ee8). That seat fired REMOTE
§8.4's `enroll` and displayed the answering envelope — a leaf AND ITS PRIVATE
KEY — as a QR the next device scanned; the surface that showed it had a back
control whose whole product was forgetting the key. REMOTE §15.4 retired the
act and the envelope together, and here they are deleted together:
`codec/enroll.rs`, `seat/acts/enroll.rs`, `envelope.rs` and the `enrolled`
reply are gone, and nothing on this seat ever holds another device's key.

What an operator-grade phone seat does instead is REMOTE §15.1's two ends of
the operator's job:

- **Mint an offer.** Two controls on the admin screen's foot, `offer operator`
  and `offer foot` — two rather than a toggle, because the grade is which of
  two devices is being let in (REMOTE §4.2) — each taking the device's name
  from the field and dark while it is empty. The act is
  `{"op":"offer","workspace":W,"name":N,"grade":G}`; the answer, `offered`,
  is the registration URL and its expiry.
- **Show it.** The **offers surface** covers the admin screen under its own
  name (`overlay::OFFERS`): who the offer is for, the URL as text (a long
  press copies it), the sentence saying it works once and for ten minutes,
  and the URL as a QR — `symbol::encode` over some sixty characters, a small
  symbol where the envelope needed version 33 — painted as one mesh at a
  whole-device-pixel pitch, as before.
- **List what is pending.** Under the symbol, and reachable on its own by the
  `offers` control beside the two mints: every pending offer of the focused
  workspace as *name · grade · state · word*. The rows are re-read every four
  seconds while the surface stands, because a row moves `open → claimed →
  proved` on the NEW device's clock.
- **Approve, or decline.** Two controls under each row. **`approve` is dark
  until the row is `proved`** (`OfferRow::approvable`) — the server refuses an
  approval of anything else, and the control says so before the wire does.
  `decline` is always live. The operator's whole job is to read the word off
  the new device (§5) and approve the row that shows the same one.

**One value holds the surface** — `codec::Pending`: the workspace it was read
for, the URL minted here if one was, and the rows — on the worker's standing
and the snapshot, never in the §14 cache. Every act re-reads the rows behind
itself (`worker::after::pending`), which is also the read that settles a lost
reply: none of the three acts is ever re-sent (§19), and the rows say whether
a mint landed, an approval seated its row away, or a decline voided one. A
refresh keeps the URL the surface is showing; a listing read for another
workspace does not paint under this one (`Pending::about`).

**Closing is only closing.** The name line's control and the platform's back
drop the value (`Cmd::Forget`) and cross no wire. There is no key to forget:
the URL carries none, and a second look at it is one `offers` away from
nothing — the URL itself is not listed, so an operator who closed the surface
before the device scanned mints again under the same name, which REMOTE §15.1
says replaces the code.

**Grows-only on the way in** (REMOTE §3.2): a row state this build has never
heard of is carried as its word and enables nothing; a grade word is said
back as the server said it.

**What is not built, named.** The offer has no typed verbs on this seat
(`/offer`, `/offers`, `/approve`, `/decline` are the desktop's); the controls
above are its whole surface. A row's expiry is carried and not painted — the
phone states the ten minutes once rather than counting them down. And the
walk (§15) reaches `offer` and `offers` but not `approve` or `decline`: a
pending row is a server's answer and the walk dials none, so `parity.toml`
cites the two.

### 13.19 Sign-in from the glass: the act, and the third held lane (bl-5a41)

REMOTE §8.3's pair, consumed. The gap it closes is upstream's own and is
structural rather than a misclick: a sign-in performed at THIS seat spawns
`bz --login` on this phone with a workspace directory derived here, so the credential lands
where no agent will ever read it. The server runs it instead, inside the named
workspace's own directory, and streams the flow back — **nothing credential-shaped
crosses this wire**, at either end (§8.3: the token moves from the provider to
the server's box over the provider's own channel).

**Two gestures, and the wire already had both.** `login` is the act: it starts
the run and answers the run's STANDING rather than waiting a browser's minutes
out. `login-tail` is a held read: buffered from the start, live to the settled
exit, the exit's frame last. Their receipt and their first frame are the same
value at the same moment, which is what lets the act seed the tail with no
special case (`seat::acts::login`).

**It is a depth, not a control on the composer's row.** The provider selector
under the composer states each row's credential fact and stays tappable
*because* an operator may be about to sign it in (§13.2) — and what a sign-in
produces is a URL to copy, a device code to type and, when it fails, a command
to run by hand. None of that fits in a popup over a composer, and a band under
it would push the transcript off the glass for the minutes a browser flow
takes. So it is the seventh aimed entry beside the admin screen: one
workspace, what it can sign in to, and room to read.

**The screen lists the sign-in CATALOG, and the selector lists the routing
TABLE** (edition 24, bl-892e; upstream brazen bl-6feb). They are two reads in
one row shape, and they answer different questions. `providers` is the rows a
run in this workspace can route to — the rows its config names, plus the
built-in presets a credential resolves for — and a preset nobody has signed
into is **absent** from it; signing in is exactly how it enters. `catalog` is
every row carrying a sign-in flow, signed in or not, read off the config and
the credential store and never the network. A fresh workspace therefore has an
empty table and a full catalog, so a sign-in screen painted from the table
would offer nothing to sign into — which is why this screen reads
`snap.catalog` and the composer's selector reads `snap.providers`, each the
server's own rows with the server's own sentences on them, and neither derives
anything. One row reader serves both (`codec::pick::row`); the catalog rides the
§14 cache beside the table under the same per-workspace pairing, so the screen
opens on what the server last said and corrects itself a round trip later.
Opening the screen IS the `catalog` ask, exactly as opening the records screen
is its five, and the chip that opens it carries `act:catalog` beside
`act:login` for that reason (PARITY §4).

**Tapping a row opens its tail; the button beside it starts a run.** The two
are different gestures and the wire says so, one a read and one an act. A row
that cannot be signed in shows the server's reason where the verb would be and
its button is dark — the greying discipline the selector already keeps, which
never derives the reason and never hides the row. The server's refusal for an
unsigned workspace arrives as the act's own `ok: false` and is painted in the
banner, where every refusal in this app is.

**The lane's stop condition, which is this rung's real decision.** The other
two lanes take theirs from the world: the queue stands for the seat's whole
life, and the tail stands while the focused row states a flight. A sign-in has
neither, so it is bounded from both ends and needs both.

- **The glass says which run is watched.** A lane on a provider nobody has
  picked would be a held socket for a question nobody asked, so tapping a row
  (or starting its run) is what makes one wanted. **Leaving the screen does
  not make it unwanted** (bl-95f2): a run waiting for a code outlives the
  screen it was started from, and a back press that dropped the watch dropped
  the waiting run with it — the only way forward was a restart, which mints
  a new address and voids a code already fetched. So the watch is kept until
  another row is picked or the focus moves to another workspace, where the
  same row name is another pair; a quiet held read is the whole cost.
  The watch lives in the WORKER, beside the lane it governs (§14.1's "one
  reader, one authority"), and the snapshot carries it back with the lines —
  so which row is open has one home and the screen paints rather than
  remembers it.
- **The run says when it is over.** The server's lane ends at the outcome
  frame, so a seat that went on wanting one would redial a FINISHED sign-in
  once a cadence for as long as the screen stood open — replaying a settled
  buffer and ending again, forever. The fold's own `outcome` is the gate, and
  the lines stay on the glass after it: what an operator needs most from a
  failed sign-in is the reason and the fallback command, and a screen that
  cleared itself at the moment of failure would take both away.

**A frame folds by the LANE it came from, never by the subject.** The server's
cursor is per read, so a lane that expired at its hold hands the next one the
whole buffer from zero (§8.3: *"a dropped lane, a re-attached seat and a
settled run are one case"*). Folding that onto what stands would print every
line twice. So the first frame of a lane this fold has not seen REPLACES it
and every later frame of the same lane appends — which is also why the act's
receipt can seed the fold with no special case, and why nothing here needs to
know whether a frame is the first.

**`err` is which stream a line came down, never a verdict on it.** bz writes
its whole human-facing flow to stderr, the authorize URL included, so the two
streams paint the same and neither is coloured. It is upstream's own defect
(their bl-b4e5, defect 3) arriving here as a rule.

**Every row is finished from this phone** (bl-ee2d; REMOTE §8.3 at edition
31, yog bl-0127). This paragraph used to say a browser-only row could not be
completed from a phone at all, because its redirect bound to the server's
loopback. The server no longer fires that flow. Two things can come back from
a start, and the glass finishes either:

- **A device-capable row** streams an address and a user code and its run
  stays up polling. Unchanged: both are doors (§24 item 5), the human finishes
  in the phone's browser, and the run settles by itself.
- **A row with no device endpoint** prints its authorize address and stops,
  with nothing stored and **no `outcome`**: the run is waiting for a code. The
  lane states the address as the `authorize` key on every frame while it
  waits, so the seat acts on a fact and never finds a URL in prose.

**What the screen does while a run waits** (`signin/finish.rs`; the words
are `crate::signin`'s). Under the tail of a fold that states `authorize` and
no `outcome` (`LoginView::awaits`):

1. `open the sign-in page` — a door in the brand whose tap hands the address
   to the phone's browser through the same typed door every address here
   uses (`tools::paper::to_browser`), and whose long press copies it. Held to
   the one address rule: `https://` or it is not a door (`signin::page`).
2. A paste field (`PASTED`, the registration door's field kind: one
   machine-written line, uncorrected) and `send`, dark until something is
   pasted.
3. `send` is `login` again for the same workspace and row with `code`: the
   paste with the whitespace around it dropped and nothing else touched
   (`signin::pasted`) — some pages hand over `code#state` and some a whole
   address, and the box that checks it is the one that reads it. **Which of
   those a row's page gives is said by the run's own lines**; this seat names
   no vendor and no shape.

**The code's receipt is not a new run's** (`seat::pass::login::handed`). The
finish is the same run's second command line, so the lane already held goes
on being followed — its cursor carries every line the finish prints and the
exit after them. The receipt is the whole standing, and adopting its lines
would print whatever landed in between twice; what is taken from it is the
one standing fact, that the run stopped waiting, so the paste door leaves the
glass at once and a code cannot be handed over twice. `outcome` 0 then reads
`signed in`; anything else is the run's reason as the last line and the
fallback beside it, as it always was.

**`authorize` is replaced, never accreted** (`LoginView::absorb`): the newest
frame's word is the truth, present or absent. It is the one key of the fold
that is not an append.

**Leaving for the browser loses nothing, and no state was added to make that
so.** Which run is watched is the worker's and outlives a trip to another
app; a waiting run is quiet, so its lane ends at the server's hold with no
exit, which is not a failure — the fold is unsettled, the lane is still
wanted, the next pass redials it, and the replay states the address again. A
process the platform killed meanwhile has forgotten which row was open;
opening the screen and tapping the row is the same `login-tail`, and the
same replay.
What was pasted and not yet sent stands in the shell until it is sent, until
`start over` replaces the run it was for, or until no run on the glass is
waiting for it — never merely because the screen was left (bl-95f2). Coming
back to the screen therefore shows the same waiting run, its door and its
paste; no copy of the server's state is held to make that so — the watch is
which row is open, and the lane replays the rest.

**A code nothing is waiting for is refused in the server's words**, in the
banner — never started, already settled, or a server that restarted and
forgot the run. The sentence names the restart, and the row's own `sign in`
is that restart: there is no second verb, and the tail is not edited on the
strength of a refusal — the lane says what stands. A code in doubt (the reply
lost) is never re-sent: it is spent once, and the tail says whether it was
taken (`acts::login::SPENT`).

**The edition gate is the key itself.** Only a server at edition 31 or later
writes `authorize` (§8.3: an older one *never wrote `authorize`, so no seat
that honours the table sends it* a `code`). Painting the paste door exactly
when the fold states one is therefore the gate, with no edition carried to
the screen: against an older server the lane stops on bz's own instruction,
with no exit and no field. `crate::ledger::spells` would answer the same
question from a number the snapshot does not carry, and would be a second
statement of what the frame already said.

**The finish, as it stands on the glass** (bl-95f2, from driving it on a
device):

- **A row's standing is its own line under the name**
  (`signin::standing`). It used to ride after the name on the row's button,
  and a qualified name (`<row>@<machine>`) is long enough that the line was
  elided before the state — the two rows that most needed it could not be
  told signed-in from not.
- **Under `open the sign-in page`, one sentence** (`signin::FIRST`): *the page
  may ask you to log in first; the code comes after*. A browser holding no
  session with the vendor asks for its own login, which otherwise reads as
  the sign-in having failed; the seat cannot know in advance whether it will.
- **The start reads `start over` while its row's run waits for a code**
  (`signin::start_word`), because firing it then replaces that run (REMOTE
  §8.3: only the newest URL can be finished).
- **The keyboard does not cover the field or `send`.** The keyboard's inset
  shrinks the safe area the screen scrolls in, so while the field holds the
  caret the two are scrolled into view — a no-op when they already show.
- **The keyboard's own paste key works.** games-activity's connection does
  not answer an IME's paste action (`performContextMenuAction`), so only a
  clipboard chip — a plain commit — reached the field. `dev.yog.Pasting` is
  seated in its place before the native side is handed it and answers paste
  by committing the clip at the caret; `KEYCODE_PASTE` takes the same path.
  This mends every mirrored field (the registration door and the needle
  too), and it is a read the platform grants the app holding input focus.

**What this does not solve.** There is no paste *button* of the app's own:
the paste is the keyboard's. **A row whose vendor refuses this seat's
pasted-code flow** — a client registered with no redirect the flow can use —
fails on the vendor's page, in the vendor's words, and nothing the server
returns says so in advance: the catalog row states a credential fact and a
`blocked` reason, the lane states lines and `authorize`, and neither knows
what the vendor holds for the client. The app does not guess; the run's own
lines are what it shows. A loopback-redirect row's last step is copying an address out of the
browser's address bar from a page that did not load — legible, and awkward
on a phone; that is the row's shape upstream.

**A row on another machine signs in that machine** (bl-3085; REMOTE §5.7).
The catalog carries `<row>@<client>` rows after the server's own, and
`login` and `login-tail` name such a row whole, so the run is the far
machine's and the credential is minted and kept there. The list here is flat
— it is not the rule's three menus (§25) — so each row is named whole, which
is what tells the server's `chat` from a machine's. Two sentences follow
the name (`crate::signin`, read through `codec::pick::machine`): the
button's help says which box the run starts on, and the line under an open
tail says `signs in <machine>, for the model calls <workspace> routes to it`
instead of the server's sentence. Either flow on another machine completes
from this phone exactly as the server's does: the address, the device code
and the wait for a pasted code arrive on the same lane and are the same
doors. *(A third sentence stood here until bl-ee2d — that a sign-in opening a
web page opened its browser on the far machine and was finished at that box.
It stopped being true at edition 31 and is deleted, with `signin::browser`.)*
The machine is the row's own `client` key (§25 item 6; bl-7df4), never a
reading of its name; a row that states none is the server's own.

### 13.20 The conversation list is a tree, and the recency order is taken over it (bl-06d3)

**Superseded in part by §22** (bl-bf74): where the tree stands — inside the switcher (§22 item 7); the tree itself is kept. Where they disagree, §22 wins; this section stays as the record.

`src/roster.rs` (pure, under the floor), painted by `src/shell/screens/rows.rs`.

**A subagent is not a conversation somebody started, and the list said it
was.** A workspace whose root had dispatched two named children painted three
sibling rows in age order with nothing distinguishing them — the operator
could not see the tree that stopping, messaging and adjudication all address.
The server had already said so: `depth` is on the conversations row and has
been since REMOTE §9.4's rung landed, and this seat read it and dropped it.

**Two facts, and the second was the reason the first could not simply be
painted.** The wire's order is §2.3's descent — id-sorted siblings, pre-order
within a subtree — so a row's parent is the nearest row above it one rung
shallower. bl-e837 sorted that flat by recency, which is right for a phone (a
list you thumb is a list of what moved) and which destroyed the adjacency an
indent depends on: an indented row three places from its parent says less than
no indent at all.

**So the recency order moved one rung up.** The SUBTREES are ordered newest
first and each keeps the server's own descent inside it. Nothing is derived to
do it: a root row's `last_active_unix` is already *the subtree's* last action
(REMOTE §9.9 says so in those words), which is exactly the key a subtree wants
— and a child's own stamp never lifts its tree, because that would count one
fact twice and put a busy tree in two places. The sort stays stable, so
subtrees sharing a stamp keep the server's order between them.

**A row whose root this answer did not carry is a subtree of one, not a
special case.** The first row opening a subtree even at depth 2 is the general
path with the parent absent, and it needs no arm of its own.

**The indent is the desktop seat's own** — 16 points a rung, capped at eight,
added over a bounded count rather than multiplied out of a wire width — because
two seats reading one `depth` off one wire must not disagree about what a
subagent looks like (lernie `ui/convs.rs`). The row is laid out BESIDE its
indent rather than padded inside it, so the tappable rectangle the parity walk
observes is the row a thumb actually sees.

#### The indent alone was a poor witness, so the thread is drawn (bl-4d17)

The offset above says a row is somebody's child and nothing else. An operator
looking at a phone's list could not read the tree back out of it: two children
of one parent look like two unrelated indents, a child three rungs down looks
the same as a child one rung down that happens to follow a deeper row, and
nothing at all says which row a given indent hangs FROM. The operator's word
for it was *clumsy*, over a screenshot with three of the failure on it.

**So the column between a row and the screen edge carries the thread**, in the
reddit/HN idiom: one rule per rung of depth, continuing down past every row
whose level still has a sibling to reach, and an elbow turning into the row's
own box. `src/roster/thread.rs` is the reading and `src/shell/screens/rows/
thread.rs` is the ink.

**The box is the language's row, not a box** (bl-83be, `docs/STYLE.md`): bare
ground at rest with a hairline under it, a tint only under a thumb, no
outline; its first line in the row's tone and the lines after it in weak
ink, so the list reads as names and the state each is in. The rails are
faint ink — structure, read after the words. The workspace bar above it
(§13.14, bl-6e8a) and the admin foot (§13.17) are bands of the same chips,
each an equal share of the width, a label eliding inside its share rather
than pushing a neighbour off the glass.

- **The reading is taken off the descent, not off a parent field**, because the
  wire carries no parent id. §2.3's order is id-sorted siblings in pre-order,
  so *"does level L have a later sibling below this row"* is answered by
  looking forward for the first row shallow enough to close the subtree — the
  same fact `roster::ordered` already relies on, read once more. `threads`
  returns one `bool` per column, outermost first, and the LAST entry is the
  row's own: `true` is an elbow whose rule carries on (├), `false` is the last
  child (└). A root's rails are empty, which is the general path with no
  ancestor rather than an arm of its own.
- **The rails share the indent's cap and its arithmetic.** Past eight rungs the
  OUTERMOST rules are the ones dropped, so the elbow is always in the column
  the row's box begins at; and the painter reads every column's centre out of
  `roster::indent` rather than learning the step, so the two halves of one
  column cannot disagree.
- **They are strokes, not box-drawing glyphs.** `└` and `│` are the idiom's
  usual spelling and neither is in egui's bundled proportional face — the
  precedent is `ATTENTION_MARK`, where U+25CF painted as the missing-glyph box
  on the first screen an operator lands on. A stroke also spans a row of any
  height, and these rows are one, two or three lines tall.

**And the box beside it is painted rather than handed to a button**, which is
what fixes the other two halves of the complaint. `egui::Button` CENTRES its
text — that is the whole of why the list read as two alignments, short rows
centred and long rows apparently left-aligned because they had overflowed the
edge — and `TextWrapMode::Truncate` elides a whole galley to ONE row, so a
two-line row cannot ask for it. Each line is laid out as its own single-row
job against the box's width, so **every line elides with `…` and nothing
clips**, at every depth.

**A row's words are `roster::lines`, and every one of them is folded to a
single line there.** REMOTE §9.10 carries *the provider's own first clause*,
and a clause may be three sentences with hard breaks in it: unfolded, one
failed call took four lines of the list and pushed the rest off the glass. The
row now says `failed · <clause, one line, elided>`; the whole text is on the
conversation screen, one tap away. A reddened row with no clause still says
nothing extra, which is the third thing it is. An empty preview is no line at
all rather than a blank one, so a list of conversations nobody has spoken in
is a list of short rows.

The fixture that proves it is the walk's own: `screens-seed.sh` hangs two fans
off the roots the corpus answer already carries, at the `conversations` depth
only — three depths, siblings that continue and siblings that end, one long
preview that must elide and one failure with a hard break in it. Every row is
a COPY of a server row with the fields that say where it sits moved onto it;
no field is invented, which is the rule the `running` seed already keeps.

## 14. The standing pass: the paint-first cache (bl-de96), and the held lanes beside it (bl-8e3c)

Switching out of the app and back re-read the whole world through the wire
while the operator watched three empty lists fill. The operator's ruling is
recorded with its own caveat — *generally opposed to caches, amenable here* —
and this section is what that permission is bounded by. §14.1, added when the
wire moved to protocol 13, is the other half of what stands between passes:
the two reads the server answers as a sequence, and how this seat holds them.

**One writer, one reader, one authority.** The model's worker writes after a
pass the server ANSWERED; the model's boot reads it once, synchronously,
before the first frame; the next cadence read replaces whatever it painted.
Nothing consults it to decide anything — it decides only what is on the glass
for the second before the first answer lands. It is never consulted again for
the life of the process. The queue's envelope in the file is the attention
lane's last frame (§14.1) rather than a read of the pass's — still an answer
the server gave, written by the same writer at the same moment.

**The focus rides with the rows, because rows are only paintable under the
focus they were asked at.** That is the invariant `Snapshot` already keeps,
and the file keeps it too: a stored depth that disagrees with the stored focus
is refused rather than half-read. It also means the app reopens where the
operator was, which is the same fact rather than a second feature.

**It stores the server's own envelopes, and that is a deliberate deviation
from the ball's sketch.** bl-de96 asked for the decoded snapshot serialized
with a version stamp; writing that means writing a reply ENCODER, and
`tests/conformance/replies.rs` records why this client has none — *"a reply
encoder would be a second implementation of the server's own spelling with
nothing to check it against"*. `Entry` alone is a tree of blocks and untyped
usage, and an encoder for it would drift from the decoder the first time a
field moved, silently and only in the cache. So the file holds the reply
envelopes verbatim and reading them goes through the ONE decoder every wire
answer goes through. What the sketch was protecting against — a local file
speaking with the server's authority — is answered instead by strictness:
**any doubt discards the whole file**. Absent, unreadable, not JSON, another
layout version, another protocol version, an envelope the decoder refuses,
an envelope of the wrong kind, a depth that disagrees with the focus: one
answer to all of them, because a caller has one thing to do with all of them.

**Two version stamps, because two things can move**: the file's own layout,
and `hello::PROTOCOL`, since the envelopes inside are the wire's bytes and a
protocol move can change what they mean.

**It is written on change and nowhere near the enrollment path.** A pass whose
snapshot equals what was last stored writes nothing; a live conversation
changes every pass and a quiet one never does, and the write is proportionate
either way, because this app already paid to receive the same bytes over TLS
on the pass that produced them. The file is `<internal>/cache/seat.json`, a
sibling of `<internal>/wire/` — material and snapshots share no file and no
directory, and nothing in `crate::cache` reads or writes a key.

### 14.1 The held lanes beside the pass (bl-8e3c)

`src/seat/lane.rs`, `src/seat/pass/adopt.rs`, `src/seat/pass/publish.rs`,
`src/transport.rs` (`Seat::hold`, `Open`, `Hangup`), `src/codec/follow.rs`
(`Stream::absorb`), and — since bl-5a41 — `src/seat/pass/login.rs` with
`src/codec/login.rs`.

**There are THREE lanes since bl-5a41**, and the third is why this section
reads as a mechanism rather than as a pair. `login-tail` (§13.19) is
follow-class for the same reason the other two are — its answer is written at
the provider's pace, not the asker's — and it needed nothing new here: one
arm on `Subject`, one fold in `adopt`, one line in `wanted`. What it DID
need was a stop condition of its own, and §13.19 states it, because the two
that were here have theirs from the world (the queue stands for the seat's
whole life; the tail stands while the row flies) and a sign-in's is its own
run ending.

**The premise this replaces.** §7 used to say the tail was *"read one shot
at a time, and no connection is held"*, on REMOTE §5.5's words about a
read that starts holding nothing. That was true of the ask and false of the
intake: the wire intake this seat dials HOLDS every follow-class read — the
first frame at connect, a frame per change, the terminator when the hold
ends, thirty seconds being the follow lane's own bound. A one-shot read of a
held lane blocks for the whole hold. `follow` was already in that class, so
the 500 ms live tick was blocking for a step at a time and decoding the last
append alone; protocol 10 put `attention` in the same class (REMOTE §14.1),
which made the standing pass — it asked the queue on every cycle under an
open conversation — wait a hold per pass. The server's own note names the
hang and the remedy: the strict-equality preface is what converts it into the
upgrade sentence, and this seat is the upgrade.

**The ruling: the phone holds these lanes, beside the pass, on one
mechanism.** The alternative was attacked first and refused on its own
terms. A one-shot ask with an explicit bound needs the wire to offer one, and
it does not — neither `attention` nor `follow` carries a field a seat could
shorten the hold with. The seat-side bound is a hang-up after the first
frame, and that parks a server thread per read for the hold's length: sixty
of them a minute at the tail's old rest, on a lane whose whole reason is to
cost the server nothing while nothing changes. So the seat holds, which is
the desktop seat's shape (lernie DESIGN §4.12: *"a read that deliberately
never finishes, and therefore one that must never be in the serial pass"*),
and the three costs §7 priced for holding are paid or dissolved:

- **A held socket.** One per lane, the follow lane only while the focused
  row states a flight. Against the pass's one to three connections every two
  seconds, a lane redialled once per thirty quiet seconds is the cheaper
  read — which is REMOTE §14.1's argument for the lane, arriving at the seat.
- **A second thread.** A lane is a reader parked on one held connection and
  nothing else: it decodes nothing and decides nothing, and hands each frame
  to the worker down the worker's own command channel (`Cmd::Lane`). The
  worker adopts a frame where it adopts every gesture, so **no lock is
  added** (AGENTS.md rule 7 keeps `state.rs` the only home for one) and the
  standing keeps its one home — `queue` and the tail's fold are fields of
  `Standing`, written by the worker and by nothing else. The desktop crosses
  a lock here; this seat already had a channel.
- **The real append fold.** `Stream::absorb` is the server's own operation
  copied — `fold(a).absorb(fold(b)) == fold(a ++ b)` — so a server frame and
  this seat's accumulation agree by contract. The attention frame replaces
  (REMOTE §14.1's own ruling) and the follow frame appends (§5.5's), and the
  two folds are two arms of one `adopt`, chosen by the lane's subject and
  checked against the reply's kind.

  **The fold has a second half since PROTOCOL 15** (bl-ee21): the frame's
  `tools` list appends by the same rule the prose accretes by, and what the
  concatenation MEANS — two transitions per call, merged by `tool_use` — is
  `codec::follow::window`'s, derived on every read rather than stored beside
  the transitions. `tools` is required and empty-included, so a frame in the
  pre-15 spelling refuses by name rather than reading as *nothing is running*.

**The pass is the lane's clock, and a special case dissolved with it.** A
lane is opened by a pass and only by a pass: every pass ends by making what
stands match what is wanted — the attention lane always, the follow lane
while the focused row flies — hanging up what is no longer wanted first and
dialling what is missing after, and only when the server has just answered.
A lane that ended, for any reason (the hold's bound, the step's commit, a
socket that went away, a dial that failed), is reopened at the next pass and
never by itself. One rule covers the redial-storm case (a server that is
down costs one failed dial a pass, and the pass's own grace is the
sentence), the hold-expiry case (REMOTE §10's *"a stream that ended and a
dial that failed are one case"*, re-asked within a cadence), and the
step-end case (§5.5: the fold is emptied, the committed entry arrives with
the next transcript read, and the next stream's first frame is whole). There
is no lane-side timer, no retry counter and no back-off, because the
cadence already is one.

**A frame decides whether it is still wanted by its lane's id, never by its
subject.** The worker hangs up a lane whose subject the focus has left
*before* it opens one on the new subject, so a frame from a dropped lane
carries an id no held lane has and is ignored — including the old stream's
end, which must not empty the new stream's fold. The hang-up is a socket
shutdown from the worker's thread (`Hangup`, a cloned handle on the same
socket), which wakes a reader parked up to a hold away; a flag it could only
read between frames would not. Stopping the model is the same act on every
lane, so a stop is seen at once rather than at the next frame.

**What moved on the surfaces.** The queue has one asker now — the lane — so
`Cmd::Attention` and `Model::list_queue` are gone: the queue screen (§13.8)
opens and asks nothing, and the pass under an open conversation asks three
questions again rather than four. The live tick (`LIVE_REST`) is gone with
the one-shot follow read: arriving text appears at the server's write
cadence, which is what bl-4822 was reaching for with a poll. `Seat::ask` is
now `Seat::hold` with every frame collected, so a held lane and a one-shot
answer differ only in who reads the frames and when — the one door REMOTE
§3's *"the streaming form is not a second form"* asks for.

**What rung 2 inherits** (§17.1, bl-b82d). The lane reader is the mechanism
a foreground service holds from the pocket; what that rung still decides is
the lane's own stop condition and how a frame becomes a notification without
a worker on the glass to adopt it. Rung 1's scheduled fetch is untouched —
it asks `workspaces`, which is not follow-class, and is answered in one
frame by any intake.

**The harness holds too.** The scripted server (`src/test_support/serve.rs`)
gained two turns — `Hold`, frames and then the connection kept open until the
seat hangs up, and `Feed`, frames written as the test sends them, the
terminator when it drops the sender — so a test is the world changing at
the moment it says so. The attention lane is served aside from the script,
by op: it stands for the seat's whole life and its redial's timing against a
test's gestures is nobody's to script, so scripting it positionally would
have put one line in every script and made every request index a moving
target. The follow lane is positional, because its dial is the pass's and
the pass's order is a script.

### 14.2 The poster: an act leaves at once (bl-2cad)

`src/seat/poster.rs`, `src/seat/worker/post.rs`, `src/seat/say.rs`,
`src/seat/model.rs`.

**The principle** (operator): things really happen on the server, and every
interface should be able to read its own replica and send in parallel,
regardless of what else is going on. The wire already says so — a seat's reads
and acts are each a connection of their own (REMOTE §3) and none excludes
another; the one exclusive read in the protocol is a tool host's `invocations`
(§5.1), which no seat asks.

**The defect.** Every wire crossing this seat made, the three held lanes
aside, ran on the model's one worker thread, as an arm of one command table.
So a message the operator sent waited in the worker's queue for whatever read
the worker was inside: a pass of up to four reads, a lane's dial, the five
reads the records screen opens with, the read that follows another act. Each
is a fresh connection with a five-second connect bound, so on a slow network
the gap between the tap and the message leaving was that bound several times
over — and the composer's echo stood muted the whole while, with nothing on
the wire.

**The shape is the desktop seat's** (lernie's poster beside its asker: *"on
its own thread because an act must not wait behind a read that is mid-pass"*).
Two threads over one `Seat`:

- **The worker makes every read.** The pass, a gesture's read, the read that
  shows what an act did, and the tending of the held lanes — unchanged.
- **The poster posts every act**, the moment the handle sends it, on its own
  connection. `Model`'s act handles (`model/acts.rs`) send down the poster's
  channel and no longer down the worker's.

**What an act earned goes back to the worker as a command** (`Cmd::Posted`).
Each act is two halves (`worker::post`): the crossing, which the poster runs,
and a fold — what the answer does to the standing, and the read that makes the
act visible (§13.9's re-pane, the trail's re-read, the pending offers, the
candidates listing, the assignments). The worker owns the standing and makes
every read, so the fold is run there, and the pass that follows is the
worker's as it always was. **No lock is added and nothing is shared**: the two
threads meet at two channels, which is how a lane's frame already arrives.

**Acts are serial among themselves.** The operator said them in an order, and
a start is two gestures that must stay adjacent (§8.1). What they are not
serial with is any read — in either direction: a focus move or a refresh does
not wait behind an act whose reply is slow.

**Where an act is aimed is the poster's own copy of the focus, and the handle
keeps it right.** The focus used to be the worker's alone, which was sound
only because the worker spent every command in order. Now the handle builds
the focus once per focus gesture and sends it to both threads — the poster
first (`Model::aim`, `Cmd::Aim`, `Post::Aim`) — so *tap a conversation, then
send* lands where the tap aimed even while the worker is still reading the
conversation before it. One move is not the operator's: a start is followed
into the conversation it founded (§25), which the worker does when the list
first shows the row. It tells the poster (`Post::Founded`) with the count of
the operator's moves it was made after; both threads count the same gestures
off the same handle, so a count behind the poster's own means the operator has
moved since, and the follow is dropped there exactly as that move will
overwrite it on the worker. A count, not a comparison of places: a tap on the
place the operator already stood is still a move.

**The read that follows an act is asked at the focus the act was posted at**,
not wherever the worker stands when the receipt arrives — it is about the
place the act was fired from.

**Stopping joins the poster first, then the worker.** Every act already said
is posted before the poster returns, and its receipt is in the worker's queue
ahead of the stop sent after it — so nothing said is dropped on the way out.

**What this does not change.** No act is ever sent twice (§19.2); the three
fates and the sentence a lost reply earns are as they were. The cadence, the
grace (§13.2), the cache (§14) and the lanes (§14.1) are the worker's and
untouched. The tool host (§6, §18) was always a thread and a connection of its
own.

**The harness.** The scripted server takes connections in order, so a test
that says something waits first for the worker to rest, and one that says two
things in a row waits for the pass the first receipt woke (`Snapshot::passed`)
rather than for a predicate already true. `seat/tests/parallel.rs` is the one
case about the moment the worker is not resting: a rendezvous feed tells the
test a read is at the server and unanswered, and the message must reach the
next scripted turn while it is.

## 15. Render-and-see: the headless emulator loop (bl-243b)

An agent working on this app could not look at it. Every verdict was either a
host test over pure code or an operator's eyes on a phone, and the whole class
of defect between them — *the screen paints, but the way to it does not
exist* — was unreachable by either. `make screens` closes that: a headless
emulator boots, this app is installed, a named walk drives it through its
screens, and each one leaves a PNG an agent can read and a verdict a gate can
fail on. `scripts/screens.sh` is the loop; `scripts/screens-seed.sh` is what
puts the device in each state, split from it because a seed is what a screen
IS and the loop is what is DONE with it.

### 15.1 The accessibility tree still cannot be read, and now we know why

The ball behind this section asked for structural assertions read out of
`uiautomator dump`, and **that surface does not exist**: egui paints into one
opaque view, so the dump comes back as a single `android.view.View` — no label,
no button, no row, and byte-for-byte the same XML on every screen. The dump is
captured beside every screenshot anyway, so the emptiness lives in the run's
own evidence rather than in a sentence somebody has to believe.

**bl-fe4c walked the way out and it was a dead end.** The parity gate (§15.5)
wanted exactly that tree, and its ruling preferred exporting it over any
self-report. What was found, in this order, is worth keeping because each step
looks like the answer until the next one:

1. **eframe's `accesskit` feature alone does nothing here.** It enables
   `egui-winit/accesskit`, which pulls `accesskit_winit` — whose android
   adapter compiles only under that crate's own `accesskit_android` feature, an
   implicit optional-dependency feature in no default set which neither eframe
   nor egui-winit forwards. The fall-through is a `null` adapter whose update
   method has an empty body: every frame's tree is built and dropped, and the
   dump is as empty as before. eframe is Android-aware enough to `compile_error!`
   on the wrong activity backend here, and still never enables the right
   adapter — that guard is the gap's fingerprint.
2. **Naming `accesskit_winit` directly does put the real adapter in.** No
   Gradle work and no Java of ours: the crate carries a prebuilt DEX and
   installs its own `View.AccessibilityDelegate` on the GameActivity surface at
   runtime.
3. **And then the app aborts.** Raising its first accessibility event,
   `accesskit_android` (`event.rs:64`) unwraps the JNI call
   `getParent().requestSendAccessibilityEvent(..)`; under GameActivity's
   surface view that call returns a `JavaException`, and the unwrap is a
   `SIGABRT`. Measured on the emulator, in this walk's own output: the roster
   painted, the dump attached, and the next step found a dead app and a
   launcher. The same three lines with the same unwrap stand in the newest
   `accesskit_android` release, so it is not a version behind.

**So the dependency came out, and the reason is users rather than tests.** An
accessibility client is not only `uiautomator` — it is TalkBack. Shipping this
would abort the app for exactly the people accessibility exists for, which is
worse than exporting no tree at all. The manifest records the failure at the
line where the dependency would go; **bl-a6f3 is the named exit**, and it is
one feature, one dependency and one deletion when upstream stops unwrapping.

**The fallback is PARITY §6's own** — *"a debug-gated in-process inventory: the
shell serializes the act-tags it painted to a file the harness reads. No new
dependency; weaker, because it is self-reported rather than observed"* — and
the assertion in §5 is unchanged either way, because only where the inventory
bytes come from differs. `src/shell/act.rs` is the recorder; what it can
honestly claim, and the disclosure argument for the channel it writes to, are
stated there.

### 15.2 So the app states what it painted

`src/shell/app/probe.rs` writes one line to logcat when what it would say
changes — the app's answer to *"what am I showing?"*, which is the only place
that fact honestly lives. It carries **two kinds of thing and no more**:

- **the screen's name**, written at the dispatch arm that chose it. Not
  derived a second time from the same state: a derivation beside a branch is a
  second authority for one fact, and the two disagree the first time a branch
  moves.
- **one rectangle per NAMED control, in device pixels** — the name spelled at
  the paint site (`note_control`, generalized under bl-35bd from the mark's own
  field). None of them carries text or an accessibility node, so a rectangle
  the app states is the only way a harness reaches one: the mark, which is the
  sole way into the configuration surface (§13.2); the first conversation row,
  whose long press is the only way into the row menu (§13.5); and the roster's
  two world entries, which are the only way to the trail and the queue
  (§13.8). The app says where it put each; the harness taps there and still has
  no say in what the tap means.

  **The composer is on that list, and it is the walk's typing door**
  (bl-8bbb). The field is a platform `EditText` now, but that buys the harness
  nothing: it is one view inside an app whose accessibility tree is a single
  opaque surface (§15.1), so it can no more be found by name than an egui
  widget can. What reaches it is the rectangle the app states — `tap_control
  composer`, then `adb shell input text` — and that is the whole of the door.

  **The vocabulary is the APP's, never the world's.** One rectangle per control
  the app HAS is a channel that grows when a surface is built; one per row on
  screen would grow with the world, and that is the line this channel draws —
  which is why a list reports its first row and no other.

**Nothing else may go down this channel, and the reason is disclosure.**
Logcat is device-wide and readable by anything holding the debug bridge, so a
bar title or a row label written here is world state published to the whole
device — the same editorial rule the task store keeps (AGENTS.md). A screen
name and a rectangle disclose the shape of an app whose source is public
anyway.

The marker `yog.screen` is in the MESSAGE, never the logcat tag:
`android_logger` tags a record with its module path, so a tag filter is a
harness coupled to where a file happens to live, and it would go quietly
silent the day that file moves. Every fact is frame-scoped like
`Shell::back` — taken at the end of the pass — so a screen that stops painting
stops saying it is there, and a stale rectangle can never be tapped.

### 15.3 The server is not dialled, and does not need to be

Two seeds put the app on any screen with no server anywhere:

- **A leaf, minted per run by `openssl`.** `transport::Seat::open` builds a
  configuration and dials nothing, so a self-signed CA and a leaf under it are
  enough to make the device a seat. The address names a closed port; the wire
  failure is painted, which is a screen worth a picture in its own right.
- **The paint-first cache (§14), seeded from `corpus/`.** This is the
  "recorded endpoint": the rows are the reply envelopes vendored out of the
  server's own codec, not a second spelling invented in a harness, and the
  **focus stored beside them is what selects the screen**. Roster, conversation
  list and transcript are three seeds of one file rather than three
  navigations, which is the same fact §14 already keeps — rows are paintable
  only under the focus they were asked at.

The cache's two version stamps are read out of `src/cache.rs` and the
repo-root `PROTOCOL` file (bl-6fec) by the seeding script rather than restated
in it. A stamp that outruns the script makes the app discard the file, which
surfaces as the wrong screen name and reddens the walk — the failure is loud, and it is loud in the
one place that already knows.

### 15.4 What gates

**Structure, and reachability.** The screen the app says it painted, against
the screen the walk asked for — then, once, what the whole walk could reach
(§15.5). Still no golden image and no pixel diff: a picture that fails on a
font bump teaches nobody anything, and the PNGs are for eyes, not for
assertions.

The walk, and the standing assertions it exists for:

| step | seed | asserts |
| --- | --- | --- |
| `cold` | nothing provisioned | the bootstrap chooser is the first screen |
| `roster` | a leaf | a leaf alone makes this device a seat, and "main" is its roster |
| `settings` | — tap the mark | **the configuration surface is reachable from the roster** |
| `back-to-roster` | — tap the mark | the mark toggles: a way in with no way out is the same defect wearing the other face |
| `waiting` | — tap the roster's queue entry | the whole-queue surface is reachable, and paints the seeded queue (§13.8) |
| `trail` | — relaunch, tap the roster's trail entry | the trail is reachable, and its two acts are on the glass (§13.8) |
| `conversations` | focus at a workspace | the conversation list paints under its focus |
| `row-menu` | — hold the first row | **the long-press synthesis works on a device**, and the three conversation acts are on the glass (§13.5) |
| `transcript` | focus at a conversation, at rest | the chat screen paints under its focus, and the nudge is offered |
| `running` | the same, with the stop gates on | the two stop controls paint under the server's own gates |
| `parity` | — every dump above | **every `control`-classed op is reachable or cited** (§15.5) |

**The registration door (§5) is not a beat yet** (bl-f51c). The chooser names
its three controls for the harness (`lernie`, `thrall`, `yog`) and a tap on
the first opens the door — captured by hand on the emulator when it landed —
but as a walk beat the tap missed on two runs in three: the cold screen's
insets are still settling when the probe that places the tap is read. The
beat waits on a reach that re-reads the rectangle at the moment of the tap.

**The seeds grew a state, not a screen** (bl-fe4c). `transcript` and `running`
are the same screen; what differs is the conversation row's own gates, which
REMOTE §3.1 and §9.4 put on the row so no client derives them. Three controls
live behind those gates — *stop*, *stop all* and the *nudge* — and a walk that
only ever saw one state could not observe the other's controls at all. The
`running` seed sets the two booleans to their other lawful value; it invents no
field and reads no spelling the codec does not already decode. The options the
controls row is made of (the providers reply, the roles the workspace is
actually set to, one provider's models) are seeded for the same reason: without
them there is no picked provider, so the model selector is disabled and the
§9.4 tuning band does not paint. The sign-in catalog is seeded beside them,
because the sign-in screen paints it and not the table (§13.19).

The pair in the middle is the assertion the loop was built for. It found its
first defect immediately and the defect was in the harness's own premises: the
walk was run against a stale APK, and the screen it drove had a heading no
source in this tree emits. A loop that cannot tell you which tree you are
looking at is a loop that will eventually lie to you — which is why `make
screens` builds nothing and refuses an APK that is not there, rather than
quietly rebuilding one.

**And it now says when the APK is older than the tree** (bl-c3fc). Refusing an
absent artifact left the harder half to a sentence in the README: an APK that
EXISTS and is three commits behind passes every check the walk has, and the
pictures are of a build nobody meant to look at. `scripts/screens-freshness.sh`
is the last preflight beat — the APK's mtime against the newest **tracked** file
under `src/` and `android/` — and it **warns rather than refuses**, because the
loop is often run deliberately against a known-good artifact while the tree is
mid-edit and a refusal there would be wrong. Two scope decisions are the whole
design. Prose is out: a docs edit does not change what the APK paints, and a
guard that fires on every commit is one that gets ignored, which is this
guard's own failure mode wearing the other face. And **tracked only**, which is
load-bearing rather than tidy: the APK is BUILT under `android/`, so an
enumeration of the worktree would compare every fresh build against its own
build tree and call it stale. It is its own file for the seam reason the seeds
have one — everything else in the walk needs an emulator, and this needs a git
index and two mtimes, so it is the one preflight question a host test drives
both directions of (`tests/freshness.rs`, eight arms including the empty-set
guard `make line-cap` already keeps).

**One beat is not about a screen at all** (bl-b0a9): before the walk, the run
asserts that every runtime permission the teleoperation corpus asks for is
**declared, accepted and held** on the installed app, read back out of
`dumpsys package`. A runtime permission is a chain of three — the manifest
line, an installer that took it, the grant — and the emulator installs with
`-g`, so it is the one place the granted end of that chain is observable. The
failure it exists to catch is silent everywhere else: an undeclared permission
is not refused at install, it is simply never granted, and the tool then
refuses forever on a device where the operator did everything right. It does
not invoke a tool — an invocation through the host channel needs a server, a
foot leaf and something to fire `/invoke`, which is §15.8's own loop and not
this walk's (bl-05b6) — so the refusal halves stay host tests, where they
belong.

**Three more are not about a screen either, and they are the only proof a
platform SERVICE can have here** (bl-5cbd, §16.1 rung 2). A notification
listener is declared, permissioned and bound entirely outside this app's own
code, and every way of getting it wrong fails the same silent way: the enable
appears to work and nothing ever binds. So the walk asserts the state a fresh
install is in (no notification access — the state the tool refuses from), then
performs the operator's act over the debug bridge (`cmd notification
allow_listener`, which the design already names beside the settings toggle),
then reads the platform's **`Live notification listeners`** back — the
listeners it has actually CONNECTED, not the `Allowed` list, which is only the
setting written back. The distinction is the whole beat: a component that does
not exist is allowed just as readily and never appears among the live ones, so
this is what catches a missing `<service>`, a missing
`BIND_NOTIFICATION_LISTENER_SERVICE`, a missing listener intent-filter action,
or a class the dex does not carry. The third beat posts a notification and
asserts it stands in the shade while the listener is bound — the material and
the reader in place at once, which is what §15.8's `notify` beat joins with an
invocation (bl-05b6). **What none of them proves is that this app READ it**, and no
other evidence exists to look for: the retention ruling means a shade read
leaves no trace anywhere, and one that did would be the defect rather than the
proof.

**Two harness findings that beat paid for**, in the shape of §17.5's. `cmd
notification post` takes `[-t <title>] <tag> <text>` and splits on whitespace
with no quoting of its own, so a quoted argument silently becomes two and the
row lands under a tag nobody expected — every token in that beat is one word
for that reason. And `dumpsys notification` **redacts** the content it prints
(`android.title=String [length=3]`), which is why the match is on the record's
`tag=` rather than its body; that redaction is the platform agreeing with this
rung's own ruling that a shade is not material to leave lying in a dump.

**It is not part of `make check` and will not become part of it.** It needs an
SDK, an emulator and a built APK, and a lint gate that depends on an artifact
a build step produced is a gate that cannot run on a clean box.

### 15.5 The parity gate: what the walk could REACH (bl-fe4c)

The steps above answer *did the app go where it said it would*. The last beat
answers a different question, and it is the operator requirement behind yog's
`docs/PARITY.md`: **if something is interactable in the desktop seat it must
exist here**, caught mechanically rather than noticed by hand.

**Against one roster, never against the other client.** Components meet at the
interface, never pairwise (PARITY §2): a client-vs-client diff has no authority
when the two disagree and goes quadratic at a third surface. The authority is
the server's own help table, whose rows carry `surface` since protocol 7 —
`control` for an op every seat owes a discoverable interactable, `machine` for
one spoken only by programs — and it reaches this repo inside the corpus that
is already vendored and already replayed. Raising the bar is therefore an edit
at yog: one classification changes, and on the next re-vendor this gate reddens
until a control or a cited exemption answers it.

**The tag is `act:<op>`** (PARITY §4), with the op token — the help row's
`verb`, the envelope's `op`, the corpus filename — as the one name, so no
translation table is born. The visible label stays a human word. It was meant
to ride the control's accessibility node; §15.1 is why it rides a file
instead: written at the paint site of the widget that fires the op, into
app-private storage, armed by a directory the harness creates. What that
self-report can still honestly claim — *this control was laid out and its
rectangle was on the glass* — is argued in `src/shell/act.rs`, and it is
weaker than an observation in exactly one way: nothing outside this app
confirms it.

**The four assertions** are PARITY §5's, over three strings — the vendored
roster, the observed tags, and `parity.toml`:

    roster − exemptions ⊆ inventory      (coverage)
    tags(inventory) ⊆ ops(corpus)        (no unknown tag)
    ∀e ∈ exemptions: e ∈ roster          (no rotted exemption)
    ∀e ∈ exemptions: e ∉ inventory       (no stale exemption)

The last two are what stop the exemption file becoming a place to hide. The
judgement is `src/parity`, pure and under the 100% floor; the driver is
`tests/parity.rs`, `#[ignore]`d because the inventory does not exist until a
device has been driven, and run by the walk with `PARITY_DUMPS` pointed at
the run's output. It reads `.tags` (today's inventory) and `.ui.xml` (the
dump, still captured) with one scanner that looks for the token rather than
for a format, so the changeover at bl-a6f3 deletes code instead of adding a
gate. **The half that needs no device gates on every `make
check`**: `src/parity/tests.rs` reads this tree's own `parity.toml` against the
vendored roster, so an exemption that stops parsing, stops citing, or names an
op the server no longer classes `control` reddens without an emulator.

**Presence is the claim; depth is this harness's** (PARITY §5). The gate says a
tagged node exists in the walked tree. That it is reachable in bounded
gestures, unclipped and on a screen an operator can get to are §15.4's
assertions and stay there. And **unproven is red**: a control that exists only
on a screen the walk never visits fails honestly — extend the walk, or move the
control. That is why `running` exists, and it is the shape of every future
answer to a coverage failure.

### 15.6 What it does not reach yet

The screens behind a text button — the two enrollment screens and the server
bootstrap — are named by the probe but not walked, because reaching them means
tapping a labelled control and the probe states only the mark's rectangle.
**The hits screen (§13.6) is unwalked for a second reason**: reaching it means
typing a needle AND a server answering it, and this walk dials nothing. Its
affordance is reached — `act:search` is observed on the roster, which is what
the parity gate asks — and what the answer paints is asserted off-device.
Extending it to every control is the point at which this stops being a probe
and starts being an accessibility tree written by hand; if a walk needs those
screens, the honest next step is a ball that decides which of the two this is.

### 15.7 The names the dex has to carry (bl-05b6, bl-8c32)

`scripts/apk-bridges.py` and `scripts/apk_natives.py`, a step of `make apk`.

Every call this crate makes into its own Java shell is resolved **by name at
runtime**: a class through the app's class loader, then a static method by
name and descriptor (`src/tools/bridged/door.rs`, `src/shell/jvm.rs`). Nothing
in the build checked any of it. Rename `Paper.notify` in the Java and the Rust
still compiles, the APK still assembles, the app still launches — and the
first invocation of that tool answers a `NoSuchMethodError` on a device, which
is exactly where this repo cannot look. bl-f34f read the four paper
descriptors out of a dex by hand once, and reading them by hand is a thing
that happens once.

**So `make apk` asks the artifact it just built, three directions**, because
the three failures are different: a name the crate resolves and the dex does
not carry is a tool that refuses forever; a public static of a bridged class
that no Rust site names is a door nobody comes in by — usually half of a
rename somebody stopped in the middle; and a `native` the dex declares that
the packaged library does not export is the whole app dying on launch.

**The third direction is the traffic the other way** (bl-8c32).
`Pocket.standing` is `private static native` in the dex, and its body is a
symbol in `lib/<abi>/libyog_android.so`, bound by the runtime the first time
the method is reached — a call the crate never makes, and so a seam neither
direction above looks at. The first two shipped an APK the gate passed whose packaged
x86_64 library exported **none** of the five natives: `UnsatisfiedLinkError`
in `onResume`, on every launch, before anything painted, and *"yog keeps
stopping"* as the whole of what a person saw. The failure it hides is strictly
worse than the two that were caught — total rather than per-tool, and at
launch rather than at first use.

**Per ABI, and the library is read rather than shelled out to.** One stale
copy beside a fresh one is exactly the shape that shipped (the phone's arm64
build was current, the emulator's x86_64 was not), so each ABI's declarations
are judged against the union of what that ABI's libraries export. `nm -D` is
not on every box that can assemble an APK and the NDK's copy moves with the
NDK, while the dynamic symbol table is four struct reads into a file the
script already has open — both ELF widths and both byte orders, in
`apk_natives.py`. **A library this reader cannot read is an infrastructure
fault in its own sentence and contributes no ABI at all**, never an empty one:
`leak-selftest.sh`'s rule for a fixture that is not text, and for its reason —
the box's fault and the tree's fault must not arrive as the same five
sentences. **The package is derived, never spelled**: the natives belong to
the classes this crate is answerable for, the doors it opens already name
them, and doors that no longer share one package say so instead of guessing.
`scripts/natives-selftest.py` is this direction's regression half — ten arms
over fabricated ELF objects, the second of which is the APK that shipped.

**It reads every `classes*.dex` in the APK**, and that is not thoroughness for
its own sake: the shell's own classes are not in `classes.dex` at all today —
the multidex split put them in `classes4.dex`, and which dex a class lands in
is R8's business and moves between builds. A scan of the first dex would have
found nothing and passed, so an empty enumeration is a failure here, the rule
`make line-cap` already keeps.

**The extraction reads the source, not a list somebody maintains.** A pin
table written beside the call sites would be a second spelling of the names,
drifting the first time one moved — so the pins come from the call sites
themselves, in the two doors this crate has (`Door::new`, `Bridge::open`) and
the shapes a name reaches them by: the door's own argument count, a literal
signature, and a helper carrying one for its callers. **What guards the
extractor is the reverse direction**: a method shape it cannot read is a
public static nothing resolves, and it says so by name. Two more guards sit
beside that — no pin at all is a broken scan rather than a clean tree, and a
second door naming no class is the shape a bridge the extractor cannot read
would arrive in. `scripts/bridge-selftest.py` drives all six arms over
fixtures, in `leak-scan --self-test`'s shape and for its reason.

**It proves the seam and nothing about the platform**, which is why it is a
complement to §15.8 rather than an answer to it. A method that exists and
throws is a green pin.

### 15.8 The invocation loop: what only a device can answer (bl-05b6)

`scripts/invoke.sh`, `scripts/invoke-judge.sh`, `tests/invoke.rs`; `make
invoke`.

Every tool this client advertises is host-tested and is advertised on the
strength of that. What no test here had ever done is put an invocation through
the tool-host channel **to a device** and read the capture back — and the half
that gap covers is exactly the half a host test cannot reach: an activity
launch the platform refuses for being in the background, a notification that
really is in the shade, a battery figure that is this device's.

**It is a second loop, not a beat of the walk.** `make screens` dials nothing
and looks at screens; this dials and opens none. The seeds differ (a
**foot**-grade leaf, and an address that answers), the run needs a `yog`
binary, and the two answer different questions — so it is its own script beside
`screens.sh`, its own emulator, and its own target. Neither can be part of
`make check`, and this one doubly: an emulator AND a server.

**`yog gesture` will not do, and that is the ball's own finding.** The
invocation mailbox is per-process in-memory state, so an `/invoke` run in a
second process addresses a different mailbox from the one the phone's parked
`invocations` read is waiting on. The gesture has to cross the listener, which
means a seat — `tests/invoke.rs`, `#[ignore]`d for `tests/parity.rs`'s reason
exactly, and the only piece of this that is not shell. **Its envelopes are
written by hand on purpose**: this crate's codec refuses `invoke` and `capture`
by name (REMOTE §4.2 — *a foot is invoked; it never invokes*), so the asking
side has no spelling here to borrow, and `Seat::ask` hands back reply frames as
JSON without the product's vocabulary growing a verb it must not have.

**The world is `yog fixture`'s**, which exists for exactly this: it lays a
state, states the address it minted material for, and hands back an
operator-grade leaf. Two acts are the harness's own and both are the operator's
elsewhere — the foot leaf, minted by the server's own recipe (`WIRE_FOOT=1`
puts `OU=foot` on the certificate, REMOTE §4.2), and the registration, which is
an empty file whose existence is the fact (REMOTE §1.5: no gesture manages one).

**The device reaches the server over `adb reverse`, and that is a disclosure
decision as much as a plumbing one.** The emulator's host alias is what a human
reaches for and this repo's leak gate refuses that literal — rightly, since no
rule can tell one routable quad from another by looking. `adb reverse tcp:P
tcp:P` makes the device's own `127.0.0.1:P` the host's, which is a literal this
tree may hold and, better, is the address the server's certificate is
already minted for.

**Every invocation is answered with the app in the BACKGROUND**, which is the
state a teleoperated phone is actually in. That order is load-bearing twice
over: the foreground service that keeps a foot's read open is armed by the
activity's own resume (§18.1), so the advertisement is proved while the app is
in front and the pocketing comes after — and `open`'s refusal exists only in
this state.

**The four, and why each one:**

| beat | what it proves that a host test cannot |
| --- | --- |
| `shell` | the whole route, with a value this run minted: server → device → tool → capture |
| `device` | a figure that is THIS device's — the platform is asked for the battery level a second way and the two must agree |
| `notify` | a row on the platform's own shade, read back out of `dumpsys notification` on the tools channel |
| `open` | a refusal **Android** makes, not this app: nothing of yog's is on the screen, and the capture says so in band naming the act that fixes it |

Two beats stand before them and are not invocations at all: the device
**advertised** its set over the wire (which is what the driver waits on rather
than a clock), and the platform holds the foreground service that makes the
rest of the run a pocketed foot's.

**One defect the loop found on its first run, and it was the app's rather than
the harness's** (bl-be13, fixed in §3). Installing a package makes the platform
re-apply its overlays; that lands as a configuration change no `configChanges`
flag can absorb (`assetsPaths` has none) and destroys the activity that is
already up. A destroy used to **hang** in `GameActivity`'s native teardown —
`NativeCode::~NativeCode` waiting on an app thread winit never returns — until
the platform ANRed and killed the process. The walk never meets it because
minutes of seeds and taps sit between its install and its first relaunch. §3
is the fix and the measurement; **the harness's second launch stays**, because
it was never only a workaround: the churn still destroys the activity, the
process now ends there cleanly, and a relaunch is what puts the app back on
the settled package.

## 16. The full seat and the teleoperation corpus (bl-eac2)

Two operator rulings, 2026-09-03, and this section is the design they
authorize:

1. **The phone's role is Lernie AND Thrall** — a full seat plus a foot, not a
   chat-first companion. The chat-loop slice stops being a scope fence.
2. **Working teleoperation tools on the phone are wanted** — android tool
   development is in scope in this chain.

**The design lives here, not in REMOTE, and §12.1's own test says why**: *"an
ask that is really about a phone would be an amendment there, and none has
been."* Every teleoperation tool below is an ordinary REMOTE §5.1 advertised
element — three facts, a capture as text — and every seat surface below is an
op the vendored roster already classes `control`. Nothing in this section adds
a noun, a verb, a field or a protocol; where a half needs a doc amendment it is
this file's own (§8, §11, §13.4), each marked where it stands.

### 16.1 Half A — the teleoperation corpus

**Teleoperation means operating *through* the phone from elsewhere**: an agent,
driven from any seat, spending tools whose subject is this device — what it can
see, say, sense and show. The subject-locality invariant (REMOTE §5) is what
makes the corpus lawful without a wire change: these tools' subject is the
phone, so the phone is the executor, and the name a model loads
(`<client>_<tool>`, §5.2) already says so.

**Rung 0 stands and is the fallback.** The nine landed tools (§6: shell, the
file trio, the five interface tools) already teleoperate — `ui_read`/`ui_tap`/
`ui_type` can drive any app on the device by puppeting its glass. The corpus
below adds the *direct, honest verbs* for what the interface tools can only do
by puppetry, each priced in the platform's own currency. Four rungs, each a
ball, ordered by what each costs:

| rung | tools | platform cost | ball |
|---|---|---|---|
| 1 — the paper tools | `device`, `clipboard_set`, `notify`, `open` | no service; `notify` wants the POST_NOTIFICATIONS runtime ask (API 33+); `open` is platform-refused from background (BAL, API 29+) and says so in band | **landed** (bl-f34f) |
| 1b — the sighted pair | `camera` (a still, answered as a path — the screenshot precedent), `location` (one fix) | CAMERA / ACCESS_FINE_LOCATION runtime asks over the bl-d815 hook; both are foreground-bound at this rung — background camera is OS-refused, background location is a separate settings-trip grant this rung does not ask for | **landed** (bl-b0a9) |
| 2 — the notification listener | `notifications` (the shade as text) | a NotificationListenerService: the InterfaceService enable class — a settings act, and the restricted-settings block a second time for sideloads | **landed** (bl-5cbd) |
| 3 — the pocketed foot | no new tool: the host loop is held open by a foreground service, so invocations reach a phone in a pocket | the REMOTE §14.2 rung-2 price — a permanent notification, radio wakes, task killers; off unless the leaf is foot-grade | **landed** (bl-8bd0, §18) |
| net — the network | `http` (one request through the platform's stack), and the packaged `curl`/`busybox` on the shell tool's PATH | no service and no grant: `INTERNET` is a normal permission this app already holds for the wire. The executables cost an installed 5.8 MB per ABI and a NOTICE, nothing else | **landed** (bl-fc4e, bl-f22a) |

**Rung 1's one open platform question is closed, and the answer is in the
platform's own source** (bl-f34f). *Is a clipboard WRITE restricted the way a
read is?* No: `ClipboardService.clipboardAccessAllowed` applies the
focused-window and default-IME tests only under `OP_READ_CLIPBOARD`; its
`OP_WRITE_CLIPBOARD` arm is three lines — *"Writing is allowed without
focus"*, `allowed = true`, break — and is identical in every AOSP branch from
android10 through main. Two limits ride with it and both are written where a
model reads them: a denied write is a bare `return` from a void binder call,
so nothing throws and nothing reports (the one denial left to meet is the
`WRITE_CLIPBOARD` appop set to ignore, which defaults to allowed), and Android
13+ auto-clears a clip about an hour after it is set. Reading the rule rather
than watching one device do it is the stronger answer here, because the
question was never *does this phone allow it* but *what does the platform
permit* — and a read-back check cannot even be built, the READ being the half
that is blocked.

**Rung 1b answered two questions this section left open, and both answers are
about honesty rather than mechanism** (bl-b0a9).

*What a still ANSWERS.* A path, and the file lives in **the app's own storage
under one fixed name** (`camera.jpg`), overwritten by the next call unless the
caller names its own. Three facts decide it. A capture is text (REMOTE §5.3),
so the bytes cannot ride the wire and encoding them would be this client
adding a shape to the boundary — the screenshot's answer, given again because
it is the same question. The app's storage is the one directory this uid can
always write, which is why the interface tools already default there. And a
timestamped name per shot would leave an agent that photographs all day
filling private storage nobody is watching, on a device with no sweep; a
caller that wants to keep two names the second itself. The capture sentence
carries what a reader can act on without the image: the dimensions, the byte
count, which lens, and the path.

**The honest limit rides with it: nothing in this repo fetches those bytes
back.** `read_file` answers text, so a JPEG through it is replacement
characters, and no gesture on the wire carries a file. The path is a handle
for the operator holding the phone (or the cable), and `ui_read` remains what
a model should read when the question is *what is on the screen*. That gap is
the screenshot's too, it is a **wire** question rather than a client one, and
no ask has been made — recording it here is the point, because a tool
description that implied otherwise would be the decoy shape again.

*What a fix must SAY.* Three lines — the position, the accuracy in metres, and
**always the age** — because the failure mode is not a refusal, it is a model
acting on a stale fix: a phone indoors for an hour still has a last-known
location and it is somewhere else. Two details make the age load-bearing
rather than decorative. It is computed from the platform's **monotonic**
elapsed-realtime stamp, not `Location#getTime`, because a clock correction
would otherwise make an hour-old fix read as new. And an answer states its
**provenance** — a new fix taken while the call waited, or the last one this
device recorded — rather than deriving staleness from a threshold constant
this design would then have to defend; the caller is told which it is and the
age tells it how much that matters. A fix with no accuracy says *accuracy
unknown* rather than reporting a zero, which is `device`'s rule for a battery
that reports no level.

*Three gates, and one of them is this app's own scanner.* The runtime grant
(the dialog once per run when this app is in front, on **each tool's own
request code** through the bl-d815 hook, and the settings act named otherwise —
`notify`'s shape, and the scanner's request id stays the scanner's so a tool's
answer can never be read as an answer to the enroll screen's ask); the
foreground fact, which the platform enforces for the camera and for a new fix
alike; and, for the still only, **the enrollment scanner holding the same
camera** — opening it twice would evict that session and leave an operator
staring at a dead preview mid-enrollment, so a scan in progress refuses in band
naming the act that clears it. It is reachable precisely because a still needs
this app in front, which is when the scan screen might be up.

**Rung 2 IS the SMS-adjacent surface, and the SMS permissions are refused.**
The teleoperation want behind "SMS" is reading what the phone was told — a 2FA
code, a message — and the shade already carries it as the messaging app's
notification text, behind one settings enable. `READ_SMS`/`SEND_SMS` are
hard-restricted permissions (Play refuses them by policy; sideloads meet the
appops gate), and sending SMS is the operator's own voice on a channel with no
undo — not built without an explicit operator ruling. One enable instead of a
hard-restricted grant, and the read want is answered whole.

**Rung 2 landed with three rulings, and all three are about what a tool may
know rather than what it may do** (bl-5cbd).

*What a caller may read is the whole shade, and no filter is offered.* The
platform's grant has one shape — a listener sees every notification on the
device or none — so a per-app allowlist inside this app would advertise a
narrowing the OS does not enforce, and it is this section's refused per-tool
toggle screen in another costume: a second authority beside the OS grant,
drifting the first time one of them is changed. The severability the house
rule wants is the enable itself.

*Nothing is retained, and that had to be decided rather than defaulted.* A
listener service is a continuous feed — the one tool in this corpus that
receives without being asked — so the tempting shape is a buffer that answers
"what arrived while you were away". It is refused. The service overrides
neither callback, holds no history, writes no file and logs nothing (logcat is
device-wide, and a shade is the last material that belongs there); every answer
is `getActiveNotifications` at the moment of the call, because the platform
already holds the shade and a copy would be a second store of one fact,
durable, on a device nothing sweeps, carrying exactly the material this rung
exists to read. **The cost is real and is stated where the model reads it**: a
dismissed notification is gone, and the tool cannot answer for a moment nobody
asked about. A capability that forgets is worth more here than one that
remembers, and saying so is cheaper than the buffer would have been.

*The rung reads and does not act.* A bound listener may dismiss a notification
and fire its buttons. Neither is built: those are acts on somebody else's app
with no undo, and the ball that wants one is where that gets argued rather than
arriving as a side effect of the enable.

**What only a real device can answer** is the sideload's restricted-settings
block (§6): over the debug bridge the enable is unconditional, so the emulator
proves the service binds and the walk's own beats prove the states either side
of the enable, while the block — which presents as a toggle that will not
stick — meets an operator on a phone. Every refusal names it anyway, because
the sentence has to be right before the device is met.

**Rung 3 shares its grant with the attention lane, and §18 is where it landed.**
A foreground service is the platform's one "my ask may stand" grant (REMOTE
§14), and this device should hold at most one: the service that keeps the
host's `invocations` read standing is the same service bl-b82d's attention lane
wants. `dev.yog.Pocket` is that service, founded by this rung with **one lane
and room for the second** — bl-b82d adds its lane to this class rather than
declaring another, and §18.6 states what it inherits. Unlike the attention
half, the foot half is app-only: `invocations` is an existing follow-class
read, gated on nothing upstream.

**The net rung is two answers to one want, and both are built** (bl-fc4e,
bl-f22a). The want came off a real drive: the model on this phone proposed the
two shapes itself, having found that Android's `toybox` carries no `wget` and
no `curl` — so the shell tool had a network and nothing to spend it with.

*The direct verb is `http`*, and it is the cheap half: one request through
`HttpURLConnection`, which is the platform's own client, so TLS is the
DEVICE's — its trust store, its roots, the CA the operator installed — and
this app ships no certificate bundle to go stale. Its price is a permission
this app already holds for the wire. Two rulings ride with it. **The answer is
bounded and the file is not**: a capture is a model's tool result, so the text
is cut to a stated cap keeping the head and the tail and naming what went,
while `save_to` streams the whole body to a file under this app's own storage
and answers the path — and that path is what `open` hands to Android, which is
how a downloaded APK reaches the installer for the operator to tap. And **the
containment of a saved path is decided in this crate**, not left to the
platform: a walk out of the app's storage is refused by name, because a
refusal arriving as the OS's `EACCES` teaches a model nothing about what it
may ask for, which is this corpus's editorial rule.

*The packaged half is `curl` and `busybox`* (bl-f22a, its own ball because it
is its own artifact). It is the same rung because it answers the same want
from the other end: a command line is what a model reaches for, and a verb
cannot be piped into `sed`. Four facts decide its whole shape.

**`nativeLibraryDir` is the only place an app may execute from.** Since API 29
an app's own writable data directory is W^X, so nothing written or copied
there at runtime can be `exec`d at all — and the installer fills
`nativeLibraryDir` from `lib/<abi>/` in the APK, which Gradle fills from
`jniLibs` and only for files named `lib*.so`. So the executables ship as
`libcurl_bin.so` and `libbusybox_bin.so`: the name is not a disguise, it is
the one shape the platform will carry an executable in. It also forces
`useLegacyPackaging` on — the AGP default maps libraries straight out of the
APK and points `nativeLibraryDir` INSIDE it, at a path nothing can execute.

**Symlinks, not wrapper scripts**, which is the same rule read the other way:
a script in the app's storage could never run, but a SYMLINK there is not
executed — the kernel resolves it and executes the target. `dev.yog.Kit`
makes one link per packaged executable once per process, and the shell tool
puts that directory at the FRONT of a command line's `PATH`, so a name the
platform also carries resolves to the packaged copy.

**Neither carries a CA bundle, because the device has one — but it has to be
handed over as a FILE, and that is a finding rather than a preference.** curl
is built `--without-ca-bundle --without-ca-path`, and the obvious answer was
to point it at the platform's certificate DIRECTORY. It does not work, and it
fails in the shape that looks most like a bad certificate: Android names those
files by OpenSSL's **old** subject hash (`X509_NAME_hash_old`, the 0.9.8 one)
while OpenSSL 1.0 and later look a directory up by the new hash. Measured on a
current emulator, the store holds `01419da9.0` and OpenSSL 3 goes looking for
`8d89cda1.0` — so `--capath` at the platform's own store finds nothing and
every https fetch fails to build a chain. `dev.yog.Kit` therefore
concatenates the roots into one PEM beside the links, from the newest store
this device has (the Conscrypt apex from API 30, `/system` before it), and the
shell tool points `SSL_CERT_FILE` at it. **It is rebuilt at every launch**,
which is what keeps it a projection of the platform's store rather than a
second copy: a root the operator adds is there the next time the app starts,
and nothing here can go stale for longer than one launch. A device whose store
this app cannot read gets the links WITHOUT a bundle, and curl then fails a
handshake in its own words rather than this app pretending to a trust store it
does not have.

**busybox ships without TLS on purpose.** `CONFIG_FEATURE_WGET_HTTPS` is
busybox's own small TLS and it does not verify certificates; an unverifying
https client beside a verifying curl is exactly the decoy this corpus's
editorial rule exists to exclude. `busybox wget` speaks plain http, `curl`
does https, and the shell tool's description says which is which — the same
shape `clipboard_set` takes about the read it does not offer.

*What the two halves cost together* is one line in the manifest's permission
list (already held for the wire) and 5.8 MB of installed files per ABI, all
of it the packaged pair (curl 5,807,408 bytes, busybox 236,608, both
stripped). **The APK itself did not grow**: measured on the x86_64 debug
artifact either side of the change, 28,154,585 bytes before and 27,398,462
after, because `useLegacyPackaging` also COMPRESSES the libraries the default
stores uncompressed — the pair adds 2.6 MB of compressed entries and the
existing library gives back more than that. What is bigger is the INSTALL,
which is what extraction means, and that is the honest number to quote. The build is pinned by version and sha256 in the `Makefile`
and performed by `scripts/natives.sh` from upstream tarballs — nothing binary
is vendored into this repository, which is also why the disclosure gate never
has to judge a blob it cannot read. `NOTICE` carries the licences, the sizes
and the GPL-2.0 correspondence for busybox.

**The consent surface is three gates that already exist, and no new one.**
thrall's model is an operator-authored document whose entries are the consent
(its DESIGN §3.4); this device's lawful deviation (§6) is that the table is
built in, so the document cannot be the gate. What gates instead, in order of
standing:

1. **The mint.** A foot-grade leaf — or a seat leaf, whose host rides beside it
   — is the operator's explicit enrollment of *this device as hands* (§9: the
   grade is on the certificate, and minting it is the friction §4.2 wants).
2. **Registration.** Which workspaces' agents can ever see the advertisement is
   REMOTE §1.5's partition, decided at the server by the operator.
3. **The platform's own grants.** Each capability class is an OS permission or
   a service enable the operator grants in system settings — severable there,
   per capability, enforced by the one party that actually can (the OS), and
   revoking it turns every invocation into an in-band refusal naming the
   grant. A per-tool toggle screen inside the app was considered and refused:
   it would be a second authority beside the OS grant, drifting the first time
   the operator revoked one and not the other — the severability the house
   rule wants is already where the capability is.

Two standing rules carry over unchanged: **the advertisement is static and
whole** (§6's two-tables argument, and one more since the usurper guard — a set
that tracked permission state would rewrite the server-side document on every
grant flip), and **`subject_cwd` stays never-consented** (§6's invariant, with
its test). A model reaches a phone tool only through the §5.2 `load` act, after
a `get` that showed the descriptions — which is where the per-tool background
and permission honesty (§6's containment rule) must be written, because it is
the one text the model reads before spending a call.

**Reconciliation with bl-5710 ("no tool corpus ships"), which this design does
not reverse.** Three facts, verified against the yog store and REMOTE §5.4:

- bl-5710 is **resolved, not standing**: the operator ruling of 2026-08-31
  (*ship some basic tools — a default install must be able to write a file*)
  landed as the worktree lane's last rung — the server performs its own
  builtins at its front door. Its residual (does thrall ship a *pool* corpus)
  is thrall's question and blocks nothing here.
- It **never governed a foot's advertised set**. Its defect was the shipped
  worker grant offering names in every conversation's `tools:` array with
  nothing behind them — a decoy paid for once per conversation. A phone tool
  is in no grant: it reaches a model only through an explicit `load` from a
  roster that shows presence, so the decoy shape cannot arise.
- Its editorial lesson is kept as a rule of this corpus: **every refusal a
  phone tool can earn names the one operator act that fixes it** (the grant,
  the enable, the foreground fact), because a refusal that teaches is the
  difference between a priced capability and a decoy.

**The usurper hazard is inherited as a fix, not a defect.** thrall bl-2d78
found the advertised set last-writer-wins under one identity; yog bl-1462
closed it server-side (REMOTE §5.1: a second parked `invocations` read refuses
in band, and a set-changing advertisement is refused while one is parked). The
phone inherits that guard for free, and the visible residual is the same guard
working — two processes serving under one CN is refused loudly, which §6's
one-identity-two-connections shape never does.

**But the guard is not free of a window, and the phone opens it itself**
(bl-cc54). Both halves of it stand on a parked read, and a foot executing a
tool holds none: below edition 32 this loop is serial (§6's *Push, not poll*
closes the window above it), so for a tool's whole runtime the device
is absent and its set may be replaced with no refusal. The remedy is §6's —
re-assert at the end of every hand-off, which bounds the window to one tool's
runtime, and read the receipt's `wrote` (PROTOCOL 8), which turns a silent
self-heal into a sentence on the roster. Neither half is a client amending
REMOTE: the re-assertion is an ordinary §5.1 gesture, and `wrote` is a field
the server now states.

**Refused shapes, recorded**: the SMS permission pair (above); a generic
run-any-intent tool (the wrapper meta-tool REMOTE §5.2 refused twice — `open`
is typed instead); a clipboard *read* tool (platform-blocked in background,
focused-app-only in foreground — `ui_read` is the honest alternative and reads
what is actually on the glass); and any third-party wake path (§14.3's
refusal, already ruled).

### 16.2 Half B — the full-seat re-scope of the parity ledger

**The fence is retired.** Forty-three of `parity.toml`'s lines cited one group
reason — *outside the chat-loop slice (DESIGN §2)* — which was a scope
statement wearing an exemption's clothes. Under ruling 1 a scope fence is no
longer a reason: every line now cites the ball that will build its surface, or
a reason that survives the ruling. **No line may cite §2 again.**

**All forty-three became unbuilt-with-ball, and zero became
per-platform-never.** Attacked before settling: every one is a server act or
read fired from glass — the typed-name armings, count fields and text bodies
they want are things this app's composer and rows already do, and nothing
about a phone refuses any of them. The reasons that DO survive are structural,
and were never §2 citations: `follow` and `roles` are ops no gesture fires
(their views are reached through other controls), and they stand unchanged;
`search` (bl-4c2b, **landed** — §13.6) and `seen` (bl-2889, **landed** —
§13.8, the act on the queue row) were already unbuilt-with-ball.
`enroll` is the one re-classification: §11's "enrolls nobody" was the
chat-first framing speaking, and under the mesh ruling (§5) a full phone seat
mints and *displays* the QR the next device scans — bl-2ee8, which amends
§11's clause when it lands.

The groups mirror the seat's own, one ball each:

| group | ops | ball |
|---|---|---|
| conversation acts | interrupt, retarget, flag — **landed** (§13.5); fork — **landed** (§13.16) | bl-f97c, then bl-99fd |
| the held tool call | answer, revoke, restore — **landed** (§13.7) | bl-b39d |
| work review | files, work-diff — **landed** (§13.15) | bl-5a56 |
| conversation machinery reads | agent, steps, step, rail, governing, inbox — **landed** (§13.11) | bl-146b |
| the ball pane | balls, workspace-balls, board — **landed** (§13.9); close, assign, release, create, update | bl-d587, then bl-f36e |
| candidates | fan, retire, deliver, science — **landed** (§13.12) | bl-2f17 |
| fleet and watch | fleet, disband, arm, disarm — **landed** (§13.13) | bl-477e |
| trail and attention | ops, ack, clear-trail, attention — **landed** (§13.8); seen — **landed** (§13.8) | bl-35bd, bl-2889 |
| admin and armed deletions | config, marks, scan, delete-agent, delete-workspace — **landed** (§13.17) | bl-f645 |
| roster and discovery | clients, lineages, help — **landed** (§13.14) | bl-3685 |
| the minting seat | enroll — **landed** (§13.18) | bl-2ee8 |
| sign-in from the glass | login, login-tail — **landed** (§13.19) | bl-5a41 |

**Ordering.** The teleoperation corpus is the operator's stated want and goes
first (bl-f34f → bl-b0a9 → bl-5cbd → bl-8bd0, serialized on `src/tools.rs` and
`android/`). The seat groups serialize against one another — they share the
conformance decision table, `parity.toml` and the shell's surfaces — and rank
behind the corpus where they contend; bl-f97c and bl-b39d lead them, because
interrupt and the held-call answer are the two the daily-chat workflow (W2)
actually misses.

**What does not move yet.** The conformance decision table's §2 constants
(`tests/conformance/expect.rs`) remain true statements of the tree — this
codec still spells none of those shapes — and each group ball moves exactly
its own rows when it lands, which is the codec's standing
grow-per-consumer rule. §8's "one rung" paragraph is narrowed rather than
deleted: the bare start rung stays the default, and the ball rung becomes
wanted when the ball pane's ACTS land (bl-f36e), which is §8's own growth rule
doing what it says. The read half (bl-d587, §13.9) does not want it: a pane
that only reads binds nothing, and the rung is a binding.

## 17. The scheduled fetch: attention reaches a pocketed phone (bl-fcc5)

Rung 1 of yog REMOTE §14, whole. The gap it closes is stated there and is
platform-shaped, not wire-shaped: *"a phone seat learns its turn has come at
its next read, and a phone in a pocket performs none: the platform ends a
backgrounded app's sockets and schedules it nothing."* The server initiates
nothing toward a client (REMOTE §3) and §14.3 refuses every shape that would
change that — a server-side punch at a phone whose NAT mapping is dead, a
vendor push relay, an out-of-band mail adapter. What is left is the platform's
own door, and this section is this app walking through it.

**The whole of it: the OS runs a job, the job performs one ordinary ask, a
rise becomes a notification.** No wire change, no new gesture, no server
dependency, nothing upstream to wait for.

### 17.1 What it asks

`Query::Workspaces` — the roster read this seat already performs at cadence.
Its rows carry `attention`, the per-workspace count the roster screen paints
its attention mark from (`src/shell/screens.rs`), and that is the cheapest
attention-shaped read the vendored corpus answers: one connection, one frame,
rows a handful long, and nothing derived on this end that the server did not
already say. It is deliberately NOT `Query::Attention`: that read is
follow-class since protocol 10 (REMOTE §14.1) and the wire intake holds it,
so a scheduled job that asked it one shot would wait a hold. The seat holds
that lane on the glass (§14.1); holding it from the pocket is rung 2's
(bl-b82d). This rung is gated on nobody and could land the day it was
designed.

### 17.2 What wakes a human

**A rise, and only a rise.** `src/attention.rs` keeps what each workspace's
attention stood at when it was last announced. A count that stayed put was
already announced; a count that FELL is the operator having dealt with it. So
a notification is posted only for a workspace whose attention is higher than
its own last announced number — and every run, silent or not, records what it
saw, so a count that drops and climbs again wakes the operator a second time.
Rows are joined into one notification, never one apiece.

**The post replaces, it never appends** (`Notify.STANDING`, a fixed id): a
pocketed phone carries one standing attention row rather than a stack of
them. That is REMOTE §14.1's own rule about frames, arriving at the same
answer from the platform's side.

**Every failure is silence.** No material, a server that will not answer, an
answer this end cannot read: the run ends with no notification and *no state
written*, and the next schedule tries again. A phone in a pocket must never
nag about network — the operator did not ask for a fetch report. The one
direction the design deliberately fails in is the other one: an unreadable
memory file reads as *nothing announced*, which can cost one notification the
operator has seen before and can never cost a wake that does not happen.

**It never writes the paint-first cache** (§14). That cache has one writer,
the seat model's worker; a fetch that stored a roster over a focus the
operator had taken deeper would paint the wrong screen on the next resume. The
fetch's memory is its own file — `<internal>/attention/seen.json`, a sibling
of `wire/` and of `cache/`, one writer and one reader, holding no key and no
world.

### 17.3 What it costs, and where the operator turns it off

**JobScheduler, not WorkManager.** WorkManager's whole job on API 28+ is to
build the same `JobInfo` and add a database to remember it. This app schedules
ONE periodic job with no chaining and no work graph, so the library would be a
dependency (AGENTS.md rule 6, and it drags Room and a startup provider) bought
for an API already in the platform.

**The OS owns the cadence and the battery price is the platform's floor.**
`setPeriodic` is a request: 15 minutes is the platform's minimum rather than
this app's choice, and in Doze the run is batched into a maintenance window
and can be hours late. Each run is one short mTLS connection and a handful of
rows; the job declares a network requirement, so a phone with no network is
never woken to fail. **Timeliness is what this rung does not solve and cannot**
— that bound is the platform's (REMOTE §14.2), and rung 2 is what buys it,
with a permanent notification and radio wakes as the price.

**The off switch is Android's own, and it is one switch.** The `Attention`
notification channel carries the cost statement above in its own description,
where the operator reads it in system settings, and `Watch` asks
`Notify.armed` both before it arms AND at the top of every run — so silencing
the channel stops the *checking* as well as the telling, and a run that finds
it silenced cancels the job. A fetch whose only product is a notification
nobody may see is battery spent for nothing. There is no second switch inside
the app: that would be a second authority beside the OS grant, drifting the
first time one of them was revoked (§16.1's refused per-tool toggle screen,
for its reason).

**It is armed on every resume**, from `MainActivity` — which is also the
resume after the permission dialog is answered, and re-scheduling an identical
job is how JobScheduler is told nothing changed. It is `setPersisted(true)`
(hence the `RECEIVE_BOOT_COMPLETED` declaration, which receives no broadcast
and exists only because JobScheduler requires it for persistence): a fetch
that quietly stopped at the next reboot until the operator happened to open
the app is the silent degradation this design excludes, and a phone that
reboots in a pocket is the case the rung is for. An unenrolled device is not
gated separately — the run stats one directory and returns, and duplicating
the material contract in Java to avoid that would be a second copy of a fact
`src/material.rs` owns.

### 17.4 The direction of the call, and what a test can reach

**Java calls Rust here, where every other bridge is Rust calling Java.** A job
may start this process with no Activity ever created, and `ndk_context`'s
globals are filled by android-activity on the way to `android_main` — so a
bridge asking the JVM for a class would be reading a handle nothing had
written. `dev.yog.Watch` declares one `native String probe(String dir)`;
`Java_dev_yog_Watch_probe` lives in `src/shell/sys.rs`, the crate's one
`unsafe` location, and is four lines over `attention::sweep`. The answer is
the two-line protocol this crate already speaks (title, then the line under
it), and an empty string is silence.

**So the decision is host-testable and is tested at the floor**: the sweep
dials a real one-shot mTLS server on loopback (the transport's own recipe) and
the suite drives a first rise, a repeat, a fall, an empty roster, and every
class of silence — no material, half material, material that will not build a
seat, a server that does not answer, an answer to another question. What only
a device can prove is that the platform actually RUNS the job: `make screens`
reads `dumpsys jobscheduler` back and fails if this app has no periodic job
armed after a launch.

### 17.5 Two platform findings the walk paid for

**A job scheduled in the first resume after a force-stop or an install can be
cancelled by the platform seconds later.** `JobScheduler.schedule` returns
`RESULT_SUCCESS`, `dumpsys` shows the registration for a moment, and it is
gone — the cancellation the stopped state implies landing after the call that
made it. It was measured on a cold-booted emulator, where the race is wide;
on a warm one the same sequence sticks. **This is why `MainActivity` arms on
every resume rather than once at startup**, which was written for the
permission dialog's sake and turns out to be load-bearing for a second
reason: the next resume re-arms, so the exposure is one period at worst and
nothing an operator can reach is left holding a promise the platform dropped.
`make screens` judges a resume for the same reason — it asks the question in
the window where the answer means something.

**A `grep -q` on a piped `dumpsys` fails on the runs that MATCH.** `dumpsys
jobscheduler` is hundreds of kilobytes, `grep -q` exits at the first hit, the
writer takes SIGPIPE, and `set -o pipefail` makes the pipeline 141 — so the
beat reddens exactly when the thing it is checking for is present. Both fetch
beats hold the dump in a variable and match with a herestring. It cost two
full walks and it is the shape to look for whenever a harness beat fails only
under `pipefail`.

### 17.6 Rung 2: the held lane, and the consent that turns it on (bl-b82d)

Rung 1 asks on the platform's schedule and cannot be timely — *"that bound is
the platform's"* (§17.3). Rung 2 is what buys the seconds, and REMOTE §14.2
prices it exactly: *"a permanent notification, the radio wakes, and vendor task
killers that fight even granted services. Off by default, enabled as an
explicit operator act."* This section is that rung, and the two decisions it
had to make for itself.

**The whole of it: a foreground service holds the process, a thread parks in
`Query::Attention`, and a frame is the wake.** No wire change and no server
work — the lane landed upstream at protocol 10 (REMOTE §14.1) and this is the
seat's second consumer of it, beside the one on the glass (§14.1).

**It is `dev.yog.Pocket`, not a second service**, which §18.6 already ruled:
one `specialUse` grant per device, one arming point (`MainActivity.onResume`),
one standing row, `START_NOT_STICKY`. What §18.6 left open was *"whether the
service should stand when only one of the two lanes is wanted"*, and the answer
turned out to need no arbitration at all: **the two lanes are mutually
exclusive by GRADE.** A foot may not ask the world anything (REMOTE §4.2, and
§14.1 there says of this lane *"a foot never reaches it"*), and a seat hosts no
tools — so `pocket::line` answers for hands, `pocket::attending` answers for a
seat, and no device is ever both. One service, one notification, one line.

#### The consent is Android's own unrestricted-battery switch

**Three gates, and not one of them is a setting this app stores** (`Lane.line`):
this device is a seat, the `Attention` channel is not silenced, and **this app
is allowed unrestricted battery**. The third is REMOTE §14.2's explicit
operator act, and choosing it rather than an in-app toggle is the same ruling
§18.2 made for the foot, one switch along:

- **It is off by default and it is the operator's**, granted in Settings > Apps
  > yog > Battery, where Android states in its own words what it means.
- **It is a fact the platform keeps**, read through
  `PowerManager.isIgnoringBatteryOptimizations`. A stored want beside it would
  be the second authority §16.1 refuses, disagreeing the first time one of the
  two was changed — which is precisely why §9 refused a stored component and
  §18.2 refused a foot toggle.
- **It is severable and it is honest about what it authorizes.** The switch's
  own subject is this app running unrestricted in the background at a battery
  cost; that IS the thing this rung asks for. Taking it back stops the hold at
  the next pass and at the next resume, and deletes no state because none was
  written.
- **A harness can perform it**, which is not a detail: the foot's operator act
  is a certificate a harness can mint (§18.7), and a consent no walk could
  grant would be a rung whose off-by-default half could never be measured
  against its on half. `cmd deviceidle whitelist ±<pkg>` is the same list the
  settings screen writes.

**The app asks for no permission to raise that dialog.** Reading the exemption
needs none; `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` would let this app put the
system's own prompt up, and it is not declared — the operator's act stays the
operator's, which is §1.4's posture at a switch rather than at a key.

**The channel gate is rung 1's, deliberately shared.** §17.3's rule is that
silencing the `Attention` channel stops the checking as well as the telling,
and it applies here unchanged: a held lane whose only product is a notification
nobody may see is battery spent for nothing. The standing row this rung holds
is on a channel of its OWN (`yog.attention.held`, low importance, its own
description carrying the price) — the wakes are news and the hold is evidence,
and an operator may want one and not the other.

#### The lane's stop condition, and what one memory buys

**The lane stands while the three gates hold, and every pass re-reads them.**
The resume is what arms a hold and the reader is what ends one, so an operator
who revokes the exemption, silences the channel, or re-provisions this device
as a foot has the hold taken down without visiting a second place.

**A life is one dial, and a life that said nothing rests one hold.**
`attention::wake` dials, holds, and answers the first rise the server writes;
`Lane` posts it and dials again. The rest is thirty seconds — the server's own
hold width, REMOTE §5.1's stated number, taken from where it is already
stated. The price is that a change can wait one rest before it is heard, which
is still seconds against rung 1's quarter-hours; what it buys is the bound on
a server that is simply gone, two connections a minute rather than a spin.
There is no ladder and no attempt counter, for §18.5's own reason: a phone that
changes networks hourly has no number of failures after which giving up is
right.

**Both rungs decide with ONE memory, and that is what stops them
double-waking.** `attention/seen.json` (§17.2) holds what was last announced
per workspace, and rung 2 writes it through the same `risen` rule rung 1 does.
The two are comparable because the server derives them from one predicate: a
`workspaces` row's `attention` is the count of that workspace's agents whose §6
predicate fires (yog `answer::chrome::workspace_stats`), and the attention
queue is every agent whose predicate fires across every workspace
(`answer::queue::queue`) — one rollup and one flattening of the same thing. So
a queue frame folded per workspace IS rung 1's number, a rise announced by
either rung is silent at the other, and the post lands on rung 1's own fixed
notification id, so a pocketed phone carries one standing attention row
whichever wrote it.

**Every failure is silence**, unchanged from §17.2: no material, a server that
will not answer, a frame of a kind this end does not expect. A frame this
codec cannot read ENDS the lane rather than being guessed at (REMOTE §3's third
rule), and the rest before the next dial is what keeps that from spinning.

#### What the emulator proves, and what only a device can

The walk's own beats (`lane_beats`, `scripts/screens-background.sh`): a seat
with no exemption holds no service — the off-by-default half, without which the
next beat would prove the opposite of the design; the platform holds the
exemption when it is granted; a consenting seat holds `dev.yog/.Pocket`
promoted to the foreground; the standing row is on `yog.attention.held`; and
taking the exemption back stops the hold.

**The wake itself was measured, once, with a server beside the device**, which
the walk cannot do because it dials nothing. A `busy` fixture server on
loopback through `adb reverse`, a seat leaf registered into its workspace, the
battery exemption granted, the app launched once and then sent HOME: the
platform held `dev.yog/.Pocket` foreground with `types=0x40000000` and its
standing row on `yog.attention.held`, and a notification landed on
`yog.attention` reading **"home wants attention" / "home 5"** — the queue's own
five rows, folded per workspace, through rung 1's rise rule and onto rung 1's
notification id, with nothing on the glass. That is the rung, end to end. The
rig is not committed: it is `scripts/invoke.sh`'s own shape with a seat leaf
and no invocations, and what is worth keeping is the reading.

**What only a real device can answer** is §18.7's list, unchanged and now
owed twice: Doze on a phone that is genuinely still for hours, the battery a
held lane costs over a day, and a vendor power manager that stops a granted
foreground service. The emulator never enters deep Doze on its own, so the one
thing this rung most wants proved — that a wake arrives while the CPU is
suspended — is still owed by a handset.

## 18. The pocketed foot: a foreground service holds the lane (bl-8bd0)

Rung 3 of §16.1, and the gap it closes is the one §16.1's own table names:
until this rung the tool host served only while the app process lived.
Backgrounded, the platform ends a cached app's sockets and the foot is absent
until somebody looks at the phone — fine for a seat with hands beside it,
wrong for a device enrolled AS hands.

**The whole of it: a foreground service holds the PROCESS, and the host was
moved out of the activity so there is a process worth holding.** No new tool,
no new gesture, no server dependency. `invocations` is the same follow-class
read it always was.

### 18.1 The host belongs to the process now

Until this rung the `Host` handle was a field of `shell::boot::Running`, so its
lifetime was the activity's — and the platform destroys the activity when the
app is swiped out of Recents (`stopWithTask` defaults to false; the service
survives, the activity does not). A foot that went with the screen would be
absent exactly when the phone is pocketed, which is the rung's whole subject.

`src/state.rs` is the crate's first lock and AGENTS.md rule 7's named home for
it: one slot, holding **at most one LIVE host**. Two things fall out of that
and both are the point.

- **A stopped host does not own the slot forever.** `Health::Stopped` is a
  refusal no redial mends, and it is published as the worker returns, so
  `Host::alive` reads the PUBLICATION rather than the thread — a `JoinHandle`
  finishes a moment later, and a predicate that read it would answer
  differently depending on when it was asked. Without this the operator's own
  remedy (open the app) would silently do nothing inside a process that had
  stopped one.
- **A latent race is dissolved rather than papered over.** An activity that is
  destroyed and created again — the ordinary android relaunch — used to build a
  *second* `Host` on this device's certificate while the first worker was still
  parked on its `invocations` read, which REMOTE §5.1's one-reader guard refuses
  naming this very device. The slot refusing the second is what makes that
  question unaskable.

The frame reads `state::standing()` where it used to hold a handle, so the
roster's tools line and the shade's notification are written from one fact.

**What the process-lifetime promise is bounded by, since bl-be13.** The
activity's destroy ends this PROCESS (§3), so a foot held here goes with the
window rather than outliving it, and the swipe-out-of-Recents case this section
opens with is the case it costs. That is a smaller loss than it reads as, and
it is stated where the promise is made rather than only where the kill is: what
stood before was not a foot that survived the swipe, it was a process whose
main thread was parked forever in `GameActivity`'s native teardown — one that
could not create an activity, could not answer a binder call, and was ANRed and
SIGKILLed by the first thing that needed it. The remedy is unchanged and is
this section's own: open the app, whose resume arms the service. The exit is
the one upstream line §3 names.

### 18.2 The operator act is the leaf, and there is no switch

§16.1's consent surface is three gates that already exist, and this rung adds
none. **A foot-grade leaf IS the act**: REMOTE §4.2 puts the grade on the
certificate, §9's bootstrap discipline derives the component from it and never
stores one, so a device carrying `OU=foot` holds its lane while pocketed and
every other device does not. `crate::pocket::line` answers `None` for anything
else, and `None` is the service's whole stop condition.

**An in-app toggle was considered and refused**, for §16.1's own reason: a
second authority beside the fact the certificate already states, disagreeing the
first time an operator replaced a leaf without visiting the switch. It would
also have to be *stored*, and a stored want is exactly the second home §9
refused for the component itself. The severability the house rule wants is
already where the capability is — re-provision a Lernie leaf and the next
resume takes the hold down, which the walk asserts.

**The platform's own switches are the other two**, and they are real: the
`Serving tools` notification channel in system settings (whose description
carries the price), and **Active apps → Stop**, which Android documents as
removing the whole app from memory. Neither is duplicated in this app.

`MainActivity.onResume` arms it, for §17.5's reason and one more of its own: an
API 31+ foreground service may only be started from a user-visible state, and a
resume IS that state. Re-starting a service that already runs is how the
platform is told nothing changed.

### 18.3 The type is `specialUse`, because the alternatives have clocks on them

Android 15 (API 35, which this app targets) permits `dataSync` and
`mediaProcessing` foreground services **six hours in any 24**, then calls
`Service.onTimeout` and throws if the service does not stop itself. For a foot
that is meant to be reachable for days that is not a price, it is a defect on a
timer — and `dataSync` is additionally barred from being started by a
`BOOT_COMPLETED` receiver on 15. `connectedDevice` is exempt from both but
means a Bluetooth/NFC/USB companion and carries a runtime prerequisite this app
has no business declaring. **`specialUse` is the platform's own "none of the
above"**: uncapped, no runtime prerequisite, and its
`PROPERTY_SPECIAL_USE_FGS_SUBTYPE` is where the honest sentence goes. That
property is reviewed by Play and never by the platform; this crate is
`publish = false` and ships through no store, so the sentence is true because it
was written to be, not because anything checks it. `FOREGROUND_SERVICE` and
`FOREGROUND_SERVICE_SPECIAL_USE` are both declared — API 34 made the per-type
permission mandatory, and without it `startForeground` throws `SecurityException`
rather than degrading.

**No BOOT_COMPLETED receiver, and the reason is not the platform's** — *until
bl-d22d, which is §18.8 and reverses the closing sentence of this paragraph.*
`specialUse` is *not* on Android 15's barred list, so one would be lawful. It
would also be useless: this service cannot CREATE a lane. A service may start a
process with no Activity in it, and this app's tool bridges resolve their
classes through handles android-activity fills on the way to `android_main`
(`src/shell/jvm.rs`), so a host built from a service would be a foot whose
platform tools all refuse. `onStartCommand` returns `START_NOT_STICKY` for the
same reason. **The honest limit was: after a reboot the foot is absent until the app is
opened once**, with the scheduled fetch (§17) still waking the operator about
attention, so the phone was not silent — only its hands were. **bl-d22d closed
it** (§18.8): the question really was about the bridges rather than about the
service, and the answer was one hand-over — a Service holds both values
`ndk_context` carries, so a boot receiver can now build a real host.

### 18.4 What the notification says, and where the price is stated

The notification is not decoration: a foreground service without one is a
service the platform kills, and it is the only surface a pocketed phone has.
`crate::pocket::notice` writes it from the host's standing, in the roster's own
vocabulary — one fact, two surfaces, and a phone that says `reconnecting` on
the glass must not say `serving` in the shade. Four states and no fifth:

| standing | title | what the line under it carries |
|---|---|---|
| serving, presented | *this phone is standing by as hands* | how many tools are offered, and either "nothing called yet" or the served count and the last tool — then the price |
| serving, not yet presented | *this phone is offering its tools* | how many tools are being presented, and the price |
| redialling | *this phone is reconnecting* | the sentence that broke the channel, that no tool call reaches this phone until it returns, and that yog keeps trying more slowly each time |
| stopped | *this phone has stopped serving* | the sentence that ended it, and that **nothing is on the network now** — the other half of an honest price |
| hands, no lane | *this phone is not serving* | the one act that answers both of its causes |

**A healed disarming is appended wherever it applies**, in `host::RESTORED`'s
own words and with a count. REMOTE §5.1's guard heals a replaced advertised set
automatically; being *told* is the part that is not automatic, the roster is
where it is painted, and a pocketed phone's roster is not being looked at.

**The price is stated in both places it is read** (the house rule): the
channel's description in system settings, which is where a standing cost
belongs (§17.3's precedent) and which also names the two acts that end it, and
the notification's own text, which is what the operator actually sees. REMOTE §14.2
prices this rung as a permanent notification and radio wakes and this says so
in the operator's own words.

**A stopped lane does NOT stop the service, and that was a decision.** The
tempting shape is to stop when the host stops, since a stopped host spends
nothing. It is refused: the notification is then the only evidence that a
pocketed phone has stopped answering, and a service that vanished would take
that evidence with it. A stopped host holds no socket and no thread — the line
says exactly that — so what stands is a notification and a resident process,
which is the cheapest possible way to keep an operator-actionable fact where
the operator will meet it.

**Without `POST_NOTIFICATIONS` the service still runs**; Android documents the
notification as simply absent from the drawer while remaining in the
foreground-services manager. Nothing here asks for the grant — a service is not
a screen, and `Notify` is where the ask lives.

### 18.5 The redial ledger: what this client takes from thrall, and what it does not

thrall's redial loop (its bl-916d, `src/run/redial.rs`) is the same problem on a
box that roams less. Reading it against this client's landed ladder (bl-8641)
found a defect that would have made this whole rung a lie, so the ledger is not
a formality. **Adopted:**

- **Classification by who failed at which leg, never by the server's prose.** A
  device that decided its own lifetime by reading sentences would be one the far
  end could rewrite by rewording. `Stop::Wire { why, read, served }` carries the
  leg; `crate::transport::Wire` carries the class.
- **The three-row matrix, which needed a third class here.** `Wire` had two
  variants and collapsed *the server said no* with *the server said something
  unreadable* — the decoder already draws that line (its outer error is
  unreadable, its inner one is the server's `ok: false`) and `answered` was
  discarding it. `Wire::Unusable` is that line made visible: a stream that ended
  without answering, a frame that is not JSON, a reply of a kind the gesture does
  not earn, a version that cannot be spoken to.
- **THE ONE REFUSAL THAT MUST BE RETRIED, and it is the defect.** A read parked
  when the connection dropped does not leave until the server tries to answer
  it, so a redial inside that window meets REMOTE §5.1's one-reader guard
  refusing **this very device** — its own dying predecessor, not a rival. This
  client treated every refusal as final, so a phone's *first wifi handover*
  stopped its foot for good, three seconds after the drop, with a sentence
  naming itself. A pocketed foot cannot have that defect and it is the one this
  rung exists to prevent.
- **The predecessor floor, at thrall's own constant.** 32 seconds — REMOTE
  §5.1 states one hold's width as a contract (*"a peer that vanished without a
  FIN frees the slot within one hold's width — thirty seconds"*), plus two,
  because this end's window began before it noticed the drop. Asking sooner
  earns the same sentence and spends a handshake to hear it.
- **An advertise-refusal still ends the channel** (bl-2d78's settlement): that
  one means another connection holds this device's read with a different set in
  force. Two refusals, two answers, never collapsed into one retry.
- **A read answered `superseded` ends the host, and it does not dial again**
  (bl-83d3, thrall's bl-1f02; REMOTE §5.1, edition 29). Since yog bl-96e0 an
  accepted advertisement is a new activation of its certificate: it ends
  whatever `invocations` read that certificate holds, and the ended read is
  answered with the ordinary reply, no rows, and `superseded: true`. So a
  redial after a drop takes this device's own queue back at once — every
  channel opens with the advertisement — and the predecessor floor above is
  met only on a server older than edition 29. When the process the ended read
  was parked for is dead, nobody reads the answer. A host that does read it is
  one still **alive** while something else bearing its certificate advertised,
  and the one thing it must not do is what every other ending on the read
  does: its next dial would open with an advertisement, which would end the
  read that replaced it, and two processes would take one queue from each
  other in turn. It used to do exactly that — the key was ignored, so the host
  read an empty hold, asked again, was refused, waited one hold's width,
  advertised and took the queue back. Now `Foot::invocations` hands the key
  back as its third answer (`None`), `Stop::Superseded` carries it, and the
  host publishes `Health::Stopped(host::SUPERSEDED)` — a sentence naming a
  newer activation and both readings of it, drawn from the answer's own key
  and never from prose. It is no leg's refusal: the read was answered.

  **What that costs, named.** A stopped host frees the process's slot (§18.1),
  so the next thing that makes a host — the activity being created, or the
  pocket service starting — is a new activation and takes the queue back. Two
  devices bearing one certificate therefore still alternate, but at the pace
  of an operator opening an app, each stop saying why on the glass and in the
  shade, rather than every thirty-two seconds in silence. One certificate on
  two devices was never a supported state; it is now a loud one.
- **A channel that SERVED returns the ladder to its floor** — replacing this
  client's weaker "a channel that was accepted". The two differ exactly where it
  matters: a rival holding this device's read accepts every advertisement while
  refusing every read, so the weaker predicate would reset the ladder forever on
  the one ending that has to back off. An answered read — an empty one counts —
  is the server having parked this device for its own hold.
- **No disarm knowledge across redials.** A `wrote: true` on a channel's FIRST
  presentation says nothing and is discarded (`host::serve`, bl-cc54); a redial
  makes a fresh channel, so that silence holds across one. Nothing is remembered
  over the gap and there is nothing to resume.
- **No deadline of its own**, and no attempt count. A device that changes
  networks hourly has no number of failures after which giving up is right.

**Deliberate divergences, each with its reason:**

- **The cap moved from 30 seconds to thrall's 64, and it had to.** This
  client's 30 was chosen so a phone walking back into the house is served again
  within half a minute — but a cap *under* the 32-second floor makes the ladder
  inert for the one ending that repeats, so a rival permanently holding this
  device's read would be dialled every 32 seconds for as long as the battery
  lasted. Above it, the series climbs past the floor and that case settles at a
  minute. The half-minute promise is kept by the reset, not by the cap: a
  channel that was served starts again at one second, which is what a wifi
  handover is.
- **The entry is opened per host, not per dial**, as thrall does — but this
  client's `Foot` is opened once by `shell::boot` and outlives every channel,
  because the material read is a fact about this box and asking it again would
  ask the same question.
- **No `notice` callback.** thrall prints the ending sentence as it happens
  because under a loop it is no longer returned; this client publishes a
  `Standing` on every boundary and the sentence rides `Health::Redialling`,
  which the roster and the shade both read. Same requirement, and this end
  already had the channel for it.
- **A single-entry process does not exit.** thrall still exits when it cannot be
  a foot at all, because supervision is the right owner on the server's box. There is
  no supervisor on a phone and no exit code anything would read; the equivalent
  is `Health::Stopped` reaching both surfaces, which §18.4 is about.

### 18.6 Doze, flaps, and what bl-b82d inherits

**Doze does not take the socket away, and that is the platform's own rule.**
Network access is restricted per UID for processes below the
foreground-service threshold; a running foreground service puts this process
at `PROCESS_STATE_FOREGROUND_SERVICE`, which is above it. What Doze still costs
is *wakeups*: a foreground service grants no wakelock, so with the CPU
suspended nothing here fires on time. **So the redial is the feature, not the
fallback.** A phone changes networks, sleeps, and comes back with a dead TCP
mapping the far end has not noticed; the ladder above is what turns that into a
one-second gap instead of a dead foot.

**Vendor task killers remain the residual REMOTE §14.2 named** and no design here can
answer them: an OEM power manager that stops a foreground service is doing what
Android's own Active-apps switch does, and the app cannot tell them apart.

**bl-b82d added its lane to `dev.yog.Pocket`, not a second service, and §17.6
is what it decided.** It inherited what this paragraph said it would: the grant
and the type (one `specialUse` service per device), the `Notify` channel
discipline (its own channel, its own description, its own price), the arming
point (`MainActivity.onResume`), and `START_NOT_STICKY`. The open question —
whether the service should stand when only one of the two lanes is wanted —
turned out to need no arbitration: **the lanes are mutually exclusive by
grade**, a foot never reaching the attention lane (REMOTE §4.2) and a seat
hosting no tools, so exactly one of `pocket::line` and `pocket::attending` ever
answers. The stop condition is §17.6's: three gates, re-read every pass.

### 18.7 What the emulator proves, and what only a device can

Host tests at the coverage floor own the decision: which devices hold the
pocket, what the shade says in every state a host can publish, and the whole
redial matrix over a real mTLS server (`src/pocket/tests.rs`,
`src/state/tests.rs`, `src/host/tests/redial.rs`). `make screens` owns the half
no host test can reach — whether the PLATFORM accepts any of it — in seven
beats (`scripts/screens-background.sh`), which is also why the two background
lanes moved into their own file: unlike the read-only platform beats, these
MOVE the device.

The walk asserts, in order: a **seat**-grade device holds no foreground service
(the off-by-default half, without which the next beat would prove the opposite
of the design); a foot-grade leaf makes the platform hold `dev.yog/.Pocket`;
the platform **promoted** it (`isForeground=true`, which is what puts this
process above the Doze threshold) and recorded the **specialUse** type; a
notification stands on the foot channel; the process **survives a background
kill with the screen away** (`am kill` reaps a package's background processes,
and a foreground-service process is not one — surviving it is precisely the
property this rung buys); the hold stands through an **airplane-mode cycle**,
with the flap itself asserted before the survival is judged; and
**re-provisioning a seat leaf stops the hold**, which is the operator act
reversed.

**What only a real device can answer**, and none of it is dodged here: whether
a vendor's power manager leaves the service alone for days; what the hold
actually costs a battery over that time, which is the number REMOTE §14.2 prices and
no emulator can measure; and Doze's real behaviour on a phone that is genuinely
still, screen off, off charge, for hours — the emulator never enters deep Doze
on its own. Those are recorded as this rung's real-device residue on bl-8bd0.

### 18.8 The foot comes back after a reboot (bl-d22d)

§18.3 wrote the limit down rather than hiding it: *"after a reboot the foot is
absent until the app is opened once."* A phone that reboots in a pocket is
exactly the case this rung is for, so that sentence was a defect with a
citation. This section is its exit, and the three questions bl-d22d filed are
answered in order.

**A boot receiver was never the hard part.** `specialUse` is on none of Android
15's barred lists, so `RECEIVE_BOOT_COMPLETED` plus `Pocket.arm` was always
lawful — and always useless, because the service could not CREATE a host.

#### 1. What a service-started process holds, and the one thing it lacks

`jvm::Bridge::open` resolves this app's classes through the **Application's**
class loader, and reaches the Application through `ndk_context`'s globals —
which android-activity writes on the way to `android_main`. A process the
platform started for a Service has no `android_main` and therefore no globals,
so every bridge answers *no JVM is attached to this process* and a foot built
there would advertise tools that all refuse.

**The two values those globals hold are both things a Service already has.**
The process `JavaVM` rides in on the `JNIEnv` of any JNI call, and
`getApplicationContext()` IS the Application — the same object android-activity
publishes, and the one whose loader `Bridge::open` wants. So the fix is a
hand-over, not a mechanism: `Java_dev_yog_Pocket_serve` fills `ndk_context`
**when it is empty** and every bridge under it works unchanged.

**Once per process, by a latch of this door's own — and the obvious guard was
the defect.** *"Write it only if it is empty"* is what this was first built as,
and `ndk_context::android_context()` UNWRAPS an option: asking what it holds
panics when it holds nothing, which is exactly the state this door exists for.
It aborted rather than answering — `panic_cannot_unwind` out of the JNI symbol
two seconds into a boot-started process, then `SIGABRT`, then the platform
backing the service off for half an hour with `startForegroundCount=0` in the
dump. A panic may not cross an `extern "system"` boundary at all, so a question
that panics is not a question here. The latch answers instead, and writing
twice would have been harmless anyway: an Activity that starts later writes the
same VM and the same Application on its own way in, both writes are on the main
looper so they cannot be concurrent, and all the latch saves is a second global
reference saying the same thing.

The global reference is deliberately leaked: `ndk_context` holds a raw
`jobject` for the life of the process and owns nothing, so a `GlobalRef`
dropped at the end of the call would delete the reference it had just
published — one per process, never released, exactly as android-activity's is.

**And the door asks the slot BEFORE it builds anything** (`state::holding`). A
`Host` starts its worker the moment it is made, so a second one made in order
to be refused has already dialled and advertised — and REMOTE §5.1's one-reader
guard would refuse this device in its own name, which is the question §18.1
made unaskable. The service is armed on every resume, so without that check the
ordinary case — an app that is open — would have re-opened it every time.

#### 2. Which tools want an Activity, and why the set does not vary

This is the question §16.1's standing rule made sharp: **the advertisement is
static and whole**, so a set that varied by how the process started would be
the two-tables defect. It does not vary, and the reason is that the difference
is not a difference:

| tool | what it needs | boot-started |
|---|---|---|
| `shell`, `read_file`, `write_file`, `list_files`, `http` | nothing but this process | works |
| `ui_read`, `ui_tap`, `ui_type`, `ui_press`, `ui_screenshot` | `dev.yog.InterfaceService`, an accessibility service the operator enabled — a service, holding its own connection | works |
| `device`, `clipboard_set`, `notifications` | a Context | works |
| `notify` | a Context to post; an Activity only to RAISE the runtime dialog | posts; a missing grant names the settings act, as it already does with nothing in front |
| `open` | an Activity in the FOREGROUND | refuses in band, exactly as it already does from the background (§16.1) |
| `camera`, `location` | the foreground gate each already states | refuse in band, exactly as they already do |

**Every tool a boot-started process cannot run is a tool that already refuses
when the app is merely backgrounded**, with a sentence naming what would let it
run. That is the state a pocketed phone is in anyway — it is the state §18
exists for — so a boot-started foot and an opened-then-pocketed one answer
identically. There is nothing here for a second advertisement to say, and the
honest set is the one this app already publishes.

#### 3. So the answer is the ordinary rung, started earlier

`dev.yog.Boot` receives `BOOT_COMPLETED` and calls `Pocket.arm`, which is the
same call `MainActivity.onResume` makes and reads the same gates: a foot-grade
leaf for the tool lane (§18.2), and a seat plus an unsilenced channel plus the
battery exemption for the attention lane (§17.6). One place decides whether
anything runs; the receiver only moves WHEN it is asked.

`Pocket` takes the host up itself now (`pocket::footed` names the foot,
`shell::boot::take` makes and holds it), which the activity's boot has
always done — and the slot is what makes calling it on every start safe, so
there is no flag and no second question about whether a host exists.

**It happens on the watcher thread, not in `onStartCommand`, and that was
measured.** Taking a host up reads three files, parses a certificate chain and
builds a TLS config; done on the service's main thread it delayed the app's own
first frame past the walk's settle window on an emulator (`23-pocketed: the app
said nothing`) and would ANR a slower device inside the five seconds
`startForegroundService` allows. So the notification is posted at once and the
host comes up on the thread that was already going to re-read the line — which
is also why the shade says what the host BECAME a beat later rather than
nothing at all.

**`START_NOT_STICKY` stays, and its reason has moved.** §18.3 gave it because a
system-restarted service would be *"a notification claiming something no thread
is doing"*, and that is no longer true — a restarted service could now build a
host. It stays anyway because a sticky restart carries no `Intent` and no
operator act behind it, and the case this ball is about is answered by the
receiver, which does. Making it sticky is a separate ruling with a separate
price (a service that fights every vendor killer), and nothing here needs it.

**What a boot-start costs, against §17.3's and §18.4's own accounting: it moves
the start of a cost the operator already chose, and adds none.** A device
carrying a foot-grade leaf was going to hold a foreground service and its
standing notification from the moment the app was next opened; this makes that
moment the boot. The operator act that authorizes it is unchanged and is still
the leaf (§18.2) — re-provision a seat leaf and the receiver arms nothing. A
device that is not hands, and a seat whose operator has not allowed
unrestricted battery, get nothing at boot for the same reason they get nothing
at a resume.

**What the emulator proves** (`boot_beats`, `scripts/screens-background.sh`): a
foot-grade device is rebooted with `adb reboot`, the app is never opened, and
the platform holds `dev.yog/.Pocket` promoted with its standing row — which is
the whole of §18.3's limit, reversed. What only a real device can answer is
§18.7's list, unchanged.

## 19. The lost reply: what an act in doubt does here (bl-07b1)

yog's REMOTE §3 gained one bullet (its bl-d1f1) and it is the whole of this
section's premise:

> **A lost reply leaves an act IN DOUBT, and the recovery is a read — never a
> resend.** A connection that dies between the server completing an act and the
> reply frame landing tells the client nothing about whether the effect ran, and
> nothing on the wire can be added to say it: an act is not idempotent (§9.8 —
> two clicks of Nudge are two nudges), a server-side receipt journal could only
> assert *dispatched*, never *committed* [...] So no idempotency token rides the
> act envelope and no redelivery slot exists for acts: a client whose act earned
> a transport error instead of a reply paints the failure and consults the world,
> which is the durable record [...] **Asks are the opposite case and re-ask
> freely**: a read is answered in place, and asking twice is asking once (§9.7).

Nothing wire-visible moved — PROTOCOL stands at 8, the corpus is unchanged —
so everything below is behaviour, and most of it was already right. What was
not is named as a defect, because that is the half worth writing down.

### 19.1 Where the doubt begins, and why the line is the write

`transport::Wire` carries the class, and it gained a fourth member rather than
a flag on an existing one:

| class | what happened | dial again? | in doubt? |
|---|---|---|---|
| `Transport` | the channel failed **before** the gesture left | yes | no |
| `Lost` | the gesture was written and **nothing answered it** | yes | **yes** |
| `Refused` | the server spoke, and said no | the leg decides (§18.5) | no |
| `Unusable` | the server spoke, and this end cannot read it | no | no |

**The line is drawn by the framing, not by a guess.** An `io::Error` out of a
write is that write's bytes not being accepted, and `frame`'s reader takes a
length header and then exactly that many bytes without ever scanning — so a
frame that failed mid-write is a frame no server decoded, and a socket that
would not open said nothing at all. Both are ordinary failures. A frame written
whole is the opposite: this end cannot learn whether it arrived, whether it was
answered, or whether the answer went into a socket that had already gone.

**Two questions, two predicates, and keeping them apart is the point.**
`Wire::transport()` is *is the channel what failed* — the tool host's ladder
reads it, and `Lost` answers yes, because a foot that stopped on a dropped
completion would be exactly the wifi-handover defect §18.5 exists to prevent.
`Wire::in_doubt()` is *may the act have run anyway*, and only `Lost` answers
yes. The server's own preface is the one exchange after the write that is still
definite, so a version this end cannot read stays `Unusable`: yog's listener
writes its version before it reads a request frame (`wire::hello::admit`), so a
peer that never stated one never read the gesture.

**Asks consult none of it.** `seat::asks` — the selectors' three reads and the
live tail — re-ask on the next tick with nothing remembered, and a read's
failure is one sentence for the banner exactly as it always was. That is why
those four functions moved out of `seat::acts` into a file of their own: the
contract's own line is the seam, and a file that may resend is not the file
that must not.

### 19.2 The seat: three fates, and the draft that must not come back

`seat::posted::Posted` is the outcome every act now ends in — `Took`,
`Refused`, `InDoubt` — and `Snapshot` counts deposits in three rather than two.

**The defect this closed is one tap wide.** The composer's echo watches the
deposit counters move (bl-66fb): on a refusal it takes the operator's text back
into the field, because the server said no and saying it again is an ordinary
first attempt. A lost reply used to count as a refusal — so a phone that
dropped its connection mid-deposit handed the draft back, one tap from a second
copy of a message the server may already have taken. On a device whose radio
drops connections routinely, that is the tempting reconnect-and-replay loop the
contract forbids, wearing an operator's finger as its retry.

So an act in doubt **keeps the echo standing**, marked, with the contract under
it in the operator's own words — the reply was lost, this may or may not have
been taken, it was not sent again, and the transcript will show it if it
landed. It is a state and not a control: there is no resend button, because a
resend is a second message and the read that settles it is the transcript the
echo is already standing in. The seat re-reads that transcript every cadence
without being asked, so the recovery needs no gesture at all — and when the row
appears, the echo dissolves into it exactly as a landed one does.

**Every act names its own read**, because "consult the world" is only useful if
the client says which part: a deposit points at the transcript, a stop or nudge
at the conversation's row and its `flight`, a start at the workspace's
conversation list, and the three config writes at the assignments read the
worker makes straight afterwards anyway (bl-e9f9). One sentence builder
(`seat::posted`), so the contract is worded once.

**The banner keeps the sentence for one cadence and the echo keeps it for as
long as the doubt lasts**, which is the split that matters: an act's `note` is
taken once and replaced by the next pass, and in-doubt is a durable fact about
a particular message rather than a transient failure.

### 19.3 The foot: the one gesture that may not be repeated

The pocketed foot redials forever (§18.5), and a redial re-asserts the
advertised set on every fresh channel. That is lawful and stays: a presentation
is idempotent by design, and since PROTOCOL 8 the server's own `wrote` reports
whether it changed anything. **The completion is the gesture that may not be
repeated**, and the loop already did the right thing — the capture is moved into
the gesture and goes with the channel that could not carry it, and the redial
presents and reads afresh rather than carrying an answer over. What was missing
was that anyone had said so, and a test: the ladder had been proven on the
`invocations` leg and never with a hangup on `complete`.

**The recovery here is the server's, and this device must not help.** REMOTE
§5.3's invocation leg is at-least-once *by design*: a claim whose taker vanished
is requeued (yog bl-e658), so the work this device could not answer is offered
again on the next `invocations` read, and this device runs the tool again and
answers the new delivery. Nothing here remembers an invocation id to suppress
that — thrall's DESIGN §3.8 declines exactly the same memory and re-runs, and
this is that ruling from the other side. A device that redials must not keep
memory across the gap it redials over; the honest cost is that a tool can run
twice, and it is the effect owner's to make safe, never the wire's to promise.

**Nothing new is painted for it.** The shade and the roster already say
`reconnecting` with the sentence that broke the channel, and a doubted
completion adds nothing an operator can act on: the server re-delivers, this
device answers, and a mark for the seconds in between would be noise on the one
surface a pocketed phone has.

## 20. The release channel: the phone reconciles as far as Android allows (bl-7a68)

`src/update.rs`, `src/shell/update.rs`, `android/app/src/main/java/dev/yog/{Update,Release}.java`,
`scripts/sign-apk.sh`, `.github/workflows/{apk,release-plz}.yml`,
`release-plz.toml`.

Operator ruling 2026-09-05: *all of my devices should be running effectively
full CD — any new publication should result in an upgrade of the running
versions.* Four of the five components already answer it, and every one of
them answers the same question: **read the newest live version off a registry,
compare it with what is installed, install if it differs, restart only when the
box says it is idle.** The server's box runs the OCI image with a reconciler
timer off `ghcr.io`; a workstation runs the native binary with an hourly
reconciler off the crates.io sparse index; the seat and the foot install the
newest live `lernie` and `thrall` and adopt them at the next launch.

**The phone is different in exactly one respect, and everything here follows
from it.** Android will not let a process replace itself. An unattended install
needs a privileged installer, a device owner or an app-store channel, and this
app is none of them. The most an app may do is *ask*. So the phone gets the
same reconciler with the last rung replaced — **detect and offer, never
install.**

### 20.1 The publication: one signed APK per release

Before this ball this repository had no release workflow at all. It now rides
the same shape as its siblings: `release-plz.yml` runs the whole of `ci.yml`
inside its own run, keeps one release PR fresh, merges it when the gate is
green, and — for any manifest version no tag yet names — tags `v<version>` and
cuts a GitHub Release. `release-apk` then builds that tag, signs it, and
attaches the APK to that release.

**Nothing publishes to a registry, and that is structural.** `Cargo.toml`
carries `publish = false` because the deliverable is an APK. None of the
crates.io machinery the sibling repositories carry belongs here: no trusted
publisher, no `id-token: write`, no registry token, and no constraint on the
workflow's filename.

**And that same key is why the tag is cut by the workflow rather than by
release-plz** (bl-abe9). release-plz's release command begins
`project.publishable_packages()` and answers `nothing to release` when that
list is empty; the filter is cargo metadata's reading of the MANIFEST's
`publish` key, so a `publish = false` crate is dropped before any tag, version
or config is consulted — `git_only` does not lift it, measured against
release-plz 0.3.162 in four configurations. The channel published nothing
between 0.0.1 and that measurement: `main` carried a bumped version, no tag
named it, `releases_created` stayed false and the signing job never ran. So the
release job's one step is now the workflow's own `gh release create`, writing
the two outputs the jobs below already read; release-plz keeps the half it
does correctly, which is the version-bump PR. The tag spelling lives in that
step (`v<version>`); `release-plz.toml`'s `git_tag_name` states the same
spelling for the PR half.

**THE FIRST VERSION IS TAGGED BY HAND, AND EVERY ONE AFTER IT IS THE
WORKFLOW'S** (bl-951a). Reading versions off tags means there is nothing to
read when there are no tags, and the pipeline says so rather than guessing: on
the push that armed it every job ran green and released nothing — the release-PR
job answered *"yog-android: next version is 0.0.1"* and then *"the repository is
already up-to-date"* (the manifest already carried 0.0.1, so there was no bump
to open a PR for), and the release job answered *"nothing to release"* with an
empty `releases` output, on which `read the released tag` and `sign and attach
the APK` correctly skipped.

So the seed is an operator act, performed once per repository: tag the tip
`v<version>`, cut the GitHub Release, and attach an APK from `make apk-release`
— the same recipe the workflow spends, run on the box that holds the key. Both
sibling repositories paid the same bootstrap for the same reason. It is not a
gap in the pipeline and there is nothing to fix: a release path that invented a
first version out of an empty tag list would be guessing at the one number
nobody can take back.

**`apk.yml` is how an APK is built on a runner, and there is one of it.** Both
`ci.yml`'s android leg and the release path call it; the only difference is a
`tag` input. Empty is a build. Non-empty means materialize the signing key from
the repository secrets, build the release variant, sign it, and upload it onto
that release. One input rather than a `sign` flag beside a `tag`, because the
two could then disagree and a signed build that goes nowhere has no meaning.

**The feed is therefore `GET /repos/<owner>/<repo>/releases/latest`, and the
artifact is one URL under it** — anonymous and unauthenticated, like every
other box in the fleet. A device holds no registry credential, and that is the
property that makes this channel possible rather than a place to park a token.

### 20.2 The key is permanent, and it is the constraint the rest bends around

Operator ruling 2026-09-05: **one signing key for the app's lifetime.** An
Android signing key is not rotatable — a device that installed under key A
refuses an update signed by key B, and the only remedy is uninstall and
reinstall, which loses the app's enrolment. The key is a PKCS12 keystore held
outside every checkout, backed up offline by the operator, and read by CI from
the repository secrets `ANDROID_RELEASE_KEYSTORE` (base64) and
`ANDROID_RELEASE_KEYSTORE_PASSWORD`. It may not live in this tree and cannot:
the disclosure gate refuses a `.keystore` path outright.

`scripts/sign-apk.sh` is the one recipe both doors spend. Three of its
decisions are findings rather than taste, and each is written at the line it
governs:

- **Signing is after the assemble, not inside Gradle.** A `signingConfig` puts
  the keystore and its password into the Gradle daemon's own model — a
  long-lived process with a cache directory — and states none of the signature
  schemes in the build file. Signing afterwards keeps the key in one
  short-lived process and names the schemes.
- **Scheme v3 and only v3, measured.** apksigner intersects the schemes it is
  allowed with the ones the APK's own `minSdk` needs, and `minSdk 28` is
  exactly where v3 landed: asking for v1 and v2 as well produces an APK with no
  `META-INF/*.SF` in it at all, while the same command at
  `--min-sdk-version 21` writes them. v3 is also the scheme that carries a
  signer LINEAGE, which is what keeps "one key for the app's lifetime" from
  being a trap — a future rotation could attach a lineage rather than orphan
  every installed copy.
- **The password is read by reference, through `env:` and never `file:`.**
  apksigner reads a `file:` reference SEQUENTIALLY — the store password off the
  first line, the key password off the next — so a file holding one password
  answers `--ks-pass` and then dies on `--key-pass` with *end of file reached*.

**The first release-signed install replaces a debug-signed one exactly once,
and the platform refuses to do it in place.** Android identifies an app by its
signer as well as its package, so the release-signed APK is a different app
wearing the same name: the phone must uninstall `dev.yog` first, and the
device's enrolment goes with it and has to be re-landed. `deploy-phone.sh`
names that act rather than performing it, on both the failing exit code and the
quiet message, because adb reports it both ways.

**`make deploy-phone` follows the key.** A box holding it builds and installs
the release-signed APK, so a phone deployed by hand is on the same signature as
one that took an update off the channel — a phone left on the debug key can
never take one. A box without the key builds the debug APK exactly as before:
removing the key deletes a default and edits no script.

### 20.3 The version has one home

`Cargo.toml`'s `version` is the single authority. release-plz bumps that line
and the release job tags `v<version>` off it (§20.1); `android/app/build.gradle` reads the same line for
`versionName` and derives `versionCode` from it (two digits per component,
which is what Android orders a downgrade by); the app compares
`CARGO_PKG_VERSION` against the tag the feed answers with. A literal spelled in
the Gradle file as well would be a second authority for one fact, and it would
drift the first time somebody released without editing it — which is every
release, because nothing in the release path opens that file.

### 20.4 The read, the offer, and what is not built

`crate::update` is the whole decision and it is pure: the bridge's two-line
answer in, an offer or nothing out. `None` is every state that offers nothing —
the fetch has not come back, the network refused, there is no release, the body
was not JSON, the tag is not newer, the release carries no APK — and they are
deliberately one answer, because the offer is one row and the absence of the
row is the vocabulary for all six.

**The check is once per process, started by the first roster paint.** A phone
has no timer worth the battery, and opening the app is the only moment an offer
could be seen anyway, so opening the app IS the cadence.

**And it is ASKED once, not read once.** The bridge answers the empty string
while its fetch is in flight and a two-line answer once it has concluded —
whether that is the release document or a refusal — and the shell stops asking
the moment an answer exists, holding the decision in a `OnceLock`. Three states
rather than two, because a refusal spelled during the fetch would be
indistinguishable from one the network gave: a phone with no network would then
cache the wrong verdict, and a phone with a slow one would be crossed the JNI
boundary on every frame forever. That is not hypothetical — an early build
polled the bridge from every roster frame and the render-and-see walk
(§15) lost two of its taps to the stalls, which is how the third state was
found.

**The offer is one row on the roster**, beside the two other structural things
that screen says about this device — its identity, and what it is hosting. Not
a modal: the phone seat is a working surface and an update prompt in front of a
live conversation is the interruption this suite's notice discipline exists to
avoid. Tapping it downloads the asset and hands it to the system installer
through a `FileProvider` content URI; the person taps again. Two taps and no
surprise. The row carries **no `act:` tag**: the parity gate judges tags
against the server's op roster and this control fires no op, so a tag here
would name an op that does not exist.

**What is deliberately not built.** No silent install and no self-update path —
the platform forbids both to an app like this one. No background download on a
metered connection: nothing downloads until the row is tapped. No version list
— `latest` is one release, exactly as the other four reconcilers read one. No
downgrade: the tag has to be strictly greater. And **no offer at all over
plaintext** — an APK is code this device is about to run, so the one transport
it may arrive over is the one the feed itself came over.

**The rollback story is stated rather than implied.** crates.io yank is the
fleet's rollback lever and a GitHub Release has no equivalent, so rolling back
here is *delete the release and publish another*.

### 20.5 The protocol-skew consequence

A seat that updates ahead of its server speaks a newer `PROTOCOL`, and REMOTE
§9.5's hello is fail-closed. Every other box in the fleet closes that skew
within the hour on its own; **a phone cannot**, because the last rung needs a
tap — so a phone whose person is not holding it stays skewed indefinitely. The
row is what makes that recoverable: the refusal names both versions, and the
one act that fixes it is on the screen an operator lands on.

## 21. The address list: the phone dials its server's endpoints in order (bl-eb8e; yog REMOTE §15.3)

**This section replaced the punched wire** (bl-3d62). yog REMOTE §15 reversed
§13 the day the cellular pair measured out as unable to punch over TCP: the
server now listens on a public port, and the rendezvous, the hole-punch, the
DHT client and the two files they read (`rendezvous.pub`, `pairing.salt`) are
deleted from every component in the act that lands it (REMOTE §15.4) — not
kept beside the new way. On this device that removed `src/dht`,
`src/rendezvous`, `src/ladder`, the held punched streams and their pings, the
punch port (the one listening socket this app ever had), the awake and
network doors only a roving ladder read, and `socket2` from the manifest.

What is left is REMOTE §15.3's one paragraph, and all of it is here:

- **`address` is a list.** The file holds one `host:port` per line, in dial
  order; a one-line file — every device provisioned before this — is a list
  of one. `material::list` is the one reader, and the registration answer's
  array is read through it too (§5). A v6 literal is bracketed.
- **A dial tries the endpoint that worked earlier in this run first, then
  every other in the file's order** (`transport::Seat::dial`). The first is
  the public name; an operator whose router will not hairpin states the LAN
  address second, and a phone at home falls through to it.
- **An endpoint is passed over when its socket will not open or its handshake
  does not verify.** Dialling a private address from somebody else's network
  is harmless — whatever answers there cannot present the operator's CA — and
  nothing has crossed in either case, so falling through repeats no gesture.
  Every write failure ahead of the request's last byte is that same class
  (§19.1), so one arm serves all three.
- **Each resolved address is given five seconds to connect** (`CONNECT`), and
  the handshake and preface ten (`PREFACE`): a network that drops a SYN costs
  the next endpoint seconds, not minutes.
- **What worked is RAM, never disk** (`state::worked`, keyed by the leaf's
  path): a phone that moved between networks pays one bounded miss on the
  remembered endpoint, takes the next, and remembers that instead; a restart
  begins from the file's order.
- **A list that reached nothing says why of every line in it**, each
  endpoint's refusal in its own sentence, joined in order. It is still
  `Wire::Transport` — nothing was written — so the tool host's redial (§18.5)
  and the seat's banner read exactly what they read.
- **The files the rendezvous left behind are ignored.** Nothing names
  `rendezvous.pub` or `pairing.salt`; present, they are neither read nor
  required, so a device provisioned by an older server keeps working on its
  one-line `address` wherever that address is still dialable.

**What this costs a phone that is already enrolled, said plainly.** A device
whose `address` names a host that was only ever reachable by the punch — a
loopback or `:0` address behind the rendezvous — has nothing dialable left. It
registers again (§5) and takes the server's stated list.

**What is no longer true elsewhere in this document.** Any remark that
survives in §17 or §18 about a punched line dying in the background describes
the deleted wire. Per-ask connections are the whole
transport again (§2): no stream outlives its answer, so there is nothing for
the platform to kill between asks.

## 22. The Hermes shape on the phone (bl-bf74, under bl-92d3)

Operator ruling 2026-10-12: the desktop seat was rebuilt to ape the Hermes
Agent terminal UI (lernie DESIGN §4.42, its `docs/STYLE.md` §2 and §5), and
this seat is to get *an android analogue, with good updates — emulating the
design decisions while aware that the screen is smaller and touchier*. This
section is that analogue: every part of §4.42, in its order, mapped to what it
becomes under a thumb, with the reason. **Where it contradicts §7, §8, §13.2,
§13.5, §13.7, §13.8, §13.14 and §13.20, this section wins**, and each of those
carries a line at its head saying so; their paragraphs stay as the record of
what was tried and why, and the rulings in them that are about the wire (the
server states, the seat never derives; the queue is the server's statement;
the row acts address the row; the outbox; the floor's order; the inset spent
once) are untouched.

**The two facts every item below bends around.** A phone has no chords and no
Esc: every key in §4.42 becomes a *tap target at least 48 points tall*
(§13.2's floor), and Esc becomes the platform's back gesture, which §13.2
already rules *taken by whatever has a depth to walk*. And **the field is a
platform `EditText` composited over the GL surface** (§13.2, bl-8bbb): egui
can paint nothing over its rectangle, so anything that stands near the prompt
is LAID OUT beside it — above it, never on top of it — and anything that must
cover the window hides the field (a field nothing placed is hidden, keeping
its text).

**Words are the phone's own** (§13.3): a *workspace*, the one word at both ends of the wire
(REMOTE §2); *conversations* for the list; no *servers* level, because this device
is a client of one server (entries are an upstream ask, §13.4).

1. *Amended by §23 item 4: the box stands directly under the transcript and the rule takes the bottom edge — the desktop's order; this item's floor is the order it replaced.* *Amended by §24 items 1–3: the chat is the first screen, a `TOUCH`-tall top line with `≡` and `+` stands over the transcript, and the mark is the drawer's foot's.* **One column → the chat is the home screen.** The transcript fills the
   glass; under it, in the floor's order (§13.2, bl-192c — claimed bottom-up,
   the transcript is what gives way): the prompt line, the status rule above
   it, and — only while they have something to say — the ask and the dock
   above the rule. **The standing bar goes from this screen**: the rule
   carries the name (2), the mark moves onto the rule (2), and the back
   control is the platform's gesture (7). The bar stays where there is no
   rule: the configuration surface the mark opens (W1, W5), the foot's screen
   and the enrollment screens — whole-window surfaces, as §4.42 keeps
   enrollment whole-window. Reason: on a 360-point portrait screen the bar,
   the records/files band, the knob row and the controls band were 192 points
   of chrome over a transcript that had four lines left with the keyboard up
   (round-3 shot `a9-after-keyboard`); one 48-point rule is the whole of what
   replaces them.

2. *Amended by §23 items 4 and 14: the rule is at the bottom edge, under the box, and it is one line of runs — each knob a door with its mark inside it, the name never dropped.* *Amended by §24 item 4: the workspace knob and the mark leave the rule for the drawer.* **The status rule → a 48-point band of tappable segments, above the
   prompt.** Left to right: **the mark** (drawn small, the §13.2 mark, still
   the one way to the configuration surface and still the walk's `mark`
   rectangle), then `<state> · <elapsed> | <N waiting> | <model> | <spend>`,
   then `— <name>` at the right end. The state is the wire's word for the
   focused conversation in its state's ink, `ready` in weak ink with nothing
   selected; **the banner stands in the state slot** (§13.2's *status where
   it happened*: a refusal in the error accent, *reconnecting…* in the working
   accent, a note in the annotation accent) and a tap on it puts it down,
   which is the Esc the desktop spends. `N servers` is deleted: it is always
   one here. `spend` is absent until this seat reads what a conversation
   spent (it reads no price today) — the rule says nothing rather than `$0`.
   **Order, and the drop:** `N waiting` stands before the model because it is
   the one green on a resting screen and must outlive the model at 360
   points; segments drop from the right of the facts — spend, then model,
   then elapsed — and the state, the waiting count and the name never drop:
   the name elides inside what is left. **Above the prompt, not under a
   bar**, for two reasons: it is a row of tap targets and the thumb lives at
   the bottom of a phone, and it rides the keyboard with the prompt, so the
   state of the conversation is beside the words being typed about it.
   **Each segment is a door** (mirroring lernie bl-4e55's controls, which make
   the same segments clickable on the desktop): the name opens the switcher
   (7); `N waiting` opens the queue (`/attention`); the model opens the
   **model overlay** (10) — the phone's `/roles`; the state slot dismisses a
   banner and otherwise does nothing. A segment narrower than 48 points is
   padded to 48: the floor is the target, not the ink.

   **Operator ruling 2026-10-12 (bl-79bb) — this replaces the segment list,
   the drop order and the model overlay above.** The knobs stand ON the rule
   as **dropups**, and there is no model overlay: a tap on a knob opens its
   list upward from the segment inside the tappable area (§13.2's popup rule,
   `shell::place`, the `controls/drop.rs` idiom), shows the cached list at
   once and asks for a fresh one; a small mark stands on the segment while
   the ask is out — `…` in the annotation accent, because the palette has no
   yellow (STYLE §3's six accents) — and turns into `✔` in the attention
   accent once the answer lands; a tap on a row sets it and closes the list,
   as does back. **Left to right**: the mark, then **workspace, provider,
   model, effort, priority** — the operator said *context* for the third
   knob; the wire's role rows carry provider, model, effort and priority and
   no context knob, so effort takes that slot — priority only where the
   provider's row takes the lane; then **this conversation's diagnostics**:
   tokens in and out (the transcript's model turns' own `input_tokens` /
   `output_tokens`, summed), spend (*amended by bl-a7ec: the `agent` row's
   `spend.usd`, the ledger's own words, absent where unpriced — never
   `$0`*), the
   state and how long since it acted, context-window use (*amended by
   bl-96fc: the wire does state it — the `agent` row's `context` object,
   which `codec::records` already decodes; see the note below*); then the name, the switcher's
   door, where it fits. **Only facts about this conversation**: `N waiting`
   leaves the rule (the switcher's head and `/attention` carry it) and
   there is no servers count. **Drop order**: the name, then the diagnostics
   from the right, then priority, then effort; workspace, provider and model
   never drop and elide inside their share. The selectors set the worker
   role on the focused workspace through the acts the controls band spent
   (`codec::pick`). `/model` opens the model dropup.

   **As landed (bl-79bb).** The segments, their words, the drop and the
   reload mark's reading are `crate::status`, pure and host-tested (`fit` at
   320, 360, 420 and 480 points: the three selectors alone up to about 400,
   effort from about 420, priority from about 480 on the walk's fixture
   widths); `shell/status.rs` paints the band and `controls/*` keep the
   knobs. Readings decided here: **a selector is not let fall below one and a
   half touch targets** (`status::SHARE`) before a knob leaves, because a
   provider elided to one letter says nothing; **`/effort` and `/priority`
   are verbs** beside `/model`, because a knob the width dropped must still
   be reachable — a verb-opened knob is held on the rule while its list is
   open, whatever the drop says; the **workspace dropup** lists the cached
   workspaces, a tap focuses one (start mode there), and its reload is a
   pass, sooner (`Cmd::Refresh`, the `passed` watermark); provider and model
   are fresh when an options list lands (`listed`); effort and priority read
   nothing, so they carry no mark. **The banner is a line of its own over the
   rule**, not a slot in it: at a phone's width the three selectors that
   never drop leave no room for a sentence. It says, in order, the
   operator's own act's sentence (a verb's refusal, a dark knob's reason) in
   the annotation accent, the server's failure in the error accent, or the
   redial in the working accent; a tap puts it down (a failure stays down
   until a different sentence replaces it). The rule's type stays `SMALL`
   (STYLE §4's band exception, carried over from the band it replaces). The
   mark stays on the switcher's seat panel too, for the switcher has no rule.
   The walk: `settings`/`back-to-roster` tap the mark on the rule from the
   start screen, and `modelled` is the model dropup open on the transcript.
   The probe names `rule-workspace`, `rule-provider`, `rule-model`,
   `rule-effort`, `rule-priority` and `rule-name`; `rule-waiting` is not
   named, the count having left the rule.

   **As landed (bl-96fc) — the second line.** At the walk's 411-point
   emulator only the mark and four selectors fit on the rule, so the drop
   order above took the conversation's state, tokens and name off every
   phone — the facts the ruling says the bottom is for. So **the band is two
   lines where one will not hold both halves**: the mark and the selectors on
   the 48-point rule, and the diagnostics on a `SMALL`-type line directly
   under it, half a touch target tall; one line where everything fits (a
   tablet, landscape). The decision is `status::layout`, pure and
   host-tested beside `fit`: one line exactly when `fit` drops nothing,
   else the selectors fitted alone and the diagnostics on their own line.
   **The diagnostics' order is the state and how long since it acted, the
   tokens in and out, `context N%`, the name** — the state first because
   it is the one word in its state's ink. **The second line lets go of the
   context, then the tokens**, and never of the state or the name, which
   elide inside what is left; "from the right" in the ruling would have
   dropped the name first, which is the defect this note exists to close.
   The name is still the switcher's door, a target the line's height —
   below the touch floor, accepted because back and `/conversations` are
   touch-tall ways to the same overlay. **Context:** the wire states it on
   the `agent` row (`context`: the model, the prompt tokens, the window and
   the server's own unclamped percent; lernie bl-d74b paints it on the
   desktop); this seat paints `context N%` from the focused conversation's
   `agent` row, and nothing where no row is held or the row states none —
   absent is never `0%`.

   **As landed (bl-a7ec) — the row on the pass.** The standing pass (§14)
   asks the focused conversation's `agent` row right after its transcript,
   one more read at the same cadence, and the answer is `Snapshot::head` —
   so the rule's figures stand on the first pass a conversation is focused
   and move with every pass after, the one each act wakes included; the
   records screen is no longer what puts them there. The §14 cache stores
   the envelope beside the transcript on the transcript's pairing (absent is
   ordinary, present without a focused conversation discards the file), so
   a resumed seat paints them before the wire answers, and the walk's
   transcript seed carries the corpus's row re-addressed at the conversation
   it opens. **Spend joins the diagnostics** off the same row: the `usd`
   the ledger rendered, after the tokens and before the context
   (`state · tokens · spend · context · name`, the desktop's order), absent
   where the workspace has no price table. **It is the first to leave** —
   the second line lets go of the spend, then the context, then the tokens,
   and a one-line rule drops it after the state — so the ruled order of the
   two that were there stands as it was.

   **As amended (bl-9817) — the rows and the share.** **Every row of a
   dropup is a touch target**: `TOUCH` tall and the list's full width, its
   words at the left edge (`controls/drop.rs` lays the rows top-down,
   justified); the list still caps to the room above the rule and scrolls
   inside it (`shell::place::fit`). Round 2 measured them at about 28
   points. **`status::SHARE` is 70 points, measured, not one and a half
   touch targets**: the padding either side, the caret's room and four
   letters with their ellipsis at `SMALL` (`clau…`). At the walk's 411
   points 72 dropped effort by two points (`effort: high` with its caret
   wants 97); 70 keeps it, the selectors at about 71 each (`alba`,
   `ant…`, `clau…`). **All five do not fit at 411 at any readable share**:
   with priority (`priority: on`, 75) beside effort, the three selectors
   would get 44 points each — 8 points of type, under one letter — and even
   with the faces stripped to their bare values (`high`, `on`) they would
   get 65, under `anth…`'s 72. So priority stays the first knob the width
   lets go of (`/priority` still reaches it); on the walk's measured faces
   effort stands from about 407 points of glass.

3. *Amended by §23 item 4: the prompt line stands on the rule, directly under the transcript. The hints below are now what the code says (`draft::hint`, bl-6caf); until then the field said `message` on a conversation and `start a conversation` in start mode.* *Amended by bl-4faf (lernie bl-81d0): the field carries no asking cue at all — no tint, no asking hint; it looks and hints the same whether or not the conversation is in the queue. The code never painted the tint this item promised.* **The prompt line → the `EditText` behind `›`, with a `send` word.** `›`
   in the brand at the left edge plus `M` (the body face carries U+203A; the
   baseline's `❯` paints as tofu, as on the desktop), the platform field
   after it, the hint in weak ink while it is empty — *say it*, *begin a
   conversation on `<workspace>`* in start mode (*it is waiting on you*
   while it asked, and an attention tint, until bl-4faf removed both: what
   says a conversation waits is the attention count and the transcript's
   own rows). It rests at
   the touch floor and grows only while it holds the caret (§13.2, bl-0691,
   kept). **There is a send, and it is the word `send` in the brand at the
   field's right end, bare ground, painted only while the draft holds
   text**: enter is a newline on this stack (§13.2 — the field is declared
   multi-line and the IME's action key is the keyboard's), so the desktop's
   *the field is the control* has no phone reading, and Shift+Enter has no
   phone meaning at all. A word and not a glyph because the glyph set the
   bundled faces carry has no arrow anyone has measured, and a word cannot be
   misread. `send` fires the line whatever it is: prose deposits, `/word …`
   fires the verb (5). **`›` is the verb door** (5): a tap on it opens the
   verb sheet. The start shares the same line and the same field (§8's one
   widget id), and `✎ plan` has no phone predecessor to become, so no
   `/plan` is added.

4. *Amended by §23 items 5–7: the working folds in three stages, the echo stands in the operator's bubble, and every block is bubbled by role.* *Amended by §23 item 15: who spoke is `user` and the model id with no colon, reasoning `<model id> (thinking)`, and a finished thought or remark is one `<who> · <first line>` line.* **The transcript idiom → the desktop's gutter and trail, at the phone's
   width.** A block's `RULE`-wide speaker stripe (STYLE §5) becomes the
   gutter glyph: `›` in the brand for the operator, `¦` in weak ink for the
   model, `·` for a peer, a tool's answer or the machinery; who spoke still
   reads by weight (`theme::speaker`). A turn's tool calls stand under one
   fold head `+ tool calls (3)` (`−` open), each call a stem line `• name("preview")`
   with `✔` in weak ink or `✖` in the error accent, the result folded to its
   head and unfolded in place; a `response` elbow parts the trail from the
   prose after it; a `HAIRLINE` parts turns. **The stems are painted strokes**
   — the conversation tree's own rails (`shell/screens/rows/thread.rs`,
   §13.20), because `├ └ │` are in none of the bundled faces. **Kept from §7
   unchanged**: the projection (`crate::rows`), derived expansion, the held
   row in the attention accent, the turn rollup, the outbox echo, the
   `running` word with no pulse, block-unit copy by long press. **The knob
   row goes** (*show full response*, *show intermediate steps*): they become
   two toggle rows of the verb sheet, `/full` and `/steps`, shown with their
   state — 48 points back to the transcript, and policy reached the way every
   other policy is. The fold toggle stays a 48-point target (a fingertip, not
   a glyph). **At the head of the transcript, the conversation panel** — a
   framed card (the outline amendment, 12): the name, the workspace, the
   model, where it hangs (the §13.20 subtree path), one line each, the long
   ones behind `+` folds; with nothing focused, **the seat panel**: this
   device's identity line (`<name> · Lernie`), the `tools:` line (W3's
   proof), the update offer (§20.4) when one stands, and the two ways in —
   `tap › for commands`, `tap the name for conversations`. The records and
   files band goes: `/records`, `/files` (5).

   **As landed (bl-18da).** The vocabulary is `crate::rows`, pure and
   host-tested: a row carries a `Kind` (said, a trail's head, a call, a met
   call, a lone result, reasoning, a remark), and `rows::lines` groups the
   projected rows into what the glass paints — something said at the
   gutter, a head, or a step on its stem — with what parts each from the line
   above; `rows::glyph` and `rows::mark` say the glyph and the call's ending.
   `shell/chat.rs` and `shell/chat/{tap,trail,panel}.rs` paint it. Readings
   decided here: **a call and its result meet at the projection**, keyed on
   the tool-use id (`rows::call`): the row's head is the desktop's
   `name("first argument")` (bl-eb4e, its sixty-character elision byte for
   byte), the result is its payload, folded to its first line and unfolded
   in place in the code face; a result whose call is not on the read keeps
   its own `✔ tool result — ok · N chars` row, and a call no result met says
   `bash("ls") — running` / `— held for you` / `— exit N` in words as before.
   The `⚙` gear is gone from every label (the stem's `•` says *call*), and a
   met call drops §7's `· N chars` hint, as the desktop's met row did.
   **The rollup is kept and IS the head**: a finished turn's aggregate reads
   `tool calls (N)` with the census beside it in faint (its tool-call term
   dropped, the head counting calls), and under it the turn's own remarks
   stand on the stem behind `¦`. A run that did not roll up — a turn still
   running, or one that ended on machinery — gets a head of its own, **open**
   until shut, keyed `#trail` beside the rollup's `#turn`. **A blank stands
   only where the gutter's glyph changes** or a trail starts; the hairline
   stands before the operator's second and later prompts, and `response`
   after a trail. **Touch**: a head, a step with a fold and a said row with a
   fold are touch-tall lines whose whole width is the toggle (`+`/`−` at the
   end of a said row's name line); a row with nothing to fold is a plain
   line, so short exchanges keep their density. **The conversation panel**
   is `crate::panel`: the name in `INK`, then `on <workspace>`, `<model> ·
   <in> in · <out> out` (the model that last answered — the wire's
   conversation row names none — and the turns' own counters, the rule's
   `status::tokens`), and `under <root> / <parent>` read off the descent;
   a fact over 36 characters stands behind `+`. It is the first thing in the
   transcript's scroller, so on a long conversation it scrolls away with the
   head, as the desktop's does. The seat panel stays the switcher's
   (bl-3edc). The knob row was already gone (bl-0d15). The walk's
   `transcript` seed appends two tool-heavy turns built from copies of the
   corpus's own entries (`scripts/screens-seed.sh`).

5. **The slash verbs → a verb sheet, opened by typing `/` or by tapping `›`.**
   Typing `/` costs a keyboard-layer switch on most IMEs, so the way in is
   also a tap, and the tap is on the glyph that already says *prompt*.
   **The sheet is open exactly while the draft begins with `/`** — derived
   from the field, never a flag beside it (one home: the field's text). A
   tap on `›` puts `/` at the head of the draft; whatever was already typed
   stays after it, and **that remainder is the verb's words** — §13.5's *the
   composer is the parameter*, kept: type the reason, tap `›`, tap `flag`.
   The sheet is a box laid out above the rule (never over the field), as tall
   as the room between the top inset and the rule, **scrolling** — the
   desktop's non-scrolling window of rows around a cursor is an arrow-key
   idiom and a phone has no arrows — of 48-point rows, each `/word  summary`,
   narrowed as the operator types after the slash. **A tap on a row**: a noun
   opens its overlay; a verb that takes no words fires; a verb that takes
   words completes the line to `/word <remainder>` and fires on `send`, or
   at once when the remainder already holds the words. A verb missing its
   words fires nothing and says why in the state slot (the dark-chip rule of
   bl-0691, kept). The back gesture with the sheet open removes the `/` and
   leaves the remainder. **The rows are the words the phone's controls
   carried** (§4.42's own rule — nothing renamed, the `act:` tags move with
   the words), filtered by what the server offers on the focused row:
   - nouns: `/conversations` (the switcher, 7), `/records`, `/files`,
     `/attention` (the queue — the roster's `waiting`), `/trail`, `/balls`
     (this workspace's — the aimed chip's word) and `/balls all` (the
     roster's — both controls said `balls`, so the wider one takes a word
     rather than a new name), `/board`, `/science`, `/diff`, `/fleet`, `/clients`, `/config`,
     `/login`, `/model` (10), `/help`, `/find <needle>` (§13.6's field);
   - verbs on the focused conversation, listed under the server's own gates
     (REMOTE §3.1, §9.4): `/stop`, `/stop all`, `/nudge`, `/interrupt
     <words>`, `/retarget`, `/flag <reason>`, `/revoke`, `/restore`;
   - toggles: `/full`, `/steps` (4).
   The desktop's `/doctor`, `/prices`, `/enroll`, `/roles`, `/unmake`,
   `/refresh`, `/pin`, `/delete` and `/plan` are not added: the phone has no
   such control today (its minting, unmaking and deletion live inside
   `/config`, §13.17–13.18; its reads refresh at cadence), and a port does
   not grow surface. **What is deleted**: the aimed bar (§13.14), the
   roster's world entries (§13.8), the records/files band, the knob row and
   the stop chips. **The row menu stays** (§13.5): a long press on a
   conversation in the switcher still acts on THAT row, which no verb on the
   focus can.

   **As landed (bl-0d15).** The table, the line parser and what a tap or a
   send yields are `crate::verbs`, pure and host-tested; `shell/slash.rs`
   paints the sheet in the overlay's frame (so a row scrolled out of view
   records its tags, item 6) and performs what a row does. Readings the list
   above left open, now decided: **the narrowing is by the line's first
   word**, and a first word no row begins shows every row, because then the
   line is the words of a verb not yet chosen (the *type the reason, tap `›`*
   path); **a tap's words** are what follows the verb when the line names it,
   what follows a partial word of it, or else the whole line; **`/interrupt`
   stands under the `stop` gate** (`stoppable`), the desktop's reading, while
   `/retarget`, `/flag`, `/revoke` and `/restore` stand whenever a
   conversation is focused; **`/model` is not yet a row** — the model
   overlay arrives with the rule (4/7) and the controls band keeps the
   selectors until then; **`/conversations` focuses the workspaces** until
   the switcher (3/7). `›` toggles: tapped with the sheet open it takes the
   `/` back off, the back gesture's own act. A refusal (a verb missing its
   words, a line naming no verb) is said at the sheet's head until the state
   slot exists (4/7). The roster's world entries are deleted with the
   switcher (3/7), not here: the roster has no prompt line to open a sheet
   from. The walk's probe names a sheet row by its word (`balls`, `diff`,
   `records`, …; two-word rows are not named), `prompt` is the door, and the
   walk reaches a surface by typing `/<prefix>` into the composer and tapping
   the narrowed row; `slashing` is the transcript with the sheet open, and
   `running` now opens the sheet to prove the stops.

6. **An overlay, not a covering pane → a framed sheet over the transcript,
   full width.** Every screen that painted its own bar over a depth — the
   world screens (queue, trail, balls, science, diff, fleet, clients, config,
   login, help), search hits, records, files and the model overlay — keeps
   its body and loses its bar: it stands in a `SURFACE` box with a
   `HAIRLINE` frame, full width less `S` (the desktop's `L` side margin is
   a third of a phone's line), from `S` under the top inset to the floor. Its
   first line is a 48-point row — the name, what it is open on in weak ink,
   and `close` at the line's other end — and the whole line closes it, as
   does the back gesture. **One stands at a time**: `Shell`'s `opened`,
   `records` and `files` fold into one `Overlay` value, which is the
   desktop's rule and a subtraction here. **The rule and the prompt stand
   down under an overlay** and the field is hidden (the keyboard goes with
   it) unless the overlay holds a field of its own — the single-purpose
   fields (§13.2) are egui's and ride the IME mirror as they do today. A
   body longer than the box scrolls inside it; a control laid inside the
   scroll is *reachable*, and `shell::act` records its tag (the desktop's
   bl-eb29 reading, adopted for the parity walk, 13).

   **As landed (bl-3f9a).** The decisions are pure and host-tested in
   `crate::overlay`: the `Overlay` value (the ten world surfaces, the ball
   pane's three views, records, files and the search hits), `standing` —
   records and files stand only while their conversation is the focus, a
   world surface stands at any depth, and with nothing held the hits stand
   over the roster while a search answer does (the hits are never *held*:
   their standing is the answer's) — and the name line's words, including the
   parity tag the line carries in place of the bar's back control
   (`workspaces`, `conversations` or `transcript`, unchanged per screen) and
   what a close yields: put it down, *forget* when minted material covers the
   admin surface (§13.18 — closing drops the key and stays on `config`), or
   drop the search's question with its answer. `shell/overlay.rs` paints the
   frame and performs the close; opening one drops every pick and arm the
   last visit held, because one value now stands for all of them. **The width
   is the pass's own**: the box fills what `app::pass` gives every screen —
   its 10-point side gutter already holds content off the glass's edge — so
   "less `S`" is that gutter, not a second margin inside it. The name line's
   rectangle is reported to the probe as `close` (§15.2).

   **As amended (bl-dfad) — the line's words.** The name line says the
   verb sheet's word for the surface (`Overlay::title`), not the screen's
   name where that is a wire op's token: `diff` where it said `work-diff`,
   `balls` where it said `workspace-balls` (open on the workspace) or
   `balls` (open on `all workspaces`); the screen's name stays the probe's.
   **Its far end says `done`, not `close`** (`overlay::DONE`): `close` is a
   ball act's wire word and its label (PARITY §4's one name), and the ball
   pane stood with two of them; the line's act is unchanged.

7. *Amended by §23 item 1: a drag from the left edge opens it too.* *Superseded by §24 items 1 and 2: the switcher is gone; the drawer holds the list, the workspace and the seat panel, and back on the chat with nothing standing leaves the app.* **The switcher → the roster and the conversation list, fused into one
   overlay; the platform back walks to it.** Opened by tapping the rule's
   name, by `/conversations`, or by the back gesture from the chat. One
   heading row per workspace (name, agent count, the attention mark), the
   focused workspace open under its heading with `+ new` first under it
   (*amended by bl-a3b6: after the tree it stood below the fold of any
   workspace with a few conversations, so founding one needed a scroll*) and
   then its conversations as the §13.20 tree — threaded rows, rails, recency
   over subtrees; the others folded, because their conversations are a read this
   seat makes only at the focused workspace (§14), and a tap on a heading
   is what focuses one. A tap on a conversation focuses it and closes the
   switcher; `+ new` closes it with the field in start mode (§8). **Its head
   is the seat panel** (4): the identity, the `tools:` line and the update
   offer, because this is the screen every back lands on. **The back rule**:
   with an overlay or the sheet open, back closes it; on the chat, back opens
   the switcher — the list is the parent of a chat in every phone chat app,
   and §13.1's *roster → conversations → transcript* survives as the one
   depth above the chat; in the switcher, back leaves the app (nothing is
   left to walk). The mark is on the rule and toggles the configuration
   surface exactly as before (W5).

   **As landed (bl-3edc).** The rows, their order and what a tap yields are
   `crate::switcher`, pure and host-tested (`entries`, `Entry::taken`), over
   `crate::roster`'s order and rails unchanged; `shell/switcher.rs` paints
   them in the overlay's frame as `Overlay::Switcher`, whose screen name is
   `conversations`. Readings decided here: **nothing focused is the
   switcher's screen** — `overlay::standing` puts it over the roster depth
   whenever no search answer stands, so the roster screen is gone rather than
   kept beside it, and its name line's `close` there leaves the app
   (`Close::Exit`, back's own act at that depth); everywhere else the line
   closes onto the chat and **back is not taken by the line** (`Line::back`
   is false for this one overlay), so it falls through to leaving. A tap on a
   folded heading focuses it and holds the switcher open; the open heading
   does nothing (re-focusing it would drop the conversation under the
   switcher). **The rows are §13.20's, unchanged**: the wire's conversation
   row carries no model, so a row says its name, stamp, preview and failure
   in its tone's ink and nothing more. **The mark stands on the seat panel**,
   beside the identity, until the rule carries it (4/7) — the switcher has no
   bar and the configuration surface must stay one tap from the first
   screen. `+ new` puts the caret in the field and the keyboard up through
   one more `dev.yog.Field` call (`summon`), taken by the next pass that
   places the field. The update offer's check starts on the first paint of
   the seat panel. The chat with a workspace and no conversation is the
   `start` screen (bar, banner, one line, the starter), and its bar's `<` and
   the transcript's open the switcher. The walk: `seated` (nothing focused,
   headings folded), `settings`/`back-to-roster` from its mark, `start`, the
   world surfaces by verb (`/attention`, `/trail`, `/board`, `/help` — the
   two-word `/balls all` row is not named by the probe, so its picture is
   gone and its tag is read off the sheet), `switching` (back from the chat),
   `row-menu` inside it, and `started` (`+ new`, keyboard up).

8. *Retired by bl-d560 (§13.7's note): no call parks at PROTOCOL 20, so the box and its cells are deleted and nothing stands between the transcript and the prompt line; a queue row is answered by a typed reply. Kept as the record.* *Amended by §23 item 9: the cells offer a pass only at the scopes the held row lists.* **The ask above the field → §13.7's held band, re-shaped as a box above
   the rule.** While the focused conversation asks (`Standing::asking` — the
   queue's read stands), a box framed and named in the attention accent
   stands between the transcript and the rule: one line of the queue row's
   words, folded at the server's own clause (`codec::queue::folded`,
   bl-8c94 — `held: <tool> · <class>`, with `why +` unfolding the decision
   above it, the call's input never here), then the choices. **Six rows at 48
   points is 288 points, more than the room above a keyboard on a 360-wide
   phone, so the fold is a grid**: the choices are numbered cells two to a
   row — `1. seen` · `2. pass` / `3. pass · conversation` · `4. pass ·
   workspace` / `5. refuse` · `6. hold` — 144 points for all six, one row
   when nothing is parked (`1. seen` alone). The numbers are kept for the
   desktop's spelling (§7's *byte for byte*) and carry no input meaning here;
   a tap answers. **The scope chooser goes**: reach is a cell, so the verdict
   and its scope are one tap, and the *reset when the parked call changes*
   rule (§13.7) dissolves with the state it guarded. The server still decides
   whether a wide answer is allowed. `go to it` is not among them, as on the
   desktop: the operator is there.

   **As landed (bl-289f).** Which cells, their words, their order, the op
   each fires and the row's words above them are `crate::ask`, pure and
   host-tested off the corpus's own queue rows; `shell/ask.rs` paints the box
   and spends a tap through the two acts §13.7 already had (`answer` with the
   cell's verdict and scope, `seen` with the row's two keys), unchanged on the
   wire. Departures from the text above: **the cells say the desktop's words
   byte for byte** — `3. pass for this conversation`, `4. pass for this
   workspace` (lernie `ui::ask`, `queue::wider`), not `pass · conversation`
   — and a cell wraps its words onto a second line inside its 48 points
   rather than eliding them, because half a 360-point glass cannot hold them
   on one. **The box stands while the focused conversation has a row in the
   queue at all** (`ask::asking`, both keys), not only while a call is
   parked: that is the desktop's `Standing::asking`, and a row with nothing
   parked offers `1. seen` alone. **The queue's read already stands here**:
   the attention lane is held at every depth (§14.1), so nothing new is
   asked. **The box's first line is its name** — `it is asking` in the
   attention accent — **with the `why +` fold at its other end** (only where a
   call is parked); under it the held line `held: <tool> · <class>`, the
   decision when the fold is open, then the queue pane's own words for the
   flag, the firing sentence (`says`, else the signal tokens), the failure and
   the preview, one line each, in the annotation, weak, error and plain inks.
   The fold is viewport state with no reset: the comparison against the
   parked call's id went with the scope it guarded. The probe names the fold
   `ask-why`; the walk's `asked` beat is the transcript seed (its queue row
   holds a call at the focused conversation) with that fold opened.

   **As amended (bl-58ca) — the box folds.** Round 2 measured the box at
   about 38% of a 411x914 glass, six lines of transcript left. **Folded, the
   box is its name line and its cells**: the name line carries the row's ONE
   summary after the name — the parked call and its class, else the
   failure, else the last words, else the flag, else why it fires
   (`ask::summary`) — and the fold at its end (`ask::folds`, standing
   wherever something is behind it, parked or not) opens the decision and
   every other line (`ask::behind`, never the summary twice). The summary
   rides the name line rather than standing under it because a line of its
   own left the transcript at 47% of the glass; on the line, it holds half
   exactly (walk beat `transcript`: the box from 50% to 68%, the dock,
   banner, rule and prompt below). **The cells stand three to a row where a
   third of the box is at least `ask::CELL` (104 points) at `SMALL` type,
   two otherwise** (`ask::across`: three at 411, two at 360). Their words
   WRAP onto a second small line inside the 48 points rather than eliding:
   `pass for this…` would make cells 3 and 4 the same words, and 104 is
   `3. pass for this` at `SMALL` plus the padding, so no cell's words ever
   need a third line. **The walk shows the class** (bl-c9ea): the corpus's
   held reason is the bare class word, a sentence the server's control never
   writes, so the folded line read `held: Bash` alone; the transcript seed
   now gives its held row the server's own shape (`<tool> <input>
   classified <class> (<evidence>)`) and the transcript's last words, and
   the line reads `held: Bash · writes`.

9. **The live dock → one tap line above the rule.** While any conversation
   under the focused workspace is live or in flight (the conversation rows'
   own word — the dock asks nothing of its own): `+ 2 running · <the first's
   name>`, 48 points tall; a tap unfolds one 48-point row apiece (name, state,
   age), a tap on which focuses it; a tap on the head folds it. `Ctrl+T` has
   no phone meaning and is not spelled. Whether it is unfolded is viewport
   state and dies with the process, like a fold.

   **As landed (bl-365c).** Which rows and what they say are `crate::dock`,
   pure and host-tested (`running`, `line`, `row_words`): the focused
   workspace's conversation rows the pass already holds, filtered to the
   server's `live` and `in-flight`, in the switcher's order
   (`roster::ordered`), so the first named is the newest subtree's. A row
   says its name in ink, its state in its tone's ink and its age as the
   switcher spells it (`roster::stamp`). `shell/dock.rs` paints it between
   the rule and the ask box — the rows between the line and the rule, so
   the line keeps its place as it unfolds — and the line is the working
   accent, the one hue that says *running*. The fold is egui temporary
   memory. A tap on a row focuses that conversation, as a switcher row does;
   the dock carries no `act:` tag, because it is a second door onto the
   switcher's focus and no deleted control's op moved onto it. The walk:
   the `running` seed puts a second row the server calls `live`, and
   `docked` is that screen with the line tapped open (probe name `dock`).

10. *Amended by §23 item 14: the knobs on the rule are doors, not chips.* **The controls band under the composer → deleted, and spent three ways.**
    Its stops (`stop`, `stop all`, `nudge`) are verbs (5) under the same
    server gates. Its two selectors and the tuning pair (§13.2, bl-0267,
    bl-dfbb, bl-809d, bl-0691) move, whole and unchanged in rule — tap is the
    act, the read is truth, the dark knob says why, `effort: <level>` —
    into **the model overlay**, opened by the rule's model segment or
    `/model`: provider, model, effort and priority as four 48-point rows
    with their drop lists, each list still placed by `shell::place` (the
    one popup left on that screen). The band's `SMALL` type exception
    (STYLE §4) is deleted with it: at a full row each, body size fits. The
    `act:` tags (`providers`, `models`, `model`, `effort`, `priority`,
    `stop`, `nudge`) move with their controls. Reason: one 48-point band of
    six elided chips was the phone's version of the strip the desktop
    deleted, and the model belongs on the rule — the fact read at a glance —
    with its setting one tap behind it.

    **Superseded by the operator's ruling of 2026-10-12 under item 2**: the
    band is not spent into a model overlay; its selectors and tuning pair
    move onto the rule as dropups, whole and unchanged in rule otherwise
    (tap is the act, the read is truth, a dark effort knob says why), and
    the `act:` tags ride them there.

11. *Amended by §24 item 2: the release row is on the drawer's foot, its check starting on the drawer's first paint.* **What stays the phone's, untouched.** The first-run three-bootstrap
    surface (§9, W1), the two enrollment screens and the scan (§11–§12), the
    foot's screen (W4), the minting seat (§13.18, inside `/config`), the
    pocketed foot's service (§18), the scheduled fetch and its held lane
    (§17), the address list (§21, which replaced the punched wire), the lost-reply fates (§19) and the
    release row's behaviour (§20.4 — it moves to the seat panel, 4 and 7;
    its check now starts on the first seat paint rather than the first
    roster paint, the same once-per-process `OnceLock`).

12. **Colour, touch and glyphs.** The six-state soft-neon palette stands
    (STYLE §3): the brand on `›` and `send`, the attention accent on the
    ask, the waiting count and asking rows, every other accent read off the
    wire's words. The touch floor stands at 48 points for every segment, row
    and cell. **STYLE §1's *no outlines* is amended by the desktop's one
    exception**: a `HAIRLINE` frame marks what FLOATS — an overlay, the verb
    sheet, the ask (in the attention accent) — and the panel at the head of
    a transcript; nothing else is boxed. **The glyph set is the desktop's
    table** (lernie `ui::theme::glyph`), moved into the pure
    `crate::theme::glyph` here so its spellings are host-tested and pinned to
    the desktop's, with the substitutions it already made against the same
    bundled egui faces: `❯`→`›`, `┊`→`¦`, `─`→`—`, `│`→`|`, `●`→`•`,
    `✓`→`✔`, `✗`→`✖`, `▾ ▸`→`− +`, and the stems drawn as strokes. The
    phone cannot run the desktop's `has_glyphs` assertion on the host (egui
    is compiled for android only, Cargo.toml's shell set), so the proof is
    two-sided: the desktop's test proves the table against the same
    `default_fonts` faces, and this crate's test refuses any glyph this tree
    has already measured as tofu (`●`, `└`, `│`, `▼` outside monospace —
    `roster::ATTENTION_MARK`, `rows/thread.rs`, `theme/anatomy.rs`); the
    walk's pictures are the eyes on it.

13. **What is proven, and how it stays proven.** The walk (§15.4) keeps its
    shape and changes its beats with the ball that changes each screen:
    `roster` and `conversations` become `switching` (the switcher, focused
    workspace open); `transcript` and `running` stay (the chat, at rest and
    under the stop gates — `running` now proves the stop VERBS by opening
    the sheet); new beats `slashing` (tap `›`: the sheet), `overlaid`
    (`/records` from the sheet), `modelled` (the model overlay), `asked`
    (the seeded held row — the ask box) and `docked` (the `running` seed
    with the dock unfolded). The probe's control vocabulary (§15.2) gains
    `prompt` (the `›` door), `rule-name`, `rule-model`, `rule-waiting` and
    one rectangle per sheet row the walk taps; the `mark` keeps its name.
    The parity gate (§15.5) must be green at every landing: each `act:` tag
    a deleted control carried must be observed on its new home in the same
    ball. **The reach bound tightens**: every overlay is two taps from the
    chat — `›`, the row.

**Round 2 (bl-c509) — the whole walked once, after all seven landed.**
Each step was judged by its own beats; walked end to end on a 411-point
emulator, these were wrong and are fixed here: **the chat had lost its
left gutter** — the prompt line is laid right-to-left and the field's
width forgot the gap before `›`, so the door hung 8 points past the edge
and the bottom-up block widened to it (every chat line, the rule and the
ask box painted 2 points from the glass); **the rule's dropups opened
downward** over the diagnostics and the field — item 2 says upward, so the
knobs' tappable area now ends at the top of the prompt line; **the verb
sheet shared its room with the ask box and the dock** — four rows over a
six-cell box, with the stop verbs `running` exists to prove scrolled out
of sight — so while the draft is a slash line the dock and the ask step
aside and the sheet has all the room above the rule (item 5's *as tall as
the room between the top inset and the rule*); **the fleet overlay ran off
the glass** — its starters were laid at their own widths, which the
overlay's frame (item 6) narrowed past, so they share the row as chips now;
**the trail overlay's frame ran into the gesture bar** — its acts row was a
bare `horizontal` in a bottom-up layout (bl-9cfd's defect, a new site), so
it is allocated its touch-tall band first, as the ball pane's is;
and **the `headed` beat never showed the panel** — the running seed's
queue row put an ask box over the rule and scrolled the panel away, so the
held row is the transcript seed's alone. **Glyphs** (item 12): a server
sentence can carry what the bundled proportional face lacks — the op
table's `balls` summary says `ball⇄workspace` — so `theme::glyph::SWAPPED`
stands `↔` (in the emoji face the family falls back to, as `✔` is) for `⇄`
where the table is read; the corpus is the server's and is not edited.
**Model prose** (item 4, bl-7355): `crate::markdown` reads a model's
fenced blocks (the code face on the surface, scrolled sideways — the
desktop's bl-beef block), `#` headings (the heading size), code spans (the
code face on the surface) and `*` italics (egui's skew), each without its
marks; a mark that does not close is a literal. `**strong**` loses its
marks and keeps the body's face and ink: the bundled set has no bold face,
a font file cannot enter this tree, and a brighter ink would be a colour
claiming a state. Spans and headings lead the desktop, which reads fences
alone today (lernie bl-f5a7 is the same defect filed there), so §7's *one
reading of one transcript* holds again when that lands.

**The order it lands in, and why each lands on main.** Each step is its own
ball with `--parent bl-92d3` — **not** nested as subtasks delivering into the
epic's worktree, as the desktop's were — because the operator wants the
updates to flow: a ball that closes lands on `main`, release-plz cuts a
version, `release-apk` attaches the signed APK, and the phone's update row
offers it (§20). So every step must leave a whole, usable app behind it:

1. (bl-3f9a) **The overlay frame** — one `Overlay` value, every bar-painting depth
   re-homed into the framed sheet, back and the name line close it. Reached
   by today's entries; nothing else moves.
2. (bl-0d15) **The verb sheet** — `crate::theme::glyph`, the pure verb table and line
   parser, `›` as the door, `send` as a word, the sheet; the aimed bar, the
   records/files band, the knob row and the stop chips deleted.
3. (bl-3edc) **The switcher** — roster and conversation list fused into one overlay,
   the seat panel at its head with the update row, back opens it from the
   chat, the roster's world entries deleted.
4. (bl-79bb) **The rule** — the bar deleted from the chat, the mark and the segments
   and their doors, the banner in the state slot, the controls band moved
   into the model overlay.
5. (bl-289f) **The ask** — §13.7's band re-shaped (8).
6. (bl-18da) **The transcript idiom and the panels** (4).
7. (bl-365c) **The dock** (9).

One to four each need the one before; five to seven need the rule and not each other (the `--needs` edges on the balls say the same).

## 23. The phone keeps step: the tabs and the drawer, the chat as state, every control told, and the settings pane (bl-d489)

Operator ruling 2026-10-15, verbatim: *"Spin out a sub-thread to re-tackle
the design for the mobile app to align better to what we've been doing here,
and rebuild it."* *What we've been doing here* is the desktop seat's three
sections after the Hermes shape §22 already apes — lernie DESIGN §4.44 (the
bar, the tabs, the workspace at the bar's foot), §4.45 (the chat as state:
the sent message on the glass at once, the bubbles, the working that folds in
three stages, every door lit, the held call's offered scopes) and §4.46 (the
wheel, every control told under the pointer, every act on the keyboard, the
settings pane as one knob table). This section reads each part in its order
and states what it becomes under a thumb, with the reason; **where it
contradicts §22 items 4, 7 and 8 and STYLE §5's *block*, *control* and
*shape*, this section wins**, and each carries a line saying so. The two
facts §22 bends around still hold — no chords, no Esc, a platform field the
paint cannot cover — and a third joins them: **a phone's glass is the budget
every band spends from**, so nothing lands here that costs a row without
earning one.

**§4.44 — the bar, the tabs, the foot.**

1. *Superseded by §24 item 2: the swipe opens the drawer, which is the bar under a thumb; the workspace is the drawer head's.* **The bar → the switcher is the list, and a swipe from the left edge
   opens it.** The desktop's bar is a column that opens to the pointer and
   lingers after it; a phone has no pointer to linger after and no width to
   give a column. The list it holds is §22 item 7's switcher, already one
   gesture away (back, the rule's name, `/conversations`), and the one
   thing a bar adds that the switcher lacks is the gesture every phone list
   has: **a drag that begins within `theme::EDGE` (24 points) of the left
   edge and travels right opens the switcher** (`shell::back` reads it
   beside the back gesture; the decision — begun at the edge, moved far
   enough — is `crate::drawer`, pure and host-tested). The linger, the pin,
   the two dragged widths and the collapsed glyph column are **not ported**:
   each is an answer to a pointer. The workspace at the bar's foot is the
   rule's workspace dropup (§22 item 2), which is already the one place a
   workspace is chosen and stays.

2. *Amended by §24 item 3: the strip stands from the first tab, between `≡` and `+`, and says `new conversation on <workspace>` in start mode.* **The tabs → a strip over the transcript, standing only while two or
   more conversations are open** (`crate::tabs`, pure; `shell/tabs.rs`
   paints it). The desktop's reading is kept whole: *open* is a navigation
   the operator performed, so the set is per run, filled by every door that
   focuses a conversation (the switcher, the dock, the ask, a start
   resolving) and by nothing else; a tab is the conversation's name with
   the asking `?` in the attention accent before it while it asks, the
   focused one in `INK` over a brand hairline, the rest in `INK_WEAK`, and
   `×` in `INK_FAINT` after it; a tap focuses, `×` closes and focuses the
   neighbour to its left (or right at the left end), the last close puts
   the focus down to the workspace; a tab the listing no longer knows
   leaves with it — **judged only by a listing that knows the focused
   conversation** (bl-6f02): a listing that lacks the focus was not read
   under it (a moved focus with the server unreachable publishes an empty
   one, §14), and the walk caught the strip emptied by exactly that; a start's tab is its claim's and is renamed in place when
   the listing resolves it. **Two phone readings.** The strip is `TOUCH`
   tall and **scrolls sideways** rather than wrapping — a wrapped strip of
   five names is three rows of a phone — with the focused tab scrolled
   into view the frame it is focused. And **it stands only from the second
   tab**: with one conversation open it is the name the rule already
   carries, 48 points spent on nothing, which the budget above refuses;
   the desktop stands it from the first because a desktop has the row to
   spare. The strip is laid between the transcript and the top inset, so it
   never rides the keyboard.

**§4.45 — the chat as state.**

3. **The out-of-frame time and the dragged widths** (items 1 and 2) are
   the bar's and are not ported with it.

4. **The box beside the transcript** (item 3; amended by bl-6caf). This
   item first said the phone had it first — the prompt line directly under
   the transcript and above the rule — and that nothing moved. **It did
   not**: §22 item 1 laid the prompt line at the floor with the rule, the
   dock and the ask above it, the opposite of the desktop, and the emulator
   captures of 0.0.40 against the desktop's 0.1.107 showed it (bl-9b97).
   The order now is the desktop's (lernie §4.45 item 3), claimed bottom-up
   as bl-192c rules, the transcript being what gives way: **the rule takes
   the bottom edge** (with the diagnostics' small line under it where one
   line will not hold both halves, §22 item 2); **the banner line** stands
   directly over the rule; **the live dock** stands on those while anything
   runs (§22 item 9); **the box** — `›`, the field and `send` — stands on
   them, **directly under the transcript**, so the words typed are beside
   the words they answer. *(The ask stood on the box until bl-d560 retired
   it — §13.7's note.)* While the draft is a slash line the verb sheet takes
   the room over the box and the dock steps aside (§22 item 5). Start mode
   is the same floor with no dock. A knob's list still opens upward from its door, which
   now puts it over the box: it is egui's foreground layer anchored to the
   door, as the desktop lays its dropup, it covers the box only while it
   stands, and the native field steps off the glass meanwhile — as it does
   while a told sentence stands (10), whose box above a knob is over the
   field too. The keyboard still lifts the whole floor: the inset is spent
   once (`app::pass`), and the rule rides it under the box.

5. **A sent message is on the glass the frame it is sent** (item 4): §7's
   outbox echo is this row and has been since bl-66fb — the deposit clears
   the field and the same frame paints the words at the transcript's end
   behind `›` in the brand, **in `INK_WEAK` until the receipt lands and in
   `INK` after** (`outbox::Fate`), standing until a transcript read carries
   the words, a refusal putting them back in the field, a lost reply leaving
   the row in the pending ink beside the in-doubt notice. One reading is
   corrected to the desktop's: the echo stands **inside the operator's
   bubble** (7), as the row it will become, and not on a rule of its own.

6. **The working folds in three stages** (item 5; `crate::rows`,
   `rows/trail.rs`, `shell/chat/trail.rs`; amends §22 item 4's *open until
   shut* head). The ruling is the desktop's, verbatim there and read the
   same here: **a step in flight stands whole**, and the working is open
   while any step is; **a finished step is compact** — a call whose result
   landed is its call line with `✔`/`✖` beside it and ONE line of its
   output under it in weak ink, elided at the width it has; a finished
   thinking or intermediate prose is **`<who> · <first line>` in one line**,
   elided at the width it has, in `INK_WEAK` — no label line over a text
   line (bl-75c6, lernie `chat::working::compact`; `rows::compact`) — and
   each compact step is a `TOUCH`-tall door, pressed-lit, that opens it
   whole in place: the who line over the payload. **The `+`/`−` stays at
   the line's end**: the desktop's hover says a line is a door and a phone
   has none, so the glyph is the phone's affordance. **A prose step folds
   whenever it has words**, not only when its payload runs past one line:
   its one line is elided at a phone's width, so a short thought would
   otherwise be cut with no way to read the rest. An intermediate response
   under an open working answers the `steps` knob, as every other finished
   step does, not `full`;
   **a settled turn's working is one line**, what it hides counted by kind
   (below), between the operator's turn and the final answer, a tap opening
   it to the compact steps. §22 item 4's `tool calls (N)` head, its census
   and the `#trail` head over a run that did not roll up are the heads this
   replaces; the `response` elbow stands only while the working is open.
   The stages decide where nobody tapped; a tap is remembered as the
   viewport state it already is (the fold set), keyed under the
   conversation. **`/full` and `/steps` become knobs** (11): a policy an
   operator sets once is a setting, not a verb typed per session, and the
   rows leave the sheet.

   **The one line says what it hides, by kind** (bl-0db5, following lernie
   bl-db54; amends this item's first `+ worked · N calls · M notes`). The
   desktop's defect, operator 2026-10-20: *"the tool collapse goes too far
   and there's no way to reopen it. Everything between the user prompt and
   the LLM response should break down into a status line showing what is
   hidden: '16 tool calls, 13 thoughts, 4 intermediate responses'"*; and
   the ruling that brings the phone along, operator 2026-10-20: *"The user
   interface in general in lernie has gotten much better. Adapt the mobile
   app to it, and implement the new version."* The old line lumped the
   thoughts and the prose between as notes and read as a label. Now it
   counts four kinds in a fixed order — `tool calls` (a call, its answered
   form, a result whose call is not on this read), `thoughts` (reasoning),
   `intermediate responses` (the model's own prose inside the working),
   `notes` (anything else said there, such as an unread entry) — a kind it
   holds none of left out, singular for one, parted by ` · `
   (`rows::trail::head_word`, the one spelling both heads use). At rest:
   `+ 16 tool calls · 13 thoughts · 4 intermediate responses`; open, the
   same behind `−`. **`worked` / `working` go**: the counts are the
   sentence, and the stage shows only in whether the line stands open.
   **A working with nothing countable does not exist**: every step is one
   of the four kinds and a working is at least one step (a rollup needs an
   inference call, a head of its own needs a run), so the line is never
   bare and no fallback word is kept for it. The line stays the full-width
   `TOUCH`-tall door, pressed-lit (8), and its long press (10) says it is
   the way back to the hidden steps: shut, *opens what the turn did — every
   step it hid: the calls, their results, the thoughts and the prose
   between*; open, *folds the working back to its one line* — the
   desktop's two sentences. Nothing else here moves: the three stages, the
   fold set keyed under the conversation, and the `fold` knob.

   **An unanswered working never folds, and a running turn always says
   what it is doing** (bl-4faf, mirroring lernie bl-8b6a §4.45 item 5 and
   bl-81d0). Operator ruling 2026-12-04, verbatim: *"I'm not seeing the
   thinking or really any accessible "what is happening" while the model is
   doing. I just got "3 tool calls". There should be thinking, there should
   be invocations. I never got a final response back from the model at
   all."* So:
   - **The counted line folds only a turn whose final prose stands.** A
     working with no final model prose after it in its turn — the turn
     died, was stopped, or the operator spoke again first — stands open
     with its compact steps, as it did while running. This seat already
     read it so (`rows::turns` rolls a turn up only where its last row is
     the model talking; any other run gets the `#trail` head, open until
     shut), and it is read off the turn's shape with nothing stored. **The
     `response` elbow after an open working stands only before the model's
     own prose**: a wound or a note after an unanswered working is not its
     answer (`rows::trail::between`).
   - **While the server says the focused conversation runs and no row of
     its last turn is in flight** — no call unanswered, no thought or prose
     streaming — **one live line stands at the transcript's foot**
     (`rows::doing`), under the echo where one stands, saying the fact the
     shape gives: `«live» the model is thinking — no words of it have
     arrived` where the row's `flight` is `inference` and the lane's last
     delta (`Snapshot::delta`, the frame's `delta` word) was `thinking`;
     `«live» the model is responding — nothing said yet` where it is
     `inference` with nothing else to go on; and `«live» waiting on the
     model` for any other flight — a result the model has yet to answer, or
     the wait after a sent message once a driver has taken it. **Where the
     desktop reads the transcript's shape and, for the sent-message wait,
     the roster's word that a driver runs it (lernie bl-81d0), this seat
     reads the row's `flight` alone**: it is the one liveness fact every
     live surface here already spends (`crate::live`, REMOTE §9.4 — the
     server states, the seat never derives), and it covers both cases with
     one reading. A stopped or idle conversation has no flight and shows no
     line. The last turn is the rows after the last message delivered to
     the conversation, so a call an older turn never answered does not hush
     it. No thinking text is invented: the line says the fact and nothing
     under it.

   **An opened call shows its whole input** (bl-4faf, mirroring lernie
   bl-8b6a §4.48 item 2 and bl-81d0). Operator ruling 2026-12-04, verbatim:
   *"Bash tool call interface is good except that when expanded I don't get
   to see the whole command. I'd like to be shown the full "what ran"."* The
   call line's head (`rows::call::head`) elides the input at 60 characters
   and is kept as it is. Opened, and in flight, the step carries the
   complete input above its output in the code face, nothing elided,
   wrapped at the width it has (`Row::input`, `rows::call::whole`): for an
   object input holding a string, its first string value as written in
   `INK` — real newlines, not JSON escapes — then **every other key beneath
   it**, one `key: value` line each in `INK_WEAK`, the value as compact
   JSON; otherwise the input pretty-printed; input that is not JSON, as
   itself. An input with one key looks as it did — its value alone. *First*
   is serde_json's map order, alphabetical; the head keeps reading the
   object's first value. A call's input is said once: a running call's
   payload is no longer the raw input under its head. On the live lane the
   input is what the window carries, which the server has already bounded
   and flattened to one line (REMOTE §5.5); the committed block carries it
   whole and replaces it.

7. **Four bubbles, by role** (item 7; `crate::theme::bubble`,
   `shell/chat.rs`; amends STYLE §5 *a block … never bubbled*). Under each
   block stands a filled block at `RADIUS` with the gutter glyph kept
   inside it: the operator's turn on the brand's tint, a trail on the
   ground inside a hairline, intermediate prose on `SURFACE`, the turn's
   final prose on `RAISED` — the desktop's four fills, derived from the
   palette with no new literal, faint. Which bubble a row gets is decided
   in the projection (`rows::lines` knows the turn's shape), never by the
   painter counting. The `bubbles` knob (11) turns them off.

8. **Every door lights** (item 6): under a thumb, lit is *pressed* —
   `anatomy::row`, `chat::tap::line`, the chips and every egui button
   already paint `RAISED` while the pointer is down on them
   (`is_pointer_button_down_on`). The audit here is of the seats that do
   not: the rule's segments, the tabs, the fold doors and the told sentence
   (10) go through the same painters, and a control painted elsewhere fails
   the rule in 10.

9. *Retired by bl-d560 with the ask itself (§13.7's note); kept as the
   record.* **The held call offers only the scopes the server permits** (lernie
   bl-da16; yog REMOTE §9.26, corpus edition 23; amends §22 item 8's six
   cells). The server states on each held row which scopes a pass may take
   (`held.scopes`: `call` alone for a secret or destructive call, all three
   otherwise); the ask's cells are `seen`, a pass per listed scope, `refuse`
   and `hold` — four cells on a secret call, six on an ordinary one — so a
   tap is never an answer the server will refuse in band. A row that states
   no scopes (an older server) offers all three, the desktop's rule. The
   corpus moves to edition 23 to carry the field, which is the vendoring
   this seat has deferred since 19.

**§4.46 — told, keyed, tuned.**

10. **Every control tells, on a long press** (item 2; `shell/theme`'s
    painters; `rules/no-bare-control.yml`; the walk's `told` beat). The
    desktop's hover has no phone; its long press does, and it is the gesture
    a phone already uses for *what is this*. **Every painter takes the
    control's help sentence beside its word** — a row, a chip, a segment, a
    cell, a tab, a fold door, `›`, `send` — so a control without one does
    not compile; a long press (`Response::long_touched`) on the control
    opens the sentence in the overlay's box directly above it, in `INK` at
    `BODY`, standing until the next tap anywhere (the pointer cannot leave
    a phone). The sentence defines what the control does in the operator's
    terms. **Where a long press already means something** — a conversation
    row's menu (§13.5), a block's copy (§13.2) — the sentence is the first
    line of that menu, in `INK_WEAK`, and copy stays copy: a block is prose,
    not a control. **A step of a working is a control** (its fold), so its
    long press tells and no longer copies its payload; the payload stands
    unfolded as copyable prose, where §22 item 4's *block-unit copy*
    survives. **The three holds** are the desktop's where the phone can
    hold them: the compiler; the rule, confining `egui::Button`, `Checkbox`,
    `selectable_label`, `Slider` and `link` to `src/shell/theme/`; and the
    walk, whose `told` beat long-presses the rule's model segment and reads
    the sentence off the probe (`shell::app::probe` prints `told: <words>`),
    because the host compiles none of the paint and the emulator is the one
    eye on it. The `help` knob (11) turns the long press off.

11. **The settings pane, and the knobs are one table** (item 4;
    `src/settings.rs`, `shell/settings.rs`; `/settings`, a row of the verb
    sheet, an overlay named `settings`). Everything on it is a fact about
    this device — REMOTE §7's per-seat state — and it is **not the mark's
    configuration surface** (W5, §13.2), which is the server's enrollment
    and the foot's: the mark stays, the pane is new. Each knob is a row of
    `settings::KNOBS` — key, label, help sentence, kind (a toggle, or a
    number with unit, floor, ceiling and step), default — and the pane, the
    file and the defaults test read the table. The knobs:

    | key | what it tunes | default |
    |---|---|---|
    | `scale` | the glass's scale, text and air alike (egui's zoom factor) | 1 |
    | `help` | whether a long press tells (10) | on |
    | `bubbles` | the fills under blocks by role (7) | on |
    | `fold` | whether a working folds itself once the answer stands (6) | on |
    | `full` | whether delivered prose and the live tail stand open (was `/full`) | on |
    | `steps` | whether thinking, calls, results and rollups stand open (was `/steps`) | off |
    | `dock` | whether the dock stands unfolded when a conversation is focused (§22 item 9) | off |

    A number is a slider, a toggle a check, each `TOUCH` tall over its
    sentence in `INK_WEAK`; `defaults` at the foot puts every knob back. The
    file is `settings.json` beside the cache in the app's private storage,
    holding only knobs set off their default — a device that touched nothing
    writes nothing and a default moved in a later build reaches it — and it
    is the operator's, never the server's: the cache's fail-closed rule does
    not apply, an unreadable file is the defaults. The wheel, the delay, the
    linger, the ease, the two widths, the pin and the delete confirmation
    have no phone fact to tune and are **not ported**.

12. **The wheel and the keyboard** (items 1 and 3) are **not ported**: a
    phone scrolls by the platform's fling, and the slash words are its
    keyboard — every pane, verb and door is `/word` (§22 item 5), which is
    the half of *operable without a mouse* a touch screen keeps.

13. **The lifecycle rule** (item 5) holds as on the desktop: a control is
    its word and its sentence declared together and read by one painter;
    one added without a sentence does not compile, one painted outside the
    painters fails the rule, and the walk's `told` beat is the eye that the
    sentence opens.

14. *Amended by §24 item 4: the mark and the workspace knob leave the rule for the drawer, and `rule-workspace` goes with them.* **The rule is one line of runs, not a band of chips** (bl-6caf; lernie
    §4.42 item 11, §4.44 items 3 and 5). The ruling, operator 2026-10-20,
    verbatim: *"phone still looks mostly like the old one"* — under the same
    day's *"The user interface in general in lernie has gotten much better.
    Adapt the mobile app to it, and implement the new version."* (6). The
    rule was a band of filled chip buttons with a painted caret on each and a
    large mark at its left; the desktop's is a line of text. It reads now:

    `<mark> — <workspace> ⏶ | <provider> ⏶ | <model> ⏶ | <effort> ⏶ | <priority> | <state · age> | <tokens> | <spend> | <context> — <name>`

    - **What went**: the filled chip on the rule (`anatomy::chip` stays for
      the screens that are bands of acts), its button padding, the caret
      painted over its words, `dark_chip`, and `CARET_ROOM`.
    - **The mark** stands at the left end, its picture drawn at the line's
      height (the rule's `SMALL` type) inside its touch-square seat: still
      the configuration door, still the walk's `mark` rectangle.
    - **Each knob is a door** (`shell/theme/door.rs`): its words in `INK`
      and `⏶` in `INK_WEAK` after them **inside the same seat** — one tap
      target, the mark the affordance and never the name — `TOUCH` tall,
      `XS` of air either side, **bare ground at rest and `RAISED` while
      pressed** (8, the phone's lit). The reload marks ride in the mark's
      place, as the desktop's `↻`/`✔` do: `…` in the annotation accent while
      the list is asked for, `✔` in the attention accent once it lands.
      Priority is a flip and opens no list, so its door wears no mark; a dark
      knob (a model with no provider, effort the provider will not take) is
      its words in `INK_FAINT` with no mark, and its tap still says why. The
      name is a door the same way, unmarked.
    - **A tuning knob's words are its name and its value with no colon** —
      `effort high`, `priority on` — as the desktop's are (lernie
      `ui::status`). The walk of bl-6f02 found the phone still saying
      `effort: high` beside the realigned rule; the colon joined a label to a
      value in the chip era and is punctuation the desktop dropped
      (`codec::pick::face`).
    - **The separators** `|` and the leads `—` are `INK_FAINT`, `XS` off
      either side.
    - **`⏶` is the desktop's own glyph** (`theme::glyph::DROP`, in the table
      the glyph tests judge): the bundled icon face, the proportional
      family's last fallback, carries U+23F6, where the body face has no
      `▾`, `▴` or `▼`.
    - **The drop rule is the desktop's** (`status::fit`, pure and
      host-tested): the diagnostics leave from the right — context, spend,
      tokens, state — then priority, then effort; workspace, provider and
      model never drop, and **the name never drops** (bl-79bb's list put it
      first). The width is paid in two passes: every other run stands at its
      words, and the three selectors are water-filled into what is left — a
      short one keeps its words, the long ones share one cut, never below
      `status::SHARE`. That is **56 points**, read off the faces' advance
      widths at `SMALL`: the door's air (8), ` ⏶` (13.5) and `clau…` (33.5);
      the chip's padding and caret room made it 70. bl-96fc's budget stands:
      where one line will not hold both halves the diagnostics and the name
      stand on their own small line under the rule, in the same shape —
      `<state · age> | … — <name>` — which is a budget decision, not the old
      look. On the walk's 411 points the rule holds the mark, workspace,
      provider, model and effort, and priority is the first to leave
      (`/priority` reaches it).
    - **The probe's names stand** (`mark`, `rule-workspace`,
      `rule-provider`, `rule-model`, `rule-effort`, `rule-priority`,
      `rule-name`), each the door's seat, so the walk taps what it tapped.

15. **The speaker lines as the desktop spells them** (bl-75c6, under
    bl-9b97; lernie `ui::chat::rows::block`, `rows::role::OPERATOR`; amends
    §22 item 4 and §7's live tail). Operator ruling 2026-10-20, after the
    phone release that followed item 6's amendment, verbatim: *"phone still
    looks mostly like the old one"* — under the earlier ruling of the same
    day that item 6 quotes, *"The user interface in general in lernie has
    gotten much better. Adapt the mobile app to it, and implement the new
    version."* The phone headed a turn `user:` and `<conversation name>:`
    and put `thinking:` over its text; the desktop says neither. Now, read
    off the committed bytes (`crate::rows`):

    | row | its who line |
    |---|---|
    | the operator's turn | its sender as the server spells it — `user`, or `op`, which is the operator too |
    | a model's prose | the model id (`EntryKind::Model.model_id`) |
    | its reasoning | `<model id> (thinking)` |
    | a turn with no blocks | the model id, over `(no content blocks)` |
    | the live tail | the same two, the model id being the model that last answered on this read; `«live»` (the desktop's word for the growing turn) only before any turn has |
    | a delivered message | the sender's name where it wears one, else its id; `<name> ended: <epitaph>` on a deposit |

    **No colon anywhere**: the who line stands on its own line over the
    body, so the colon was punctuation joining two things that are no
    longer on one line. **The model id, not the conversation's name**: the
    desktop reads a model turn as said by the model that ran it, and the
    two seats read one record alike; the conversation's name is already on
    the glass (the rule's `— name`, the tab, the panel), so repeating it on
    every turn told nothing, while the id says the one fact a turn can
    differ in — one turn can run on another model than the conversation's
    current assignment. The model-id hover the projection carried goes with
    it, and `rows::rows` takes no name from outside. The who line paints in
    the speaker's ink (`theme::speaker`), the body beneath in `INK` and the
    pending echo in `INK_WEAK`; the gutter glyph is unchanged.

**What this does not solve, and the principle that answers it.** A strip of
tabs on a 360-point glass holds three names; the switcher is still the list,
and the strip is the two or three the operator is between. A long press that
tells is a long press that no longer menus on a control, so a control that
had a menu keeps it with the sentence as its head — nothing lost, one line
gained. The knob table is the desktop's shape with the phone's rows; a knob
the phone has no fact for is absent, not off.

**The order it lands in, and why each lands on main.** As §22's did: each
ball carries `--parent bl-d489`, lands on `main`, is released, and the
phone's update row offers it. Each step leaves a whole app behind it:

1. **The held call's scopes** (9) — the corpus to edition 23, `Held::scopes`,
   the cells by it.
2. **The working in three stages, and the echo in the bubble** (5, 6).
3. **The bubbles** (7).
4. **The tabs and the drawer** (1, 2).
5. **The settings pane** (11; `/full` and `/steps` leave the sheet).
6. **Every control tells** (8, 10, 13).
7. **The walk, whole, and the phone** — every beat re-captured on the
   emulator, new beats `tabbed`, `told` and `tuned`, and the signed APK
   installed on the operator's phone over adb.

## 24. The chat first, the drawer for everything between chats, and the sign-in that finishes on the phone (bl-8e08)

Operator ruling 2026-10-24, verbatim: *"Rebuild the lernie mobile app to
more closely match the environment that we've rebuilt on the server. My goal
is that at the end of this, I have a good portable interface to the same
chats and the same tools that I have on the server. Default view is mostly
around the chat itself. Same collapsing chat panes; new stuff comes in,
collapses, etc, until you get just one line between user message and main
response. The default pane that you're interacting with gets all the 'chat'
controls, while everything between chats, workspaces, etc, those all go on a
pull out left side menu. Auth workflows should work, and should authenticate
the server, not just the client. Usability is key. Don't be afraid to ape
designs from other LLM apps."*

**Five readings, each checked against what stands.** *The environment
rebuilt on the server* is the desktop seat's window — lernie DESIGN §4.42
through §4.47, which §22 and §23 already ape part by part. *The collapsing
chat panes* are §23 item 6's working in three stages, landed and released;
this section changes nothing in them and the walk's last ball reads them by
eye against the desktop's. *The chat controls* are the rule's knobs, the box,
the `›` sheet, the ask and the dock — everything about the focused
conversation. *Everything between chats, workspaces, etc.* is what §22 item
7's switcher holds plus every world surface the sheet opens — the workspace
choice, the conversation list, the queue, the board, the fleet, the clients,
the config, the sign-in, the help, the settings, and the seat's own panel.
*A pull-out left side menu* is a **drawer**: the one surface every phone LLM
app opens from its top-left corner and from the left edge, over the chat,
holding the list and the places. **Where this section contradicts §22 items
1, 2, 7 and 11, §23 items 1, 2 and 14 and STYLE §5's *shape*, *status
rule*, *switcher* and *tab strip*, this section wins**, and each carries a
line at its head saying so. The two facts §22 bends around and the third
§23 adds still hold.

**One principle, the desktop's own (lernie §4.44): a workspace is not a
choice made in the chat.** Changing it is a whole new list of conversations,
providers and roles — the ruling's *entirely different yog backend*. The
desktop took the workspace off the rule and put it at the bar's foot; the
phone kept it on the rule because it had no bar. Now it has a drawer, and
the workspace leaves the rule for the drawer's head. Everything else below
is that one move's consequences plus the ruling's two additions, the first
screen and the sign-in.

1. **The chat is the first screen, and the drawer stands open over it while
   nothing is focused** (`crate::overlay::standing`, `shell/screens.rs`).
   A provisioned seat opens on the chat: the focused conversation's
   transcript, or the start line on the focused workspace. With no workspace
   focused there is no chat to paint under the drawer, so the drawer stands
   open and does not close — the general path with empty inputs, not a
   roster screen of its own: `Overlay::Switcher` and `Depth::Roster`'s
   special standing go, and `Close::Exit` with them. The cache's focus
   (§14) is what makes a relaunch land where the operator was, which it
   already does.

   **As landed (bl-d3fe).** `Depth` is two deep — `Workspace` (no
   conversation focused: a workspace, or nothing) and `Conversation` — and
   `overlay::standing` holds one rule for the hits: they stand over the chat
   at either depth while an answer does, since the find field is the
   drawer's and a search is asked from anywhere, so `/find` drops no focus
   any more. The drawer's standing is `drawer::stands(open, focused)`,
   read once per pass before the chat paints and false under any overlay:
   an overlay opened from the drawer floats over the chat it closed onto,
   and with nothing focused the drawer stands again when the overlay
   closes. Under it, with nothing focused, the chat paints its top line
   alone — `≡` and the empty strip, no `+`, no rule.

2. **The drawer** (`crate::drawer`, pure and host-tested — what it holds, in
   what order, what a tap yields, and the gesture that opens it;
   `shell/drawer.rs` paints it). It is a panel sliding in from the left
   edge over the chat, **`drawer::WIDTH` wide — five sixths of the glass,
   never more than `drawer::CAP` (360 points)** — with a scrim over what is
   left of the chat at `drawer::SCRIM` alpha, which takes no tap but the
   one that closes the drawer. It is laid on egui's foreground layer, so
   nothing under it is pressed through it, and the native field steps off
   the glass while it stands (as under any overlay, §22 item 6). Its edge
   eases in and out over `drawer::EASE` (0.12 s, the desktop's number for
   the bar's edge, §4.44 item 1) on the input clock, because a panel that
   snaps is the one the ruling called jarring on the desktop.

   **Four ways in, one way out, and back obeys the platform.** It opens
   from the chat's `≡` (3), from the left-edge drag §23 item 1 already
   reads (`drawer::opens`, unchanged), from `/conversations` (the verb
   keeps its word and its `act:conversations` tag; the sheet is the
   keyboard, §23 item 12), and from the rule's name (§22 item 10's door,
   kept). It closes on a tap on the scrim, on a drag from inside it that
   travels left past `drawer::REACH`, on the platform's back, and on every
   navigation it performs. **The back rule changes**: back closes an open
   drawer, sheet or overlay; back on the chat with nothing standing leaves
   the app — the platform's own meaning, and what every drawer app does.
   §22 item 7's *the list is the parent of a chat* was true of a list that
   was a screen; a drawer is a side of the chat, not a parent of it, and
   a back that opened it would be a back the operator cannot use to leave.

   **What it holds, top to bottom, one scroll.**

   - **The head**: the focused workspace's name with `⏶` as one door (the
     rule's workspace knob moved whole — `Slot::Workspace`'s pick, its
     reload marks, its `+ new workspace` last row; `act:workspaces`),
     opening its list **downward** inside the drawer, since the head is
     at the top; and `+` at the head's right end, the start's own door
     (`composer::start`, `act:prepare act:prompt`), standing while a
     workspace is focused. With nothing focused the head says `workspace ⏶`
     and the list is open under it — the one thing there is to do.
   - **Find**: the §13.6 search field, one `TOUCH`-tall line under the
     head, its hint `find`; a send opens the hits overlay over the chat and
     closes the drawer. The field is the platform `EditText` the search
     screen already places (`NEEDLE`), placed here instead; the search
     overlay keeps its body and loses its field.
   - **The conversations**: §13.20's tree for the focused workspace, rows
     as the desktop bar's open row reads them (lernie §4.44 item 1): the
     state glyph in its ink, the name in `INK` — the focused one in the
     brand — the asking `?` in the attention accent before it, the preview
     beneath in `INK_WEAK` on one line, the age at the right end. A tap
     focuses and closes the drawer (`act:transcript`); a long press opens
     §13.5's row menu with the told sentence as its head. The `convs`
     words, marks and ages are the switcher's, moved, not a second
     spelling. The empty list says why, as the switcher's did.
   - **The places**: under a hairline, every surface that is not about the
     focused conversation, as a grid of chips three to a row (`anatomy::chip`,
     STYLE §5's *band of chips*), each `TOUCH` tall at `SMALL`, in the
     sheet's own words and wearing the sheet's own tags: `attention` (the
     waiting count after it in the attention accent while it is non-zero),
     `trail`, `balls`, `science`, `fleet`, `work`, `clients`, `config`,
     `login`, `help`. A chip floats its overlay over the chat and closes
     the drawer. A surface that needs a workspace is dark with nothing
     focused and its tap says so. **The sheet keeps every row** — nothing is
     renamed or removed by giving it a second door — because the sheet is
     the half of *operable without a mouse* a touch screen keeps.
   - **The foot**, fixed under the scroll: `settings` as a row (its overlay),
     and the seat panel's lines in `INK_WEAK` — the identity, the `tools:`
     line, the update offer in the brand (§20.4; its once-per-process check
     starts on the drawer's first paint) — with **the mark** at the row's
     left, its picture at the line's height in a `TOUCH`-square seat, still
     the configuration door and still the walk's `mark` rectangle. The
     seat panel moves here whole from the switcher's head; nothing about
     what it says changes.

   **As landed (bl-d3fe).** Three readings of this item differ from its
   letter, each for a fact under it. **The width is `drawer::width(glass)`**
   — `SHARE` (five sixths) of the glass clamped to `CAP` — a function and
   not a constant, because the glass's width is the frame's. **`+ new
   workspace` has no row**: no act this seat sends makes a workspace (the
   desktop's row is bl-673e's and names an op the phone's codec does not
   spell), and a row that fires nothing is the defect the sheet's rule
   refuses; the row arrives with the act. **The chips say `diff`, not
   `work`**: the list above wrote the op's name where the item's own rule
   is *the sheet's own words*, and the sheet's word for `work-diff` is
   `diff` (§22 item 5) — the places are `verbs::places`, the sheet's rows
   verbatim, so one spelling cannot drift from the other. Two more
   readings decided here. The head's list is rows laid DOWNWARD inside the
   drawer's own scroll, not a popup — `theme::row` apiece, `act:conversations`
   on each because a tap lists that workspace's conversations, the head's
   door carrying `act:workspaces` and the reload marks the rule's knob
   wore (`…`/`✔` against `Snapshot::passed`); a pick folds the list and
   holds the drawer open, since what it opens is the new list under the
   head. The find field is the IME mirror's `NEEDLE` (an egui `TextEdit`
   riding `shell::bridge`, not a platform view — the item's *platform
   `EditText`* was the composer's, which the search screen never had), and
   its send is `find` in the brand at the field's right end while it holds
   text, the prompt line's own shape; a hit then closes the hits
   (`Close::Unsearch`) as it focuses, because an overlay that stands over
   every depth would otherwise stand over the tap that answered it. A row
   says the failure clause beneath where the server reddened it, else the
   preview — the switcher's third line kept, folded to one. The mark on the
   foot shuts the drawer when it opens the configuration surface: a
   navigation like every other. The probe's names: `scrim`,
   `drawer-workspace`, `workspace-row` (the first row of the head's list),
   `drawer-new`, `find`, `row` (the first conversation, kept for
   `long_press_row`), each chip by its word, `drawer-settings`, `mark`,
   `update`; `rule-workspace` and the switcher's `new` are gone, and the
   screen is `conversations` whenever the drawer stands.

3. **The chat's top line** (`shell/transcript.rs`, `shell/tabs.rs`; amends
   §23 item 2). One `TOUCH`-tall line under the top inset: `≡` at the left
   end in `INK` in a `TOUCH`-square seat (`theme::glyph::MENU`, a glyph
   the glyph test must hold the body or icon face to; `act:conversations`,
   its told sentence *opens the drawer: the conversations, the workspace
   and every other place*), then the tab strip filling the remainder, and
   `+` at the right end in a seat of its own, the start's door
   (`act:prepare act:prompt`). **The strip stands from the first tab**:
   §23 item 2 stood it from the second because a line spent on one name
   was a line the budget refused, and now the line is spent on `≡` whatever
   stands in it, so the focused conversation's name is where every chat
   app puts it — the title, over the transcript. In start mode the strip's
   place says `new conversation on <workspace>` in `INK_WEAK`. The panel
   at the head of the transcript (`chat::panel`) stays: it carries the
   facts the title cannot.

   **As landed (bl-d3fe).** **`MENU` is `☰` (U+2630), not `≡`**: read off
   the bundled faces' own `cmap`, U+2261 is in the monospace face alone and
   the proportional family — body, emoji, icon — paints it as tofu, where
   U+2630 is the icon face's; `≡` joins `glyph::TOFU` so the table cannot
   take it back. The row's state glyphs the drawer needs — `▶`, `✔`, `■`,
   `?` — join the table beside it (lernie `convs::glyph`'s). `tabs::FROM`
   is 1. The probe names the two doors `menu` and `new`; the start screen
   loses its *back for the others* sentence, since back no longer opens
   anything there. The row's `+` is the fold glyph's spelling (`glyph::SHUT`),
   one `+` on the glass.

4. **The rule without the workspace and without the mark** (`crate::status`,
   `shell/status.rs`; amends §22 item 2 and §23 item 14; *amended by §25:
   a machine selector stands before the provider*). It reads
   `<provider> ⏶ | <model> ⏶ | <effort> ⏶ | <priority> | <state · age> |
   <tokens> | <spend> | <context> — <name>` — the desktop's line (lernie
   §4.44 item 3) byte for byte in its segments. `Slot::Workspace` leaves
   `status::selectors` and the rule's `KEPT` set; its pick, rows and reload
   are the drawer head's. The mark's seat at the left end goes with the
   mark. The drop rule loses its first word: provider and model never drop
   and share one cut; priority, then effort, drop before them; the name
   never drops and opens the drawer. The probe's `rule-workspace` goes and
   the walk reaches the workspace list at `drawer-workspace`. `/workspace`
   (the knob's verb, `Does::Knob(Slot::Workspace)`) opens the drawer with
   its list open.

   **As landed (bl-d3fe).** `Slot::Workspace` stays in the enum as the
   slot the verb names and nothing else: `Chip::Workspace`, the rule's
   `workspaces` dropup and `rule-workspace` are gone, `KEPT` is provider and
   model. `/workspace` is a row of the sheet now, beside `/conversations`,
   whose tag is `act:conversations` and whose doing is `Does::Drawer`; the
   rule's name carries `act:conversations` too, since both open the drawer.
   The lead `—` before the first knob went with the mark, so the rule has
   the whole line: on the walk's 411 points it holds provider, model,
   effort AND priority (§23 item 14's *priority is the first to leave* is
   this item's), which `status::lines::tests` holds. `status/said.rs` is
   the diagnostics' words, split from the fit at the cap.

5. **The sign-in finishes on the phone** (`shell/screens/world/signin.rs`;
   `crate::signin`, pure and host-tested — what a tail line carries and
   which door it is; amends §13.19's painting). Two facts first, because
   the ruling asks for them and both already hold. **The server is
   authenticated, not only the client**: the channel is mTLS both ways
   (REMOTE §4, `crate::tls`) — this seat verifies the server's leaf against
   the operator CA the enroll envelope carried (`ca`, §11) and presents its
   own, and a server that cannot chain to that CA gets a TLS refusal, never
   a frame. **And a sign-in signs the server in, not the phone**: `bz
   --login` runs on the server inside the workspace's directory and the
   credential lands there (REMOTE §8.3, §13.19), which is why a provider
   signed in from this phone is signed in for every seat and every agent of
   that workspace. What did not hold is that the flow could be *finished*
   from here: the tail painted the authorize URL and the device code as
   weak prose, which a phone can neither follow nor select (§13.2: no
   selection on the glass). So:

   - **A line carrying a URL is a door.** `signin::doors` reads each tail
     line for `https://` tokens; a line that holds one paints its words
     with the URL in the brand, `TOUCH` tall, and a tap opens it in the
     phone's browser through the one typed door the device already has
     (`dev.yog.Open.typed("url", …)`, DESIGN §16.1 — the bridge the `open`
     tool spends, called from the foreground, where it is never refused).
     A long press copies the URL (`shell::clip`), the one gesture §13.2
     gives prose. The operator finishes the flow in the phone's browser;
     bz polls the token endpoint from the server; the row's fact turns on
     the next cadence of the standing `catalog` read.
   - **A device code is a copy door.** A token of the device-code shape
     (`signin::CODE`: two runs of four letters or digits joined by `-`, the
     shape every device flow prints) paints as `copy <code>` in the brand
     at the line's end; a tap copies it, and the platform's own clip
     preview says so.
   - **Starting a run watches its tail.** `sign in` fires `login` and, in
     the same act, `watch_login` on that row (`act:login act:login-tail`,
     lernie §4.24's *one control fires two ops*): the URL appears under the
     row without a second tap, which was the tap the ruling's *should work*
     was failing on. A row's fact line says `signs in the server, for every
     seat of <workspace>` in `INK_WEAK` beneath it while its tail is open,
     so the operator reads what a credential landing here means before
     they land one. *(A row on another machine names that machine instead
     — §13.19, bl-3085.)*
   - **The sign-in is one tap from the drawer** (`login` among the places,
     item 2); it was reachable only by typing `/login`.
   - **A row with no device flow is finished here too** (bl-ee2d; §13.19
     holds it whole): its run stops waiting for a code, and under its tail
     stand `open the sign-in page` and a paste field whose `send` hands the
     code back. *(This bullet used to say such a row could not complete from
     a phone. It can.)*

   **As landed (bl-a2ee).** The reading is `crate::signin`, pure and
   host-tested against a fixture of the lines a run prints: `signin::doors`
   reads a line into runs of prose and `https://` addresses, peeling the
   punctuation that leans on a token so `visit https://…/device.` opens the
   address and keeps the full stop; an `http://` address stays prose, for
   the reason `crate::update` refuses a release offered over plaintext.
   `signin::CODE` is a template (`AAAA-0000`) that is also the matcher —
   **capitals** or digits, not letters, because `open-this` in prose is not
   a code and no device flow prints one in lowercase; the code stays in the
   sentence where it was said and earns its `copy <code>` door at the line's
   end, and a line's first code is the door. The painter lays a line with a
   door in it as a wrapped run of its parts, each address its own `TOUCH`-
   tall door in the brand (tap opens through `tools::paper::to_browser`, the
   `open` tool's own `dev.yog.Open` with the `url` kind; long press copies,
   `shell::clip::copies`), and the walk reaches the first row at
   `signin-row`, its button at `signin-start`, the first address door at
   `signin-url` and the first code door at `signin-code`. **Starting a run
   watches its tail in the WORKER, not at the painter or the model**: the
   act's receipt already adopted the run and watched it
   (`seat::pass::login::started`, *firing the act is also asking to watch
   it*), and what was missing was the act IN DOUBT — the doubt sentence named
   the tail as the read that settles it while nothing opened one — so
   `worker::after::signed` now watches on a lost reply too, and a refusal
   alone watches nothing (a run that never started has said nothing). A
   `Cmd::Watch` sent beside `Cmd::Login` was refused because it races the
   pass and would dial a lane on a pair with no run; the button carries both
   tags because the one control does fire both ops on the wire. The
   `login` chip among the drawer's places is bl-d3fe's.

6. **What is deliberately not ported, and the principle.** The bar's
   linger, pin and dragged widths (lernie §4.44, §4.45) are answers to a
   pointer, as §23 item 1 ruled; a drawer under a thumb is open or shut.
   No bottom navigation bar: the places are not where the operator lives,
   and a bar of five icons under the box would ride the keyboard. No
   avatar, no account: the identity is the leaf and it stands on the foot.
   The conversation list is still one workspace's — the seat-wide waiting
   count is the `attention` chip's number and the switcher's head is gone
   with the switcher.

**The order it lands in, and why each lands on main.** As §22's and §23's
did: each ball carries `--parent bl-8e08`, lands on `main`, is released, and
the phone's update row offers it. Each step leaves a whole app behind it.

1. **This section** (bl-4574), with STYLE §5 amended.
2. **The drawer, the top line and the rule** (1–4; bl-d3fe): one ball,
   because the workspace knob, the mark, the switcher and the seat panel
   each leave one place for the drawer in the same act, and an app between
   the two halves would have the workspace in two places or none.
3. **The sign-in that finishes** (5; bl-a2ee), beside it: it touches the
   sign-in screen, the bridge and nothing the drawer touches.
4. **The walk, whole, and the phone** (bl-326b): every beat re-captured on
   the emulator — `seated` is now the drawer over an empty chat,
   `switching` the drawer over a transcript, `row-menu` inside it, new beats
   `drawer-workspace` (the head's list open) and `signing` (a seeded tail
   with a URL door and a code door) — every capture read against the
   desktop's `target/snapshots` by eye (the port is judged by eye, never by
   the design's items), `parity.toml` re-judged, and the signed APK
   installed on the operator's phone over adb.

   **As landed (bl-326b).** The walk went green on the first run and the
   eye found two defects the structural gate cannot: the chat's top line
   stood the strip on a second row with `+` hugging its end, and the
   drawer's foot ran under the gesture bar with the tools line wrapped off
   the glass. Both were one egui fact each. A child ui advances its parent
   by what it USED, not by what it was given, so the strip's remainder now
   claims its whole width (`set_min_size`) and `+` lands at the right end;
   and `Ui::horizontal` sizes its band to `interact_size` and centres seats
   on that, so the strip is `horizontal_centered` inside a scroller held
   to the line's height with no bar. A bottom-up block places a child of
   unknown height growing DOWN from the cursor, so the foot's panel is
   sized before it is placed — the lines counted, every line truncating —
   and stands on the floor. The `signing` beat captures the row after
   `sign in` with no server to answer it: a tail carrying a URL exists only
   on a live lane and no seed can write one, so the doors stand on
   `src/signin/tests.rs` and on the operator's phone, not on a capture. The
   `drawer-workspace` beat opens the head's list and closes it again. A
   long press on a drawer row paints its sentence twice (bl-0246), and a
   fresh `target/natives` cannot build (bl-ab0f); neither is this ball's.

## 25. The machine level: each level is its own list (bl-5e0b)

**What was wrong.** Since yog REMOTE §5.7 a workspace's `providers` listing
carries, after the server's own rows, one row per provider per registered
machine offering its model access, named `<row>@<client>`. The rule painted
that as one flat provider list, so an operator with two machines scrolled a
dozen rows where each machine has about four.

**The ruling.** The seat reaches n servers and workspaces; a workspace
reaches n machines — the server itself, and each registered machine offering
its model access; a machine serves n providers; a provider offers n models.
**Each level is its own list.** The word for the new level is *machine*, on
this seat and on the desktop.

1. **The rule reads** `<machine> ⏶ | <provider> ⏶ | <model> ⏶ | <effort> ⏶ |
   <priority> | <diagnostics> — <name>` (amends §24 item 4). The machine is
   a selector like the two beside it: it never drops and shares their cut
   (`status::KEPT`). Its probe name is `rule-machine`.

2. **The machine list** is the server itself — shown as `server` — then
   each machine a row of the listing is on, once each, in the
   listing's order. It is derived from the providers listing, never from the
   roster: a registered machine that offers no model access is not a place a
   provider can be picked.

3. **The provider list** is the chosen machine's rows only, each shown
   WITHOUT its qualification, with the fact the row states about itself.
   With no machine in force or browsed the provider selector is dark.

4. **A pick opens the next list** (closes bl-c64c). Picking a machine opens
   the provider list on it; picking a provider opens the model list; picking
   a model is the act. The first two write nothing — they are a path, as the
   provider pick always was (§13.2) — and the one write is the `model` op,
   naming the provider by its whole name. The next list is asked open on the
   frame after the pick, because the tap that picked is still closing its
   own list.

5. **The wire is untouched.** The name the assignment writes is the
   listing's own — qualified for a machine, bare for the server. **The
   machine is derived, never stored**: what is in force is the provider's
   row, and its machine is that row's own statement (item 6). The one new piece of
   state is the machine a list is browsing between the machine pick and the
   provider pick (`Shell::machine`); it goes at the provider pick and when
   the focus leaves the workspace. Picking the machine already in force
   keeps its provider.

6. **The machine is the server's statement, and the name is never read for
   it** (bl-7df4; yog bl-471d, REMOTE §5.7 at edition 30). Which client a
   name selects is the server's reading — the clients registered in the
   workspace, the longest registered name that fits, a row standing before
   the joiner — and a row's own name may carry the joiner, so the name alone
   cannot say where the row ends. The server now states its reading: every
   `providers`, `catalog` and `roles` row whose provider is on a registered
   machine carries `client` and `row` beside the name (`codec::pick::Place`),
   and a row carrying neither is the server's own. This seat groups by
   `client`, shows `row`, and writes the name whole
   (`codec::pick::machine`). It used to repeat the server's rule against the
   `clients` read of the same workspace — a second derivation of one fact,
   wrong whenever the roster in hand was older than the listing or not yet
   read; that split, the roster it was read against and the `clients` read
   the rule fired for it are deleted, and nothing replaces them. **Against a
   server older than edition 30 every row reads as the server's own, under
   its whole name**: nothing is hidden, and nothing is attributed to a
   machine on a guess — and there is deliberately no fallback split. The
   role assignment states it as well as the listing because a machine that
   is asleep lists no rows, and what is set must still say where it runs.
   An optimistic pick is read off the listing row it was picked from.

7. **A list takes the height its rows need, up to the room above the rule**
   (closes bl-64e1; `controls/drop.rs`). The list is placed as one of
   unknown height — handed the whole room — and the scroller inside takes
   the room as its floor and as its cap, so it stands at the smaller of its
   rows and the room. Two things held a list to one row, and both were the
   list's own last measure: the cap was read off what it took the last time
   it was laid out, and the popup's area hands its content that same height,
   which a scroller never asks past unless it is under its floor — by
   default about one row. A list first laid out before its rows arrived
   took nothing, so a provider offering fifteen models showed one.
   **As landed:** bl-5e0b removed the first and the phone still showed one
   row; bl-c5b5 removed the second.

8. **A start shows the conversation it founded** (closes bl-82d7;
   `seat::worker`). The `prompt` receipt names the conversation by the name
   the server minted, and the name has no id until the conversation list
   carries a row that answers to it. The worker keeps that name
   (`Standing::claimed`), and the first pass whose list carries it moves the
   focus to that row and is taken again under it. A focus gesture made in
   between ends the claim — the operator went somewhere, and nothing moves
   them back. A receipt that names nothing claims nothing. Until the row
   appears the start page stands; no row is invented for it.

9. **Everything that names a provider sends the listing's own name**
   (bl-3085; `seat::tests::far`). `models`, `model`, `login` and
   `login-tail` carry `<row>@<client>` whole, and what comes back — a
   model list, a sign-in's tail — is kept under that name, apart from the
   server's row of the same bare name. The sign-in screen is the one
   surface that paints the name whole (§13.19): its list is flat. The
   ball's first wording, *painted whole* in the picker, is superseded by
   item 3.

**What this does not solve.** A machine is listed by the name the server
knows it by, which is a registration's name and not a person's word for the
box. A machine whose listing went unanswered inside the server's bound is
absent from the list, with no sentence saying so. There is no verb for the
machine list; `/model` still opens the model list.
