//! **The decision queue's rows** (yog DESIGN §8.5, VISION §5 V5.2) — every
//! conversation the server says is waiting on the operator, and why.
//!
//! **The whole row is read**: the signals, the flag, the preview and the ages
//! are the whole-queue surface's (bl-35bd), and this decoder refuses a row
//! whose shape it does not recognize instead of reading past it. Nothing on a
//! row is answered by a verdict (yog bl-42c7, PROTOCOL 20): a conversation
//! that needs a decision asks in prose and is answered by a typed reply.
//!
//! **One recorded narrowing**, the `alignment` verdict's precedent exactly:
//! `signals` rides as its tokens rather than as an enum. The vocabulary is the
//! queue surface's to paint, and a strict table here would refuse a whole
//! answer the day upstream names a ninth signal.

use serde_json::Value;

use super::conv::{AgentState, STATES};
use super::fields::{arr_of, bool_of, i64_of, opt, opt_val, pick, str_of, usize_of};

/// One conversation waiting on the operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRow {
    /// The §3.1 workspace name and the agent id — the same two keys, in the
    /// same vocabulary, that every gesture takes, so answering a row is
    /// copying two values rather than translating between two vocabularies.
    pub workspace: String,
    pub agent: String,
    pub display: String,
    pub state: AgentState,
    pub uncertain: bool,
    /// Why this row fires, in the server's own tokens (the narrowing above).
    pub signals: Vec<String>,
    /// **Why this row fires, in words** (REMOTE §9.11 at protocol 12): the
    /// firing rules' own sentence, kept in one home on the server so it
    /// crosses rather than being re-worded per seat. Empty is a row that
    /// fires for no rule with words — the tokens above still say which.
    pub says: String,
    pub preview: String,
    pub age_secs: i64,
    pub pending: usize,
    pub failure: Option<String>,
    pub flag: Option<Flag>,
}

/// A raised flag, when somebody asked for a look at this conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub at: String,
    pub reason: String,
}

/// Read one queue row, strictly.
pub(crate) fn row(v: &Value) -> Result<QueueRow, String> {
    let o = v.as_object().ok_or("attention row: not an object")?;
    Ok(QueueRow {
        workspace: str_of(o, "workspace")?,
        agent: str_of(o, "agent")?,
        display: str_of(o, "display")?,
        state: pick(o, "state", &STATES, AgentState::Unknown)?,
        uncertain: bool_of(o, "uncertain")?,
        signals: arr_of(o, "signals")?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| "attention row: non-string signal".to_owned())
            })
            .collect::<Result<Vec<String>, String>>()?,
        says: str_of(o, "says")?,
        preview: str_of(o, "preview")?,
        age_secs: i64_of(o, "age_secs")?,
        pending: usize_of(o, "pending")?,
        failure: opt(o, "failure", str_of)?,
        flag: opt_val(o, "flag", flag)?,
    })
}

fn flag(v: &Value) -> Result<Flag, String> {
    let o = v.as_object().ok_or("flag: not an object")?;
    Ok(Flag {
        at: str_of(o, "at")?,
        reason: str_of(o, "reason")?,
    })
}

#[cfg(test)]
mod tests;
