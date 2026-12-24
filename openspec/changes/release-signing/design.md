# Design

## Context

See `proposal.md` for the reason, and `explore.md` for the choices of the owner and the facts, which this file names as F1 to F39. These facts shape the design:

- If `dist` signs, each build job gets the certificate, and the build scripts of all dependencies run there (F1). Its signature has no identifier and no notarization (F3).
- `dist` can leave the builds to a workflow of the project, and still make the checksums and the release (F4).
- The publishing takes each file from the stored sets with a name `artifacts-*` (F6), and it takes the checksums from the manifest of each build (F5).
- A secret of a GitHub environment reaches only a job that names the environment, and the environment can allow named tags only (F7).
- The ticket of Apple for a package also covers the program in it (F28).

The page `docs/src/content/docs/decisions/code-signature.md` decides the identifier, the kind of the certificate and the hardened runtime. This change does not alter that decision.

## Goals / Non-Goals

**Goals:**

- No code of a dependency runs in the job that holds the certificate.
- A dry run takes the same way as a release, up to the steps that need a secret.
- A user can check a file with a tool of their choice, and needs no key of the project.

**Non-Goals:**

- A defense against an administrator who can push a tag. The owner knows this risk and keeps it (explore.md, R2). For each other person, the rule in `.github/rulesets/version-tags.json` refuses the tag. The owner applies it with the secrets.
- A second way to sign on another machine.

## Decisions

### D1: The project builds the archives, and dist does the rest

`dist-workspace.toml` gets these settings, and loses `github-build-setup`:

```toml
installers = ["pkg"]
build-local-artifacts = false
local-artifacts-jobs = ["./release-build"]
github-attestations = true
github-attestations-phase = "host"

[dist.github-custom-job-permissions]
"release-build" = { contents = "read", id-token = "write", attestations = "write" }
"release-verify" = { contents = "read", checks = "read" }

[dist.mac-pkg-config]
identifier = "io.github.mu-portal.mu-portal.pkg"
install-location = "/usr/local"
```

The table `github-action-commits` gets the commit of `actions/attest`. `crates/mu-cli/dist.toml` gets `include = ["../../target/licenses/THIRD-PARTY-LICENSES.txt"]`.

`dist` then writes a workflow in which `custom-release-build` takes the place of its build jobs. The checksums, the job `custom-release-verify` and the publishing wait for it.

With the installer `pkg`, `dist` names the package in the table on the release page, in `sha256.sum` and in its manifest (F22). It also makes a package in the build, which holds the unsigned program. The signing job replaces it (D3).

The alternative was `macos-sign = true` of `dist`. It gives the certificate to each build job, dry runs included, and a run with no secret fails (F2).

### D2: The workflow of the builds

`.github/workflows/release-build.yml` is a reusable workflow with the input `plan`. Its top level gives the permission `contents: read`. It has three jobs:

| Job | Machine | What it runs | Upload |
|---|---|---|---|
| `build`, one for each target | as before: `seattle-macos`, and for each Linux target a machine with the other processor type | `mise run release:build` | `artifacts-build-local-<target>` for Linux, `unsigned-<target>` for macOS |
| `sign` | `seattle-macos` | `mise run release:sign` | `artifacts-build-local-aarch64-apple-darwin` |
| `prove`, after both | `ubuntu-24.04` | `mise run release:prove`, then one step of `actions/attest` for each target | `artifacts-proofs` |

- The job `build` gets its tools from `jdx/mise-action`, as `.github/build-setup.yml` does today: `rust`, `protoc`, `zig` and `cargo-zigbuild`, and now `cargo-dist`, `cargo-about` and `cargo-cyclonedx`. The file `.github/build-setup.yml` goes away, and with it its rules in `hk.pkl` and `renovate.json`. The matrix of the job names each target, its machine and its upload. A test compares it with the settings.
- The task `release:build` does the work of the job `build-local-artifacts` that `dist` generates today. It runs `release:licenses` first, because the archive holds that file. Then it runs `dist build --artifacts=local` for the target, with the tag of the plan (`announcement_tag`), and `release:sbom`. `dist print-upload-files-from-manifest` gives the list of the files for the upload. The task adds the SBOM and the manifest of the build with the name that `dist` uses, `<target>-dist-manifest.json`, and copies all of them into one directory. The job uploads that directory.
- Only the job `prove` has the permissions `id-token: write` and `attestations: write`. It runs no program that a build made.
- No job and no step has an `if` or a `continue-on-error`, because the publishing counts a skipped job as a good one. The steps of `actions/attest` are the one exception (D6).

