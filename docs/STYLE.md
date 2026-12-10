# yog-android — Style

The visual language of the phone seat, and its one home (bl-549b, operator
request 2026-09-06: *a more modern look — fewer boxes, soft neon, an
interface that makes sense from its layout*). The desktop seat cites this
file and carries only its own deltas (lernie bl-73d2); the server has no
face. `docs/DESIGN.md` says what each screen IS; this file says what every
screen LOOKS like, and it is normative: a screen that departs from it is a
defect, and the fix is here or in `src/theme.rs`, never on the screen.

## 1. The three rules

1. **Colour means state.** A hue on the glass says what a thing is DOING and
   nothing else. Six states, six colours, no seventh (operator ruling
   2026-09-06, §3). Hierarchy — what is a title, what is a row, what is a
   detail — comes from spacing, type size and alignment, never from colour
   and never from a border.
2. **No outlines.** Nothing on the glass is boxed. A block is raised from the
   ground by a tint (§2, the elevation ladder); rows are separated by
   spacing and at most a hairline; a control at rest is bare ground and
   tints only under a thumb. The one stroke that remains is the brand focus
   ring on the field that holds the caret. **Amended by DESIGN §22
   (bl-bf74), the desktop's one exception adopted:** a `HAIRLINE` frame
   marks what FLOATS — an overlay, the verb sheet — and the panel at the head of a transcript. A stroke on
   a thing that floats says what is over what; nothing else is boxed.
   **Relaxed 2026-12-06 (bl-4c42; operator ruling).** The rule above was inferred
   from a wish for a modern look and was read more strongly than it was
   meant. **A control may be bordered**: a button, a field or a chip may wear
   a `HAIRLINE` wherever that is what makes it read as a thing to press. What
   stays refused is what the rule was written against — a screen of boxes
   inside boxes. A bare
   control is still permitted; neither form is a defect.
3. **One module.** Every colour, size and gap on the glass is read from
   `src/theme.rs` — the palette as bytes, the state accents, the spacing,
   type and touch scales — through `src/shell/theme.rs`, the one adapter
   into egui: it installs the tokens as egui's `Visuals` once at app start
   and answers a `Color32` by the NAME of a state at a paint site. No screen
   spells a colour (`rules/no-literal-colour.yml` refuses one), and no
   screen holds a size of its own.

## 2. Ground, elevation, ink

Dark, with no light face. The ground is the mark's own void, so the app and
its launcher icon stand on one surface.

| token | bytes | what it is |
|---|---|---|
| `GROUND` | `10 8 15` | the glass; every screen's body; a control at rest |
| `SURFACE` | `22 20 30` | elevation one: a field, a popup's body, a row under a thumb |
| `RAISED` | `36 33 48` | elevation two: a control while pressed or open |
| `HAIRLINE` | `48 44 62` | the most a boundary may be: one point between rows |
| `INK` | `232 230 238` | primary text |
| `INK_WEAK` | `152 148 168` | secondary: a stamp, a count, a hint, a resting row |
| `INK_FAINT` | `98 94 114` | a placeholder, a disabled control's words |

The ladder climbs: each row above is brighter than the one before, asserted
(`theme::tests::elevation_climbs_and_ink_descends`). Ink is legible on every
surface — `INK` at WCAG 7:1 or better, `INK_WEAK` at 4.5:1 — also asserted.
An ink may lean toward the ground's violet, but never so far as to read as
a hue: it stays under half the saturation of the least saturated accent.

## 3. The six states, and the accent each wears

Operator ruling, binding: six colours, each a STATE, soft neon. Tokens name
the state, never the hue.

| state | colour | bytes | covers |
|---|---|---|---|
| `Attention` | green | `110 222 148` | asking for you: waiting on the operator, a queue entry, the attention mark on a row or a workspace |
| `Working` | blue | `96 168 255` | doing work: a tool call running, a foot executing, a step in flight. **The brand** — the focus ring, the send, the operator's own words |
| `Inference` | purple | `196 140 255` | the model is generating: the streaming tail, a turn in inference |
| `Annotation` | orange | `255 170 92` | high salience, neither working nor failed: an operator note, an interrupt, a host that restored its own set, a reply in doubt, a warning a screen must say |
| `Rest` | grey | `= INK_WEAK` | done, archived, nothing happening — the opposite of attention. A tool result that returned well |
| `Error` | red | `255 108 132` | failed and it will not mend itself: a refusal, a stopped host, a wire that will not dial |

**Soft neon is a bound, not a mood:** no accent is more than two-thirds
saturated (`theme::tests::accents_are_soft`), and every one reads on every
surface at 4.5:1 or better. An accent is spent as INK or as a RULE (a
three-point vertical line beside a block), and as a tint of a block at low
alpha; never as a full-saturation fill behind text.

