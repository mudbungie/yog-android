//! The seat's view model (bl-5a98): the phone's equivalent of the window's
//! asker — it owns the `Seat`, re-asks the standing set (workspaces, the
//! focused workspace's conversations, the focused conversation's transcript
//! and its own `agent` row) at human cadence off the UI thread, publishes decoded rows for the frame
//! to paint, and posts Acts (the message deposit) from the composer.
//!
//! Mirrors the server side's asker/poster split; one connection per ask
//! (REMOTE §3, "the seat polls") stands until upstream rules otherwise. The
//! frame renders snapshots and blocks on nothing: every wire crossing
//! happens off it, and the sides talk over channels — no locks, so rule 7
//! stays vacuous here.
//!
//! **Reads and acts never wait for each other** (bl-2cad). The worker thread
//! makes every read — the pass, a gesture's read, the read that shows what an
//! act did — and tends the held lanes, each a thread of its own; the poster
//! thread posts every act the moment it is said (`seat::poster`). So a
//! message leaves at once, whatever read is in flight.

use crate::codec::{
    ConvRow, Entry, Found, LoginView, OpRow, ProviderRow, QueueRow, RoleRow, WsRow,
};

/// What the frame paints: the standing set as of the last completed
/// refresh, with the focus it was asked under — one value, published
/// atomically, so a frame never pairs one focus with another focus's rows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub focus: Focus,
    pub workspaces: Vec<WsRow>,
    /// The focused workspace's conversations; empty when none is focused.
    pub conversations: Vec<ConvRow>,
    /// The focused conversation's transcript; empty when none is focused.
    pub transcript: Vec<Entry>,
    /// **The kind of the follow lane's last content event**, the server's
    /// token verbatim (REMOTE §5.5) — `None` where no lane is held. What the
    /// live line reads to say the model is thinking rather than responding
    /// while no word of either has arrived (`rows::doing`; bl-4faf).
    pub delta: Option<String>,
    /// **The focused conversation's own `agent` row** (bl-a7ec), read beside
    /// its transcript on every pass — what the rule's context and spend are
    /// painted from. `None` when none is focused.
    pub head: Option<crate::codec::Agent>,
    /// **The focused workspace's providers**, as the server last listed them
    /// (bl-0267). Empty until the selectors have been opened once, and empty
    /// again the moment the focus moves to another workspace: a sign-in is a
    /// per-workspace fact, so one workspace's list under another's name would
    /// be the same wrong claim as one focus's rows under another's.
    pub providers: Vec<ProviderRow>,
    /// **The focused workspace's sign-in catalog** (bl-892e): every row it
    /// can sign in to, signed in or not, in the same row shape. The sign-in
    /// screen paints this and never `providers`, because a fresh workspace's
    /// routing table is empty and signing in is how a row enters it. Held
    /// and emptied on the terms of the field above — it is the same
    /// per-workspace fact, one question along.
    pub catalog: Vec<ProviderRow>,
    /// Each provider's models, keyed by the provider they belong to — the key
    /// IS the pairing, so no frame can paint one provider's list under
    /// another's name.
    pub models: std::collections::BTreeMap<String, Vec<String>>,
    /// **What the focused workspace's roles are actually set to** (bl-e9f9),
    /// as the server last answered. Empty is two things a control must not
    /// tell apart wrongly: a workspace with nothing assigned, and a server
    /// too old to answer the read at all — both mean *nothing to seed from*,
    /// and neither is an error.
    pub roles: Vec<RoleRow>,
    /// How many times the assignments have been read. The controls watch it
    /// move to know their optimistic value has been overtaken by truth —
    /// they never read the number.
    pub roles_read: usize,
    /// **How many passes the server has answered, and how many option lists
    /// it has** (§22 item 2's reload mark): a dropup remembers the count when
    /// it asks and reads *fresh* once it moves. Watermarks, never numbers.
    pub passed: usize,
    pub listed: usize,
    /// **What this seat's deposits have earned** (bl-66fb): how many the
    /// server took, and how many it refused, since the worker started. The
    /// composer's echo reads the CHANGE and never the number — it remembers
    /// both at the moment it sent and watches for either to move, which is
    /// what tells a muted echo from an inked one without a receipt id the
    /// wire does not carry.
    pub landed: usize,
    pub refused: usize,
    /// **How many deposits earned no reply at all** (yog REMOTE §3, bl-07b1).
    /// A third counter and not a second reading of `refused`, because the two
    /// are opposite instructions to the operator: a refusal is the server
    /// saying no, and the composer takes its draft back; an act in doubt may
    /// have been taken, and the one thing that must not happen is its being
    /// said again. The echo watches this move exactly as it watches the other
    /// two, and stands where it is when it does.
    pub doubted: usize,
    /// **The decision queue as the server last answered it, whoever asked**
    /// (§13.7, §13.8). Two surfaces spend it now — the held-call band under an
    /// open conversation, which a pass reads it for, and the queue screen,
    /// which asks for it when it opens (bl-35bd) — so the rows are held by
    /// `Standing` rather than by one depth's pass, and every published
    /// snapshot carries the last answer whichever gesture earned it. That is
    /// the queue's own nature rather than a convenience: it names no workspace
    /// and no conversation, so nothing about the focus it was read under binds
    /// it to that focus.
    ///
    /// Empty is *nothing is waiting on you*, and — before the first read of a
    /// launch that also missed the §14 cache — *nobody has asked yet*. The two
    /// paint the same, because an empty band and an unasked one are the same
    /// absence on the screen in front of you.
    pub queue: Vec<QueueRow>,
    /// **The ops trail as it was last read** (yog §4.2, DESIGN §13.8). Empty
    /// is two things that paint the same and are not worth telling apart: an
    /// server that has done nothing since the trail was cleared, and a seat
    /// that has not opened the surface. Neither is an error, and both mean
    /// *there is nothing here to read*.
    ///
    /// It rides the snapshot and never the §14 cache, for the search's reason:
    /// the cache is the standing set a pass re-asks, and this is a gesture's
    /// answer — opening the trail is what asks for it.
    pub trail: Vec<OpRow>,
    /// **What the ball pane last read** (DESIGN §13.9), carrying which of its
    /// three reads answered it. `None` is *nobody has opened it*; a pane
    /// holding one view's answer is unpaintable under another, which is the
    /// same pairing law the §14 cache keeps over rows and their focus.
    ///
    /// It rides the snapshot and never the cache, for the trail's reason: a
    /// pass asks the standing set, and this is a gesture's answer.
    pub pane: Option<crate::codec::Pane>,
    /// **What the records screen last read** (DESIGN §13.11), carrying the
    /// conversation it is about. `None` is *nobody has opened it*; records
    /// about another conversation are unpaintable under this focus, which is
    /// the pane's own pairing law one surface along (`Records::about`).
    ///
    /// It rides the snapshot and never the §14 cache, for the pane's reason:
    /// a pass asks the standing set, and this is a gesture's answer.
    pub records: Option<crate::codec::Records>,
    /// **What the candidates screen last read** (DESIGN §13.12), carrying the
    /// workspace it was read for. `None` is *nobody has opened it*; a listing
    /// under another workspace is unpaintable, which is the records screen's
    /// pairing law at a third site.
    ///
    /// It rides the snapshot and never the §14 cache, for the pane's reason:
    /// a pass asks the standing set, and this is a gesture's answer.
    pub candidates: Option<crate::codec::Spread>,
    /// **Which machines may execute for the focused workspace** (DESIGN
    /// §13.14), carrying the workspace it was read for. `None` is *nobody has
    /// opened it*; a roster under another workspace is unpaintable, which is
    /// the candidates screen's pairing law at a fourth site.
    pub clients: Option<crate::codec::Machines>,
    /// **What the focused conversation's worktree holds** (DESIGN §13.15),
    /// carrying the conversation it was read for and the path its preview was
    /// asked at. `None` is *nobody has opened it*; a listing about another
    /// conversation is unpaintable under this focus, which is the records
    /// screen's pairing law at a fifth site (`Files::about`).
    pub files: Option<crate::codec::Files>,
    /// **What the focused workspace's attempts changed** (DESIGN §13.15), on
    /// the same terms one subject along (`Work::about`).
    pub work: Option<crate::codec::Work>,
    /// **What one config file holds** (DESIGN §13.17), carrying the
    /// destination it was read at — the answer echoes none, so a file cannot
    /// paint under another destination's name.
    pub config: Option<crate::codec::Config>,
    /// **Which task branch the focused workspace is marked with** (DESIGN
    /// §13.17), carrying the workspace it was read for (`Marks::about`).
    pub marks: Option<crate::codec::Marks>,
    /// **What a reviewer has staged for the focused workspace** (REMOTE
    /// §9.22, DESIGN §13.17), carrying the workspace it was read for
    /// (`Staged::about`) — the answer echoes none, so a listing cannot paint
    /// under another workspace's name. `None` is *nobody has opened the
    /// surface*; an empty listing is *nothing is staged*, which is an answer
    /// and not a refusal.
    pub proposals: Option<crate::codec::Staged>,
    /// **The offers surface** (REMOTE §15.1, DESIGN §13.18): the focused
    /// workspace's pending offers, and the registration URL this seat just
    /// minted. `None` is *the surface is closed*; a `Some` with no rows is
    /// *nothing is pending*, which is an answer.
    pub offers: Option<crate::codec::Pending>,
    /// **What the last needle found** (yog DESIGN §8.5, bl-4c2b). `None` is
    /// *no search was made* — never *nothing matched*, which is a `Some`
    /// carrying its own needle and no hits. The two are the same value to
    /// anything that reads only the hit count, and they are opposite screens.
    ///
    /// It rides the snapshot and never the §14 cache: the cache is the world
    /// the server wrote down, and a search is a question this operator asked
    /// a moment ago — reviving one on the next boot would be the app opening
    /// on a search nobody just made.
    pub search: Option<Found>,
    /// **The sign-in this seat is following** (REMOTE §8.3, DESIGN §13.19),
    /// carrying the provider it is about. `None` is *nobody has opened one*;
    /// one provider's lines under another's name are unpaintable, which is
    /// the pairing law every read here keeps, one subject along.
    pub login: Option<Signing>,
    /// The last refresh's failure or a refused deposit, one sentence for
    /// the banner. `None` is "the server answered".
    ///
    /// **A wire that is being re-dialled is not in here** (bl-eec1) — that is
    /// [`Snapshot::reconnecting`] below. This field is the Error state: what
    /// failed and will not mend itself.
    pub error: Option<String>,
    /// **The wire is down and the redial has not given up** (bl-eec1,
    /// STYLE.md §3: *Working*). A pass that failed is a redial in progress,
    /// not a fault — returning to a pocketed app races the radio waking, and
    /// what the operator saw was a red name-lookup banner that cleared
    /// itself. It is true for exactly the passes the failure is inside its
    /// grace, so it and the wire's half of `error` are mutually exclusive by
    /// construction; a gesture's own refusal rides `error` beside it, because
    /// that is a different thing failing.
    pub reconnecting: bool,
}

/// **One sign-in, and whose it is** (DESIGN §13.19): the provider the run
/// belongs to, and everything it has said so far. The provider rides with the
/// view for `Marks`' reason exactly — the answer echoes no subject, so a
/// surface that painted it under a row the operator has since moved to would
/// be showing one provider's flow under another's name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Signing {
    pub provider: String,
    pub view: LoginView,
}

impl Signing {
    /// Whether this is the named provider's run.
    pub fn about(&self, provider: &str) -> bool {
        self.provider == provider
    }
}

/// Where the operator is looking. Depth is monotone: an agent without a
/// workspace cannot be spelled, so narrowing focus never leaves a stale
/// deeper level behind.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Focus {
    pub workspace: Option<String>,
    pub agent: Option<String>,
}

pub(crate) mod acts;
mod asks;
mod cmd;
mod lane;
mod model;
mod options;
mod pass;
mod posted;
mod poster;
mod say;
mod worker;

pub use model::Model;

#[cfg(test)]
mod tests;
