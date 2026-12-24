---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-24T01:57:57+00:00
head: 269424877a94a7023b94fb47d9ea01be166a81ec
round: 5
next_id: 23
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-22 | verify | blocker | in-change | The cancel case of the_signing_leaves_nothing_behind sends TERM from the stand-in for xcrun as soon as that stand-in runs. This proves that the child started, not that the script has stored its process id in `request`. Order that fails: the script forks the request, the system pauses the script, the stand-in makes its fifo and sends TERM, and the script then runs its trap before `request=$!`. clean_up sees an empty `request` and kills nothing. The stand-in stays in `cat no-end` and holds the stderr pipe that the test reads to its end, so the test hangs until nextest stops it. The keychain and the secrets are deleted in that order, so the required behavior holds. The window is very short, so this is rare and needs a loaded machine. | crates/mu-cli/tests/release_tasks.rs:1862 — "let request = "mkfifo no-end; kill -TERM $PPID; exec cat no-end";" | Close the window in release:sign: set a flag before the request starts, and let clean_up kill the process of `$!` (with an empty default) while the flag is set. The shell sets `$!` at the fork, so a signal at any later moment ends the request, and the test no longer depends on the assignment. |  | severity? should-fix 0.66 | false-test |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-19 | should-fix | accepted | Two requirements use the same scenario title. The test a_signature_that_fails covers the one of the signing, and the test a_proof_that_fails covers the one of the proofs. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | af03fef2b64482868ea1cb31b49fd49e0e5f695b | 6d76103c27673ef7764c61d5b7079829647046851b8409164fb3c3e49809a869 | c777293e12ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 147ce900fdbfcfcac533ce5587e467833b6ecc8f | e591fab360d9086c9f7547287bb0fe3b9be2f2c1e7decba0be3f5bb72cc6ea56 | c5bebf2907aa | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 759bcc11553dba1456882aa50159a8a4e13acbe1 | 06fd4ba7fa7682152ad9a9dc10e89c4bae4382b7cae748776504915279f38a0f | c5bebf2907aa | changes-requested | 6 | 0 | 1 | 14 |  |
| 4 | implementation | retry | 8933e4d1158c21c6af1cb72cc5179563894334c1 | 62c2ee09a9acbd1e584434ef25cb9b4375594a70c8b748b92e0f1641cc1ce30d | c5bebf2907aa | approve | 0 | 0 | 0 | 6 |  |
| 5 | implementation | narrow | 269424877a94a7023b94fb47d9ea01be166a81ec | 62c2ee09a9acbd1e584434ef25cb9b4375594a70c8b748b92e0f1641cc1ce30d | c5bebf2907aa | changes-requested | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A release holds one archive for each platform | MET | dist-workspace.toml:12 — "targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]"; dist-workspace.toml:11 — "installers = ["pkg"]"; crates/mu-cli/tests/repo_config.rs:2615 — "assert_eq!(strings(&settings["installers"]), ["pkg"]);" |  | 3 |
| Each job of a release has a fixed machine | MET | .github/workflows/release-build.yml:64 — "runs-on: seattle-macos"; .github/workflows/release-build.yml:34 — "runner: seattle-macos"; crates/mu-cli/tests/repo_config.rs:2705 — "assert_eq!(runner, MACOS_MACHINE);"; crates/mu-cli/tests/repo_config.rs:2740 — "assert_eq!(builds, expected);" |  | 3 |
| The release workflow follows its settings | MET | mise.toml:200 — "run = "dist generate --check""; hk.pkl:43 — "check = "mise run lint:release""; crates/mu-cli/tests/repo_config.rs:2627 — "assert_eq!(commands, ["dist generate --check"]);" |  | 3 |
| Each action of a release has a fixed commit | MET | dist-workspace.toml:55 — "[dist.github-action-commits]"; .github/workflows/release-build.yml:121 — "- uses: actions/attest@"; crates/mu-cli/tests/repo_config.rs:2841 — "None => used.split_once('@').is_some_and(\|(_, at)\| is_commit(at)),"; crates/mu-cli/tests/repo_config.rs:2843 — "assert!(holds, "{path}: {used}");" |  | 3 |
| A change of a release file starts a dry run | MET | .github/workflows/release-start.yml:21 — "- packaging/**"; .github/workflows/release-start.yml:46 — "RELEASE_TAG: ${{ github.event_name == 'push' && github.ref_name \|\| 'dry-run' }}"; crates/mu-cli/tests/repo_config.rs:3317 — "assert_eq!(paths, expected);" |  | 3 |
| Each binary runs before a release is published | MET | mise.toml:835 — "alone server start --server "$socket" --config "$work/config""; mise.toml:730 — "\|\| refuse "The file $file of the archive is missing, is a link or is empty""; crates/mu-cli/tests/release_tasks.rs:517 — "assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);"; crates/mu-cli/tests/release_tasks.rs:574 — "fails_naming(&archive.verify(&[]), &[&format!("The {field} of mu")]);"; crates/mu-cli/tests/repo_config.rs:2911 — "assert_eq!(runs, targets);" |  | 5 |
| The macOS program of a release has a signature | MET | mise.toml:575 — "masked codesign "$@" --sign "$application" --keychain "$keychain" --timestamp "$content/mu""; mise.toml:759 — "codesign --verify --strict "$program" \|\| refuse "The signature of mu is wrong""; crates/mu-cli/tests/release_tasks.rs:1471 — "calls_in_work(&signing, "codesign"),"; crates/mu-cli/tests/release_tasks.rs:1089 — "fails_naming(&archive.verify(&[]), &[name]);"; crates/mu-cli/tests/release_tasks.rs:1168 — "fails_naming(&output, &["Developer ID Application"]);" |  | 5 |
| A release has an installer package for macOS | MET | mise.toml:588 — "pkgbuild --root "$root" --install-location / --identifier io.github.mu-portal.mu-portal.pkg"; mise.toml:791 — "cmp "$program" "$packed" \|\| refuse "The program in $package is not the one in the archive""; crates/mu-cli/tests/release_tasks.rs:1718 — "PACKED.map(\|file\| format!("./{file}"))"; crates/mu-cli/tests/release_tasks.rs:1226 — "fails_naming(&output, &["mu-portal-aarch64-apple-darwin.pkg", reason]);"; crates/mu-cli/tests/repo_config.rs:3221 — "assert_eq!(references, [PACKAGE_IDENTIFIER; 2]);" |  | 5 |
| Apple accepts the macOS files before a release | MET | mise.toml:601 — "xcrun notarytool submit "$package" --wait --timeout 30m --output-format json "$@""; mise.toml:610 — "if [ -z "$sent" ] \|\| [ "$status" != Accepted ]; then"; crates/mu-cli/tests/release_tasks.rs:1768 — "assert_eq!(calls[2..], [&submit[..], &["stapler", "staple", package]]);"; crates/mu-cli/tests/release_tasks.rs:1795 — "fails_naming(&output, &["the log of 0123", status]);"; crates/mu-cli/tests/release_tasks.rs:1551 — "assert_eq!(signing.0.calls("xcrun"), xcrun, "nothing for Apple");" |  | 5 |
| Only the signing job gets the certificate | MET | .github/workflows/release-build.yml:71 — "name: ${{ github.event.inputs.tag == 'dry-run' && 'dry-run' \|\| 'release' }}"; mise.toml:514 — "trap clean_up EXIT"; crates/mu-cli/tests/repo_config.rs:3098 — "[("sign".to_owned(), Json::from("mise run release:sign"))]"; crates/mu-cli/tests/repo_config.rs:3156 — "assert_eq!(runs, ["mise run release:sign"]);"; crates/mu-cli/tests/release_tasks.rs:1857 — "signing.left_nothing();" |  | 5 |
| The checksums belong to the signed files | MET | mise.toml:625 — "printf '%s *%s\\n' "$sum" "$file" > "$work/finished/$file.sha256""; .github/workflows/release-build.yml:37 — "upload: unsigned-aarch64-apple-darwin"; crates/mu-cli/tests/release_tasks.rs:1900 — "assert_eq!(sums, format!("{} *{file}\\n", sum.expect("a checksum")));"; crates/mu-cli/tests/release_tasks.rs:1910 — "fails_naming(&signing.sign(&DRY_RUN_ENV), &["no checksum", missing]);"; crates/mu-cli/tests/repo_config.rs:3180 — "assert_eq!(entry["upload"], format!("{start}{target}"));" |  | 5 |
| Each file for a user has a proof of its origin | MET | mise.toml:674 — "cosign sign-blob --yes --bundle "$bundle" "target/distrib/$file" < /dev/null"; mise.toml:665 — "refuse "The uploads do not hold exactly the files of the plan: $wrong""; crates/mu-cli/tests/release_tasks.rs:1998 — "assert_eq!(pair[0], ["sign-blob", "--yes", "--bundle", bundle, &path]);"; crates/mu-cli/tests/release_tasks.rs:2046 — "fails_naming(&prove(&tools), &[file]);"; crates/mu-cli/tests/release_tasks.rs:2083 — "fails_naming(&prove(&tools), &[&format!("{upload}/{file}")]);" |  | 5 |
| GitHub attests a release only | MET | .github/workflows/release.yml:228 — "artifacts/*"; .github/workflows/release.yml:172 — "needs.plan.outputs.publishing == 'true'"; .github/workflows/release-build.yml:122 — "if: github.event.inputs.tag != 'dry-run'"; crates/mu-cli/tests/repo_config.rs:3237 — "assert!(at < publish, "the attestation comes first");"; crates/mu-cli/tests/repo_config.rs:3269 — "assert_eq!(attested, expected);"; crates/mu-cli/tests/repo_config.rs:3023 — "assert_eq!(conditions(BUILD_WORKFLOW), vec![attest; 3]);" |  | 3 |
| Each binary has a list of its crates | MET | mise.toml:443 — "refuse "The SBOM does not list exactly the crates of the program: $wrong""; packaging/sbom/filter.jq:4 — "\| .components \|= map(select($inside["\\(.name) \\(.version)"]))"; crates/mu-cli/tests/release_tasks.rs:1024 — "["mu-core 0.2.0", "serde 1.0.2", "luau0-src 0.24.1+luau748"]"; crates/mu-cli/tests/release_tasks.rs:1046 — "fails_naming(&output, &["no license", "serde 1.0.2"]);"; crates/mu-cli/tests/release_tasks.rs:1070 — "fails_naming(&output, &["a path of this machine"]);" |  | 5 |
| Each archive holds the license texts of its crates | MET | mise.toml:363 — "refuse "The license texts leave out these crates: $missing""; mise.toml:745 — "refuse "The license texts leave out this part: $1""; crates/mu-cli/tests/release_tasks.rs:535 — "fails_naming(&missing.pack().verify(&[]), &[&reason]);"; crates/mu-cli/tests/release_tasks.rs:1272 — "fails_naming(&archive.pack().verify(&[]), &["leave out", name]);"; crates/mu-cli/tests/repo_config.rs:2773 — "assert_eq!(texts, policy);" |  | 5 |