**The brand is not a seventh colour.** It is the working blue, and it is
worn where the operator's own act is on the glass: the caret's field, the
send, the operator's message rule. The application mark keeps the walk's own
hues (`crate::icon`, pinned byte-for-byte against the launcher icon); it is a
picture and not a state.

**The wire's row tone reads onto the six** (`theme::tone`, REMOTE §11):
`good` is done and so is `Rest`; `bad` is `Error`; `live` is the streaming
tail and so `Inference`; `in-flight` is a tool running and so `Working`;
`plain` and `weak` are the ink scale, not a state.

**A step's framing reads onto them too** (`theme::framing`, REMOTE §4.4): a
step still being written is *a step in flight* and so `Working`; one an
interrupt cut is *an interrupt* and so `Annotation`; a failed step is `Error`
and a complete one is `Rest`. The word beside the hue is the server's own, and
this seat never spells a second one for it.

**A word this build has not heard of wears RESTING ink** (REMOTE §3.2, DESIGN
§2.1). The protocol is a major now and additions ship inside one, so any of
those vocabularies can carry a word a newer server spells and this build does
not. It is never painted as the nearest known hue — that is the lie the rule
exists to stop — and never costs the row. It rests, because rest is the one
accent that claims nothing, and the label says *unknown `<noun>`: `<word>`* so
the operator reads the server's own word rather than a colour standing in for
it.

**A speaker is told by weight, not hue** (`theme::speaker`). The rule beside
a transcript block is the brand for the operator's words, full ink for the
model's, weak ink for a peer agent's, faint for an ended one. Four speakers
would otherwise be four colours, and colour means state.

## 4. Scales

Spacing, in points — every gap on the glass is one of these (`theme::space`):
`XS 4 · S 8 · M 12 · L 16 · XL 24`. The default item gap is `S`; a control's
padding is `M` across and `S` down; a screen's side gutter is `M`.

Type, in points — four sizes and no fifth (`theme::type_scale`):
`SMALL 12 · MONO 13 · BODY 15 · HEADING 20`. A button's words are body size:
a control is text, not a smaller kind of text. **The one exception is the
controls band under the composer** (bl-0691), whose six controls at body size
spend two hundred points of a phone's row on three verbs and leave the two
selectors nothing to read a provider name in; its words are `SMALL` and its
chips are padded at `S`, and that is the whole of the exception — an opened
list is body size like every other list. **The exception goes with the band
(DESIGN §22 item 10)**: its controls move to the model overlay at a full row
each, where body size fits. The status rule's runs are `SMALL` ink inside
a `TOUCH`-tall line, which is a line of facts and not a control's words —
its knobs are doors in that line, not buttons (DESIGN §23 item 14).

Touch: every row and every control stands at least **48 points** tall
(`theme::TOUCH`, DESIGN §13.2), full width where it lists. A block's corner
is `RADIUS 10`; a speaker's rule is `RULE 3` wide.

## 5. Anatomy

**The shape, whole** (DESIGN §22, bl-bf74 — the desktop's Hermes shape at a
phone's width; **§24 puts a `TOUCH`-tall top line over the transcript — `☰` at its left end, the tab strip from the first tab, `+` at its right — moves the workspace and the mark off the rule into the drawer, and makes the drawer the one place every surface that is not about the focused conversation is opened from; §23 adds the tab strip over the transcript from the second open conversation, the drawer swipe, the bubbles, the told sentence on a long press and the settings overlay, and item 4 lays the floor in the desktop's order**): the chat is the home screen; the transcript fills it; from
the floor, bottom-up, stand the status rule at the bottom edge, the banner
line and the dock over it while they have something to say, and the prompt line
directly under the transcript. Everything else is an
overlay, asked for by a tap on the rule or on `›`, and closed by its name line
or the back gesture.

**The status rule** (`status`; DESIGN §23 item 14; **§24 item 4 takes the mark and the workspace off it**): one line `TOUCH` tall
at the bottom edge, `SMALL` runs: `<provider> ⏶
| <model> ⏶ | <effort> ⏶ | <priority> | <state · age> | <tokens> | <spend> |
<context> — <name>`, the `|` and `—` in `INK_FAINT` with `XS` either side.
**Each knob is a door** (`shell::theme::door`): its words in `INK` and `⏶`
in `INK_WEAK` inside one seat, `TOUCH` tall with `XS` of air either side,
bare ground at rest and `RAISED` while pressed; the reload's `…`
(annotation) or `✔` (attention) stands in the mark's place, a flip and a
dark knob wear none, and a dark knob's words are `INK_FAINT`. The state is
in its state's ink, the other diagnostics `INK_WEAK`, the name `INK` and a
door. The diagnostics drop from the right, then priority, then effort; the
selectors and the name never drop and elide, and where one line will not
hold both halves the diagnostics and the name stand on a small line under
it. No chip, no fill and no caret on the rule.

