---
id: brain.own-key
type: brain
title: Your own provider key
brief: >-
  A cloud model the user already pays for, reached with their own key. The strongest brain available
  and the one with the best tool-calling record, at a cost of a few cents per setup; the key stays in
  the operating system's keychain and the minimised context of each call leaves the machine.
aliases: ["own key", "BYOK", "bring your own key", "API key brain", "cloud brain"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://platform.claude.com/docs/en/api/migration-2026-10-21", read: 2026-11-11 }
  - { url: "https://platform.claude.com/docs/en/about-claude/pricing", read: 2026-11-11 }
  - { url: "https://developers.openai.com/api/docs/pricing", read: 2026-11-11 }
  - { url: "https://aistudio.google.com/docs/pricing", read: 2026-11-11 }
  - { url: "https://docs.rs/crate/keyring/latest", read: 2026-11-11 }
reviewed: 2026-11-13
---

## Strengths

The models reachable this way are far stronger at choosing an action and filling its arguments than
any model that fits on a laptop, and they need no download and no local memory. For a machine that is
busy serving something else, or too small for a local brain, this is the option that works.

It is cheap. One setup run is on the order of 100,000 input and 6,000 output tokens, which at the
published prices of the small hosted models comes to a few cents, and a few tens of cents on the
mid-sized ones. The fixed part of every call is identical by design, so providers that cache a stable
prefix make it cheaper again.

## Limits

It needs a network, and the provider decides what is possible: strict schema support, whether a tool
call can be forced, and whether sampling parameters are accepted at all differ per provider and per
model, which is why `providers/capabilities.yaml` exists and why Fire validates every returned
action itself rather than trusting a promise.

Provider interfaces change without notice. One provider's current API version rejects temperature and
the other sampling parameters outright, and its newest models reject a forced tool call, so an
adapter that worked last quarter can fail today. Keeping those facts here means a change needs a
knowledge-base release rather than a new Fire.

## Licence

The agreement is between the user and their provider; Fire adds no terms of its own and the model's
weights are never on the machine. Commercial use is a question for that agreement.

The key is read from the operating system's keychain for the request and never written to a log, to
the knowledge base, to telemetry or into a prompt. On a headless Linux machine with no keychain
service the fallback is a file readable only by the Fire user, and Fire says so rather than pretending
otherwise.

## Notes

Any endpoint that speaks the same protocol can serve this brain, including a model served on another
machine on the network or a router in front of several providers, and the same capability record
decides what Fire asks of it. No official client library exists for these providers in Fire's
language, so the request surface is kept to the minimum Fire actually needs.
