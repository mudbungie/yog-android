//! **A running turn always says what it is doing** (DESIGN §23 item 6;
//! bl-4faf, lernie bl-8b6a and bl-81d0). Operator ruling 2026-12-04: *I'm
//! not seeing the thinking or really any accessible "what is happening"
//! while the model is doing.* While the server says the focused conversation
//! is running (its row's `flight`, REMOTE §9.4 — the one fact every live
//! surface here reads, so the wait after a sent message is covered the
//! moment a driver takes it) and no row of the last turn is in flight — no
//! call unanswered, no thought or prose streaming — one live line stands at
//! the transcript's foot saying the fact the shape gives. It invents no
//! thinking text: the line says the fact and nothing under it.

use super::{Fold, Kind, Role, Row, RowClass, Tone, showing};
use crate::codec::Flight;

/// What the line says while the model is waited on and nothing is open.
pub const WAITING: &str = "waiting on the model";
/// What it says while the response is open and has said nothing yet.
pub const OPEN: &str = "the model is responding — nothing said yet";
/// What it says while the response is open on reasoning that sends no words.
pub const THINKING: &str = "the model is thinking — no words of it have arrived";
/// The follow lane's word for a reasoning delta (REMOTE §5.5).
const REASONING: &str = "thinking";
/// The line's key: outside the transcript's `tx/` space, so no fold lands on it.
const KEY: &str = "live/doing";

/// **The live line, or none.** `rows` is the projection; `flight` the
/// focused row's; `delta` the lane's last delta word. None at rest, and none
/// where a row of the last turn — the rows after the last message delivered
/// to it — is the show, since that row already says it. An open response is
/// the model responding, or thinking where the last delta was reasoning;
/// any other flight with nothing in flight is the model being waited on.
pub fn doing(rows: &[Row], flight: Option<&Flight>, delta: Option<&str>) -> Option<Row> {
    let flight = flight?;
    let delivered =
        |row: &Row| row.kind == Kind::Said && row.role.is_some_and(|who| who != Role::Model);
    let last = rows.iter().rposition(delivered).map_or(0, |at| at + 1);
    if rows.get(last..).unwrap_or_default().iter().any(showing) {
        return None;
    }
    let words = match flight {
        Flight::Inference if delta == Some(REASONING) => THINKING,
        Flight::Inference => OPEN,
        Flight::Tools | Flight::Subagents | Flight::Unknown(_) => WAITING,
    };
    Some(Row {
        key: KEY.to_owned(),
        prefix: format!("{} {words}", super::project::LIVE),
        preview: String::new(),
        body: String::new(),
        input: Vec::new(),
        hover: String::new(),
        class: RowClass::Response,
        tone: Tone::Plain,
        role: Some(Role::Model),
        fold: Fold::Payload,
        kind: Kind::Said,
        expanded: false,
    })
}
