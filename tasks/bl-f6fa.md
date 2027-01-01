+++
title = "registration makes an ML-DSA-87 key, and the client completes mTLS on an ML-DSA-87 trust root"
created = 1798781422
updated = 1798781422
claimant = "Snobby"
priority = 2
root_commit = "b8421205e882caeadc666ccff26464e4e0f60dda"
tags = ["security"]
+++
Ops bl-523b, yog bl-895e. The key made at registration is ML-DSA-87 (32 random bytes from ring, wrapped as PKCS#8 seed; the public half read through rustls, so no new dependency). Dialling a P-256 server still works. Deliver only after yog's door takes ML-DSA-87 keys on every live server.