**The prompt line** (`composer`): `›` in the brand at the left edge plus `M`,
a `TOUCH`-square target of its own (it opens the verb sheet); the platform
field beside it, dressed by `shell::theme::skin` — `SURFACE`, the one-point
brand ring while it holds the caret, resting at `TOUCH` and growing to its
cap only while focused; `send` at the right end in the brand on bare ground,
painted only while the draft holds text. Its hint in `INK_FAINT`: `say it`;
in start mode `begin a conversation on <workspace>`. **No asking cue**
(DESIGN §22 item 3; bl-4faf): no tint and no asking hint — the field looks
the same whether or not the conversation waits. It stands directly under
the transcript, on the rule (DESIGN §23 item 4).

**A working's steps** (`chat::trail`; DESIGN §23 item 6): the counted line
folds only a turn whose final prose stands — a working with no answer after
it stands open on its compact steps; an opened call, or one in flight,
carries its whole input under its line in the code face — the first string
value in `INK` as written, real newlines, then every other key beneath it,
one `key: value` line each in `INK_WEAK`, the value as compact JSON, nothing
elided, wrapped at the width — then its output. **While the turn runs with no
row of it in flight**, one live line at the transcript's foot, `¦ «live»
waiting on the model` (or *the model is responding — nothing said yet*,
*the model is thinking — no words of it have arrived*, as the stream says),
in the model's weight (bl-4faf).

**The verb sheet** (`slash`): a `SURFACE` box with a `HAIRLINE` frame and
`RADIUS` corners, laid out directly above the prompt line — never over the
field — as tall as its rows or the room above it, whichever is less, and
scrolling inside that. One `SMALL` line of what it is narrowed to, then rows
`TOUCH` tall: `/word` in `INK`, the summary in `INK_WEAK`, elided at the row's
width; a verb's glyph (`■ stop`, `▶ nudge`, `⚡ interrupt`) before its word; a
toggle's state (`on`/`off`) at the right end in `INK_WEAK`; `RAISED` under a
thumb.

**An overlay** (`overlay`): a `SURFACE` box with a `HAIRLINE` frame, full
width less `S` each side, from `S` under the top inset to the floor. Its
first line is a `TOUCH`-tall row — the name in `INK` at `BODY`, what it is
open on beside it in `INK_WEAK`, `close` at the other end in `INK_WEAK` — and
the whole line is the close. Its body under that, scrolling inside the box.
The rule and the prompt stand down beneath it.

**The switcher** (`switcher`; **retired by DESIGN §24 item 2 — the drawer below replaces it**): the overlay above, named `conversations`. At
its head the seat panel's lines; then one heading row per workspace (name in
`INK`, the attention mark in its accent, the agent count in `INK_WEAK`), the
focused one open beneath it as the threaded rows below, `+ new` in the brand
as the last row under it.

**The drawer** (`drawer`; DESIGN §24 item 2): a `SURFACE` panel the glass's
full height, five sixths of its width and never more than 360 points, laid
over the chat from the left edge with a `HAIRLINE` at its right edge and a
scrim over the rest; its edge eases in and out. One scroll inside it: the
head, a `TOUCH`-tall line — the focused workspace's name with `⏶` as one
door at the left (`workspace ⏶` with nothing focused), `+` in the brand in a
`TOUCH`-square seat at the right; the find field under it, dressed as the
prompt's field, its hint `find` in `INK_FAINT`; the threaded rows of the
focused workspace's conversations — the state glyph in its ink, the name in
`INK` (the focused one in the brand), the asking `?` in the attention
accent, the preview beneath in `INK_WEAK` on one line, the age at the right
end in `INK_WEAK`; a `HAIRLINE`; the places as chips three to a row, `TOUCH`
tall at `SMALL`, a count after `attention` in the attention accent while it
is non-zero, a dark chip in `INK_FAINT`. The foot stands fixed under the
scroll: `settings` as a row, then the seat panel's lines in `INK_WEAK` with
the mark at the left in a `TOUCH`-square seat and the update offer in the
brand. Every row and chip is `RAISED` under a thumb.

**A band of chips** (the workspace bar, the admin foot —
never the rule, whose knobs are doors; `shell::theme::chip`): a band `TOUCH` tall divided EQUALLY
among its controls, so the count of controls is a fact the layout cannot
lose (DESIGN §13.14) — each chip a `SURFACE` block with `RADIUS` corners, its
label eliding inside its share rather than pushing a neighbour off the
glass. Dark chips stay on the glass in `INK_FAINT` and say what would light
them. The world entries on the roster are rows, not chips: a list of places
is a list.

## 6. Where it is asserted

`src/theme.rs` is pure and under the 100% floor: the ladder, the contrast
floors, the softness bound, the six-and-no-seventh, the tone and speaker
readings and the scales are all `theme::tests`. `src/shell/theme.rs` is the
adapter and is android-only (`tarpaulin.toml`): what it decides is nothing.
`make screens` captures every screen for eyes (DESIGN §15); the pictures
that adopted this language are in the usability campaign's round-3 notes.
