---
name: release-signing
mode: full
status: adopted
recall: done
---
# Exploration: release-signing

## Problem

Question: How does each release of `mu` show where it came from and what it holds, and how does the macOS binary start with no warning and keep its access to the saved passwords?

Why: The archives of a release have checksums only. Nobody can check who built them. macOS can refuse to open the unsigned program, and an unsigned program loses its access to the Keychain items with each new version. The archives also lack the license texts of the crates in the binary.

If nothing is done: No final version goes out, because the owner decided that the signatures come first (K2).

- K1: Each signed build has the identifier `io.github.mu-portal.mu-portal`, a Developer ID Application certificate and the hardened runtime with no entitlement (engram vhw5hg0483, `decisions/code-signature.md`). The repository holds no name of a certificate, no team and no hash.
- K2: dist builds and publishes. No final version goes out before this stage. Immutable releases go on before the first final version (engram 29h4pwetab).
- K3: The operator chose the methods: Developer ID signing and notarization, a cosign signature of each release file, a CycloneDX SBOM with a GitHub attestation, and the license texts in this stage (openspec/changes/archive/2026-12-23-release-tooling/explore.md, K2, C9, C10).
- K4: The operator makes each secret and each repository setting. The agent signs nothing with the certificate of the operator, and no value of a secret goes into the chat.
- K5: The names of the archives stay as they are (`decisions/releases.md`).

## Parts