The name `unsigned-<target>` does not start with `artifacts-`. So if the signing job does not run, the release has no macOS file, and the checks fail.

The workflow keeps each `run` step to one task of `mise.toml`, as the spec `developer-workflow` asks.

### D3: The signing job

The job names its environment by the tag of the start by hand:

```yaml
environment:
  name: ${{ github.event.inputs.tag == 'dry-run' && 'dry-run' || 'release' }}
  deployment: false
```

The environment `release` holds the secrets and allows the tags `v*` only. A pull request runs on a branch, so it could not use that environment. Its dry run names the environment `dry-run`, which holds nothing. GitHub makes that one by itself. `deployment: false` keeps the list of deployments of the repository empty (F29).

One step gets the five secrets, and runs `mise run release:sign` with them, `RELEASE_TAG`, `RELEASE_VERSION` (the `announcement_tag` of the plan, as in `release-verify.yml`) and `GITHUB_REF`. The job gets mise with `install: false`, so it installs no tool of `mise.toml`. Each job of the three hand-written workflows sets `cache: false`. By default, the action of mise restores a cache of tools and puts its programs first on `PATH`, also with `install: false`. Each other job of the repository can write that cache. The script uses the tools of macOS and of the runner.

The task does this:

1. The tag `dry-run` in `RELEASE_TAG` means a dry run. For another tag, `GITHUB_REF` must be `refs/tags/<tag>`, and each secret must have a value. A missing secret never turns a release into a dry run.
2. It makes sure that `xcrun` finds `notarytool` and `stapler`.
3. It unpacks the archive of the build into a new directory. If a file of the build is a link or a special file, the task fails. A link could bring a secret of the later steps into the package.
4. For a release, it makes a keychain with a random password in that directory, imports the certificates, and lets the tools of Apple use the keys with no dialog. The last part needs `security set-key-partition-list`, because `codesign` else waits for a person. The keychain is not the default one. A trap deletes it and each file with a secret at each exit. The `base64` of macOS accepts a wrong text, so the task checks the characters of both files and the first line of the API key.
5. It signs `mu` with `codesign --force --sign <identity> --identifier io.github.mu-portal.mu-portal --options runtime --timestamp`. The identity is the full name of the one certificate of the kind Developer ID Application, which `security find-identity` gives for the new keychain. If there is none or more than one, the task fails. The script does not print the name. `codesign`, `productbuild` and `pkgutil` can print it, so the scripts take it out of their output. For a dry run, the identity is `-`, and there is no timestamp.
6. It makes the package (D4).
7. For a release, it sends the package to Apple with `notarytool submit --wait --timeout 30m --output-format json`. The status must be `Accepted`. `notarytool` can end with status 0 for a refused file, so the script reads the answer. For another status, it prints the answer and the log of the service. The request runs in the background, because a signal ends a wait of the shell at once. So a cancelled run deletes the secrets before Apple answers. Then it attaches the ticket with `stapler staple`.
8. It packs the archive again with the signed program and `COPYFILE_DISABLE=1`, so that `tar` adds no file for the attributes. It writes the two checksum files, and it corrects the two checksums in the manifest with `jq`. If the manifest has no entry for a file, it fails.
9. It moves the finished files, the manifest and the SBOM of the build to the place of the upload. So a failure leaves nothing there.

One request covers both files: the ticket names the hash of the program, and the archive holds the same program as the package.

The five secrets of the environment `release`:

