# K19 — Content of other projects, used with credit

Others publish recipes, measured speeds and fixes for the machines Fire plans, under licences that let anyone use
them as long as the source is named. The knowledge base could cite such a source only on a derived row of the
prior table, and a release then hid its address (spec K14, §2). This spec lets it use the content of a project
under the MIT, the Apache-2.0 or the CC BY 4.0 licence, and makes the credit a rule with checks: a list of who is credited, a
file that names them, and the address shipped with the data.

Decisions are `D-K19-n`. K14's exception stays for a source that is cited and not credited; this spec adds to it
and changes D-K14-9 and D-K14-10 for credited sources only.

## 1. Scope

In: the credited sources in `policy/citable-sources.yaml`, where their names and addresses are accepted,
`CREDITS.md` and its check, what a bundle carries. Out: the content itself, which comes in its own pull requests;
a source under any other licence, from which only a single fact is taken, with its address; how Fire shows a
credit.

## 2. The rule

**D-K19-1 — A source is credited when the list says so, and only three licences can be.** An entry of
`policy/citable-sources.yaml` with `credit: true` states the licence `MIT`, `Apache-2.0` or `CC-BY-4.0` (D-K19-6); the
schema refuses any other. The entry stands for one repository, the one its `url_prefix` names, or for the `repositories` it lists of
one owner. It never stands for an owner: the same people publish under several licences, so each repository is
named after its own licence was read, in its licence file or, for CC BY 4.0, where the project states it. An address of a repository that is not listed is refused, and so is one
that reaches it from a listed one by a `..` in its path. On a model hub the kind of repository (`datasets`,
`spaces`) stands before the owner and is part of the prefix.

| Field | Credited | Not credited |
|---|---|---|
| `credit` | `true` | absent |
| `url_prefix` | the repository, or with `repositories` its owner | the source |
| `repositories` | the repositories of that owner under this licence | not allowed |
| `names` | other names it is credited by, such as its copyright holder's | not allowed |
| `licence` | `MIT`, `Apache-2.0` or `CC-BY-4.0` | any SPDX expression |
| `cited_in` | not allowed: it may be cited anywhere | the files that may cite it |
| `kind` | optional: the word a derived row's neutral reference carries | required |

The list holds the credited sources whose names the naming rule refuses. A project whose name it does not refuse
needs no entry. It is credited in `CREDITS.md` all the same.

**D-K19-2 — Where a credited source is named.** Its address is accepted where a citation stands:

- the `url` of an entry of `sources` or `derived_from`, in a data file, a recipe or the frontmatter of an article;
- the value of `source_url` or `source` in such a file: a result row's and a quality figure's.

Its names (the owner, the repository, the entry's `names`) are accepted in the text of `CREDITS.md` and `NOTICE`
at the root, each as a whole name: a longer one that only holds it is another name, and the owner's before another
repository names that one. Everywhere else they are refused as before: prose, a title, a comment, a note, an id, a file name, a
spec, a commit message, a pull request's text. *Why prose stays neutral:* an article says what is true of a
machine. Who found it out is what its `sources` are for.

**D-K19-3 — The address is shipped.** `kb compile` leaves the address of a credited source in the compiled
article, recipe, model or prior, so the credit travels with the data and Fire can show it. A result row read at
another project's page (`source: public`) is counted and enters no median of the bundle, as it enters none of
`kb results`: the index has no member for its address. A derived row also keeps its
neutral reference in `source_refs` when the entry states a `kind`, because Fire says in words what such a row
rests on. Nothing new is asked of Fire: `sources` is a member it reads on every one of these. The scan of the
bundle (D-K14-10) accepts exactly those addresses, read from the structure of each file; the same address
anywhere else in the bundle still stops the release.

**D-K19-4 — `CREDITS.md` names every project whose content is used.** One section per repository, or one for
several of an owner that share a licence, a holder and a kind of content; a repository has one section and no
second. Its heading is `<owner>/<repository>` (several are separated by commas), and it has three lines:

- `- Licence: ` the licence alone, then after a comma the copyright holder, as the source's licence file or its
  statement of the licence names them;
- `- Taken: ` what was taken and where it lives here;
- `- Read: ` the commit and the day.

`kb validate` refuses a credited entry of the list that has no section, whose section lacks one of the lines, or
whose section states another licence (`C11_CREDIT_MISSING`). It speaks of the source by its `id`, never its name.
That a project without an entry has its section is for a reviewer to see. The licence's own terms come with it: the
MIT notice beside copied files or a substantial part of a text, and the text of an Apache-2.0 project's `NOTICE` in
ours.

**D-K19-5 — What the licence of a repository does not cover.** The weights, the speculative drafters, the engine
forks and the patches a recipe points at keep their own terms, and each pin and article states them. What people
write in a repository's issues and discussions is theirs: facts, settings, commands and fixes are taken with the
address of the thread, and prose is quoted briefly or not at all.

**D-K19-6 — CC BY 4.0 is for figures in `results/published/`, and keeps its licence here.** Added 2026-12-13. The
licence allows any use, commercial use included, for the name of the author, a link to the licence, a word on what was
changed, and the notices the author gives with the work. What is taken stays under it and does not come under this
repository's Apache-2.0: the line says `CC-BY-4.0`, and `NOTICE` links the licence, says what changes were made and
repeats that the authors give no warranty. Nothing else is taken under it. An article or a recipe ships in a bundle,
which holds the address of a source and neither `NOTICE` nor `CREDITS.md`, so text under this licence would reach a
reader without what the licence asks for. That changes when a bundle carries the notices. Code is not taken under it
either, because the licence is not made for software. A repository often states it for its measurements only, in the README, beside another licence for its
code: the one that covers what is taken counts. `CC-BY-SA`, `CC-BY-NC` and `CC-BY-ND` are other licences; the first
would bind what is derived from it, the other two shut out uses Fire has.

## 3. The first credited source

`shared-benchmark-files`, the files behind eleven rows of `results/priors.yaml` (spec K14, §5), is under the MIT
licence and becomes credited. Its rows ship their address from now on.

## 4. Tests that prove it

1. `tools/tests/credited.rs`, with a throw-away list and throw-away terms: every place of D-K19-2 accepted, and
   refused once the entry is gone; prose, a comment, a note, a file name, a repository that is not listed, a longer
   name, a path that climbs and a second refused term, one that holds the credited name included, refused; `CREDITS.md` and `NOTICE` at the root only; each finding of D-K19-4, with
   no name in the report; the shapes the schema refuses; a compiled bundle that holds the address, and its scan; a
   diff read the same way.
2. `tools/tests/citable.rs`: a source that is not credited is held as spec K14 holds it.
3. `kb validate .` on this repository with the deny-list: 0 errors.
