---
verdict: approve
phase: plan
reviewed_at: 2026-12-23T23:24:22+00:00
head: 147ce900fdbfcfcac533ce5587e467833b6ecc8f
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | af03fef2b64482868ea1cb31b49fd49e0e5f695b | 6d76103c27673ef7764c61d5b7079829647046851b8409164fb3c3e49809a869 | c777293e12ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 147ce900fdbfcfcac533ce5587e467833b6ecc8f | e591fab360d9086c9f7547287bb0fe3b9be2f2c1e7decba0be3f5bb72cc6ea56 | c5bebf2907aa | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"or a license with no text, THEN the build SHALL fail."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | pap-2: The requirement says that the build fails for a license with no text. D8 runs the generator and compares the accepted licenses with deny.toml, but it names no step or option that finds a missing text, and no scenario or task tests it.; ped-1: Nothing in the plan makes the build fail for a crate whose license cannot be read. D8 names a plain `cargo about generate`. The help of cargo-about 0.9.3 says that only its option `--fail` gives a non-zero exit when a license expression cannot be read, synthesized or clarified. No scenario and no task names this case. |
| R-2 | 1 | 1 | blocker | in-change | drift | ["artifact",["design.md","D6: The proofs of origin"],"It first compares the list of archives, packages and SBOMs with the seven names that a release has."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  | severity? should-fix 0.66 | release:prove holds its own list of seven file names. That is one more copy of the target list, which the dist settings and the matrix of release-verify.yml already hold, and no planned test compares it. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each binary has a list of its crates"],"The SBOM SHALL list each crate whose code is in the binary, with its version and its license, and no other crate."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | D7 lists every normal dependency, so the SBOM names the procedural macros and their own crates (such as serde_derive and syn). They run in the compiler and are not in the binary, but the requirement and the goal ask for the crates in the binary and no other. The design gives no reason, and it even rejects cargo-auditable for leaving the macros out. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"IF a crate has a license that the policy in `deny.toml` does not allow"] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The license texts accept an exception of `deny.toml` for every crate. `deny.toml` allows CC0-1.0, BSL-1.0, CDLA-Permissive-2.0 and Unlicense for named crates only. With one flat list, the build passes for another crate with such a license, and the planned test asserts that flat list. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"and of each part of the binary that is no crate"] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | No check in a release proves the texts of the parts that are no crate. `release:verify` looks for `luau0-src` only. Task 1.2 checks the three parts one time by hand, and its command builds the macOS file only, while musl and the C++ library are parts of the Linux binaries. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A release never goes out with a macOS program that has no Developer ID signature."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | I1 has no test for a `RELEASE_TAG` that is empty or not set in `release:verify`. D5 only says that the task gets the variable, and the planned tests run `dry-run` and a version. A script that takes no tag for a dry run passes them, and then skips each check of the certificate. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A dry run never uses a certificate and never sends a file to Apple."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The test of I3 runs a dry run with no secret in the environment only. A script that uses the certificate whenever the variables have a value passes it. Then a dry run that gets the secrets signs with the certificate and calls Apple, which I3 forbids. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The check refuses a wrong signature"],"the program or the package does not pass the check of its signature"] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | D5 adds about ten separate checks for macOS, and the plan asks for one failure of the program or the package. The wrong checksum of the package has no scenario at all. If the script loses the check of the runtime flag, of the identifier, of the ticket or of the package checksum, the planned tests can still pass. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: No path of the machine"],"the SBOM tool writes the path of the checkout into a name or an address"] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The scenario puts the path of the checkout into a name or an address, but cargo-cyclonedx writes it elsewhere. In the author's scratch output, the path stands in the `bom-ref` of the root in `metadata`, in the `bom-ref` of ten workspace crates and in the entries of `dependencies`. The final comparison of D7 reads names, versions and licenses only, so a path that stays passes. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The checksums belong to the signed files"],"The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  | severity? blocker 0.65 | No step compares `sha256.sum` with the signed files. `dist` writes it from the manifest that `release:sign` corrects, and the planned test uses a manifest that the test itself writes. `release:verify` reads the single checksum files only, and task 4.2 does not name `sha256.sum`. So a wrong field in the manifest publishes the checksum of an unsigned file. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `verify_refuses_an_unsigned_release`."] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | Only stand-ins prove that a program with no Developer ID certificate is refused. A stand-in for `codesign` fails because the test tells it to, whatever requirement text the script gives. If that text is too weak, `verify_refuses_an_unsigned_release` passes, and the first signed release passes too. The real refusal is never seen. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["path","mise.toml",78] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | release:sign and release:verify write the signing identifier again, beside the one in the task build. The design follows the build call by copy and names no single source for the value. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The project builds the archives, and dist does the rest"],"identifier = \\"io.github.mu-portal.mu-portal.pkg\\""] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package identifier is written in the dist settings, the layout file and the pkgbuild call of release:sign. The planned comparison covers the first two only, not the one that builds the package. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path",".github/workflows/release.yml",152] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The build job and release:build replace the generated build job of dist, but Reuse does not name it. D2 drops its tag flag and its upload list from the manifest, with no reason. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The package"],"with the identifier `io.github.mu-portal.mu-portal.pkg` and the version of the release"] | fixed | ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package version in a dry run is not defined. D4 gives `pkgbuild` the version of the release, but the signing step gets only the secrets, `RELEASE_TAG` and `GITHUB_REF`, and `RELEASE_TAG` is `dry-run` there. No scenario names the package version for a release either. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/release-signing/.openspec.yaml | 1391c805bb905833100723951a4e75dd228b01d1 |  |
| openspec/changes/release-signing/clarify.md | 505e552bcebd8650749b69cc3d51ee22b9b46650 |  |
| openspec/changes/release-signing/design.md | c04f3eccd89195d33e71ff4258c3bf1509df07da |  |
| openspec/changes/release-signing/explore.md | c6a9e07cebe219206b7c1f8c4282b7bd5fa88dd0 |  |
| openspec/changes/release-signing/proposal.md | 08583dcbac9b4187c22793e0cc5c44ad7e6f6305 |  |
| openspec/changes/release-signing/specs/release/spec.md | abcc29f7580c477bd4671d82111bbefabe8c7abb |  |
| openspec/changes/release-signing/tasks.md | sha256:9b72e54e6b3c2a7c06cdce429c1182f364610e09889c621b376064a8a336af5e |  |