| Secret | What it holds |
|---|---|
| `MACOS_CERTIFICATES` | One `.p12` file with both certificates and their private keys, in base64 |
| `MACOS_CERTIFICATES_PASSWORD` | The password of that file |
| `MACOS_NOTARY_KEY` | The API key of App Store Connect, the `.p8` file in base64 |
| `MACOS_NOTARY_KEY_ID` | The id of that key |
| `MACOS_NOTARY_ISSUER_ID` | The id of the issuer |

The plan of the first stage named a secret for the name of the certificate. The script finds each certificate by its kind, so that secret is not needed.

`rcodesign` signs on Linux and was the alternative. Its last release is two years old (F21).

### D4: The package

The script makes a directory with `usr/local/bin/mu` and the four texts in `usr/local/share/doc/mu-portal`. `pkgbuild` packs it with the identifier `io.github.mu-portal.mu-portal.pkg` and `RELEASE_VERSION` with no `v`. A dry run has the version of the source there. `productbuild` wraps it with the layout file `packaging/macos/distribution.xml`, which allows `arm64` only (F34). For a release, `productbuild` signs with the one certificate of the kind Developer ID Installer and `--timestamp`. The script finds its full name as in D3, because the manual of `productbuild` asks for the full name. A dry run makes a package with no signature.

The identifier of the package differs from the one of the program. macOS keeps the first one in its list of installed packages, and the second one in the rules of the Keychain.

Both identifiers stand in more than one file, because each tool reads its own file. `crates/mu-cli/tests/support/mod.rs` gets one constant for each. The tests of `build`, `release:sign` and `release:verify` compare the calls with the first one. The tests of the settings, the layout file and `release:sign` compare them with the second one.

`dist` makes a package too, but only with the program and with no limit for the processor type. So the script uses only its name and its place in the manifest.

A disk image was the alternative. It can hold a ticket too, but the user must then copy the program to a place in the path by hand.

### D5: The check of the signature and of the package

`release:verify` gets the variable `RELEASE_TAG`. Only the exact text `dry-run` leaves out the checks of a release. An empty or missing variable fails the task. The list of files in an archive grows by `THIRD-PARTY-LICENSES.txt`. The task makes sure that this file names `luau0-src`, the license files of the crates, the standard library of Rust and, for a Linux target, musl and the C++ library. For the macOS target, the task does this too, before it starts `mu`:

1. `codesign --verify --strict` passes for the program. The identifier is the one of D3, and the flags hold `runtime`.
2. For a release, the program also passes the requirement of a Developer ID Application certificate and the check for the ticket of Apple. The requirement names the identifier and the kind of the certificate, and no team.
3. The checksum of the package is right. `pkgutil --expand-full` unpacks the package with no installation. The list of its files is the one of D4, and its program is executable and has the same bytes as the one in the archive. `pkgbuild` adds `._` files for the attributes of macOS (F26), so the check leaves out these names.
4. For a release, `pkgutil --check-signature`, `stapler validate` and `spctl --assess --type install` pass for the package.

`mu` in the archive of a dry run has a signature with no certificate, which fails step 2. So a release cannot pass with such a program.

### D6: The proofs of origin

`mise run release:prove` gets the files of the three builds. It takes the names of the archives and the package from the plan of `dist`, which the workflow gets as its input, and the name of each SBOM from the name of its archive. A name that it cannot place fails the task. So the script holds no list of targets. The publishing puts the files of all uploads with a name `artifacts-*` into one directory. A build runs foreign code, so it could upload a second file with the name of a checked one. For that reason the job downloads each of these uploads into a directory of its own. The task compares them with the plan: each file must be in the upload of its own target, and there must be no other file and no other upload. The builds are over then, so nothing of this can change later. Then the task runs for each of the seven files:

```sh
cosign sign-blob --yes --bundle "$file.sigstore.json" "$file"
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity "https://github.com/$GITHUB_REPOSITORY/.github/workflows/release-build.yml@$GITHUB_REF" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com "$file"
```

The identity names `release-build.yml`, because Sigstore uses the workflow file that holds the job (F31). The second command is the one that the guide gives to a user, so each run tests it. For a release, `GITHUB_REF` is the tag.

A dry run makes these signatures too, and publishes none of them. Its identity names the branch, so the check of a user, which names a tag, refuses it. For that reason the task refuses a dry run that starts on a tag.

