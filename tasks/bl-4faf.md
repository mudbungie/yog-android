+++
title = "Phone mirror of lernie's 2026-12-04 chat rulings: no ask box, an unanswered working never folds, a running turn says what it is doing, an opened call shows its whole input"
created = 1796444023
updated = 1796880931
claimant = "Bagpipes-phone"
priority = 2
root_commit = "b8421205e882caeadc666ccff26464e4e0f60dda"
+++
Mirror of the lernie ball bl-8b6a (operator ruling 2026-12-04, quoted there in full: "Remove this ENTIRELY. I don't want the multiselect shit. Models can just ask me questions… when expanded I don't get to see the whole command. I'd like to be shown the full what ran."). Here: src/ask.rs + shell/ask.rs (DESIGN §22 item 8), rows/trail.rs + rows/turns.rs fold rule, rows/call.rs HEAD elision. Wait for lernie's ball to land and copy its words and rules so the two seats read alike.