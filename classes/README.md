# classes/

The hardware class taxonomy.

| File | Schema (`schema/1/`) |
|---|---|
| `rules.yaml` — usable model memory, tiers, families and tags that Fire derives the profile summary from | `class-rules.schema.json` |
| `cards.yaml` — the memory bandwidth a graphics card's maker rates it for, keyed by the card's PCI ids; Fire lays the figure of the row that answers for the best device over the probe's facts as `summary.best_device_rated_bandwidth_gbps` (spec K14, §3) | `class-cards.schema.json` |
| `<family>.md` — one article per class family (`class.<family>`), sections `What defines it`, `What runs well`, `Limits`, `Notes` | `article-class.schema.json` |

Changes here need two reviewers.

## Adding a card to `cards.yaml`

Read the maker's own page for the part on the day, and cite it on the row. Take the device ids from the PCI ID
repository at a commit, and move the file's own `sources` entry to that commit. A row states only what a page it
cites prints: the memory type, the bus width, the data rate, the bandwidth. Where the maker of the graphics
processor prints no data rate, a board maker's specification of a card of that name may give it (`basis: reported`,
and the `note` says whose). A laptop part is a row of its own with `form: laptop`, or no row. The file's header
says how a row answers, what one id for several parts means, which cards are covered and which are owed; keep
that list true in the same pull request.