An attestation of GitHub is different. `gh attestation verify <file> --repo mu-portal/mu-portal` passes for each workflow and each branch of the repository. So a user cannot tell a file of a dry run with an attestation from a file of a release. For that reason:

- `dist` attests the files in its publishing job, which does not run in a dry run (F16).
- The three steps that link an SBOM to the files of its target have the condition `github.event.inputs.tag != 'dry-run'`. A test allows this condition and no other.

If the attestation of an SBOM passes and a later check fails, an attestation stays for a file that nobody published. It does no harm, because the file is not public.

### D7: The SBOM

`mise run release:sbom` makes `mu-portal-<target>.cdx.json`:

1. The task `release:crates` asks Cargo for the crates of the target: each normal dependency of `mu-cli` with no macro (`cargo tree -e normal,no-proc-macro`), and each build dependency with a name that ends in `-src`. A macro and the crates that only it uses run in the compiler, and their code is not in the program. A `-src` crate holds C or C++ code that the build puts into the program. Today the only one is `luau0-src`, the Lua engine (F38).
2. `cargo cyclonedx` writes its SBOM for the target.
3. The filter `packaging/sbom/filter.jq` removes each entry and each dependency that is not in the list, by name and version. It also removes the path of the checkout from each reference and each address.
4. It compares the names and versions of the SBOM with the list. If they differ, or an entry has no license, the task fails and names the crate. It also fails if the finished file still holds the path of the checkout.

This filter gave the exact list for macOS and for Linux on x86-64 (F39). `cargo cyclonedx` writes its file beside each `Cargo.toml`. The task removes these files.

`cargo-auditable` puts the list into the program and was an alternative. Its list has 77 crates too many (F13), and it needs another way to build the program.

### D8: The license texts

`mise run release:licenses` runs `cargo about generate --fail` for the target with `packaging/licenses/about.toml` and `packaging/licenses/about.hbs`. It writes `target/licenses/THIRD-PARTY-LICENSES.txt`. Build dependencies are on, so the text of `luau0-src` is in the file (F38). The file then also names the tools of the build. That is more than needed and does no harm.

With `--fail`, the tool stops for a crate with a license that it cannot read or that is not accepted (F14). Then the task compares the crates that the file names with the list of `release:crates`. It fails if one is missing or a text is empty. Some crates bring no license file. For these, the file holds the standard text of their license.

`cargo-about` has two gaps, which the review of the implementation found. If it does not know the text of a license file, it writes the standard text with no name of an owner, and it does not say so. It also leaves out a file about other code in a crate, such as `NOTICE` or `LICENSE-THIRD-PARTY`. So the task adds a part with each license file and each notice that a crate of the program brings, and each text comes one time. The alternative was a table for each such crate in `about.toml`. That table needs a checksum of the file, and nothing finds a new crate that needs one.

The task takes the texts for the code that is no crate from the pinned tools, so each text fits its tool (F36):

| Part | Platform | License |
|---|---|---|
| The standard library of Rust | all | MIT or Apache-2.0 |
| musl | Linux | MIT, with the notice of musl |
| The C++ library of LLVM, which zig brings | Linux | Apache-2.0 with the LLVM exception |
| The C++ runtime of LLVM, which zig brings | Linux | Apache-2.0 with the LLVM exception |
| The unwinder of LLVM, which zig brings | Linux | Apache-2.0 with the LLVM exception |
| The runtime of zig | Linux | MIT |

`about.toml` holds the list of accepted licenses, and `deny.toml` holds the policy. An exception of `deny.toml` counts for one named crate, so `about.toml` holds it in the table of that crate and not in its global list. A test compares both parts, so the policy has one owner. `cargo deny` checks each pull request. So a new license fails there first, and not in a release.

### D9: The pins and the paths

