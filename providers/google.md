---
id: provider.google
type: provider
title: Google (Gemini API)
brief: >-
  Cloud models reached with the user's own key. A schema-adherence mode and a mode that requires a
  tool call both exist, and sampling parameters are accepted, so the adapter is close to the common
  shape; the differences are in how history and reasoning are carried between turns.
aliases: ["Google", "Gemini", "AI Studio", "Gemini API"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://aistudio.google.com/docs/function-calling", read: 2026-11-11 }
  - { url: "https://aistudio.google.com/docs/pricing", read: 2026-11-11 }
reviewed: 2026-11-13
---

## What it supports

A tool-choice mode that holds the model to the declared schema, and a mode that requires some tool to
be called. Sampling parameters are accepted normally. Function results are sent back as their own
step in the conversation.

The small hosted model of this family is among the cheapest options for a setup run at the published
prices, and a free tier exists, which makes it a reasonable first key for a user who has none.

## Limits

Where the provider does not store the conversation, the full history has to be sent with every
request. Fire sends no conversation history at all — the state machine is the memory and each call
carries only the current state, so this costs nothing here, but an adapter written for a chat
application would notice it.

Reasoning is carried between turns by provider-specific markers that the official client libraries
handle. Fire has no official client library in its language, so whether the reasoning path behaves as
documented through a hand-written adapter is unverified.

## Notes

Whether this provider's compatibility layer for the other common request shape behaves the same way
with tools was not checked, so Fire speaks this provider's own interface. One capability row exists
today, for the small hosted model; others are added when their flags have been checked rather than
assumed from the family.
