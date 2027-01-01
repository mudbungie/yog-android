+++
title = "host push test a_pushed_id_already_held_is_not_started_twice fails now and then: it expects job a's start before job b's, and they start on two threads"
created = 1798782029
updated = 1798782029
priority = 3
root_commit = "b8421205e882caeadc666ccff26464e4e0f60dda"
+++
Seen twice in three full-suite runs on cedarmoon 2026-12-31, both under CPU load, at src/host/tests/push.rs:192. Passes alone every time. The assertion should accept either order of the two starts.