- The signature and the notarization of the macOS binary, and the place of their secrets.
- The proof of origin: a cosign signature for each file, and a GitHub attestation.
- The SBOM of each binary, and the link between the two.
- The license texts of the crates in each archive.
- The checks before the publishing, and the documentation for a user who wants to check a download.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | With `macos-sign = true`, dist puts the certificate, its password and its name into the environment of each build job, the Linux jobs and the dry runs included. The build scripts of all dependencies run in these jobs. | `dist generate` on a scratch copy with the setting |
| F2 | GitHub gives an empty text for a secret that does not exist. dist takes an empty certificate for a certificate, so a build with no secrets fails. | `cargo-dist/src/sign/macos.rs`, function `var`, tag v0.34.0 |
| F3 | dist gives `codesign` no identifier and no timestamp option. It reads the hardened runtime from the variable `CODESIGN_OPTIONS`, which the generated workflow does not set. It has no notarization. | `cargo-dist/src/sign/macos.rs`, tag v0.34.0 |
| F4 | With `build-local-artifacts = false` and `local-artifacts-jobs`, a workflow of the project replaces the build jobs of dist. The checksums, the checks and the publishing wait for it. | `dist generate` on a scratch copy, https://github.com/axodotdev/cargo-dist/blob/v0.34.0/book/src/reference/config.md |
| F5 | dist writes `sha256.sum` from the checksums in the manifest of each build, and not from the files. A job that changes an archive must correct the manifest too. | `generate_unified_checksum` in `cargo-dist/src/lib.rs`, tag v0.34.0 |
| F6 | The publishing job takes each file from the stored sets with a name `artifacts-*`. An unsigned archive must have another name there. | `.github/workflows/release.yml` |
| F7 | A secret of a GitHub environment reaches only a job that names the environment. The environment can ask for an approval, and it can allow named tags only. All of this is free for a public repository. | https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments |
| F8 | A job in a called workflow can name an environment. The caller must hand all its secrets on (the value `inherit`), and the generated workflow does. | https://github.com/github/docs/blob/main/content/actions/how-tos/reuse-automations/reuse-workflows.md, F4 |
| F9 | The repository has no secret and no environment. Immutable releases are off. | `gh secret list`, `gh api repos/mu-portal/mu-portal/environments`, `gh api repos/mu-portal/mu-portal/immutable-releases` |
| F10 | Apple makes a ticket for a notarized single program, but nobody can attach the ticket to the program. macOS asks Apple online at the first start. An installer package or a disk image can hold its ticket. | https://developer.apple.com/documentation/security/customizing-the-notarization-workflow |
| F11 | The notarization takes 5 minutes for most software, and 15 minutes for 98 percent. It needs a zip archive, a disk image or a package. `notarytool` reads an API key from a file. | The same page, `xcrun notarytool submit --help` |
| F12 | For macOS, `cargo tree` lists 530 crates of `mu`, with the macros. cargo-cyclonedx 0.5.10 lists all of them but `mu-cli`, which is its root, and 94 more that are not in the program. Each one has a license. For static Linux on x86-64, it lists 92 more. | Both tools on a scratch copy |
| F13 | The list that cargo-auditable 0.7.8 puts into a program has 77 crates too many, and it leaves out 73 macros. | A debug build in a scratch copy |
| F14 | cargo-about 0.9.3 lists the same 530 crates as `cargo tree` for macOS. With the build dependencies too, its text file of the licenses has 801 kB, and 33 kB when compressed. It took 11 seconds with no network. With `--fail`, it stops for a crate with a license that is not accepted, and it accepts an exception for one named crate. For 124 crates with no license file, it takes the standard text of the license. | `cargo about generate --offline` on a scratch copy |
| F15 | dist makes its SBOM one time on a Linux machine, with cargo-cyclonedx 0.5.5 and with no target. | `dist generate` on a scratch copy with the setting |
| F16 | dist can make the GitHub attestation in the publishing job. The commit of the action comes from the settings, as for the other actions. | `dist generate` on a scratch copy |
| F17 | `actions/attest` links an SBOM in JSON to a file with the input `sbom-path`. | https://github.com/actions/attest |
| F18 | cosign signs a file with the identity of the workflow, with no key to keep. It writes one bundle file for each signed file. A user checks it with the path of the workflow and the tag. | https://github.com/sigstore/cosign/blob/main/README.md |
| F19 | The designated requirement names the identifier, the kind of the certificate and the team, and not the one certificate. A second certificate of the same team gives the same access to the Keychain items. | `decisions/code-signature.md` |
| F20 | Each signed build can read all Keychain items of `mu`. | `decisions/code-signature.md` |
| F21 | cosign 3.1.7 (Apache-2.0), cargo-about 0.9.3, cargo-cyclonedx 0.5.10 and actions/attest 4.2.2 have releases of the last five months. apple-codesign, which signs on Linux, has its last release of 2024-11-29. | crates.io, `gh api repos/<repository>/releases/latest` |
| F22 | dist can build an installer package from the setting `installers = ["pkg"]`. It then names `mu-portal-aarch64-apple-darwin.pkg` and its checksum in the manifest. dist makes the package in the build job, so it holds the unsigned program. | `dist plan` on a scratch copy, `cargo-dist/src/backend/installer/macpkg.rs`, tag v0.34.0 |
| F23 | An installer package needs a certificate of another kind, Developer ID Installer. An account can hold five of each kind. | https://developer.apple.com/help/account/certificates/create-developer-id-certificates |
| F24 | Apple revokes a leaked Developer ID certificate after a request by mail. Then no program with this certificate can be installed or started, also if it is installed already. | The same page, https://developer.apple.com/support/certificates/ |
| F25 | An expired certificate does not stop a program that was signed before. For a package, one page of Apple says that it must be signed again, and another page says that a trusted timestamp is enough. | The two pages of F23 and F24 |
| F26 | `pkgbuild` puts the program at `/usr/local/bin/mu`, and `/usr/local/bin` is in the default path of macOS. `pkgutil --expand-full` unpacks the package with no installation, and the program in it runs. `pkgbuild` also packed extra `._` files, which hold the extended attributes. | A scratch package with the program of v0.2.0-rc.1, `/etc/paths` |
| F27 | The `github:` backend of mise never picks a file with the ending `.pkg` by itself. | `is_non_executable_asset` in https://github.com/jdx/mise/blob/main/src/backend/asset_matcher.rs |
| F28 | A ticket of Apple covers the file that was sent and each file in it. So one request for the package also covers the program in it. | https://developer.apple.com/documentation/security/customizing-the-notarization-workflow |
| F29 | The name of an environment can come from an expression. With `deployment: false`, a job gets the secrets and makes no record of a deployment. The rule for the tags still holds. | https://github.com/github/docs/blob/main/content/actions/how-tos/deploy/configure-and-manage-deployments/control-deployments.md |
| F30 | A run that the button starts has the ref of the branch or tag that it was started on. `release:start` starts the run of a pushed tag on that tag. | `mise.toml`, task `release:start` |
| F31 | Sigstore names the workflow file that holds the job (`job_workflow_ref`) in the certificate of a signature, with its ref. | https://github.com/sigstore/fulcio/blob/main/docs/oidc.md |
| F32 | mise ranks a file with the ending `.json` or `.txt` far below an archive. So the new files do not change which file it installs. | `is_metadata_asset` in https://github.com/jdx/mise/blob/main/src/backend/asset_matcher.rs |
| F33 | A signature with no certificate can have the final identifier and the hardened runtime. The program of v0.2.0-rc.1 starts with it. | `codesign --sign - --identifier io.github.mu-portal.mu-portal --options runtime` on a scratch copy |
| F34 | `productbuild` takes a layout file that limits a package to Apple silicon. The program in the package keeps its bytes and its signature. | A scratch package, `cmp`, `codesign --verify --strict` |
| F35 | The setting `include` of dist puts one more file into each archive. | `dist plan` on a scratch copy |
| F36 | Some parts of the program are no crate: the standard library of Rust, and musl and the C++ library on Linux. cargo-about lists crates only. | `cargo tree`, `share/doc/rust/COPYRIGHT-library.html` of the toolchain |
| F38 | The Lua engine Luau is C++ code in the crate `luau0-src`. It is a build dependency, so `cargo tree -e normal` leaves it out, but its code is in the program. It is the only build dependency with a name that ends in `-src`. | `cargo tree -e normal,build` for macOS and Linux |
| F39 | The list is each normal dependency with no macro (`cargo tree -e normal,no-proc-macro`) and each build dependency `*-src`. With it, a filter with `jq` makes the SBOM of cargo-cyclonedx exact: 456 entries for macOS and 449 for Linux on x86-64, `mu` itself as the root, a license for each entry, and no path of the build machine. | A test of the filter on a scratch copy |
| F37 | The image of the macOS machine installs Homebrew, which brings the Command Line Tools. On a Mac of the operator, these tools hold `notarytool` and `stapler`. Nobody ran them on the machine yet. | https://github.com/cirruslabs/macos-image-templates/blob/main/templates/base.pkr.hcl, `ls /Library/Developer/CommandLineTools/usr/bin` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | More files in a release do not change what an install tool picks. | A user of mise gets a wrong file, and the names must change before the first final version. | tested | F27, F32 | none: the source of mise shows it |
| A2 | The hardened runtime with no entitlement does not break `mu`. | The program needs an entitlement, which the decision about the signature forbids. | tested | F33. Each signed local build has the same option. | none: the page `decisions/code-signature.md` holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which job gets the certificate? | A signing job of its own, in the GitHub environment `release`. It runs no code of a dependency. Only a tag `v*` can use the environment. The workflow of the project replaces the build jobs of dist (F4). | operator | no | yes | yes |
| C2 | Does a person approve each signature? | No. The operator first chose an approval, and then dropped it: the pushed tag is already the decision for a release. | operator | no | yes | yes |
| C3 | Are test versions signed and notarized? | Yes, with the same steps as a final version. | operator | no | yes | yes |
| C4 | Which certificate signs a release? | A new Developer ID Application certificate, for the releases only. The package needs a Developer ID Installer certificate too (F23). | operator | no | yes | yes |
| C5 | What does a Mac user download? | The archive, or a signed installer package that holds the ticket of Apple. The package works with no internet at the first start. | operator | no | yes | yes |
| C6 | What names do the new files get? | `mu-portal-aarch64-apple-darwin.pkg`, `mu-portal-<target>.cdx.json`, and `<file>.sigstore.json` beside each archive, package and SBOM. | operator | yes | yes | yes |
| C7 | Where does the package put its files? | The program at `/usr/local/bin/mu`, and the texts in `/usr/local/share/doc/mu-portal`. macOS asks for the password of an administrator. The documentation gives the commands that remove the files. | operator | no | yes | yes |
| C8 | How do the license texts reach a user? | As `THIRD-PARTY-LICENSES.txt` in each archive and in the package. | operator | no | yes | yes |
| C9 | What happens if Apple refuses the program or gives no answer? | Nothing is published. The wait ends after 30 minutes. There is no unsigned release in its place. | operator | no | yes | yes |
| C10 | What does a dry run sign? | The program gets a signature with no certificate. The package has no signature. Apple gets no request. | operator | no | yes | yes |
| C11 | Can the button publish from a branch? | No. A dry run works on each branch, but only a version tag can publish. | operator | no | yes | yes |
| C12 | Are builds of CI signed, and does `mu version` name the signature? | No to both. A wrong copy of `mu` could claim a signature too. | operator | no | yes | yes |
| C13 | What happens if the service of Sigstore gives no answer? | Nothing is published, and a dry run fails too. | agent | no | yes | yes |
| C14 | Which proofs does a dry run make? | The cosign signatures, with entries in the public log. It makes no GitHub attestation, because the simple check of an attestation names the repository only. | agent | no | yes | yes |
| C15 | Which tool lists the crates? | cargo-about for the license texts, and cargo-cyclonedx for the SBOM. The project removes each SBOM entry that is not in the program for the target, and a check compares the two lists. The list is each normal dependency with no macro, because a macro runs only in the compiler, and each build dependency `*-src` (F38). The license file holds the texts of all build dependencies too. | agent | no | no | no |
| C16 | How does the certificate get into the job? | One `.p12` file holds both certificates. The job finds each one by its kind, so no secret holds a name. | agent | no | no | no |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C6 | One SBOM and one signature file for each file, with the name of the file in front. Each file explains itself. | A1 | F18, F27, F32 |
| C6 | No file of its own: the SBOM and the proof are GitHub attestations only. Then an install tool sees no new file, but a user needs GitHub to read them. | none | F16, F17 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The names of the new files, in links and in the documentation | Old releases keep the old names. A link to a newer release breaks. | not supported: a file stays in its release | A copy has the same bytes, so its signature stays good | not supported: each target has its own files | A published file cannot be made again after immutable releases are on. A fix is a new version. |
| N2 | The path `.github/workflows/release-build.yml`, which each cosign signature names (F31) | The check of an older release needs the older path. The documentation shows the path of the newest release. | The same as a new name. A new name of the repository or of the organization also changes it. | not supported: one repository releases mu | not supported: one workflow signs | The same path gives the same identity |
| N3 | The identifier of the package, `io.github.mu-portal.mu-portal.pkg`, in the list of installed packages of macOS | macOS keeps the entry of the old name, and the files are replaced | not supported: the identifier has no place | not supported: one Mac has one entry | not supported: there is one package | A new installation replaces the entry |
| N4 | The identifier of the program and the team, in the Keychain items | Each item loses its access, as `decisions/code-signature.md` states | not supported: the identifier has no place | A second certificate of the team gives the same access (F19) | not supported: there is one program | A new certificate of the team gives the same access |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Sign and notarize a macOS command line program in a build | wrap | macOS code signing and notarization on a build server, signing on Linux, the signing step of the release tool | https://developer.apple.com/documentation/security/customizing-the-notarization-workflow, https://github.com/axodotdev/cargo-dist | The tools of Apple do the work, and a task of the project calls them. The step of dist gives the certificate to each build job and does not notarize (F1, F3). apple-codesign had no release for two years (F21). |
| P2 | Prove where a file of a release came from | adopt | keyless signatures of release files, build provenance on GitHub | https://github.com/sigstore/cosign, https://github.com/actions/attest | Both are the usual tools for it, and the operator chose them before (K3). |
| P3 | List the crates of a Rust program with their licenses | adopt | SBOM tools for Cargo, license texts of dependencies | https://github.com/CycloneDX/cyclonedx-rust-cargo, https://github.com/EmbarkStudios/cargo-about, https://github.com/rust-secure-code/cargo-auditable | cargo-about gives the exact list. cargo-cyclonedx gives the format and the licenses, and its extra entries can be removed (F12, F14). |

