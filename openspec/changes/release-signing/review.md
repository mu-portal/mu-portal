---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-23T23:21:15+00:00
head: af03fef2b64482868ea1cb31b49fd49e0e5f695b
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Sign the builds that the project hands out | goal | The macOS program of a release has a signature; A release has an installer package for macOS; Apple accepts the macOS files before a release; Only the signing job gets the certificate; The checksums belong to the signed files; Each file for a user has a proof of its origin |
| write down how a user checks the signature (#257) | goal | task 4.1 |
| Each release also publishes a list of each crate and each version that the binary holds, with its license | goal | Each binary has a list of its crates |
| each archive holds the license texts (#421) | goal | Each archive holds the license texts of its crates |
| Each release has a signed macOS program that Apple checked (notarization). Test versions get the same. | what-changes | The macOS program of a release has a signature; Apple accepts the macOS files before a release; The checksums belong to the signed files |
| Each release has an installer package for macOS, `mu-portal-aarch64-apple-darwin.pkg`. It is signed and holds the ticket of Apple, so it works with no internet. | what-changes | A release has an installer package for macOS; Apple accepts the macOS files before a release; A release holds one archive for each platform; A change of a release file starts a dry run |
| A signing job of its own gets the certificate, and no other job does. It runs only for a version tag. | what-changes | Only the signing job gets the certificate; The macOS program of a release has a signature; Each job of a release has a fixed machine; The release workflow follows its settings; Each action of a release has a fixed commit |
| Each release has a list of the crates in each binary with their licenses (an SBOM in the CycloneDX format). | what-changes | Each binary has a list of its crates; A change of a release file starts a dry run |
| Each archive, package and SBOM has a cosign signature beside it. GitHub also attests each file of a release, and links each binary to its SBOM. | what-changes | Each file for a user has a proof of its origin; GitHub attests a release only; Each action of a release has a fixed commit |
| Each archive and the package hold the license texts of the crates in `THIRD-PARTY-LICENSES.txt`. | what-changes | Each archive holds the license texts of its crates; A release has an installer package for macOS; A change of a release file starts a dry run |
| The check before the publishing also tests the signature and the package. | what-changes | Each binary runs before a release is published; The macOS program of a release has a signature; A release has an installer package for macOS |
| A new guide tells a user how to check a download and how to remove the package. A new Contributing page tells the owner how to make the certificates and the secrets. | what-changes | task 4.1 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-2: The requirement says that the build fails for a license with no text. D8 runs the generator and compares the accepted licenses with deny.toml, but it names no step or option that finds a missing text, and no scenario or task tests it.; ped-1: Nothing in the plan makes the build fail for a crate whose license cannot be read. D8 names a plain `cargo about generate`. The help of cargo-about 0.9.3 says that only its option `--fail` gives a non-zero exit when a license expression cannot be read, synthesized or clarified. No scenario and no task names this case. | specs/release/spec.md > Requirement: Each archive holds the license texts of its crates — "or a license with no text, THEN the build SHALL fail." | pap-2: Name in D8 how `release:licenses` finds a crate with no license text and fails, and add a scenario for it. Read the documentation of cargo-about for what it does with such a crate.; ped-1: Name `cargo about generate --fail` in D8 and task 1.2. Let `release:licenses` compare the crates that the file names with the crate list of D7 and fail with the name of a missing crate. Add a scenario for it, and a test in crates/mu-cli/tests/release_tasks.rs with a stand-in for `cargo` that leaves one crate out. |  |  | unmet-requirement |
| R-2 | plan-fit | blocker | in-change | release:prove holds its own list of seven file names. That is one more copy of the target list, which the dist settings and the matrix of release-verify.yml already hold, and no planned test compares it. | design.md > D6: The proofs of origin — "It first compares the list of archives, packages and SBOMs with the seven names that a release has." | In D6, derive the expected names in release:prove from the plan input of the workflow (the manifest of dist) or from the targets of dist-workspace.toml. If the list stays literal, name a repo_config test that compares it with the settings. |  | severity? should-fix 0.66 | drift |
| R-3 | plan-approach | should-fix | in-change | D7 lists every normal dependency, so the SBOM names the procedural macros and their own crates (such as serde_derive and syn). They run in the compiler and are not in the binary, but the requirement and the goal ask for the crates in the binary and no other. The design gives no reason, and it even rejects cargo-auditable for leaving the macros out. | specs/release/spec.md > Requirement: Each binary has a list of its crates — "The SBOM SHALL list each crate whose code is in the binary, with its version and its license, and no other crate." | Choose one: say in the requirement that the list also holds the macros of the normal dependency tree and give the reason in D7, or take the macro crates and the crates that only they use out of the list of D7. Then correct the reason against cargo-auditable. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | The license texts accept an exception of `deny.toml` for every crate. `deny.toml` allows CC0-1.0, BSL-1.0, CDLA-Permissive-2.0 and Unlicense for named crates only. With one flat list, the build passes for another crate with such a license, and the planned test asserts that flat list. | specs/release/spec.md > Requirement: Each archive holds the license texts of its crates — "IF a crate has a license that the policy in `deny.toml` does not allow" | Put each exception under the table of its crate in packaging/licenses/about.toml, and let the global `accepted` list hold only `allow`. Let the test One policy for the licenses compare the global list and each crate with its exception. Change the THEN step to say so. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | No check in a release proves the texts of the parts that are no crate. `release:verify` looks for `luau0-src` only. Task 1.2 checks the three parts one time by hand, and its command builds the macOS file only, while musl and the C++ library are parts of the Linux binaries. | specs/release/spec.md > Requirement: Each archive holds the license texts of its crates — "and of each part of the binary that is no crate" | Let `release:verify` also ask for the standard library of Rust on each target, and for musl and the C++ library on a Linux target. Extend the scenario The texts name the bundled code, and in task 2.3 test one archive without each name. Run `release:licenses` for a Linux target in task 1.2 too. |  |  | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | I1 has no test for a `RELEASE_TAG` that is empty or not set in `release:verify`. D5 only says that the task gets the variable, and the planned tests run `dry-run` and a version. A script that takes no tag for a dry run passes them, and then skips each check of the certificate. | design.md > Invariants — "I1: A release never goes out with a macOS program that has no Developer ID signature." | State in D5 that only the exact text `dry-run` skips the checks of a release, and that an empty or missing `RELEASE_TAG` fails. Add both cases to `verify_refuses_an_unsigned_release` in crates/mu-cli/tests/release_tasks.rs (task 2.3). |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The test of I3 runs a dry run with no secret in the environment only. A script that uses the certificate whenever the variables have a value passes it. Then a dry run that gets the secrets signs with the certificate and calls Apple, which I3 forbids. | design.md > Invariants — "I3: A dry run never uses a certificate and never sends a file to Apple." | In task 2.1, let `a_dry_run_signs_with_no_certificate` run `dry-run` a second time with all five secrets set. Assert the identity `-`, no call that makes a keychain or imports a certificate, and no `notarytool submit` or `stapler staple`. Add this case to the scenario. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | D5 adds about ten separate checks for macOS, and the plan asks for one failure of the program or the package. The wrong checksum of the package has no scenario at all. If the script loses the check of the runtime flag, of the identifier, of the ticket or of the package checksum, the planned tests can still pass. | specs/release/spec.md > Scenario: The check refuses a wrong signature — "the program or the package does not pass the check of its signature" | In task 2.3, let each check of D5 fail alone, as task 2.1 does for the signing tools: codesign, another identifier, no `runtime` flag, the certificate requirement, the ticket of the program, `pkgutil --check-signature`, `stapler validate` and `spctl`. Add a package checksum that differs, names another file or is missing, and put it into a scenario. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | The scenario puts the path of the checkout into a name or an address, but cargo-cyclonedx writes it elsewhere. In the author's scratch output, the path stands in the `bom-ref` of the root in `metadata`, in the `bom-ref` of ten workspace crates and in the entries of `dependencies`. The final comparison of D7 reads names, versions and licenses only, so a path that stays passes. | specs/release/spec.md > Scenario: No path of the machine — "the SBOM tool writes the path of the checkout into a name or an address" | Let `release:sbom` fail if the finished SBOM still holds the path of the checkout. In task 1.3, let the stand-in write the path into `metadata.component.bom-ref`, a component `bom-ref`, and a `ref` and a `dependsOn` of `dependencies`. Name these places in the WHEN step. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | No step compares `sha256.sum` with the signed files. `dist` writes it from the manifest that `release:sign` corrects, and the planned test uses a manifest that the test itself writes. `release:verify` reads the single checksum files only, and task 4.2 does not name `sha256.sum`. So a wrong field in the manifest publishes the checksum of an unsigned file. | specs/release/spec.md > Requirement: The checksums belong to the signed files — "The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package." | Add to task 4.2: download `sha256.sum` of the dry run, run `shasum -a 256 -c sha256.sum` beside the three archives and the package, and make sure that it names all four. Add the same check to task 6.1. |  | severity? blocker 0.65 | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | Only stand-ins prove that a program with no Developer ID certificate is refused. A stand-in for `codesign` fails because the test tells it to, whatever requirement text the script gives. If that text is too weak, `verify_refuses_an_unsigned_release` passes, and the first signed release passes too. The real refusal is never seen. | design.md > Invariants — "Test: `verify_refuses_an_unsigned_release`." | Let the test assert the exact requirement text that `codesign` gets. Add to task 4.2: run `release:verify` on a Mac with the downloaded files of the dry run and a version as `RELEASE_TAG`, and make sure that the check of the certificate refuses the program. |  |  | false-test |
| R-12 | plan-fit | should-fix | in-change | release:sign and release:verify write the signing identifier again, beside the one in the task build. The design follows the build call by copy and names no single source for the value. | mise.toml:78 — "codesign --force --sign "$identity" --identifier io.github.mu-portal.mu-portal --options runtime" | In D3 and D5, define the identifier once in mise.toml (for example MU_SIGN_IDENTIFIER in [env]) and read it in build, release:sign and release:verify. Move SIGNING_IDENTIFIER to tests/support/mod.rs so the tests of all three tasks compare one value. |  |  | drift |
| R-13 | plan-fit | should-fix | in-change | The package identifier is written in the dist settings, the layout file and the pkgbuild call of release:sign. The planned comparison covers the first two only, not the one that builds the package. | design.md > D1: The project builds the archives, and dist does the rest — "identifier = "io.github.mu-portal.mu-portal.pkg"" | Say in D4 that release:sign takes the identifier from one source (the layout file or [dist.mac-pkg-config]). If a literal must stay in the script, have the test The layout of the package compare the pkgbuild argument too. |  |  | drift |
| R-14 | plan-fit | should-fix | in-change | The build job and release:build replace the generated build job of dist, but Reuse does not name it. D2 drops its tag flag and its upload list from the manifest, with no reason. | .github/workflows/release.yml:152 — "dist build ${{ needs.plan.outputs.tag-flag }} --print=linkage --output-format=json ${{ matrix.dist_args }} > dist-manife" | Name the job build-local-artifacts of release.yml in Reuse as the pattern of release:build. State in D2 which tag release:build gives dist (from the plan input) and that the upload list comes from dist print-upload-files-from-manifest, or give the reason not to. |  |  | wrong-behaviour |
| R-15 | plan-edges | suggestion | in-change | The package version in a dry run is not defined. D4 gives `pkgbuild` the version of the release, but the signing step gets only the secrets, `RELEASE_TAG` and `GITHUB_REF`, and `RELEASE_TAG` is `dry-run` there. No scenario names the package version for a release either. | design.md > D4: The package — "with the identifier `io.github.mu-portal.mu-portal.pkg` and the version of the release" | Give `release:sign` the version from `announcement_tag` of the plan, as release-verify.yml does, without the `v`. Add the expected `--version` for `v0.2.0-rc.2` and for `dry-run` to the test of The content of the package. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | af03fef2b64482868ea1cb31b49fd49e0e5f695b | 6d76103c27673ef7764c61d5b7079829647046851b8409164fb3c3e49809a869 | c777293e12ea | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: pap-2 concerns one clause of its requirement. The other parts of that requirement have decisions. It was not checked whether cargo-about fails by itself for a crate with no license text.
- plan-approach: D3 and D4 pass `Developer ID Installer`, the start of the name, to `productbuild --sign`. The manual page productbuild(1) says that the name of the identity is the same as the Common Name of the certificate, and it documents no match on a part. The dry run makes an unsigned package, so only the first signed test version tests this. Task 2.1 reads that page. A lookup of the full name with `security find-identity` in the new keychain avoids the question.
- plan-approach: D3 does not say that the signing job hands on the SBOM and the manifest of the macOS build, which arrive in `unsigned-<target>`. `release:prove` needs that SBOM, so a dry run shows the gap.
- plan-approach: D5 does not name the search for `luau0-src` in the license file. The scenario `The texts name the bundled code` and task 2.3 carry it.
- plan-approach: The section `Change the release workflow` of docs/src/content/docs/contributing/changelog.md names `.github/build-setup.yml` as a settings file. The change deletes that file, and D10 does not list this edit.
- plan-approach: The items under `Not in this change` of `## What Changes` are exclusions, so the intent map has no entry for them.
- plan-approach: The facts about dist, Apple, GitHub and Sigstore that explore.md takes from scratch copies and web pages were not run again. The repository facts that the design cites were read at head.
- plan-edges: I1: A release never goes out with a macOS program that has no Developer ID signature \| enforced at release:verify in mise.toml (planned) \| boundary test verify_refuses_an_unsigned_release, without the missing tag (ped-4) and with stand-ins only (ped-9)
- plan-edges: I2: No job but sign gets a secret of the signature \| enforced at release-build.yml and the GitHub environment (planned) \| boundary test one_job_names_the_secrets
- plan-edges: I3: A dry run never uses a certificate and never sends a file to Apple \| enforced at release:sign (planned) \| boundary test a_dry_run_signs_with_no_certificate, without the case of present secrets (ped-5)
- plan-edges: I4: A failed or skipped job of the builds never lets a release out with a missing file \| enforced at the condition of the job host in release.yml, the needs of release-build.yml and the seven names of release:prove (planned) \| boundary test the_publishing_waits_for_the_builds
- plan-edges: I5: The signing task leaves no keychain and no file with a secret behind \| enforced at a trap in release:sign (planned) \| boundary test the_signing_leaves_nothing_behind, each tool fails alone
- plan-edges: I6: A release is always signed on its own tag, and each secret has a value \| enforced at release:sign (planned) \| boundary test A release from a branch, A secret is missing
- plan-edges: I7: A status other than Accepted never passes, also with exit status 0 \| enforced at release:sign (planned) \| boundary test Apple refuses, No answer from Apple
- plan-edges: I8: The archive, the package, the checksum files and the manifest always agree \| enforced at release:sign and release:verify (planned) \| boundary test New checksums, The package holds another program, not for the package checksum (ped-6) or sha256.sum (ped-8)
- plan-edges: I9: A release holds exactly seven signed files \| enforced at release:prove (planned) \| boundary test A file is missing, which covers one less and one more
- plan-edges: I10: The SBOM lists exactly the crates of the binary, each with a license \| enforced at release:sbom (planned) \| boundary test Only the crates of the binary, A crate is missing
- plan-edges: I11: The SBOM never holds a path of the machine \| enforced at packaging/sbom/filter.jq (planned), with no check of the result \| boundary test No path of the machine (ped-7)
- plan-edges: I12: A crate with no license text or with a license outside the policy always fails the build \| enforced at none for the first case and in part for the second \| boundary test none (ped-1, ped-2)
- plan-edges: I13: The license file always names each part that is no crate \| enforced at none in a release \| boundary test none (ped-3)
- plan-edges: I14: A dry run never makes a GitHub attestation \| enforced at the condition of the steps and the job host (planned) \| boundary test The attestation of the SBOMs, The attestation of the files
- plan-edges: The existing script release:gate ran on four edge tags under the handoff directory: the empty text, Dry-Run and v0.2.0- fail with the form of a tag, and dry-run passes. GitHub compares text without regard to case, so the tag Dry-Run names the environment dry-run, and the exact comparison of the scripts must then fail it.
- plan-edges: Past the limit of ten findings, two suggestions of the category unlisted-edge. The package check compares bytes and not the executable bit of usr/local/bin/mu, and nothing starts the program of the package before the publishing. The SBOM tests name no crate that is in the tree with one version and outside it with another; the scratch SBOM of macOS has 40 names with more than one version.
- plan-edges: The condition of the job host and the attestation step were read in a workflow that the author generated on a scratch copy with the settings of D1. The attestation covers artifacts/*, and the step stands before the publishing.
- plan-edges: No modified requirement drops a check that a test or a caller relies on. The parts that go away name .github/build-setup.yml, which the change deletes.
- plan-fit: The build matrix of release-build.yml also repeats the targets and runners of dist-workspace.toml. It gets no finding: the scenario One build for each target asks for a comparison of the two, so the mirror is checked.
- plan-fit: pfi-3 has the severity that the rulebook fixes for a third copy. Its drift would show in a dry run as a failed release:prove, not as a wrong published file.
- plan-fit: The license list of about.toml mirrors deny.toml. It gets no finding: cargo-about needs its own file, and a test compares the two.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"or a license with no text, THEN the build SHALL fail."] |  |  |  |  |  | pap-2: The requirement says that the build fails for a license with no text. D8 runs the generator and compares the accepted licenses with deny.toml, but it names no step or option that finds a missing text, and no scenario or task tests it.; ped-1: Nothing in the plan makes the build fail for a crate whose license cannot be read. D8 names a plain `cargo about generate`. The help of cargo-about 0.9.3 says that only its option `--fail` gives a non-zero exit when a license expression cannot be read, synthesized or clarified. No scenario and no task names this case. |
| R-2 | 1 | 1 | blocker | in-change | drift | ["artifact",["design.md","D6: The proofs of origin"],"It first compares the list of archives, packages and SBOMs with the seven names that a release has."] |  |  |  |  | severity? should-fix 0.66 | release:prove holds its own list of seven file names. That is one more copy of the target list, which the dist settings and the matrix of release-verify.yml already hold, and no planned test compares it. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each binary has a list of its crates"],"The SBOM SHALL list each crate whose code is in the binary, with its version and its license, and no other crate."] |  |  |  |  |  | D7 lists every normal dependency, so the SBOM names the procedural macros and their own crates (such as serde_derive and syn). They run in the compiler and are not in the binary, but the requirement and the goal ask for the crates in the binary and no other. The design gives no reason, and it even rejects cargo-auditable for leaving the macros out. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"IF a crate has a license that the policy in `deny.toml` does not allow"] |  |  |  |  |  | The license texts accept an exception of `deny.toml` for every crate. `deny.toml` allows CC0-1.0, BSL-1.0, CDLA-Permissive-2.0 and Unlicense for named crates only. With one flat list, the build passes for another crate with such a license, and the planned test asserts that flat list. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"and of each part of the binary that is no crate"] |  |  |  |  |  | No check in a release proves the texts of the parts that are no crate. `release:verify` looks for `luau0-src` only. Task 1.2 checks the three parts one time by hand, and its command builds the macOS file only, while musl and the C++ library are parts of the Linux binaries. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A release never goes out with a macOS program that has no Developer ID signature."] |  |  |  |  |  | I1 has no test for a `RELEASE_TAG` that is empty or not set in `release:verify`. D5 only says that the task gets the variable, and the planned tests run `dry-run` and a version. A script that takes no tag for a dry run passes them, and then skips each check of the certificate. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A dry run never uses a certificate and never sends a file to Apple."] |  |  |  |  |  | The test of I3 runs a dry run with no secret in the environment only. A script that uses the certificate whenever the variables have a value passes it. Then a dry run that gets the secrets signs with the certificate and calls Apple, which I3 forbids. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The check refuses a wrong signature"],"the program or the package does not pass the check of its signature"] |  |  |  |  |  | D5 adds about ten separate checks for macOS, and the plan asks for one failure of the program or the package. The wrong checksum of the package has no scenario at all. If the script loses the check of the runtime flag, of the identifier, of the ticket or of the package checksum, the planned tests can still pass. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: No path of the machine"],"the SBOM tool writes the path of the checkout into a name or an address"] |  |  |  |  |  | The scenario puts the path of the checkout into a name or an address, but cargo-cyclonedx writes it elsewhere. In the author's scratch output, the path stands in the `bom-ref` of the root in `metadata`, in the `bom-ref` of ten workspace crates and in the entries of `dependencies`. The final comparison of D7 reads names, versions and licenses only, so a path that stays passes. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The checksums belong to the signed files"],"The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package."] |  |  |  |  | severity? blocker 0.65 | No step compares `sha256.sum` with the signed files. `dist` writes it from the manifest that `release:sign` corrects, and the planned test uses a manifest that the test itself writes. `release:verify` reads the single checksum files only, and task 4.2 does not name `sha256.sum`. So a wrong field in the manifest publishes the checksum of an unsigned file. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `verify_refuses_an_unsigned_release`."] |  |  |  |  |  | Only stand-ins prove that a program with no Developer ID certificate is refused. A stand-in for `codesign` fails because the test tells it to, whatever requirement text the script gives. If that text is too weak, `verify_refuses_an_unsigned_release` passes, and the first signed release passes too. The real refusal is never seen. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["path","mise.toml",78] |  |  |  |  |  | release:sign and release:verify write the signing identifier again, beside the one in the task build. The design follows the build call by copy and names no single source for the value. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The project builds the archives, and dist does the rest"],"identifier = \\"io.github.mu-portal.mu-portal.pkg\\""] |  |  |  |  |  | The package identifier is written in the dist settings, the layout file and the pkgbuild call of release:sign. The planned comparison covers the first two only, not the one that builds the package. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path",".github/workflows/release.yml",152] |  |  |  |  |  | The build job and release:build replace the generated build job of dist, but Reuse does not name it. D2 drops its tag flag and its upload list from the manifest, with no reason. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The package"],"with the identifier `io.github.mu-portal.mu-portal.pkg` and the version of the release"] |  |  |  |  |  | The package version in a dry run is not defined. D4 gives `pkgbuild` the version of the release, but the signing step gets only the secrets, `RELEASE_TAG` and `GITHUB_REF`, and `RELEASE_TAG` is `dry-run` there. No scenario names the package version for a release either. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/release-signing/.openspec.yaml | 1391c805bb905833100723951a4e75dd228b01d1 |  |
| openspec/changes/release-signing/clarify.md | 505e552bcebd8650749b69cc3d51ee22b9b46650 |  |
| openspec/changes/release-signing/design.md | 43f0417e4e8adf2255ef3719f07ea0d5def5ea32 |  |
| openspec/changes/release-signing/explore.md | 818da76357ea95db818a7b7a353c92114935ec3a |  |
| openspec/changes/release-signing/proposal.md | 48b1c469cc59b068a26445fb8701406ad895b19d |  |
| openspec/changes/release-signing/specs/release/spec.md | 75acf3fcbb03e6a6ac7901ebea8cddcaa74b09b2 |  |
| openspec/changes/release-signing/tasks.md | sha256:8c5f36ae60681d41008f29e6f1e17c99e0aad4d795354b56a1fb2637540b95cd |  |
