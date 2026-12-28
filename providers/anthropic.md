---
id: provider.anthropic
type: provider
title: Anthropic
brief: >-
  Cloud models reached with the user's own key, with constrained decoding against a schema. Two
  differences shape the adapter: the current API version rejects sampling parameters for every model,
  and the newest models reject a forced tool call, so automatic choice with a strict schema is used.
aliases: ["Anthropic", "Claude", "Messages API"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://platform.claude.com/docs/en/api/migration-2026-10-21", read: 2026-11-11 }
  - { url: "https://platform.claude.com/docs/en/agents-and-tools/tool-use/define-tools", read: 2026-11-11 }
  - { url: "https://platform.claude.com/docs/en/build-with-claude/structured-outputs", read: 2026-11-11 }
  - { url: "https://platform.claude.com/docs/en/cli-sdks-libraries/libraries/openai-sdk", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What it supports

Strict schemas, per tool and for the response format, enforced by constrained decoding on the
provider's side. A request may carry up to twenty strict tools and twenty-four optional parameters,
and the first request compiles a grammar that is then cached for a day, so a stable action schema is
also the cheapest one.

Tool calls and their results are separate blocks in the conversation rather than a side channel,
which the adapter maps onto Fire's one action per call.

## Limits

Numeric bounds in a schema are ignored here: no minimum, maximum or minimum length. Fire checks every
range in its own validator instead, which keeps one action schema valid across all providers.

The API version of 2026-10-21 rejects temperature, top_p and top_k with an error even when they
carry their default values, so the adapter sends none of them. On the current flagship models,
requiring a tool call also returns an error; the working combination is automatic tool choice with a
strict schema. A model with no row in `providers/capabilities.yaml` is treated that way as well.

## Notes

A layer that accepts the other common request shape exists but is described by the provider as not
production-ready, and it ignores the strict flag, so Fire speaks this provider's own interface
instead. A model whose forced-tool behaviour has not been checked is not assumed to support it:
absence from the capability file means no record, not a yes.