## Post-merge proofs

| task | requirements | reviewed | ran | exit | commit |
|---|---|---|---|---|---|
| 6.1 | Each file for a user has a proof of its origin; Each binary has a list of its crates; A release has an installer package for macOS | gh release view v0.2.0-rc.2 --json assets --jq '[.assets[].name] \| (map(select(endswith(".tar.gz") or endswith(".pkg") or endswith(".cdx.json"))) \| length == 7) and (map(select(endswith(".sigstore.json"))) \| length == 7)' \| grep -qx true |  |  |  |
| 6.2 | The macOS program of a release has a signature; Apple accepts the macOS files before a release; GitHub attests a release only | d="$(mktemp -d)" && gh release download v0.2.0-rc.2 --pattern '*.pkg' --dir "$d" && gh attestation verify "$d/mu-portal-aarch64-apple-darwin.pkg" --repo mu-portal/mu-portal && xcrun stapler validate "$d/mu-portal-aarch64-apple-darwin.pkg" && spctl --assess --type install "$d/mu-portal-aarch64-apple-darwin.pkg" |  |  |  |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The settings name the archives | crates/mu-cli/tests/repo_config.rs: settings_name_the_archives | covered | pass | 3 |
| The runners of a release | crates/mu-cli/tests/repo_config.rs: the_runners_of_a_release | covered | pass | 3 |
| One build for each target | crates/mu-cli/tests/repo_config.rs: one_build_for_each_target | covered | pass | 3 |
| A task compares the two | crates/mu-cli/tests/repo_config.rs: lint_release_compares_the_workflow_with_the_settings | covered | pass | 3 |
| A hook step runs the task | crates/mu-cli/tests/repo_config.rs: a_hook_step_checks_the_release_workflow | covered | pass | 3 |
| One release of dist | crates/mu-cli/tests/repo_config.rs: one_release_of_dist | covered | pass | 3 |
| The actions of the workflows | crates/mu-cli/tests/repo_config.rs: each_action_of_a_release_has_a_commit | covered | pass | 3 |
| Renovate reads the settings | crates/mu-cli/tests/repo_config.rs: renovate_reads_the_release_settings | covered | pass | 3 |
| The files that start a dry run | crates/mu-cli/tests/repo_config.rs: a_release_file_starts_a_dry_run, a_version_tag_starts_a_release | covered | pass | 3 |
| A pull request publishes nothing | crates/mu-cli/tests/repo_config.rs: a_pull_request_is_a_dry_run | covered | pass | 3 |
| The attestation of the files | crates/mu-cli/tests/repo_config.rs: the_attestation_of_the_files | covered | pass | 3 |
| The attestation of the SBOMs | crates/mu-cli/tests/repo_config.rs: the_attestation_of_the_sboms, the_publishing_waits_for_the_builds | covered | pass | 3 |
| One run for each target | crates/mu-cli/tests/repo_config.rs: each_target_has_one_run | covered | pass | 5 |
| A good archive | crates/mu-cli/tests/release_tasks.rs: a_good_archive | covered | pass | 5 |
| A bad archive | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | covered | pass | 5 |
| A wrong build | crates/mu-cli/tests/release_tasks.rs: a_wrong_build | covered | pass | 5 |
| A Linux binary that is not static | crates/mu-cli/tests/release_tasks.rs: a_linux_binary_that_is_not_static | covered | pass | 5 |
| A server that does not work | crates/mu-cli/tests/release_tasks.rs: a_server_that_does_not_work | covered | pass | 5 |
| No other server is touched | crates/mu-cli/tests/release_tasks.rs: verify_names_its_own_server | covered | pass | 5 |
| A release signs the program | crates/mu-cli/tests/release_tasks.rs: a_release_signs_the_program | covered | pass | 5 |
| A dry run signs with no certificate | crates/mu-cli/tests/release_tasks.rs: a_dry_run_signs_with_no_certificate | covered | pass | 5 |
| A secret is missing | crates/mu-cli/tests/release_tasks.rs: a_secret_is_missing | covered | pass | 5 |
| A release from a branch | crates/mu-cli/tests/release_tasks.rs: a_release_from_a_branch | covered | pass | 5 |
| A signature that fails | crates/mu-cli/tests/release_tasks.rs: a_signature_that_fails | covered | pass | 5 |
| The check refuses a wrong signature | crates/mu-cli/tests/release_tasks.rs: the_check_refuses_a_wrong_signature | covered | pass | 5 |
| The check gets no tag | crates/mu-cli/tests/release_tasks.rs: the_check_gets_no_tag | covered | pass | 5 |
| The content of the package | crates/mu-cli/tests/release_tasks.rs: the_content_of_the_package | covered | pass | 5 |
| The layout of the package | crates/mu-cli/tests/repo_config.rs: the_layout_of_the_package | covered | pass | 5 |
| The package holds another program | crates/mu-cli/tests/release_tasks.rs: the_package_holds_another_program | covered | pass | 5 |
| The checksum of the package is wrong | crates/mu-cli/tests/release_tasks.rs: the_checksum_of_the_package_is_wrong | covered | pass | 5 |
| Apple accepts | crates/mu-cli/tests/release_tasks.rs: apple_accepts | covered | pass | 5 |
| Apple refuses | crates/mu-cli/tests/release_tasks.rs: apple_refuses | covered | pass | 5 |
| No answer from Apple | crates/mu-cli/tests/release_tasks.rs: no_answer_from_apple | covered | pass | 5 |
| A dry run asks for the tools only | crates/mu-cli/tests/release_tasks.rs: a_dry_run_asks_for_the_tools_only | covered | pass | 5 |
| One job names the secrets | crates/mu-cli/tests/repo_config.rs: one_job_names_the_secrets | covered | pass | 5 |
| The signing job builds nothing | crates/mu-cli/tests/repo_config.rs: the_signing_job_builds_nothing | covered | pass | 5 |
| Nothing stays behind | crates/mu-cli/tests/release_tasks.rs: the_signing_leaves_nothing_behind | covered | pass | 5 |
| New checksums | crates/mu-cli/tests/release_tasks.rs: new_checksums | covered | pass | 5 |
| The unsigned files are not published | crates/mu-cli/tests/repo_config.rs: the_unsigned_files_are_not_published | covered | pass | 5 |
| Each file gets a signature | crates/mu-cli/tests/release_tasks.rs: each_file_gets_a_signature | covered | pass | 5 |
| A signature that fails | crates/mu-cli/tests/release_tasks.rs: a_proof_that_fails | covered | pass | 5 |
| A file is missing | crates/mu-cli/tests/release_tasks.rs: a_file_is_missing | covered | pass | 5 |
| Only the crates of the binary | crates/mu-cli/tests/release_tasks.rs: only_the_crates_of_the_binary | covered | pass | 5 |
| A crate with C or C++ sources | crates/mu-cli/tests/release_tasks.rs: the_crates_of_the_program | covered | pass | 5 |
| A crate is missing | crates/mu-cli/tests/release_tasks.rs: a_crate_is_missing_from_the_sbom | covered | pass | 5 |
| No path of the machine | crates/mu-cli/tests/release_tasks.rs: no_path_of_the_machine | covered | pass | 5 |
| The settings of the archive | crates/mu-cli/tests/repo_config.rs: settings_name_the_archives | covered | pass | 5 |
| One policy for the licenses | crates/mu-cli/tests/repo_config.rs: one_policy_for_the_licenses | covered | pass | 5 |
| A crate with no license text | crates/mu-cli/tests/release_tasks.rs: a_crate_with_no_license_text | covered | pass | 5 |
| The file is missing or empty | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | covered | pass | 5 |
| The texts name the bundled code | crates/mu-cli/tests/release_tasks.rs: the_texts_name_the_bundled_code | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked && RELEASE_TARGET=aarch64-apple-darwin mise run release:sbom` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 5)
- exit 0: `mise install && mise exec -- cargo-about --version && mise exec -- cosign version` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 5)
- exit 0: `mise run lint:release` (round 5)
- exit 0: `mise run lint:release && mise run lint:actions && cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 5)
- exit 0: `mise run lint:release && mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 5)
- exit 0: `PR_TITLE="feat: sign the builds of a release" mise run lint:change-note` (round 5)
- exit 0: `RELEASE_TARGET=aarch64-apple-darwin mise run release:licenses && RELEASE_TARGET=x86_64-unknown-linux-musl mise run release:licenses && cargo nextest run -p mu-cli --test repo_config --test release_tasks --locked` (round 5)
- exit 0: `mise run check && mise run hooks:check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_dry_run_asks_for_the_tools_only)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_crate_is_missing_from_the_sbom)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_bad_archive)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_file_in_the_wrong_upload)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_dry_run_signs_with_no_certificate)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_crate_with_no_license_text)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_file_is_missing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_hook_step_checks_the_release_workflow)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_good_archive)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_pull_request_is_a_dry_run)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_linux_binary_that_is_not_static)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_proof_that_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_file_starts_a_dry_run)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_from_a_branch)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_secret_is_missing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_signs_the_program)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_version_tag_starts_a_release)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_signature_that_fails)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_server_that_does_not_work)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_action_of_a_release_has_a_commit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=apple_accepts)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_file_gets_a_signature)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_target_has_one_run)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=apple_refuses)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_wrong_build)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=lint_release_compares_the_workflow_with_the_settings)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_build_for_each_target)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_path_of_the_machine)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=new_checksums)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_job_names_the_secrets)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_policy_for_the_licenses)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_release_of_dist)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=only_the_crates_of_the_binary)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_answer_from_apple)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=renovate_reads_the_release_settings)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=settings_name_the_archives)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_attestation_of_the_files)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_attestation_of_the_sboms)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_check_gets_no_tag)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_checksum_of_the_package_is_wrong)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_crates_of_the_program)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_content_of_the_package)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_layout_of_the_package)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_publishing_waits_for_the_builds)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_runners_of_a_release)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_signing_job_builds_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_package_holds_another_program)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_check_refuses_a_wrong_signature)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_unsigned_files_are_not_published)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_texts_name_the_bundled_code)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=verify_names_its_own_server)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_license_texts_hold_the_files_of_the_crates)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_build_uploads_its_files)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_secret_in_the_wrong_form)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_proof_for_a_dry_run_on_a_tag)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_job_of_a_release_reads_the_cache)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_signing_leaves_nothing_behind)'` (round 5)

