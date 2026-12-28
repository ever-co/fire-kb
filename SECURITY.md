# Security Policy

Thank you for helping keep Ever® Fire™, its knowledge base and their users safe. This page explains how to report a
security vulnerability and what happens after you do.

## Supported versions

Security fixes are made on the `develop` branch and ship with the next release of the knowledge base. We support:

| Version                                                        | Supported                               |
| -------------------------------------------------------------- | --------------------------------------- |
| The `develop` branch and the `edge` bundles made from it       | Yes                                     |
| The latest `beta` and `stable` bundle, once they are published | Yes                                     |
| Older bundles                                                  | No: Fire refuses a bundle that expired  |

This covers everything in this repository: the articles, the recipes and service definitions, the artifact pins,
the policy and class rules, the prompts, the schemas, the `kb` tools (validation, compilation, signing and
verification), and the workflows that publish a release.

Problems in Ever Fire itself (how it verifies a release, runs a recipe step or serves its local API) belong to its
repository (`ever-co/fire`). Problems in an inference engine or a model that a recipe installs belong to that
engine's or model's own project; tell us too when a pin here should move or be withdrawn because of one.

## Reporting a vulnerability

**Please do not report security vulnerabilities in public GitHub issues, discussions or pull requests.**

Report them privately, in one of these two ways:

1. **GitHub private vulnerability reporting (preferred):** open
   <https://github.com/ever-co/fire-kb/security/advisories/new>. Only you and the maintainers can see the report, and
   we can discuss it, prepare the fix in a private fork and publish the advisory from the same place.
2. **Email:** <mailto:security@ever.co>.

Anything that could change a machine without the person's consent is treated as critical by default: a recipe, a
service definition or a pin that makes Fire do or download something its plan review does not show; a variant whose
computed safety class or consent flags are lower than its steps deserve; a pin or a host rule that lets an address
resolve to other bytes than the ones hashed; a recipe that carries a URL or a command string past the validator; a
bundle that `kb verify` accepts with a missing, wrong or development signature where the channel does not allow it;
and text in an article, a prompt or a data file that instructs the setup agent instead of informing it. So is a
secret key, a token or personal data anywhere in the repository or in a release.

Please include as much of the following as you can:

- the affected file or component (article, recipe and variant, service definition, pin, policy file, schema, a `kb`
  command, a workflow) and the commit or the release (`kb-1-<channel>-<release>`);
- the type of issue (for example an unreviewed action, a safety class computed too low, a pin or host rule that can
  be redirected, a validator or signature check bypassed, path traversal while packing or unpacking, text that
  steers the setup agent, secret exposure);
- step-by-step instructions to reproduce it, with a proof of concept if you have one;
- the impact: what an attacker can do, and what access they need first (a merged pull request, a publisher's
  account, a download host, the network, another program on the machine);
- the machine it shows on, when it depends on one: operating system, architecture, graphics card.

Please test only on a machine and an installation of your own, preferably a throw-away one: a recipe installs
software and can change system settings when the person allows it. Do not test against Ever's hosted services (the
knowledge-base and release downloads, the setup-brain gateway, the stats ingest) or other people's machines or data,
and do not run denial-of-service or spam tests against our services or against the model hub.

## What happens next

- We aim to acknowledge your report promptly, and we keep you updated while we investigate and fix it.
- We fix confirmed issues on `develop`, publish a release with the fix, and publish a GitHub Security Advisory (with
  a CVE when one applies) once a fixed release is available.
- We credit reporters in the advisory, unless you ask us not to.
- Please keep the details private until the advisory is published.

No reward is offered for reports.

## Security notes for using the knowledge base

- Use a release through Ever Fire, which verifies the manifest's signature against the keys compiled into it,
  refuses an expired release and one older than the last it accepted, and checks every file's hash. If you read a
  release yourself, verify `manifest.json.minisig` first (`kb verify`, or a standard minisign tool for the first
  signature).
- `keys/` holds public keys only. A secret key is never committed, not even a development or test key: `kb keygen`
  refuses to write inside a git work tree unless it is forced to.
- A development key is trusted on `edge` only. A development knowledge-base source or key given to Fire is
  development trust: use it only for your own development work, never on a machine you rely on.
- A recipe downloads only what `artifacts/` pins, by size and SHA-256, from a host `policy/hosts.yaml` allows. Review
  a change to a pin, a host rule or an S3 or S4 recipe variant as you would review code that runs as an
  administrator; [CONTRIBUTING.md](CONTRIBUTING.md) says which changes need two reviewers.
- The models of `candidates/` were never run by this project. Fire shows each as "not yet tested" and never chooses
  one by default.
