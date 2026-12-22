# Releasing a version

Kenning updates itself from GitHub Releases (`apps/desktop/src-tauri/src/update.rs`).
It asks for `latest.json` from the latest release and installs the installer it
names only if the installer's signature matches the public key built into the
app. A release without a valid signature is never installed.

The repository has to be public for this to work: a private repository answers
404, and the app reports that it could not check.

## Once: the update key

```bash
cd apps/desktop
npx tauri signer generate -w ~/.tauri/kenning.key
```

It asks for a password and prints a public key.

- Put the public key in `apps/desktop/src-tauri/tauri.conf.json`, in
  `plugins.updater.pubkey`, in place of `REPLACE_WITH_THE_PUBLIC_KEY_…`.
  Commit that.
- Keep `~/.tauri/kenning.key` and its password out of the repository, in a
  password manager, with a backup. Whoever holds them can ship an update to
  every Kenning. If they are lost, the installed copies cannot be updated any
  more; people have to install a new version by hand.

## Once: the repository's secrets

In the repository's Settings › Secrets and variables › Actions, add:

- `TAURI_SIGNING_PRIVATE_KEY`: the contents of `~/.tauri/kenning.key`.
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: its password.

The release workflow signs with them; nothing else can read them.

## Each release

1. Raise the version in `Cargo.toml` (workspace), `apps/desktop/package.json`,
   `apps/desktop/src-tauri/tauri.conf.json`, `bindings/wasm/package.json`
   (and its `package-lock.json`, with `npm install` there) and
   `bindings/kotlin/gradle.properties`. The workspace's crates also ask for
   each other by version (`kenning-core = { path = …, version = … }` in
   `crates/*/Cargo.toml` and the desktop app's): raise those too, or cargo
   finds no match. The version is also in the readmes (the badge, the
   installers' names) and in the install lines of `bindings/kotlin` and
   `bindings/swift`.
2. Move the changes into the new version's `## X.Y.Z` section of
   `CHANGELOG.md`. That section becomes the release notes, in the release
   and in the app.
3. Commit (`chore(release): vX.Y.Z`), tag and push:

   ```bash
   git tag vX.Y.Z
   git push origin main vX.Y.Z
   ```

4. The **Release** workflow (`.github/workflows/release.yml`) then:
   - stops if the tag and those versions differ, or if the update key
     is still the placeholder;
   - builds the NSIS installer and the MSI, signs them for the updater and
     writes `latest.json` (pointing at the NSIS installer);
   - adds `SHA256SUMS.txt`, and build provenance once the repository is
     public (`gh attestation verify <file> -R getkenning/kenning`);
   - leaves all of it in a **draft** release.

   At the same time the **CLI** workflow (`.github/workflows/cli.yml`) adds
   `ken` to the same draft; see [The command line](#the-command-line-ken).
5. Read the draft over, try its installer, and publish it. The app looks for
   `https://github.com/getkenning/kenning/releases/latest/download/latest.json`,
   so only a published release that is not a pre-release reaches anyone.
   Version 0.1.0 still asks `github.com/PTK030/kenning`, where the
   repository lived before it moved; GitHub redirects that address for as
   long as no repository named `PTK030/kenning` exists again, so never
   create one.
6. Once it is published, the CLI workflow runs again and points the
   Homebrew tap and the Scoop bucket at it, if that is set up.

A release can be built again from an existing tag with **Run workflow** on
the Release workflow.

### By hand, without CI

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content ~/.tauri/kenning.key -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "…"
cd apps/desktop
npx tauri build --config src-tauri/tauri.release.conf.json
```

This writes the installers and their `.sig` files; `latest.json` then has
to be written and uploaded by hand (`version`, `notes`, `pub_date`, and under
`platforms.windows-x86_64` the `.sig` contents and the installer's URL).

## When it reaches people

- People who left "Check for updates" on see "Update to X.Y.Z" in the
  sidebar and the tray menu within 12 hours, or at the next start.
- Everyone else sees it when they press "Check for updates" in Settings or
  under the version in the sidebar.
- Nothing installs until they press "Install and restart".

## The command line (`ken`)

`.github/workflows/cli.yml` runs on the same `vX.Y.Z` tag. It:

- stops if the tag and `kenning-cli`'s version differ;
- builds `ken` for `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`
  (static), `x86_64-apple-darwin`, `aarch64-apple-darwin` and
  `x86_64-pc-windows-msvc` (static C runtime), and runs it once where it can;
- packs each as `ken-<target>.tar.gz` (`.zip` for Windows) holding `ken`,
  `LICENSE` and `README.md` side by side;
- writes the winget manifests for `getkenning.ken` into
  `ken-winget-manifests.zip`;
- waits for release.yml's Windows job to draft the release and write
  `SHA256SUMS.txt` (or drafts the release itself when release.yml is not
  running and there is none), uploads the archives, adds their lines to
  `SHA256SUMS.txt` and attests their build provenance.

Rebuilding with **Run workflow** on the Release workflow rewrites
`SHA256SUMS.txt` without `ken`'s lines: run the CLI workflow for the tag
afterwards. **Run workflow** on the CLI workflow takes the tag and a
**dry run** box, which builds and packs everything, keeps it as the run's
`dry-run` artifact and uploads nothing.

GitHub sometimes has no macOS machine free and cancels the job after 15
minutes ("The job was not acquired by Runner"). Nothing is wrong with the
tag: use **Re-run failed jobs** on the run.

When the release is published (not as a pre-release, or a pre-release is
turned into a release), the workflow runs once more and, if the variable
below is `true`, writes `Formula/ken.rb` in
[getkenning/homebrew-tap](https://github.com/getkenning/homebrew-tap) and
`bucket/ken.json` in [getkenning/scoop-bucket](https://github.com/getkenning/scoop-bucket)
with the new version, URLs and SHA-256s. Those files are only ever written
by the workflow; change them in `cli.yml`. To push them again for a
published release, use **Run workflow** with its tag.

### Once: the tap and the bucket

1. Create a fine-grained personal access token (Settings › Developer
   settings › Fine-grained tokens) with resource owner `getkenning`,
   access to only `homebrew-tap` and `scoop-bucket`, and the permission
   **Contents: Read and write**. Give it an expiry and note it down.
2. In kenning's Settings › Secrets and variables › Actions:
   - under **Secrets**, add `DISTRIBUTION_TOKEN` with the token;
   - under **Variables**, add `PUBLISH_CLI_PACKAGES` with the value `true`.

Until the variable is `true` the tap and the bucket are left alone and no
tag fails for want of the token. With the variable set but no secret, the
job fails and says so. When the token expires, replace the secret; the
failed job can then be run again.

### How people install `ken`

| Where | Command |
|---|---|
| macOS, Linux (Homebrew) | `brew install getkenning/tap/ken` |
| Windows (Scoop) | `scoop bucket add getkenning https://github.com/getkenning/scoop-bucket`, then `scoop install getkenning/ken` |
| Any, with Rust (cargo-binstall) | `cargo binstall --git https://github.com/getkenning/kenning kenning-cli` |
| Any, with Rust (from source) | `cargo install --git https://github.com/getkenning/kenning kenning-cli` |
| By hand | the `ken-<target>` archive from the release; check it against `SHA256SUMS.txt` and with `gh attestation verify <file> -R getkenning/kenning` |

cargo-binstall finds the archive through `[package.metadata.binstall]` in
`crates/kenning-cli/Cargo.toml`, which has to keep matching the names in
`cli.yml`. Until the first release with the archives, the tap's formula
builds `ken` from source at `v0.1.0` and the bucket's manifest has nothing
to install.

### winget

The manifests in `ken-winget-manifests.zip` are not submitted anywhere. To
list `ken` in winget, unpack them into a fork of
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs), check them
with `winget validate --manifest manifests/g/getkenning/ken/X.Y.Z` and
`winget install --manifest …`, and open a pull request there; the identifier
`getkenning.ken` is then taken for good. Each later version needs the same,
by hand or with a tool such as `wingetcreate`.

## The SDKs

The engine is published for other programs from `bindings/` (see
[docs/development.md](development.md#the-sdks)), at the same version as the
app. Each registry has its own workflow, which runs when the release is
**published** (not as a pre-release), so an abandoned draft never burns a
version number on a registry:

| Workflow | Publishes | When the variable is `true` |
|---|---|---|
| `sdk-npm.yml` | `@getkenning/engine` to npm | `PUBLISH_NPM` |
| `sdk-python.yml` | `kenning-engine` wheels to PyPI | `PUBLISH_PYPI` |
| `sdk-kotlin.yml` | `io.github.getkenning:kenning-engine-jvm` and `-android` to Maven Central | `PUBLISH_MAVEN` |
| `sdk-swift.yml` | the XCFramework to the release, then `Package.swift` and a tag in [getkenning/kenning-swift](https://github.com/getkenning/kenning-swift) | `PUBLISH_SWIFT` |
| `sdk-crates.yml` | `kenning-engine` to crates.io | `PUBLISH_CRATES` |

Without its variable a workflow still builds and tests what it would
publish, and keeps it as the run's artifact, so the first release shows
whether everything builds before any account exists. **Run workflow** on
any of them takes a tag and a **dry run** box (ticked by default): to
publish a version again after setting a registry up, untick it. A registry
refuses a version it already has, so a rerun cannot change what people
installed; the Swift workflow likewise never replaces an XCFramework
already on the release, since kenning-swift's tag holds its checksum.

The variables live in kenning's Settings › Secrets and variables › Actions,
under **Variables**; the secrets below under **Secrets**.

### Once: npm

1. On npmjs.com, create the organization `getkenning` (free for public
   packages).
2. Publish the first version by hand, from a clean checkout of the tag:
   `cd bindings/wasm && npm ci && npm run build && npm test && npm publish --access public`.
3. In the package's **Settings › Trusted publishing**, add GitHub Actions
   with repository `getkenning/kenning` and workflow `sdk-npm.yml`. Then
   set `PUBLISH_NPM` to `true`. No token is stored anywhere.

### Once: PyPI

1. On pypi.org, under **Your account › Publishing**, add a pending trusted
   publisher: project `kenning-engine`, owner `getkenning`, repository
   `kenning`, workflow `sdk-python.yml`, environment `pypi`. PyPI creates
   the project on the first upload.
2. Set `PUBLISH_PYPI` to `true`. The `pypi` environment appears in the
   repository's settings after the first run; it can be given required
   reviewers to approve each upload.

### Once: Maven Central

1. On [central.sonatype.com](https://central.sonatype.com), sign in with
   GitHub as a member of `getkenning` and verify the namespace
   `io.github.getkenning`.
2. Generate a user token there (**View Account › Generate User Token**).
3. Make a GPG key for signing, publish its public half
   (`gpg --keyserver keyserver.ubuntu.com --send-keys <id>`), and export the
   private half: `gpg --armor --export-secret-keys <id>`.
4. Add the secrets `MAVEN_CENTRAL_USERNAME` and `MAVEN_CENTRAL_PASSWORD`
   (the token's two halves), `MAVEN_SIGNING_KEY` (the exported key) and
   `MAVEN_SIGNING_KEY_PASSWORD`; then set `PUBLISH_MAVEN` to `true`.

### Once: Swift

1. Create the empty public repository `getkenning/kenning-swift` if it
   does not exist; the workflow writes everything in it.
2. Give the `DISTRIBUTION_TOKEN` fine-grained token (see the tap and the
   bucket above) access to `kenning-swift` as well, with the same
   **Contents: Read and write**.
3. Set `PUBLISH_SWIFT` to `true`.

kenning-swift's tags are plain versions (`0.1.0`), as Swift Package Manager
expects; its `Package.swift` points at `KenningEngineFFI.xcframework.zip`
on kenning's release with that zip's checksum.

### Once: crates.io

`kenning-engine` depends on `kenning-labels`, so that crate goes first.

1. Publish `kenning-labels` from a clone of
   [getkenning/labels](https://github.com/getkenning/labels) at its tag:
   `cargo publish`.
2. Publish `kenning-engine` by hand from the release tag:
   `cargo publish -p kenning-engine`.
3. In the crate's settings on crates.io, under **Trusted Publishing**, add
   repository `getkenning/kenning` and workflow `sdk-crates.yml`. Then set
   `PUBLISH_CRATES` to `true`.

A new label in getkenning/labels reaches the SDKs once labels has a new
tag, that tag is in `kenning-engine`'s `Cargo.toml`, and the new
`kenning-labels` is on crates.io before `kenning-engine` is published.
