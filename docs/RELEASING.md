# Signing a release

FLE Link checks the signature of a release before it installs an update or an FLE engine. The key is kept off GitHub, so someone who takes over the GitHub account cannot sign. The public key is in `crates/flelink-core/src/signature.rs`.

The release workflow (`.github/workflows/release.yml`) leaves the release a **draft**: nobody sees it, and the updater
and `install.sh` keep using the last published release. Check that the draft has every file (the CLI packages with
their `.sha256`, the app installers, `install.sh`, `install.ps1`, `SHA256SUMS`); when a job failed, rerun it, the draft
waits. Then, on the machine with the key:

```bash
gh release download v0.1.23 --repo sirfyyn/flelink --pattern SHA256SUMS
minisign -S -s ~/.minisign/flelink.key -m SHA256SUMS
gh release upload v0.1.23 SHA256SUMS.minisig --repo sirfyyn/flelink
gh release edit v0.1.23 --repo sirfyyn/flelink --draft=false --latest
```

The last line publishes it and makes it the latest release in one step, so there is never a published release without
its files or its signature. Use the release's own tag; give the files absolute paths when the commands run from a
button (the working folder is not always the one you think). For an engine release use `--repo sirfyyn/FastLocalExperts`
(its workflow publishes on its own; mark it Latest only when that is wanted). Remove the two local files before the next
release.

An update of FLE Link without `SHA256SUMS.minisig` is refused, and so is an FLE engine newer than v1.2.6. The first install through `install.sh` cannot check the signature: no key is on the machine yet.

To try the update itself after signing (download, signature check, replacement, restart) without waiting for the next
release, start the desktop app or `flelink studio` with `FLE_UPDATE_FORCE=1`: Settings then offers the newest release
again although it is the running version.

Keep the secret key and its password in the password manager. Without them no further release can be signed, and a new key means a new FLE Link release that carries it.
