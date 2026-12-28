---
id: provider.openrouter
type: provider
title: OpenRouter
brief: >-
  A router in front of many providers, reached with one key and the common request shape. Useful when
  a user already holds a key here, with one caveat that shapes the adapter: what a request may rely on
  depends on whichever upstream provider serves it, so Fire assumes only the intersection.
aliases: ["OpenRouter", "router", "model router"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://openrouter.ai/docs/guides/features/tool-calling", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What it supports

The common request shape, so the same adapter serves it, with one key for models from many
providers. Tool definitions have to be sent on every request. An automatic mode routes a request
that uses tools to upstream providers by their tool-call reliability, which is the behaviour Fire
wants when it has no reason to prefer one.

Sampling parameters are accepted, so the adapter sends the values Fire would send to the common
shape.

## Limits

Schema enforcement and the ability to require a tool call both depend on the upstream provider, so
neither is assumed: the capability row for the automatic model sets both to no. The consequence is
that Fire validates the returned action and retries with the validator's message, which is what it
does for every brain anyway.

Because the upstream provider can change between requests, two calls in one run can differ in what
they enforce. A user who needs predictable behaviour is better served by a key for one provider.

## Notes

A specific upstream model reached through this router may well support strict schemas and forced tool
calls. That is a per-model fact, and it belongs in `providers/capabilities.yaml` as its own row once
it has been checked on this path rather than inferred from the upstream provider's own interface.
