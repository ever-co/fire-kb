# drivers/

One GPU vendor's driver on one OS: `drivers/<vendor>/<os>/` holds `driver.<vendor>.<os>`.

| File | Schema (`schema/1/`) |
|---|---|
| `article.md` — `backend_gates` and the sections `What it unlocks`, `When to update`, `When not to update`, `Limits`, `Notes` | `article-driver.schema.json` |
| `recipes/<verb>.yaml` (`update`, `verify`, `rollback`) | `recipe.schema.json` |

Driver recipes that change anything are S3 (or S4 when they reboot): they need a second reviewer
(spec `specs/K15-driver-recipes-proofs`).

What is here (K15, all derived, nothing run):

| Subject | Recipes | What a person does |
|---|---|---|
| `driver.nvidia.windows` | `verify` (S0) | updates by hand: NVIDIA publishes no digest for its installer |
| `driver.nvidia.linux` | `verify` (S0) | uses the distribution's own packages; they move with its updates and kernels |
| `driver.amd.windows` | `verify` (S0) | updates by hand: no digest could be read |
| `driver.amd.linux` | `verify` (S0) | nothing to install: the kernel and Mesa carry it |
| `driver.intel.windows` | `verify` (S0) | updates by hand: Intel prints a SHA-512, and a pin is a SHA-256 |
| `driver.intel.linux` | `verify` (S0) | nothing to install: the kernel and Mesa carry it |

The rules that keep a driver change where a person sees it:

- **A driver is changed only by its own recipe.** No engine's or runtime's recipe installs a driver's pin or
  package (`C03_DRIVER_OUTSIDE_ITS_RECIPE`), and no failed step switches to a driver's recipe, the driver's own
  failed check included (`C02_BAD_ALTERNATIVE`).
- **A pin needs the maker's own SHA-256.** No installer is downloaded to be hashed. Without a pin there is no
  `update` recipe: the article carries the check (`verify`, probes only) and the instruction, in words.
- **Never a downgrade, never a default.** An `update` variant holds the installed version below its pin, repeats
  the article's `never_when` and `prefer_keep_when`, and asks that driver changes were not declined
  (`plan.no_driver_changes`). A derived one is offered with "not yet tested on hardware like yours".
- **`backend_gates`** is the driver from which a backend exists. For a driver that is part of the kernel, the
  version is the kernel's. A build's own condition says more where it needs more.