- `mise.toml` pins `cosign`, `cargo-about` and `cargo-cyclonedx`. A prebuilt binary is better than a build from the source, because each contributor installs the tools.
- `release-start.yml` gets the path `packaging/**` and loses `.github/build-setup.yml`. The path `.github/workflows/release*.yml` covers the new workflow.
- `renovate.json`: the rule for the actions in `dist-workspace.toml` reads the line of `actions/attest` with no change. The rules for `.github/build-setup.yml` go away. Renovate reads `release-build.yml` as each other workflow. `release-build.yml` and `dist-workspace.toml` both pin `actions/attest`, `actions/checkout` and the actions for the uploads, and nothing needs the same release in both.

### D10: The documentation

- `docs/src/content/docs/guides/check-a-download.md` is new. It tells which file is for which system, how to open the package and how to remove it, how to compare a checksum, how to check the origin with `gh` or with `cosign`, how to check the signature on macOS, and what the SBOM and the license file hold.
- `docs/src/content/docs/contributing/release-signing.md` is new. It tells the owner how to make the two certificates, the API key, the environment `release` with its rule for tags, and the five secrets. Each command reads a secret from a file or asks for it, so no secret is on the screen or in the history of the shell. The page also has the steps for an expired certificate and for a leaked one.
- `docs/src/content/docs/decisions/releases.md`: the list of the files, the signing job and its reason, the two proofs, the SBOM, the license texts and the limits. The limit "no signature yet" goes away.
- `docs/src/content/docs/decisions/code-signature.md`: a released build gets its signature in the release workflow, and a certificate of its own of the same team.
- `docs/src/content/docs/contributing/changelog.md`: the steps for a final version need a signed test version first. The part "What stops a release" names the signature, Apple and the proofs. The part about the button says that a release needs the version tag. The part "Change the release workflow" names the new workflow in place of `.github/build-setup.yml`.
- `docs/src/content/docs/guides/secrets.md`: a release and a signed local build must have the same team to read the same items.
- `SECURITY.md`: how to check a download, with a link to the guide.

### What enforces each rule

| Rule | Enforced by |
|---|---|
| The settings, the jobs, the runners, the permissions, the environment and the one step with secrets | Tests in `crates/mu-cli/tests/repo_config.rs` |
| The scripts of the signature, the proofs, the SBOM and the check | Tests in `crates/mu-cli/tests/release_tasks.rs`, with stand-ins |
| The real tools work with no certificate | The dry run of the pull request |
| The certificates, the answer of Apple, the ticket and the attestations | The first signed test version |
| The environment `release` allows the tags `v*` only, and only it holds the secrets | The owner, by the page `contributing/release-signing.md` |
| No final version before a signed test version | The owner, by the page `contributing/changelog.md` |

### Facts about third-party tools

explore.md holds the checked facts with their sources. These were not checked in a run: the machine `seattle-macos` has `notarytool` and `stapler` (F37), GitHub makes the environment `dry-run` by itself, `deployment: false` works in a called workflow, and `release-build.yml` gets the tag of the start by hand. The dry run of task 4.2 proves them. Task 1.1 reads the documentation of `dist` for each new setting, task 2.1 reads the one of `security`, `codesign`, `productbuild` and `notarytool`, and task 3.1 reads the one of `cosign` and `actions/attest`.

### Telemetry

The change adds no entry point, exit point or seam of `mu`, so it needs no span and no metric.

## Risks / Trade-offs

- [A build script of a dependency changes the program before the signature] → The signature proves who signed, and not that the code is good. `Cargo.lock` fixes each dependency, and `cargo deny` checks it.
- [Each person or agent that can push a tag gets a signature] → The owner dropped the approval. The environment can get one later with no change in the repository.
- [The certificate leaks] → Apple revokes it after a mail, and each release with it stops (F24). The certificate is for the releases only, so the other programs of the owner go on.
- [The password of the certificate file is an argument of `security import`] → Other programs on the machine could read it. The virtual machine runs this one job only.
- [Apple or Sigstore is down] → The release stops and publishes nothing. The owner starts the failed jobs again.
- [The signing job runs a second time] → Apple accepts the same file again. The limit is 75 requests a day (F11).
- [The certificate Developer ID Installer expires] → Two pages of Apple disagree about an old package (F25). The package has a trusted timestamp. The archive is not affected.
- [`dist` changes the form of its manifest] → Without an entry, the signing task fails. So the dry run of the update shows it.

