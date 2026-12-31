# K21 — Signed local setup on Fire Live

**Requested 2026-12-15.** A single offline image should start the setup brain on a supported
graphics card without an extra vendor toolkit. A failed acceleration attempt must leave a
processor path. This specification owns the data and release checks. Fire F22 owns execution.

## D-K21-1 — Backward-compatible service definition

The optional source `brains/live.json` is the service definition for the short-lived setup
server. A release carrying it includes `files/brains/live.json` with its ordinary manifest
hash, size and expiry. The schema-major-1 indices retain their existing shapes. A reader
with no support for this file can ignore it. A reader that needs it must use only a verified
release, and must leave the processor-independent KB defaults usable on missing or invalid data.
The file is also an input to the brain evaluation digest. Editing it invalidates a prior run.

## D-K21-2 — Assets, policy and execution

A brain row binds one catalogue-local brain to its existing GGUF pin, a maximum count of
offloaded layers and a conservative memory reserve. The ordered rows allow an optional
smaller model. Presence alone grants no permission to fetch or run a model. Apply the
catalogue's minimum machine, license and download checks. No file contains a key, a path
from a user, an alternate host or a second set of weights.

Version 1 targets Linux x86-64. The Vulkan variant names the already pinned llama.cpp
Vulkan archive. The processor variant uses the existing sidecar archive and does not probe
a GPU. Each has a relative executable and an argument vector. Substitutions occupy whole
arguments. The host resolves only to the loopback interface and the port is locally assigned.
The model is a verified file and its alias is its artifact id. The Vulkan probe supplies a
validated device and a bounded layer count. Executables are launched directly, with no shell.

The runtime reviews the graphics API version, rejects software devices, confirms the chosen
device is enumerated and budgets GPU memory. If the check or first constrained turn fails,
it must release the failed server before using the CPU variant. The supplied 8,192-token,
one-slot context is a starting point for the setup phase. Stop it before measuring the
workload. An ordinary engine recipe stays separate from this transient setup server.

## D-K21-3 — Validation and acceptance

- Validate the object and vectors against `schema/1/live-brain.schema.json`. Reject unknown
  fields, missing processor fallback, bad placeholders, absolute paths and traversal.
- Resolve local brain identities and exact weight pins. Check a matching runtime install
  variant fetches and unpacks each archive and checks its executable. Reject unknown or
  mismatched pins and duplicate brains. Do not silently package an unvalidated launch file.
- Validate the regular and test catalogues. Compile, sign with a development key outside
  the checkout, verify, extract and compare the file in the bundle. Tampering must fail.
- A real GPU and a real CPU must each answer a constrained request before the live feature
  can claim hardware support. Until then both launch paths are derived.

## D-K21-4 — Eligibility follows the model

The ordered variants can include several servers for a backend. The tuple of operating
system, architecture, backend and artifact must be unique. A variant can restrict itself
to a nonempty `models` list of distinct GGUF pins named by this definition's local brains.
Omitting the field means all its local brains. A processor fallback must cover each model.
For each covered brain the server must still resolve through its own reviewed recipe.
The image carries one default model with its first suitable Vulkan and processor servers.
This keeps an installable engine without a compatible launch contract out of setup.

The [Colibri pin](../../engines/colibri/article.md#limits) needs an import and launcher.
The [Strata pin](../../engines/strata/article.md#limits) lacks its separate HTTP launcher.
Neither install recipe is a verified server for the dense
[4B GGUF](../../models/qwen3-5/qwen3-5-4b.md). The variants of this release stay unchanged.

## D-K21-5 — A diagnostic and a real plan ask different questions

The shared [PLAN prompt](../../agent/prompts/plan.md) applies to every setup brain.
When Fire sets the synthetic `check` slot and requests the first candidate, return
that candidate's identifier in a proposal. This tests instruction following with no
machine facts. A sentence inside a data block cannot switch a real plan into that mode.

For a real slot Fire already filtered the shortlist. A row can consist of its identifier
alone. The remaining bytes on each device already account for the candidate and reserves.
The brain should use the first eligible row unless a concrete constraint changes the
decision. A refusal needs evidence for the entire shortlist and its chosen reason.
Questions, actions and identifiers still come from Fire's allowed set.

The signed bundle test checks the template contract. The evaluation inputs digest
changes with the template. Repeat the instruction check, planning and abstention cases
and injection tests before drawing conclusions about any model's quality.

## D-K21-6 — Unattended downloads require explicit permission

Every Live model and every processor or Vulkan archive must list a download URL and
declare `gated: false`, `requires_acceptance: false` and `restricted: none`. Reject
missing or ambiguous declarations at validation time, including on alternate servers
and model-specific variants. The image builder and the offline runtime both need this
permission. Ordinary interactive installation retains its existing consent checks.

## Evidence and bounds

Read on 2026-12-15. The [Qwen configuration](https://huggingface.co/Qwen/Qwen3.5-4B/blob/main/config.json)
and [MiniCPM configuration](https://huggingface.co/openbmb/MiniCPM5-2B/blob/main/config.json)
list 32 and 42 hidden layers respectively. The 2 GiB and 1 GiB memory reserves are proposed
safety margins, not measured allocations. Qwen's [model entry](../../models/qwen3-5/qwen3-5-4b.md)
estimates the recurrent state in addition to the attention cache. The
[server interface](https://github.com/ggml-org/llama.cpp/blob/b12287/tools/server/README.md)
documents the launch options. The CPU and GPU builds come from the
[same release](https://github.com/ggml-org/llama.cpp/releases/tag/b12287). The existing
[Linux Vulkan recipe](../../engines/llama-cpp/recipes/install.yaml) supplies the compatibility
floor. Context and decoding choices follow the [constrained evaluation](https://github.com/ever-co/fire/blob/d6955f6fe9d44023c628219f1842a40b852902a0/specs/F09-agent-loop/spec.md#193-the-record-of-minicpm5-2b-on-a-processor).
