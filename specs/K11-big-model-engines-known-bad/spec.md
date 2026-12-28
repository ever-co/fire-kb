# K11 — The big-model engines, more builds, the known-bad register and tuning notes

This spec covers the two engines for models larger than the machine's card memory (Strata and Colibri), the
published builds of whisper.cpp and stable-diffusion.cpp beyond the Windows processor build, the known-bad
register (fix articles, and `known_bad` on engine articles), tuning notes for llama.cpp, and TensorFold's pin.
Decisions are `D-K11-n`; what an engine needs from Fire that Fire does not have is a request, `R-K11-n`. The
detail of each part is its entry in `DECISIONS.md` (K-35 to K-41).

Status: written. **Almost nothing here has run** (§4): Colibri, Strata and TensorFold are
`status: experimental`, every recipe variant but whisper.cpp's Linux processor build is `derived`, and every
figure an engine does not publish is a proposal.

## 1. Scope

In: `engines/colibri/`, `engines/strata/`, more variants and pins for `engines/whisper-cpp/` and
`engines/stable-diffusion-cpp/`, `fixes/`, `known_bad` on engine articles, `tuning/llama-cpp.md` and one
guide, `engines/tensorfold/` at its pinned release, the pins of all of these, and the guide of D-K11-11.

Out: Fire's code; model entries for Colibri and Strata; a Python runtime article; the mainstream engines (K12).

## 2. Decisions

**D-K11-1 — Experimental, derived, read at the pinned release.** An article pins the newest release that was
not a prerelease on the day it was read; its sources are the publisher's files at that release's tag and the
release's own assets.

**D-K11-2 — A pin is the hash the publisher states, and an archive is read, never run.** The release API's
digest, with the publisher's checksum file or signed feed beside it where one exists. An archive's layout and
what its programs ask of the system are read as data: small archives once into memory, a zip by range
requests on its central directory, a large tar by its first megabyte where that holds a list of its files.
No archive of hundreds of megabytes is fetched whole to be read. Nothing is unpacked to disk or started.

**D-K11-3 — `install` only, until Fire can serve.** Colibri's and Strata's HTTP servers are Python programs
and a model either loads is a folder or several files. So neither has a `serve`, no model entry names them,
and no plan lists them (the rule of K-19). An `install` variant is written where the archive is whole by
itself and one program of it can be started with a known result: for Colibri a bare start that ends with
status 1 and its own words, for Strata `--version`.

**D-K11-4 — A build its own publisher never ran is not offered.** Strata's two packages for the gfx1030 to
gfx1032 cards say so in their own records; their sizes and digests are recorded, and no variant uses them.

**D-K11-5 — Nothing is built on the user's machine.** Fire never builds from source on a user's machine. Where
a publisher ships no program for a system or a backend, there is no variant, and the article says so. A variant
that cannot be written for a reason on Fire's side is "owed", with the request that would unblock it.

**D-K11-6 — A card build is offered even where the install cannot prove the card is used**, for whisper.cpp
and stable-diffusion.cpp, whose servers list no devices. The alternative is no speech or image engine on any
machine with a card. Each such variant says what it does not prove.

**D-K11-7 — `known_bad` is not a ban on an engine.** A fix article's `applies_to` is a predicate over a
machine; a known-bad combination is one build, setting or file on that kind of machine. The install
variants' conditions keep a bad build off a machine; the entry says why.

**D-K11-8 — A cause is cited; a field report is marked.** Each fix article's cause is read from a primary
source. Where it also says a combination was seen to fail, its Notes say that is reported and not reproduced.

**D-K11-9 — Tuning guidance is prose until it is a parameter.** `tuning.llama-cpp` keeps the one knob a
tuning can vary (K-31); the rest is its Notes and a guide.

**D-K11-10 — A pin moves only with its article read again at the new tag.**

**D-K11-11 — PolyStrata is a guide, not an engine entry.** It is in the knowledge base named like any engine
Fire runs, with its repository and publisher. Its one prebuilt file is two Windows programs with no server, no
CUDA runtime and no checksum its publisher states, so no `install` variant would be whole by itself (D-K11-3),
and an engine article would be offered by Fire as it stands (K-34). The guide `guide.next-engine-polystrata`
holds what a later article needs, and the rule that any recipe keeps its refusal-removing projection and
`--tail-skip` off (`DECISIONS.md` K-41).

## 3. Requests to Fire

| Id | Request | Where |
|---|---|---|
| R-K11-1 | an unpack that lays one archive over another, replacing named files | K-35 |
| R-K11-2 | a Python interpreter as a program, a script as its argument, across two subjects' folders | K-35, K-36 |
| R-K11-3 | a model folder made by a step from the stored file; a build of several files | K-35, K-36 |
| R-K11-4 | a fit rule per engine: what must fit when experts are read from disk | K-35 |
| R-K11-5 | facts: `bmi2` among `cpu.isa`; a named shared library's presence | K-35 |
| R-K11-6 | a signed feed as a pin's source, or the level's meaning stated | K-36 |
| R-K11-7 | an AMD card's gfx target on Windows as a fact | K-36 |
| R-K11-8 | a program path per system and architecture, or an unpack that drops one top folder | K-37 |
| R-K11-9 | a proof that a card build runs on the card | K-37 |
| R-K11-10 | a device selector for whisper.cpp's and stable-diffusion.cpp's servers | K-37 |
| R-K11-11 | a known-bad combination's subject narrower than the engine | K-38 |
| R-K11-12 | serve parameters a tuning can vary | K-39 |
| R-K11-13 | a model entry's tensor types as data, checked before a load | K-39 |
| R-K11-14 | a result row says which drafting was on | K-39 |
| R-K11-15 | an engine's switches that must stay off, as data: stated on the article, refused in a recipe or a service definition by the validator, shown in the plan review, and never a tuning candidate | K-41 |
| R-K11-16 | an engine whose prebuilt programs belong with one commit of its source tree: a source archive at a commit as a pin, or the same rule D-K11-5 sets for builds | K-41 |

Fire's answer to each request (taken, changed or declined, and the decision of Fire's that carries it) is in
Fire's `specs/README.md`, under "The knowledge base's requests (K11 … K14)".

## 4. Not proved on hardware

Every variant but one: whisper.cpp's Linux processor install has recorded runs behind it (K-54). Each of the
others waits for a test machine of its kind; the machines each part needs are listed at the end of its
`DECISIONS.md` entry.