## Walkthrough

1. The operator makes the two certificates and the notarization key at Apple one time. Then the operator makes the environment `release` with the rule for the tags `v*`, and puts five secrets into it.
2. A pull request changes a release file. Its dry run builds the three archives, the package and the SBOMs. It signs with no certificate, checks each file on its own platform and publishes nothing.
3. The operator makes a test version and pushes its tag, as before. Nobody has to approve anything.
4. The run shows these jobs in this order: the three builds, the signature with the wait for Apple, the proofs, the checks on each platform, and the release.
5. The release page shows the files:

```text
mu-portal-aarch64-apple-darwin.pkg
mu-portal-aarch64-apple-darwin.pkg.sha256
mu-portal-aarch64-apple-darwin.pkg.sigstore.json
mu-portal-aarch64-apple-darwin.tar.gz
mu-portal-aarch64-apple-darwin.tar.gz.sha256
mu-portal-aarch64-apple-darwin.tar.gz.sigstore.json
mu-portal-aarch64-apple-darwin.cdx.json
mu-portal-aarch64-apple-darwin.cdx.json.sigstore.json
(the same for the two Linux targets, with no package)
sha256.sum
dist-manifest.json
```

6. A Mac user opens the package. The installer asks for the password of an administrator, and `mu version` works in a new terminal. macOS shows no warning, also with no internet.
7. Another Mac user unpacks the archive and starts `mu`. macOS asks Apple one time, and shows no warning.
8. A user who changes from a local signed build to the release keeps the access to the saved passwords.
9. A careful user runs `gh attestation verify <file> --repo mu-portal/mu-portal`, or `cosign verify-blob` with the bundle file. Both name the workflow and the tag.
10. Apple refuses the program. The run fails, its log shows the reasons of Apple, and no release appears.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A build script of a dependency reads the certificate. | designed-out | C1. The build jobs name no environment, so they get no secret (F7). |
| R2 | A person or an agent that can push a tag gets any code signed. | accepted | C2. The operator heard this risk and dropped the approval. |
| R3 | A build with the signature reads the saved passwords, and a test version holds code from a branch. | accepted | C3. The question named this cost. |
| R4 | A signed archive has a checksum of the unsigned one. | designed-out | F5. The signing job corrects the manifest, and `release:verify` compares each checksum. |
| R5 | The unsigned archive is published beside or in place of the signed one. | designed-out | F6. The unsigned set has a name that the publishing does not read, and the check on macOS refuses a program with no certificate when a release is published. |
| R6 | The certificate leaks, and Apple revokes it. Then each released `mu` stops on each Mac. | accepted | F24, C4. The operator heard it before the seven points. A certificate for the releases only protects the other programs of the operator. |
| R7 | The machine has no `notarytool`. | designed-out | F37. The dry run asks for each tool of Apple, so the pull request fails before the merge. |
| R8 | The first real signature fails, because a dry run cannot test it. | designed-out | C3, C9. A test version runs each step before the first final version, and a failure publishes nothing. |
| R9 | The package replaces another program with the name `mu` in `/usr/local/bin`. | designed-out | C7. The documentation names the path before the download, and the archive is the way without this effect. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1, C2, C6, C11 against F7, F29 and F30. N1 to N4. | O1 |
| old-data | v0.2.0-rc.1 stays unsigned with its own files. K1 keeps the access of the items from local signed builds. | none |
| evidence | C1 to C12 against the answers of round 1 and the two later messages. F12 to F14 test the built targets. F37 says what nobody tested. | none |
| cells | C7 and C16. The place of the files can change with a later package. A secret can get another name at each time. | none |
| undecided | Walkthrough steps 1 to 10. Step 5 shows files that dist does not list in its table on the release page. | none |
| unasked | C5 adds the package, which the operator asked for in round 1. | none |
| prior-art | P1 to P3 against F1 to F3, F10 to F18 and F21. | none |
| contradiction | C10 against R5: a dry run has no certificate, so the check must know if a release is published. C14 against K3. | O2 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | A dry run of a branch that names the environment `release` is refused by the rule for the tags, so no pull request could pass. | fixed | F29. The signing job names `release` only when a release is published. A dry run names the environment `dry-run`, which has no secret. | no |
| O2 | C10 | If the secrets are missing in a real release, the job could take the way of the dry run and publish a program with no certificate. | fixed | The tag of the start by hand decides between the two ways, and not the presence of a secret. The check on macOS asks for the certificate in each release that is published. | no |

## Not yet specified

- The secrets, which the operator adds to the environment `release` and never writes in the chat: `MACOS_CERTIFICATES` (one .p12 file with both certificates and their keys, in base64), `MACOS_CERTIFICATES_PASSWORD`, `MACOS_NOTARY_KEY` (the .p8 file in base64), `MACOS_NOTARY_KEY_ID` and `MACOS_NOTARY_ISSUER_ID`.
- The texts for the parts that are no crate (F36). The design names each part and its source.
- Whether an old package still opens after its certificate expired (F25). The signature gets a trusted timestamp in each case.
