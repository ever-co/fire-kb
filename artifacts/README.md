# artifacts/

The artifact pins: every downloadable thing (engine archive, runtime archive, driver installer, model file, Python
lock, container image, tool, benchmark input) is an entry in `artifacts/<group>.yaml`. Recipes, model entries,
brains and benchmark profiles refer to pins by id only; this is the only place a download URL appears.

A pin names an immutable revision on a host listed in `policy/hosts.yaml`, its size in bytes and its SHA-256
(quote the digest: an all-digit hash would otherwise read as a number). Container images are pinned by digest;
Python locks and benchmark inputs are KB files (`kb_file`) whose size and hash the validator recomputes. Every
pin must be used by something.

A pin that is downloaded states `requires_acceptance`, `gated` and `restricted`: a reader takes an absent value as
not known, never as "no", so leaving one out makes every plan say "not known" about something the author knew. An
archive states its `format` (it is never guessed) and may state `unpacked_bytes` and `entries`, counted from the
archive itself.

Schema: `schema/1/artifacts.schema.json`.
