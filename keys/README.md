# keys/

**Public** keys that verify KB releases. A secret key is never committed here, not even a development or test
key: tests generate throw-away keys at run time, and `kb keygen` refuses to write inside a git work tree unless it is forced to.

## Layout

```text
keys/
  <channel>/                      edge, beta or stable
    <role>-<name>.pub             a key trusted now for this channel, in minisign format
    next/<role>-<name>.pub        a key announced for the following release (rotation)
```

`<role>` is `dev`, `maintainer` or `ci`. The file name binds the key to its role: `kb verify --keys-dir
keys/<channel>` trusts each key only in the role its name gives, and a signature whose trusted comment claims
another role is refused.

## Signature policy

| Channel | Accepted signatures |
|---|---|
| `edge` | one `dev` signature, **or** both `maintainer` and `ci` |
| `beta`, `stable` | both `maintainer` and `ci` |

The `dev` key signs the `edge` releases. It is accepted on `edge` only, explicitly, never as a fallback:
`kb sign --role dev` refuses a `beta` or `stable` manifest, and `kb verify` does not count a `dev` signature there.
The manifest records the policy (`signatures.policy`) and `kb verify` checks that it matches its own table. The
release maintainers hold the `maintainer` and `ci` secret keys, and the publish job is given both, so a merge into
`stage` or `main` is signed and published with no further step.

The publish job signs a `beta` or `stable` release with both keys, one step for each, and only when the run was given
both. A run without the maintainer key validates, compiles and reports, and publishes nothing; it never falls back to
one signature. A `stable` release also has to meet the release gates (`kb gate --require`, spec K10) before it is
signed. Whatever the channel, the job then verifies the release with the public keys of `keys/<channel>/`, and one
they do not verify is not published.

All signatures of a release live in one `manifest.json.minisig`, one standard four-line minisign block per role;
a standard minisign tool verifies the first block.

## Rotation

1. Generate the new key outside the repository (`kb keygen --out-dir <safe place>`), store the secret in the
   secret store.
2. Commit its public key under `keys/<channel>/next/<role>-<name>.pub`. Every release compiled from then on lists
   its key id in the manifest's `keys.next`, so Fire learns the next key from a release signed by the current one.
3. Once Fire releases carrying the new key are out, move the file up to `keys/<channel>/`, switch the signer to the
   new secret, and retire the old public key.

Today this folder holds the `edge` development public key (`keys/edge/dev-edge-ci.pub`), and the `maintainer` and `ci`
public keys of `beta` and `stable` (`maintainer-ever-1.pub` and `ci-ever-1.pub`, the same pair in both folders).
