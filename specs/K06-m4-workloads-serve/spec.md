# K06 — Serving the agent and coding workloads, and the runtimes the engine loads (M4)

K05 gives Fire two workloads that need more than one sequence and tool calling (`coding`, `agent`: a
working window of 64 Ki tokens shared by two sequences, `requires_tools`), and Fire's F06 D-F06-47a
settles what a plan for them means: one cache of `plan.context` tokens that both sequences share. A
serve recipe whose `sequences` range is 1 to 1 refuses every such plan, and an install recipe without
a variant for them leaves out the two system runtimes the engine's builds load. This spec answers the
three requests for both:

- `R-K05-1` (Fire's `AR-F06-6`): serve two sequences on one shared cache, and pass what tool calling
  needs;
- `R-K05-2` / `R-K01-6`: install the Visual C++ runtime on Windows and the Vulkan loader on Linux where
  the probe says they are missing (Fire's F02 D-F02-56), written to K04's rules.

A spec of its own beside K05 (what a model is for) and K04 (what a recipe may say): its subject,
what the engine is started with and what it needs on the system, is neither's. Decisions are
`D-K06-n`, requests `R-K06-n`. The engine is read at the pinned build `b12287` as text (2026-11-16;
github.com/ggml-org/llama.cpp, `raw.githubusercontent.com/ggml-org/llama.cpp/b12287/<path>`); nothing
is run for it. Line numbers are at that tag.

## 1. Scope

In: `engines/llama-cpp/service.yaml`; `engines/llama-cpp/recipes/{install,serve,verify}.yaml`;
`engines/llama-cpp/article.md`; `artifacts/` (the Visual C++ redistributable); `policy/hosts.yaml`
(Microsoft's download host); `agent/reasons.yaml`; `guides/memory-planner.md`; `DECISIONS.md`.

Out: Fire's code (requests below); the schema (§2 to §7 need no shape of their own; §10's buffer term
is the one this spec asks for); the GPU vendors' own Vulkan drivers (§6); Windows' Vulkan loader, which
every GPU driver installs.

## 2. Two sequences on one shared cache (`R-K05-1`)

**D-K06-1 — The server is started with `--parallel {sequences}` and `--kv-unified`, and `sequences`
reaches 2.** `--kv-unified` is passed always, beside `--parallel`; the `sequences` range of the serve
and verify recipes is 1 to 2.

What the source says:

| What | Where (b12287) |
|---|---|
| `-np, --parallel N`: the server's number of slots; `-1` is automatic, `0` is refused | `common/arg.cpp:2513-2524`; default `-1` for the server, `arg.cpp:1373-1374` |
| An automatic count is 4 slots on a unified cache | `tools/server/server.cpp:126-131` |
| `-kvu, --kv-unified`: one KV buffer shared by every sequence; off unless the count is automatic | `arg.cpp:1695-1702`; `common/common.h:594`; `tools/server/README.md:170` |
| Both reach the context's parameters | `common/common.cpp:1742` (`n_seq_max = n_parallel`), `1769` (`kv_unified`) |
| The context is padded to 256; with a unified cache each sequence may reach all of it, otherwise `n_ctx / n_seq_max` | `src/llama-context.cpp:426-442` |
| A full-attention cache holds `n_ctx_seq` cells per stream, and there is one stream when unified, one per sequence otherwise | `src/llama-model.cpp:3393`; `src/llama-kv-cache.cpp:85`, `233-234` |
| A slot's reach is that per-sequence context, capped at the training context; `/props` reports it | `tools/server/server-context.cpp:5089-5097`, `5274`, `5694-5704` |

So the full-attention cache costs the same `n_ctx` cells either way, and the option decides how far one
sequence reaches: all of the plan's context when shared (Fire's meaning, D-F06-47a), half of it with two
separate streams. Without `--kv-unified`, `--parallel 2` would serve each sequence half the plan's
window.

*At one sequence* the option allocates the same: one stream either way, `n_ctx_seq = n_ctx` either way,
the sliding cache the same size (`llama-kv-cache-iswa.cpp:73` with `n_seq_max = 1`). It does turn on the
engine's probe for a flash-attention path over each sequence's own cells (`llama-context.cpp:400-410`,
`720-724`), which falls back where the backend lacks it, and which is the path of the server's own
default (`server.cpp:126-131`). Passing it always keeps one definition with no branch; a conditional
argument would need a boolean fact of the plan that does not exist. The M3 measurements were taken
without it; the next recorded run shows whether anything moves.

*When the two together fill the cache.* A decode that finds no room purges an idle slot's cache and
retries (`server-context.cpp:1914-1935`, `4762-4765`), so the idle conversation's next turn is read in
full; if both slots are busy, both requests end with "Context size has been exceeded"
(`server-context.cpp:4726-4758`). That is what "64 Ki shared by two" means on this engine.

*The verification proves the shared cache.* `verify`'s `context-applied` asks that `/props`'
`default_generation_settings.n_ctx` (the slot's reach) is at least the plan's context, and
`sequences-applied` that `total_slots` equals the plan's sequences. A server started with two separate
streams would report half and fail the first.

**D-K06-2 — How two sequences are counted, term by term, against what the engine allocates.** Fire's
estimator (`crates/fire-estimate/src/memory.rs` `kv_bytes_shared`, `plan_memory_for`;
`buffers.rs` `size`; F06 D-F06-47a) and the engine at b12287, for `n` sequences on one shared cache:

| Term | The engine | Fire | |
|---|---|---|---|
| Full-attention cache | one stream of `n_ctx` cells (above) | `context` tokens, once | equal |
| Sliding cache | `min(n_ctx, n_swa × n + n_ubatch)` cells, padded to 256 (`llama-kv-cache-iswa.cpp:73`) | `min(window × n, context)`, and the article's `sliding_batch` term | equal with the term: without it Fire is short by the physical batch, 512 cells per sliding cache, at one sequence as at two (R-K06-2; §10, D-K06-8) |
| Linear state | `max(1, n_seq_max)` cells × (1 + `n_rs_seq`) (`llama-model.cpp:3285`, `3398`; `llama-memory-recurrent.cpp:102-104`); `n_rs_seq` is set only for drafting (`common.cpp:1743`) | `state_bytes_per_seq × n` | equal (the entries' state leaves out the convolution row, K-20) |
| `checkpoints` | at most `--ctx-checkpoints` per slot (`arg.cpp:1669-1675`), one slot per sequence | `snapshots_per_sequence × snapshot × n` | equal |
| `logits` | `n_vocab × max(n_outputs, n_seq_max)` floats (`llama-context.cpp:2639-2664`); the server caps outputs at `n_parallel` × (1 + drafted) (`server-context.cpp:62-67`; `common/speculative.cpp:2905-2914`) | `bytes_per_vocab_entry × rows_per_sequence × vocab × n` | equal: counted for one sequence only, Fire would be short by one row per further sequence, about 1 MiB (R-K06-1; §10) |
| `scratch` | the worst-case graph is reserved for `n_seq_max` sequences (`llama-context.cpp:816`, `923`) | a fixed 0.5 GiB proposal | not sized by anyone; stays a proposal |

The knowledge base's terms keep their numbers: `snapshots_per_sequence: 1` is per slot, which is per
sequence; `rows_per_sequence: 1` says per sequence, and the multiplication is Fire's to do. No term
stands in for a gap in Fire: a fixed term in place of the `n_ubatch` cells of a sliding cache would be
wrong for every model without one, so the batch is a term per sliding cache (§10, D-K06-8).

*Worked example*, Qwen3.5 9B at 65,536 tokens, two sequences, 16-bit cache: full cache 8 × 2 × 4 × 256
× 2 = 32 KiB a token, 2 GiB once; state 48 MiB × 2; one checkpoint per sequence, 48 MiB × 2; logits
0.95 MiB × 2; scratch 0.5 GiB. Gemma 4 12B at the same: full cache 1 GiB; its 40 sliding layers
320 KiB a token, 640 MiB for two windows of 1,024 and 160 MiB for the batch (800 MiB, as the engine
allocates); checkpoints 320 MiB × 2.

## 3. Tool calling

**D-K06-3 — `--jinja` is passed, and every pinned build's own template serves tool calls.** The
server takes `tools` and a `tool_choice` other than `auto` only with the Jinja engine
(`tools/server/server-common.cpp:1377-1383`; `tools/server/README.md:236`, `1521`), which is on by
default at b12287 (`common/common.h:668`; `arg.cpp:3707-3714`). It is passed anyway: tool calling is
a floor of two workloads, and a later pin that changed the default would drop it without a word. No
`--chat-template-file` is needed: the server reads the model file's own template
(`server-context.cpp:1701`; `common/chat.cpp:913-928`, the model's `tokenizer.chat_template` and its
`tool_use` variant where it has one), and the pinned build picks a dedicated parser for each family's
template from its text (`common/chat.cpp:1286-1312`, `1415-1449`, `1466`).

Every model in the catalogue states `capabilities.tools: true`. The template of each pinned GGUF
repository, read from the model host's API at the pinned revision (`/api/models/<repo>/revision/<sha>`,
`gguf.chat_template`; text, 2026-11-16), and the handler the pinned build gives it:

| Builds | Template (SHA-256, first 12) | Handler at b12287 |
|---|---|---|
| Qwen3.5 2B, 4B, 9B (`unsloth/*`) | `7f0e529032c2` | Qwen3-Coder XML calls (`chat.cpp:1441-1449`) |
| Qwen3.5 122B-A10B | `e60df41481b6` | the same |
| Qwen3.6 35B-A3B | `55d4931433fe` | the same |
| Qwen3.8 27B | `12827f24b742` | the same |
| gpt-oss 20B, 120B (`ggml-org/*`) | `a4c9919cbbd4` | GPT-OSS channels (`chat.cpp:1308-1312`) |
| Gemma 4 12B, 26B-A4B (`ggml-org/*`, Google's QAT builds) | `ae53464bf3be` | Gemma 4, the current template, not the legacy workaround (`chat.cpp:1415-1424`) |

*Not proved on hardware:* no tool call through Fire is recorded. The first recorded run with a
request that names a tool proves it; the verification that forces one (`tool_choice: required`), for
a plan that needs tool calls, is spec K15's (D-K15-12).

## 4. The Visual C++ runtime on Windows (`R-K05-2`, `R-K01-6`)

**D-K06-4 — A second variant for each Windows build, one priority above it, where the runtime is
missing; it runs Microsoft's redistributable as an administrator.**

*Why there is no way without an administrator.* Every program and library of every Windows archive
imports `VCRUNTIME140.dll` and `MSVCP140.dll` (and the x64 ones `VCRUNTIME140_1.dll`), and none of the
archives holds them (K01 §2, from the import tables). Microsoft allows the DLLs to be placed beside
a program, but documents taking them from a Visual Studio installation's redistributable folder, and
limits redistribution of the package and of the individual DLLs to licensed Visual Studio users
([Redistribute Visual C++ files](https://learn.microsoft.com/en-us/cpp/windows/redistributing-visual-cpp-files),
read 2026-11-16). Microsoft publishes no archive of them that Fire could pin and unpack beside the
engine. So the only way is the redistributable, which installs machine-wide and asks for an
administrator. Whether Ever, as a Visual Studio licensee, should publish such an archive is not
decided (Q-K06-1); with it, a variant without elevation would come at the same priority and Fire would
take it (Fire's D-F04-102).

*The variants.* For each of `windows-x64-cpu`, `windows-x64-vulkan`, `windows-x64-cuda13`,
`windows-x64-cuda12`, `windows-arm64-cpu`: a twin `<id>-vcrt`, the same `when` plus
`os.runtimes.vc_runtime.status eq missing`, priority one above, the same backend, archives and
verification, with two steps before them: `fetch` the redistributable and run it (`installer`,
`/install /quiet /norestart`). The plain variant stays as it is: on a machine where the runtime is
present, or the probe does not say, it is the one selected. A twin one above is how it is selected where
both match (Fire's D-F04-8: the highest priority wins; at one priority Fire would take the one that needs no
administrator, which fails without the runtime). The validator's `C03_ELEVATED_PREFERRED` is answered
by `why_elevated` on the installer step: `reason.vc-runtime-system-wide`.

*Exit codes* ([Windows Installer error codes](https://learn.microsoft.com/en-us/windows/win32/msi/error-codes),
read 2026-11-16): 0 done; 3010 done, restart needed (`ERROR_SUCCESS_REBOOT_REQUIRED`); 1638 another
version of the product is installed (`ERROR_PRODUCT_VERSION`): the redistributable does not
install over a newer one and returns an error (Microsoft's redistribution page) — taken as done, and the
install's own `--version` and `--list-devices` steps prove the DLLs load.

*Not undone.* A machine-wide runtime other programs come to rely on is not removed by an undo (Fire's
D-F04-82): the step is `irreversible`, which the compiled index also states (K04, D-K04-8), and the
review says so before consent.

*The pin, and how it is kept.* Microsoft's permalinks (`aka.ms/vc14/vc_redist.x64.exe`,
`…arm64.exe`, on [the latest supported downloads page](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist),
read 2026-11-16) move with every release and cannot be a pin. Each resolves to an address on
`download.visualstudio.microsoft.com` of the form `/download/pr/<id>/<SHA-256 in upper case>/<file>`:
the file's own digest is in its path, so the address names one file. That address is the pin, its
digest the one in the path, which the package manifest of the same version in `microsoft/winget-pkgs`
states too, and its size the server's `Content-Length` (a `HEAD` request; nothing is downloaded for it).
14.52.37029.0, released 2026-11-06:

| Pin | Bytes | SHA-256 |
|---|---|---|
| `vc-redist.14.52.37029.win-x64` | 18,863,624 | `9c02c9ed120f671b900e6b9471d890e3b2414117a7e53f4ae2e855466fa2b7c9` |
| `vc-redist.14.52.37029.win-arm64` | 11,967,280 | `3c81bcf5b06156858362400d7066f65ece38e8accb5e687fc65bef5735f31ffc` |

Moving it is a reviewed change, as moving the engine's pin is: read the permalink's target, check it
against the manifest of that version, write both pins. `aka.ms/vs/17/release/…` resolves to an older
file of the Visual Studio 2022 line and is not used.

`download.visualstudio.microsoft.com` is in `policy/hosts.yaml` as a download host whose immutable path
is that form (a GUID, 64 hexadecimal digits, a file name): a **second reviewer** (CONTRIBUTING.md).

*Licence.* Microsoft's own terms for the runtime, which the installer shows: named
`custom:Microsoft Visual C Runtime licence terms` (the field's pattern has no `+`). Not an open-source
licence; it does not restrict what the result is used for; no account and nothing to accept before
the download. Fire does not redistribute it: each machine fetches it from Microsoft.

## 5. The Vulkan loader on Linux (`R-K05-2`, `R-K01-6`)

**D-K06-5 — A variant per distribution release where the loader is missing, through the system's
package manager.** The Vulkan builds load the system's `libvulkan.so.1` (K01 §2). Where it is absent the
probe says `os.runtimes.vulkan_loader.status: missing`, and every card's `backends.vulkan: missing`
(Fire's F02 D-F02-16, D-F02-56). The plain Vulkan variants ask for `backends.vulkan eq ok`, so without
these variants such a machine has none.

*The variants.* `linux-<arch>-vulkan-loader-<distro><release>`: the plain Vulkan variant's `when`
with `backends.vulkan eq missing` in place of `ok` (so the two are provably exclusive), plus
`os.runtimes.vulkan_loader.status eq missing`, the package manager (`os.package_managers has apt` or
`dnf`), `os.distro` and `os.distro_version`; priority 60, as the plain one; steps: a `pkg` step, then
the plain variant's. The package is at the version of the distribution release's own repository
(the release pocket, frozen at release), never an update that a later update removes:

| Release | Manager, package | Version | Source (read 2026-11-16) |
|---|---|---|---|
| Ubuntu 22.04 | apt, `libvulkan1` | `1.3.204.1-2` | Launchpad, `vulkan-loader` in `jammy`, Release pocket |
| Ubuntu 24.04 | apt, `libvulkan1` | `1.3.275.0-1build1` | `noble`, Release |
| Ubuntu 26.04 | apt, `libvulkan1` | `1.4.341.0-1` | `resolute`, Release |
| Debian 12 | apt, `libvulkan1` | `1.3.239.0-1` | Debian's archive (`madison`), `bookworm` |
| Debian 13 | apt, `libvulkan1` | `1.4.309.0-1` | `trixie` |
| Fedora 44 | dnf, `vulkan-loader` | `1.4.341.0-1.fc44` | the release repository, `releases/44/Everything` |
| Fedora 45 | dnf, `vulkan-loader` | `1.4.350.0-2.fc45` | `releases/45/Everything` |

x86-64 has all seven; 64-bit ARM the five whose C library meets its build's 2.38 (not Ubuntu 22.04,
2.35, nor Debian 12, 2.36). Every one keeps the plain variant's `os.libc_version` floor. Fedora 43 is
left out: its life ends on 2026-12-02 (Fedora's release schedule), and a recipe holds at most 32
variants (`recipe.schema.json`), which the install recipe nearly fills (31). A release not listed
gets no variant and its plan says so.

*The serve and verify recipes* have the same twin without the distribution (`linux-<arch>-vulkan-loader`:
`backends.vulkan eq missing`, the loader `missing`), because a plan is made before anything is
installed and their plain variants ask for `ok`.

*Elevation.* `pkg` is S3 (K04); the loader goes in the system's library folder, which only the package
manager, run as an administrator, writes: `why_elevated: reason.vulkan-loader-system-package`. There is
no variant without elevation: the engine's archive does not carry the loader, and a loader in Fire's
own folder would need a loader variable Fire does not give a program (K-21). Unlike the Windows
runtime, `pkg` is undone: Fire removes what the install added (Fire's D-F04-81).

*Licence.* The loader is Apache-2.0 (Khronos' `Vulkan-Loader`), from the distribution's repository; a
`pkg` step names no pin, so the licence is in the variant's comment.

## 5a. The engine off the network (`KR-62`)

**D-K06-6 — Every managed service states `hardening.network`, and `llama-server` states `none`.** Fire's
F10 D-F10-65 asks a start for `none` where a definition states nothing on Linux and macOS and adds no
firewall rule on Windows, so an unstated network means two things; KR-62 asks the knowledge base to
state it on every managed service.

- *The rule.* `C02_SERVICE_NETWORK`, an error: a `managed` definition without `hardening.network`.
  A validator rule and not a schema `required`, so the schema's contract points (Fire's drift test) do
  not move. Fixture `c02-service-network-unstated`; the valid base states `none` on both of its
  definitions.
- *`llama-server` states `none`.* It listens on its port and connects nowhere, read at b12287:
  `--offline` stops every download (`common/arg.cpp:3968-3974`, applied at `698`), and the model is a
  local file (`--model`). What could reach out is off unless an option the definition does not pass turns
  it on: built-in tools and MCP servers (`common/common.h:706-711`; `arg.cpp:3462-3476`), the MCP proxy
  (`common.h:697`), the peer-to-peer tunnel (`common.h:661`). The server fetches a remote image only for a
  model with a projector (`tools/server/server-common.cpp:1222-1240`, refused first at `1292-1295`), and no
  projector is pinned. Fire then confines it: Landlock on Linux, a profile on macOS, and on Windows an
  outgoing block rule of the firewall (an S3 action with a grant; without one the review says the network
  is not confined, Fire's D-F10-68, D-F10-69).

## 6. What the variants do not do

- **The GPU's Vulkan driver.** The loader finds a card through its vendor's Vulkan driver. NVIDIA's
  driver ships its own; AMD and Intel cards on Linux use Mesa's (`mesa-vulkan-drivers` on both
  families), which a minimal install may lack. The probe cannot tell before the loader is there, so
  the plan is offered and the install's `--list-devices` step (it must list `Vulkan0:`) stops it
  before any model is fetched; an undo removes the loader again. Mesa's drivers are not installed by
  these variants: their version moves with the system's graphics stack, unlike the loader's.
- **Windows' Vulkan loader.** Every current GPU driver installs `vulkan-1.dll` (K01 §2).
- **A grant.** Each of these variants is S3; under the default grant (S2) Fire does not select it and its
  plan holds the variant below it, and the review offers the grant (Fire's D-F04-102).

## 7. Requests

| Id | To | What |
|---|---|---|
| KR-62 | from Fire (engine supervision, F10 D-F10-65) | Every `managed` service definition states `hardening.network`, held by a validator rule. Answered by D-K06-6. |
| R-K06-1 | Fire (F06, `buffers.rs`) | Multiply a term of `rows_per_sequence` by the plan's sequences, as D-F06-47a does the state, the windows and the snapshots: the engine keeps one output row per slot. About 1 MiB per further sequence. Answered: §10. |
| R-K06-2 | Fire (F06) and the schema | The engine keeps a physical batch (512 cells) more than the windows in each sliding cache, at every count of sequences. A fourth buffer shape, a number of tokens added to each sliding group's cache (`tokens_per_sliding_cache: 512`, sized at the group's cost per token), lets the engine's article state it. For Gemma 4 12B the gap is 160 MiB; for gpt-oss 12 MiB. Answered: §10, D-K06-8. |
| R-K06-3 | Fire (F02/F10, device selection) | Found by `fire plan`: on a machine with more than one card and no Vulkan loader, a selector that needs the card's Vulkan UUID refuses the serve (`DEVICE_NOT_SELECTABLE`), because the UUID is read through the loader. Read it at the start, after the install put the loader in place (the definition reads the loader's list at every start), or match the card by its bus address there. One card needs no selection and plans. Answered: §10. |
| R-K06-4 | Fire (F04 D-F04-8, D-F04-102) | Found by `fire plan`: where the only variant that applies needs a grant above the default, a refusal that reads `VARIANT_NONE` ("no variant applies") hides it; Fire's D-F04-102 says the review names the variant and the grant (`CLASS_NOT_ALLOWED`), as it does where a lesser variant is selected instead. Answered: §10. |
| Q-K06-1 | the maintainers | Should Ever publish the Visual C++ runtime DLLs as an archive beside the engine (Visual Studio's redistribution terms), so that Windows needs no administrator for them? Not decided. |

Fire's shapes cover everything else: `pkg`, `installer`, `why_elevated` (Fire's F04 §11), the variant
selection of Fire's D-F04-8 and D-F04-102.

## 8. Tests that prove it

1. `kb validate . --base origin/develop --denylist <list>`: no error; these variants raise the class of
   no other variant; the `C03_SECOND_REVIEWER` notices of the S3 variants.
2. `kb compile`, `kb sign` with a throw-away key, `kb verify`; the key deleted.
3. Fire's planner (`fire plan --intent smartest --workload coding|agent --brain none`) on every
   profile of `eval/profiles/`: where a model with tools fits, the plan is install → serve with
   `--parallel 2 --kv-unified --jinja` → verify, with two sequences in its memory; where none fits, the
   plan is refused with the reason.
4. What-if profiles, written for the test: the recorded Windows machine with the runtime `missing`,
   and a Linux machine with an AMD card and the loader `missing`, planned with a grant of S3: the twin
   is selected with its runtime step; with the default grant, the plain variant, and the review names
   the grant.

**What the plans show.** Planned under `smartest` on 23 evaluation profiles: the 15 that plan `chat`
plan `coding` and `agent`, each install → model → serve (`--parallel 2 --kv-unified --jinja`) →
verify, with `sequences: 2`; the other 8 are refused for `chat`'s reasons (memory, disk, an
unmeasured bandwidth). On a what-if Windows desktop with the runtime missing, `--max-class S3` selects
`windows-x64-cpu-vcrt` (one administrator action, irreversible) and S2 the plain variant with the
grant named; on a what-if one-card Linux server with an old NVIDIA driver and no loader, S3 selects
`linux-x64-vulkan-loader-ubuntu2404` and the serve and verify twins; two cards need R-K06-3 (§10). With
`network: none` (D-K06-6) the server's start is confined by Landlock on Linux, and on Windows with a
grant of S3 the plan adds the firewall rule (`os/firewall`, S3) and the start says
`network: firewall`; without the grant, `FIREWALL_RULE_ABSENT`. A Fire whose recipe types do not hold
`why_elevated` refuses the install recipe as invalid (`RECIPE_INVALID`) and with it every llama.cpp
candidate; it never runs something else (DECISIONS.md K-28).

## 9. Not proved on hardware

Nothing here has run on real hardware. Two sequences on one shared cache and a tool call through Fire
need a recorded run (for the memory, on a test machine with a card); the Visual C++ installer needs a
fresh Windows install (Fire's F02 table); the loader packages wait for a Debian-family and a
Fedora-family test machine. Every one of these variants is `derived`.

## 10. The requests, answered

Fire answers the four requests (its specs F06 §15, F04 §16, F09 §15, F10 §10.4): `R-K06-1` — a term per
vocabulary entry is counted for each sequence (Fire's D-F06-61), with no change here, since
`rows_per_sequence` says so; `R-K06-3` — on several cards a Vulkan build planned before the loader names
its card by the bus address, found there in the loader's list at every start (Fire's D-F04-145,
D-F10-85); `R-K06-4` — a recipe that selects nothing only for want of a grant says `CLASS_NOT_ALLOWED`
and which grant selects which variant (Fire's D-F04-146, D-F09-93).

**D-K06-8 — The batch a sliding cache keeps beyond its windows is a fourth buffer-term shape, stated on the
engine's article** (`R-K06-2`, Fire's D-F06-62). `tokens_per_sliding_cache`, with an optional
`sliding_cache_multiple`: for each `sliding` group of window `w` and `n` sequences, `roundup(w × n + tokens,
multiple) − w × n` cells at the group's cost per token. The llama.cpp article states `sliding_batch: 512, 256,
published` (`src/llama-kv-cache-iswa.cpp:69-73`, `common/common.h:473`, `src/llama-context.cpp:367-369` at
`b12287`). The rounding is stated too: without it gpt-oss would be short 128 cells at one sequence (its window
of 128 and the batch make 640, which the engine rounds to 768). The order across the two repositories:
the schema holds the shape first (`C01_BUFFER_SLIDING` warns where it is used, as `C01_BUFFER_SNAPSHOTS`
does), then Fire's copy of the schema holds it and Fire reads it, and only then does an article state the
term. DECISIONS.md K-29.