## Dropped

None.

## Lens notes

- verify: The commit after the approval changes a_secret_in_the_wrong_form only. Its third value is now valid base64 with no private key in it, so on Linux and on macOS only the check of the first line of the key can refuse it.
- verify: On Linux, base64 itself refuses the first two values of a_secret_in_the_wrong_form with the same message. So on Linux these two cases do not prove the check of the characters in release:sign. The comments of the test and of the script say that the base64 of macOS accepts such a text, so the cases count there.
- verify: The read checks of task 4.1 were not read again, because this narrow round changed no document.
- verify: Tasks 6.1 and 6.2 are open. Both are proof tasks under Post-merge.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"or a license with no text, THEN the build SHALL fail."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | pap-2: The requirement says that the build fails for a license with no text. D8 runs the generator and compares the accepted licenses with deny.toml, but it names no step or option that finds a missing text, and no scenario or task tests it.; ped-1: Nothing in the plan makes the build fail for a crate whose license cannot be read. D8 names a plain `cargo about generate`. The help of cargo-about 0.9.3 says that only its option `--fail` gives a non-zero exit when a license expression cannot be read, synthesized or clarified. No scenario and no task names this case. |
| R-2 | 1 | 3 | blocker | in-change | drift | ["artifact",["design.md","D6: The proofs of origin"],"It first compares the list of archives, packages and SBOMs with the seven names that a release has."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  | severity? should-fix 0.66 | release:prove holds its own list of seven file names. That is one more copy of the target list, which the dist settings and the matrix of release-verify.yml already hold, and no planned test compares it. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each binary has a list of its crates"],"The SBOM SHALL list each crate whose code is in the binary, with its version and its license, and no other crate."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | D7 lists every normal dependency, so the SBOM names the procedural macros and their own crates (such as serde_derive and syn). They run in the compiler and are not in the binary, but the requirement and the goal ask for the crates in the binary and no other. The design gives no reason, and it even rejects cargo-auditable for leaving the macros out. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"IF a crate has a license that the policy in `deny.toml` does not allow"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The license texts accept an exception of `deny.toml` for every crate. `deny.toml` allows CC0-1.0, BSL-1.0, CDLA-Permissive-2.0 and Unlicense for named crates only. With one flat list, the build passes for another crate with such a license, and the planned test asserts that flat list. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/release/spec.md","Requirement: Each archive holds the license texts of its crates"],"and of each part of the binary that is no crate"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | No check in a release proves the texts of the parts that are no crate. `release:verify` looks for `luau0-src` only. Task 1.2 checks the three parts one time by hand, and its command builds the macOS file only, while musl and the C++ library are parts of the Linux binaries. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A release never goes out with a macOS program that has no Developer ID signature."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | I1 has no test for a `RELEASE_TAG` that is empty or not set in `release:verify`. D5 only says that the task gets the variable, and the planned tests run `dry-run` and a version. A script that takes no tag for a dry run passes them, and then skips each check of the certificate. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I3: A dry run never uses a certificate and never sends a file to Apple."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The test of I3 runs a dry run with no secret in the environment only. A script that uses the certificate whenever the variables have a value passes it. Then a dry run that gets the secrets signs with the certificate and calls Apple, which I3 forbids. |
| R-8 | 1 | 4 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The check refuses a wrong signature"],"the program or the package does not pass the check of its signature"] | resolved | resolved in round 4 from fixed 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | D5 adds about ten separate checks for macOS, and the plan asks for one failure of the program or the package. The wrong checksum of the package has no scenario at all. If the script loses the check of the runtime flag, of the identifier, of the ticket or of the package checksum, the planned tests can still pass. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: No path of the machine"],"the SBOM tool writes the path of the checkout into a name or an address"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The scenario puts the path of the checkout into a name or an address, but cargo-cyclonedx writes it elsewhere. In the author's scratch output, the path stands in the `bom-ref` of the root in `metadata`, in the `bom-ref` of ten workspace crates and in the entries of `dependencies`. The final comparison of D7 reads names, versions and licenses only, so a path that stays passes. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The checksums belong to the signed files"],"The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  | severity? blocker 0.65 | No step compares `sha256.sum` with the signed files. `dist` writes it from the manifest that `release:sign` corrects, and the planned test uses a manifest that the test itself writes. `release:verify` reads the single checksum files only, and task 4.2 does not name `sha256.sum`. So a wrong field in the manifest publishes the checksum of an unsigned file. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `verify_refuses_an_unsigned_release`."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | Only stand-ins prove that a program with no Developer ID certificate is refused. A stand-in for `codesign` fails because the test tells it to, whatever requirement text the script gives. If that text is too weak, `verify_refuses_an_unsigned_release` passes, and the first signed release passes too. The real refusal is never seen. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["path","mise.toml",78] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | release:sign and release:verify write the signing identifier again, beside the one in the task build. The design follows the build call by copy and names no single source for the value. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The project builds the archives, and dist does the rest"],"identifier = \\"io.github.mu-portal.mu-portal.pkg\\""] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package identifier is written in the dist settings, the layout file and the pkgbuild call of release:sign. The planned comparison covers the first two only, not the one that builds the package. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path",".github/workflows/release.yml",152] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The build job and release:build replace the generated build job of dist, but Reuse does not name it. D2 drops its tag flag and its upload list from the manifest, with no reason. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The package"],"with the identifier `io.github.mu-portal.mu-portal.pkg` and the version of the release"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package version in a dry run is not defined. D4 gives `pkgbuild` the version of the release, but the signing step gets only the secrets, `RELEASE_TAG` and `GITHUB_REF`, and `RELEASE_TAG` is `dry-run` there. No scenario names the package version for a release either. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The documentation and the proof on GitHub"],"- [ ] 4.2 Prove the workflow on GitHub before the merge."] | resolved | resolved in round 4 from fixed 4bb17036de3cf928c74f6bc64a6041156d768ccf | 3 |  | severity? should-fix 0.66 | ver-1.2: Task 4.2 is not done. It is no post-merge task: it proves the workflow on GitHub with a dry run before the merge, and design.md leaves four unchecked facts about the runner, the environment and the tag to it.; ver-2.3: Task 4.2 is not done. It is no proof task under Post-merge and not the review: it asks for the dry run on GitHub before the merge, and for a check of its files. |
| R-17 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","mise.toml",682] | resolved | resolved in round 4 from fixed 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  | severity? should-fix 0.78 | For an archive with no THIRD-PARTY-LICENSES.txt, release:verify fails but does not name that file. The message prints the files that are there, so the missing one is the one name it leaves out. No test removes this file: a_bad_archive removes LICENSE only, and asserts only the words 'exactly its five files'. |
| R-18 | 3 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D8: The license texts"],"The template holds a fixed part for the code that is no crate (F36):"] | resolved | resolved in round 4 from fixed 6254ef293373fbae3fe5cc9566b93201be5ac5a6 | 3 |  |  | D8 says that the template holds a fixed part for the code that is no crate, with three parts. The template holds none. The task release:licenses appends the texts from the files of the Rust toolchain and of zig, and for Linux it adds three more parts (the C++ runtime, the unwinder and the runtime of zig). design.md records no deviation. |
| R-19 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A signature that fails"] | accepted | ticket: none; reason: Two requirements use the same scenario title. The test a_signature_that_fails covers the one of the signing, and the test a_proof_that_fails covers the one of the proofs. |  |  |  | delta scenario 'A signature that fails' has 1 matrix rows for 2 requirements |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The macOS program of a release has a signature"] | resolved | resolved in round 4 from fixed 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | the requirement 'The macOS program of a release has a signature' is PARTIAL: The code holds. The scenario `The check refuses a wrong signature` asks that each check fails alone. Its only test lets each call of codesign fail, so it still passes if `codesign --verify --strict` of mise.toml line 705 is removed (ver-1). |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each archive holds the license texts of its crates"] | resolved | resolved in round 4 from fixed 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | the requirement 'Each archive holds the license texts of its crates' is PARTIAL: The scenario The file is missing or empty says: 'THEN the script fails and names the file'. For an archive with no THIRD-PARTY-LICENSES.txt, release:verify prints only the four files that are there, so its message does not name the missing file. No test removes this file. The other scenarios hold and have tests. |
| R-22 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/release_tasks.rs",1862] | fixed | 831bfa31a074228572fa09c0838df8aedcfc3330 | 5 |  | severity? should-fix 0.66 | The cancel case of the_signing_leaves_nothing_behind sends TERM from the stand-in for xcrun as soon as that stand-in runs. This proves that the child started, not that the script has stored its process id in `request`. Order that fails: the script forks the request, the system pauses the script, the stand-in makes its fifo and sends TERM, and the script then runs its trap before `request=$!`. clean_up sees an empty `request` and kills nothing. The stand-in stays in `cat no-end` and holds the stderr pipe that the test reads to its end, so the test hangs until nextest stops it. The keychain and the secrets are deleted in that order, so the required behavior holds. The window is very short, so this is rare and needs a loaded machine. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261223-185203.435.yaml | b619ca6b1465f9c16b39a943ee968f9f1d401cce | sha256:157fb310eac712f12b92ef5d1e47d2c20647caa469f66da513217f6a33c0666f |
| .github/build-setup.yml | absent | sha256:bd7bb482fcdea905440541f68607cccb130df6a3afecc48af5e404089ed1211d |
| .github/rulesets/version-tags.json | 80a329c1d18272d03dc0ccbf630db355a3ce6407 | sha256:7b9ae4253b0c92a1ce6d9e6acb8ce1e3082c7367e3cc8a2a5771ea908ff53912 |
| .github/workflows/release-build.yml | 91a6175673a7917396eb01442d5cf6fd68a59f71 | sha256:4cbb3a1add928229db1a9a415782358f7be12ac42adaf6721254e1b88c025752 |
| .github/workflows/release-start.yml | 72636f05ec835387f88c3319d527690c6d50062c | sha256:7b8937ec52e856d91f38c7beedfe39dfec29df5f99dc13e4244f1f1a48a8c2ea |
| .github/workflows/release-verify.yml | 11ed10a0d3a0568c4e6b89d0b04b74b59e6d0a96 | sha256:fc8860d8882e3b259f698ab58027816171437197c14a57efca033c81034e8d67 |
| .github/workflows/release.yml | 20f55987fa819b623aac232f1c18c3395ad4f347 | sha256:6e94f269ad7c0c0368a95e9329729127b8dcc2ad22b0e1e5785c58cbc0788ea2 |
| CONTRIBUTING.md | 7b8cd8423aae716da47a6ed85b6b4a31881c61ee | sha256:4261eba71b1010b86d2b9c3f30569a5571884a97f20efff00160d25b8287bb33 |
| SECURITY.md | 7b8a1191d1c97b6baf23e439dbcf922364135f27 | sha256:babf844125822fc810c76c505c7cbb1a202b4966aa7da9272bb04186a19e24fe |
| crates/mu-cli/dist.toml | 681903ce827e7ac5c12b1aefe85f78e74f5ec9ad | sha256:173192d18ec967b8ff18140fe82ee737391ed26231a3a06185f46ad74d56f692 |
| crates/mu-cli/tests/build_task.rs | c97810beab2bac6ce60cc3bb86005626509135e8 | sha256:70565710e560955d801aa3b0418e52c227463b398ca6e696c0d37862fd66ef39 |
| crates/mu-cli/tests/release_tasks.rs | ecd6b60c85d453e0cf04419b0955fe668cd5f1dc | sha256:9c7b84548e5a32657e90fee2a827c33fd9d4b3296c730be4775ff5023e67e117 |
| crates/mu-cli/tests/repo_config.rs | d976224ae7ebb583ff4fd6f9859c866eccd7d270 | sha256:b5e6df75af65c01720cb450c914268cb25b9b6a4b37b38a3f2d5abb212d71613 |
| crates/mu-cli/tests/support/mod.rs | 8f4183555cc8c8bb3380ce67db2efd5f858b769c | sha256:2d5887b62f4c0f9bdb496c594762ac656832c845763841e784e86845aef7efea |
| dist-workspace.toml | c541d578612319f06051911031721fa875bc4c31 | sha256:e2165617763db7b3e2cf2575d30ad420226193daaa8fb2b7b8a0e7db44b4f595 |
| docs/src/content/docs/contributing/build.md | ee840439ce98b8377752dce25b232010044bf01c | sha256:437bc57e91f61a58c920072e65f980ef9d8224b105908abdf1112fdfc242976e |
| docs/src/content/docs/contributing/changelog.md | abbff5727c0fbdc7eaa463399cf8245b1272acf9 | sha256:6c847e1c9f4e57a56791015db4cd9478c0983512c3e89786b7c6b1c9131e5447 |
| docs/src/content/docs/contributing/release-signing.md | e91ceb1bd45437f90f4e483b27ea8e4b019cb101 | sha256:c41c3ec7513ad820e3bac13d17ea3123b09690897aaf33225a1104b07531af6a |
| docs/src/content/docs/decisions/code-signature.md | 7342068447713c0fefbee40b03f6ef8e10c712f2 | sha256:f78c67da390a7f269458418d97431fcaa7d907a23d2048556bc060599cfa956b |
| docs/src/content/docs/decisions/releases.md | 7be0af9349568ddf4b48914bbe4b472f1cc0e096 | sha256:8d171aaa6bcc7cdc8c9e60d2150cf189c7438fb7b03196262a14b56527957d10 |
| docs/src/content/docs/guides/check-a-download.md | 166ad9541857ed359feb6fb9fc47b8f0d811f096 | sha256:9001790de3aa4e3034420c959a1ad65ad72c7bc2203f841dffdc8126e5b3cc34 |
| docs/src/content/docs/guides/secrets.md | a88695e18f835b4f693bb32ae773e2e487c1ff1c | sha256:ec9f0d43977ce1e7f4d23fd3ece58be6ce80e513830605464363e4fe6a6be5d0 |
| hk.pkl | 65d5499fcca94ec0af0fffa7c96890c0d9cf837a | sha256:d4ec84f878840715c56d901668488309efc842c26ea4831f8887b26ef9ae0e7a |
| mise.toml | d63bb44a2d2f37ba6605fbb8104e588ce8d4f1ae | sha256:93552af6230d15d9aad90326bbf01104816288d44d8d1efafec96d5e789f5c38 |
| openspec/changes/release-signing/.openspec.yaml | 1391c805bb905833100723951a4e75dd228b01d1 |  |
| openspec/changes/release-signing/clarify.md | 505e552bcebd8650749b69cc3d51ee22b9b46650 |  |
| openspec/changes/release-signing/design.md | dbbbc2adba53f8cebc5e7fadc03848253c2c5f84 |  |
| openspec/changes/release-signing/explore.md | c6a9e07cebe219206b7c1f8c4282b7bd5fa88dd0 |  |
| openspec/changes/release-signing/proposal.md | 9ef421559dd9daaac8065539656ea167ee1ee795 |  |
| openspec/changes/release-signing/specs/release/spec.md | abcc29f7580c477bd4671d82111bbefabe8c7abb |  |
| openspec/changes/release-signing/tasks.md | sha256:9b72e54e6b3c2a7c06cdce429c1182f364610e09889c621b376064a8a336af5e |  |
| openspec/review.json | absent |  |
| packaging/licenses/about.hbs | d411120b0c6870f6cc57d15017a8cff093be7a38 | sha256:50e9eb3dd119d269aaf335eb9b0c0bbeeeb821baa93bb8db20acc141105d41cf |
| packaging/licenses/about.toml | d8f9eab9f7113a30f63255f23ecffd891e6e047c | sha256:b2dc3f6c2003b28d7dd20279da105ff3b48455527e03c26d255e670f3270b749 |
| packaging/macos/distribution.xml | 7bbf0d091e89905e60f2a6566f0dc383d65650e6 | sha256:7f716309d48353ccd157ca8dc400a517da8e7adb31b71538342b398bd9a8ebc5 |
| packaging/sbom/filter.jq | 4e5b25d7aa912a0893a11e32be58ed79baafeea1 | sha256:1bf32a0307ee78bbde5c2a07da144b6764dddf1a609c305a2cccbd39cd536e84 |
| renovate.json | 7499966f7c3d87c712a015c298c56b40af013715 | sha256:6cc891314bf7faa4f213067a0e7ddda5167e6e44610bd523b084f282c922155c |

## Plan review (2026-12-23)

Verdict approve at head 147ce900fdbfcfcac533ce5587e467833b6ecc8f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
