//! **An unanswered working never folds, and a running turn always says what
//! it is doing** (DESIGN §23 item 6; bl-4faf, lernie bl-8b6a and bl-81d0).
//! The session behind the ruling: calls, then results, then the operator's
//! next words — and the working folded to its count with no answer under it.

use std::collections::BTreeSet;

use super::{
    call, delivered, go, go_open, model, result, streaming, text, thought, windowed, wounded,
};
use crate::codec::Flight;
use crate::rows::doing::{OPEN, THINKING, WAITING};
use crate::rows::{Before, Kind, Part, doing, lines};

/// A turn that called and was answered by nothing: the operator spoke again.
fn spoken_over() -> Vec<crate::codec::Entry> {
    vec![
        delivered("001", "user", "go"),
        model("002", vec![call("t1", "Bash", "{\"command\":\"ls\"}")]),
        result("003", "t1", "a\nb", false),
        model("004", vec![call("t2", "Bash", "{\"command\":\"pwd\"}")]),
        result("005", "t2", "/x", true),
        delivered("006", "user", "well?"),
    ]
}

#[test]
fn a_turn_with_no_answer_stands_open_on_its_compact_steps() {
    let out = lines(&go(&spoken_over()), &BTreeSet::new());
    let head = &out[1];
    assert_eq!(head.part, Part::Head);
    assert_eq!(head.row.prefix, "2 tool calls");
    assert_eq!(
        head.row.key, "tx/002#trail",
        "not the answered turn's rollup"
    );
    assert!(
        head.row.expanded,
        "the counted line is for an answered turn"
    );
    let steps: Vec<_> = out
        .iter()
        .filter(|line| matches!(line.part, Part::Step { .. }))
        .collect();
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|line| line.row.kind == Kind::Answered));
    assert!(steps.iter().all(|line| !line.row.expanded), "compact");
    assert_eq!(out.last().map(|line| line.before), Some(Before::Parting));
}

#[test]
fn the_response_elbow_stands_only_before_the_models_own_prose() {
    let mut died = spoken_over();
    died.pop();
    died.push(wounded("006", "crashed", None, None));
    let out = lines(&go(&died), &BTreeSet::new());
    assert_eq!(out.last().map(|line| line.before), Some(Before::Gap));

    let mut answered = spoken_over();
    answered.pop();
    answered.push(model("006", vec![thought("hm"), call("t3", "Read", "{}")]));
    answered.push(result("007", "t3", "ok", false));
    answered.push(model("008", vec![text("done")]));
    let out = lines(&go_open(&answered), &BTreeSet::new());
    assert_eq!(out.last().map(|line| line.before), Some(Before::Response));
}

/// The line's words, or none.
fn says(
    entries: &[crate::codec::Entry],
    flight: Option<&Flight>,
    delta: Option<&str>,
) -> Option<String> {
    doing(&go(entries), flight, delta).map(|row| row.prefix)
}

#[test]
fn a_running_turn_with_nothing_in_flight_says_what_it_waits_on() {
    let live = |words: &str| Some(format!("«live» {words}"));
    let sent = [delivered("001", "user", "go")];
    assert_eq!(says(&sent, None, None), None, "at rest, no line");
    assert_eq!(says(&sent, Some(&Flight::Tools), None), live(WAITING));
    assert_eq!(says(&sent, Some(&Flight::Subagents), None), live(WAITING));
    let unknown = Flight::Unknown("pondering".to_owned());
    assert_eq!(says(&sent, Some(&unknown), None), live(WAITING));
    assert_eq!(says(&sent, Some(&Flight::Inference), None), live(OPEN));
    assert_eq!(
        says(&sent, Some(&Flight::Inference), Some("text")),
        live(OPEN)
    );
    assert_eq!(
        says(&sent, Some(&Flight::Inference), Some("thinking")),
        live(THINKING)
    );
    let row = doing(&go(&sent), Some(&Flight::Tools), None);
    assert!(row.is_some_and(|row| row.kind == Kind::Said && row.body.is_empty()));
}

#[test]
fn a_row_in_flight_in_the_last_turn_says_it_instead() {
    let flying = Some(&Flight::Tools);
    let calling = [
        delivered("001", "user", "go"),
        model("002", vec![call("t1", "Bash", "{}")]),
    ];
    assert_eq!(says(&calling, flying, None), None, "the call says it");
    let windowing = [delivered("001", "user", "go"), windowed("Bash", "{}", None)];
    assert_eq!(says(&windowing, flying, None), None);
    let speaking = [delivered("001", "user", "go"), streaming("s", "", "so")];
    assert_eq!(says(&speaking, Some(&Flight::Inference), None), None);
    // A call no result ever met in an EARLIER turn is not this turn's show.
    let stale = [
        delivered("001", "user", "go"),
        model("002", vec![call("t1", "Bash", "{}")]),
        delivered("003", "user", "again"),
        model("004", vec![call("t2", "Read", "{}")]),
        result("005", "t2", "ok", false),
    ];
    assert_eq!(
        says(&stale, flying, None),
        Some(format!("«live» {WAITING}"))
    );
}