## Migration Plan

1. The pull request merges. Its dry run took the whole way with no certificate.
2. The owner makes the certificates, the key, the environment and the secrets by the new page.
3. The owner makes the test version `v0.2.0-rc.2`. The tasks under "Post-merge" check it.
4. If the signature is wrong, a pull request corrects it, and the next test version follows. Nothing else depends on it.

## Requirement map

| Requirement | Decision |
|---|---|
| A release holds one archive for each platform | D1 |
| Each job of a release has a fixed machine | D2, D3 |
| The release workflow follows its settings | D1, D2 |
| Each action of a release has a fixed commit | D1, D9 |
| A change of a release file starts a dry run | D9 |
| Each binary runs before a release is published | D5 |
| The macOS program of a release has a signature | D3, D5 |
| A release has an installer package for macOS | D1, D4, D5 |
| Apple accepts the macOS files before a release | D3 |
| Only the signing job gets the certificate | D2, D3 |
| The checksums belong to the signed files | D2, D3 |
| Each file for a user has a proof of its origin | D6 |
| GitHub attests a release only | D1, D6 |
| Each binary has a list of its crates | D7 |
| Each archive holds the license texts of its crates | D1, D8, D5 |

## Reuse

- The workflow `.github/workflows/release-build.yml` (new) follows `.github/workflows/release-verify.yml`: a called workflow with one task for each step. Its first job takes the step of `.github/build-setup.yml` (removed), and the task `release:build` follows the job `build-local-artifacts` of the generated `.github/workflows/release.yml`.
- The scripts are tasks in `mise.toml`, as `release:verify` and `build` are. The signature follows the call of `codesign` in the task `build`.
- The layout file `packaging/macos/distribution.xml` (new) has the form that `productbuild` defines.
- The files `packaging/licenses/about.toml` (new) and `packaging/licenses/about.hbs` (new) have the form that `cargo-about` defines. The list of licenses follows `deny.toml`.
- The filter `packaging/sbom/filter.jq` (new) is a program for `jq`, which each machine of a release has.
- The tests of the scripts go into `crates/mu-cli/tests/release_tasks.rs`. They use its `Archive` and the `StandIns` of `crates/mu-cli/tests/support/mod.rs`.
- The tests of the settings and the workflows go into `crates/mu-cli/tests/repo_config.rs`, with its readers `env_of`, `uses_in` and `release_settings`.
- The page `docs/src/content/docs/guides/check-a-download.md` (new) follows `docs/src/content/docs/guides/journal-backup.md`, and the page `docs/src/content/docs/contributing/release-signing.md` (new) follows `docs/src/content/docs/contributing/changelog.md`.

## Invariants

- I1: A release never goes out with a macOS program that has no Developer ID signature. Enforced: `mise.toml`. Test: `verify_refuses_an_unsigned_release`.
- I2: No job but `sign` gets a secret of the signature. Enforced: `.github/workflows/release-build.yml`. Test: `one_job_names_the_secrets`.
- I3: A dry run never uses a certificate and never sends a file to Apple. Enforced: `mise.toml`. Test: `a_dry_run_signs_with_no_certificate`.
- I4: A failed or skipped job of the builds never lets a release out with a missing file. Enforced: `.github/workflows/release-build.yml`. Test: `the_publishing_waits_for_the_builds`.
- I5: The signing task leaves no keychain and no file with a secret behind. Enforced: `mise.toml`. Test: `the_signing_leaves_nothing_behind`.

## Not covered

- A build script that harms the program before the signature. The signature cannot find it.
- A person with write access who changes the workflow on a tag. The rules stop mistakes, and not that person.
- A build dependency that puts C or C++ code into the program and has a name with another end than `-src`. No tool reports this. A review of a new dependency finds it.
- An installation of the package on a real Mac in the workflow. The check unpacks the package, because an installation needs the rights of an administrator. The owner installs the first test version.
- A Mac with no internet that starts the program of the archive for the first time. macOS can refuse it (F10). The package covers this case.
- The files of `v0.2.0-rc.1`. They stay as they are, with no signature.
