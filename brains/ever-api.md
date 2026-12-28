---
id: brain.ever-api
type: brain
title: Ever API brain
brief: >-
  The hosted setup brain, reached with an Ever sign-in and free within a per-account budget. It needs
  no key and no download, so it is the fastest way to start on a machine that cannot host a local
  model; the minimised context of each call leaves the machine.
aliases: ["Ever brain", "hosted brain", "free brain", "sign-in brain"]
applies_to: { fact: network.online, eq: true }
status: active
sources:
  - { url: "https://sebadob.github.io/rauthy/", read: 2026-11-11 }
  - { url: "https://sebadob.github.io/rauthy/config/config.html", read: 2026-11-11 }
  - { url: "https://www.microsoft.com/en-us/security/blog/2025/02/13/storm-2372-conducts-device-code-phishing-campaign/", read: 2026-11-11 }
  - { url: "https://datatracker.ietf.org/doc/html/draft-ietf-httpapi-ratelimit-headers-11", read: 2026-11-11 }
reviewed: 2026-11-19
---

## Strengths

Nothing is downloaded and no key is needed, so a setup can start within seconds of signing in, on
any machine that is online. It is the option to offer when the machine is below the minimum for a
local brain and the user holds no provider key.

Sign-in uses the system browser with a proof-key exchange and a loopback redirect on the desktop, and
the device grant on a command line or a machine with no browser, where the code is shown inside Fire
and the verification link is pre-filled. The code lives five minutes. The refresh token goes to the
operating system's keychain; the access token stays in memory.

## Limits

It needs a network, and it is rate-limited per account with a second key per device, so one account
cannot drive many machines through it. A limit is answered with a retry delay, which Fire treats as
"brain unavailable": the run pauses, the state is on disk, and the user is offered the choice to
continue later, use their own key, or download a local brain. A setup never fails because the free
brain ran out.

Which model serves it, where it runs, and the daily budget per account are not published yet. Its
answers have not been through Fire's evaluation harness for this schema major, so no passing grade
is recorded in the catalogue: an evaluation needs the gateway itself, and none that is not the real
service exists to call (Fire's F08 Q-F08-1), so the record stays owed.

## Licence

Use is governed by the Ever API service terms rather than by a model licence, because the model runs
on Ever's side. Nothing in those terms restricts commercial use of the machine being set up.

What leaves the machine is the minimised context of each call: the profile summary without host name,
user name, serial numbers, network addresses or home paths, the candidate identifiers, the knowledge
base snippets, and the truncated result of the last step. Never a key, never a file's contents, never
the prompts the user later sends to their own models.

## Notes

The device grant is phishable: an attacker can start a flow elsewhere and talk a user into entering
the code, a campaign that has been documented publicly. The mitigations are the ones in use here: the
code is shown only inside Fire's own interface, the scope is narrow, the code expires quickly, and
Fire's sessions are listed and revocable in the user's Ever account.
