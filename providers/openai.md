---
id: provider.openai
type: provider
title: OpenAI
brief: >-
  Cloud models reached with the user's own key, and the request shape most other services copy. Strict
  schemas, forced tool calls and sampling parameters all work, which makes this the least constrained
  adapter; the newer models need the newer request shape for tools.
aliases: ["OpenAI", "GPT", "Responses API", "Chat Completions"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://developers.openai.com/api/docs/guides/function-calling", read: 2026-11-11 }
  - { url: "https://developers.openai.com/api/docs/pricing", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What it supports

Schema enforcement per function, which requires that every object in the schema forbids extra
properties and lists every property as required, with optional ones expressed as nullable. Fire's
action schemas are written that way regardless of provider, so nothing has to be rewritten here.

A tool call can be required outright or one named function demanded. Sampling parameters are
accepted normally. The provider's own guidance is to stay under twenty functions in one turn, which
Fire does by construction: each state offers between two and six actions.

## Limits

Two request shapes exist, and the newer models need the newer one for tool use at all, so an adapter
that only speaks the older shape silently loses the strongest models. Schema enforcement is on only
when it is asked for: the older shape defaults to unenforced, so an action can come back malformed
unless the flag is set.

The published prices put one setup run at a few cents on the small models. That is an estimate from
the token counts Fire expects, not a measurement of a real run.

## Notes

This request shape is also what a local server speaks, including the sidecar that serves the local
brain, and what a router or another machine on the network offers. The same adapter therefore covers
any compatible endpoint; what differs is the capability record, which is why an endpoint that is not
this provider gets its own entry rather than inheriting these flags.
