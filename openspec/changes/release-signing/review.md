---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-24T00:33:05+00:00
head: 759bcc11553dba1456882aa50159a8a4e13acbe1
round: 3
next_id: 22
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
| R-8 | verify | blocker | in-change | The case for a wrong signature of mu lets every call of codesign fail. If the check `codesign --verify --strict` of release:verify is removed, the next call, `codesign --display`, fails too, and its message `The signature of mu cannot be read` also holds the expected words `signature of mu`. So the test passes without the check. No other test sees the loss. For a dry run, this call is the only check that the signature is valid. | crates/mu-cli/tests/release_tasks.rs:933 — "broken.tools.file("bin/codesign", "exit 1");" | Let only the call `--verify --strict <program>` with no requirement fail, keep the good answer of `--display`, and expect `The signature of mu is wrong` for a version and for `dry-run`. Give the failure of `--display` a case of its own with `cannot be read`. | regression |  | false-test |
| R-16 | verify | blocker | in-change | ver-1.2: Task 4.2 is not done. It is no post-merge task: it proves the workflow on GitHub with a dry run before the merge, and design.md leaves four unchecked facts about the runner, the environment and the tag to it.; ver-2.3: Task 4.2 is not done. It is no proof task under Post-merge and not the review: it asks for the dry run on GitHub before the merge, and for a check of its files. | tasks.md > 4. The documentation and the proof on GitHub — "- [ ] 4.2 Prove the workflow on GitHub before the merge." | ver-1.2: Open the pull request, let its dry run finish, do each check of task 4.2 with its files, and then tick the box.; ver-2.3: Open the pull request, let the dry run pass, do each check of task 4.2 on its files, and tick the box. |  | severity? should-fix 0.66 | unmet-requirement |
| R-17 | verify | blocker | in-change | For an archive with no THIRD-PARTY-LICENSES.txt, release:verify fails but does not name that file. The message prints the files that are there, so the missing one is the one name it leaves out. No test removes this file: a_bad_archive removes LICENSE only, and asserts only the words 'exactly its five files'. | mise.toml:682 — "./$name/mu" ] \|\| refuse "The archive does not hold exactly its five files: $files"" | Let release:verify name each missing file, for example with a diff of the expected and the found list in the message. In a_bad_archive, remove THIRD-PARTY-LICENSES.txt too, and assert that stderr holds its name. |  | severity? should-fix 0.78 | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'The macOS program of a release has a signature' is PARTIAL: The code holds. The scenario `The check refuses a wrong signature` asks that each check fails alone. Its only test lets each call of codesign fail, so it still passes if `codesign --verify --strict` of mise.toml line 705 is removed (ver-1). | review > requirement — "The macOS program of a release has a signature" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'Each archive holds the license texts of its crates' is PARTIAL: The scenario The file is missing or empty says: 'THEN the script fails and names the file'. For an archive with no THIRD-PARTY-LICENSES.txt, release:verify prints only the four files that are there, so its message does not name the missing file. No test removes this file. The other scenarios hold and have tests. | review > requirement — "Each archive holds the license texts of its crates" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-18 | verify | should-fix | in-change | D8 says that the template holds a fixed part for the code that is no crate, with three parts. The template holds none. The task release:licenses appends the texts from the files of the Rust toolchain and of zig, and for Linux it adds three more parts (the C++ runtime, the unwinder and the runtime of zig). design.md records no deviation. | design.md > D8: The license texts — "The template holds a fixed part for the code that is no crate (F36):" | Correct D8 in design.md: the task appends the text of each part from the files of the pinned tools, and the table names the six parts. |  |  | drift |
| R-19 | verify | should-fix | in-change | delta scenario 'A signature that fails' has 1 matrix rows for 2 requirements | review > absent-row — "A signature that fails" | add the row with its covering task or test |  |  | unmet-requirement |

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

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A release holds one archive for each platform | MET | dist-workspace.toml:12 — "targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]"; dist-workspace.toml:11 — "installers = ["pkg"]"; crates/mu-cli/tests/repo_config.rs:2615 — "assert_eq!(strings(&settings["installers"]), ["pkg"]);" |  | 3 |
| Each job of a release has a fixed machine | MET | .github/workflows/release-build.yml:64 — "runs-on: seattle-macos"; .github/workflows/release-build.yml:34 — "runner: seattle-macos"; crates/mu-cli/tests/repo_config.rs:2705 — "assert_eq!(runner, MACOS_MACHINE);"; crates/mu-cli/tests/repo_config.rs:2740 — "assert_eq!(builds, expected);" |  | 3 |
| The release workflow follows its settings | MET | mise.toml:200 — "run = "dist generate --check""; hk.pkl:43 — "check = "mise run lint:release""; crates/mu-cli/tests/repo_config.rs:2627 — "assert_eq!(commands, ["dist generate --check"]);" |  | 3 |
| Each action of a release has a fixed commit | MET | dist-workspace.toml:55 — "[dist.github-action-commits]"; .github/workflows/release-build.yml:121 — "- uses: actions/attest@"; crates/mu-cli/tests/repo_config.rs:2841 — "None => used.split_once('@').is_some_and(\|(_, at)\| is_commit(at)),"; crates/mu-cli/tests/repo_config.rs:2843 — "assert!(holds, "{path}: {used}");" |  | 3 |
| A change of a release file starts a dry run | MET | .github/workflows/release-start.yml:21 — "- packaging/**"; .github/workflows/release-start.yml:46 — "RELEASE_TAG: ${{ github.event_name == 'push' && github.ref_name \|\| 'dry-run' }}"; crates/mu-cli/tests/repo_config.rs:3317 — "assert_eq!(paths, expected);" |  | 3 |
| Each binary runs before a release is published | MET | mise.toml:780 — "alone server start --server "$socket" --config "$work/config""; crates/mu-cli/tests/release_tasks.rs:487 — "assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);"; crates/mu-cli/tests/release_tasks.rs:542 — "fails_naming(&archive.verify(&[]), &[&format!("The {field} of mu")]);" |  | 3 |
| The macOS program of a release has a signature | PARTIAL | mise.toml:532 — "codesign "$@" --sign "$application" --keychain "$keychain" --timestamp "$content/mu""; mise.toml:705 — "codesign --verify --strict "$program" \|\| refuse "The signature of mu is wrong""; crates/mu-cli/tests/release_tasks.rs:933 — "broken.tools.file("bin/codesign", "exit 1");" | The code holds. The scenario `The check refuses a wrong signature` asks that each check fails alone. Its only test lets each call of codesign fail, so it still passes if `codesign --verify --strict` of mise.toml line 705 is removed (ver-1). | 3 |
| A release has an installer package for macOS | MET | mise.toml:545 — "--identifier io.github.mu-portal.mu-portal.pkg --version "${RELEASE_VERSION#v}""; mise.toml:737 — "cmp "$program" "$packed" \|\| refuse "The program in $package is not the one in the archive""; crates/mu-cli/tests/release_tasks.rs:1501 — "PACKED.map(\|file\| format!("./{file}"))"; crates/mu-cli/tests/release_tasks.rs:1053 — "fails_naming(&output, &["mu-portal-aarch64-apple-darwin.pkg", reason]);" |  | 3 |
| Apple accepts the macOS files before a release | MET | mise.toml:559 — "answer="$(notary submit "$package" --wait --timeout 30m --output-format json)" \|\| sent="; mise.toml:569 — "xcrun stapler staple "$package""; crates/mu-cli/tests/release_tasks.rs:1551 — "assert_eq!(calls[2..], [&submit[..], &["stapler", "staple", package]]);"; crates/mu-cli/tests/release_tasks.rs:1578 — "fails_naming(&output, &["the log of 0123", status]);" |  | 3 |
| Only the signing job gets the certificate | MET | .github/workflows/release-build.yml:83 — "MACOS_CERTIFICATES: ${{ secrets.MACOS_CERTIFICATES }}"; mise.toml:484 — "trap clean_up EXIT"; crates/mu-cli/tests/repo_config.rs:3098 — "[("sign".to_owned(), Json::from("mise run release:sign"))]"; crates/mu-cli/tests/release_tasks.rs:1261 — "assert_eq!(of("create-keychain"), of("delete-keychain"));" |  | 3 |
| The checksums belong to the signed files | MET | mise.toml:573 — "COPYFILE_DISABLE=1 tar -czf "$work/finished/$name.tar.gz" -C "$work/archive" "$name""; mise.toml:578 — "printf '%s *%s\\n' "$sum" "$file" > "$work/finished/$file.sha256""; crates/mu-cli/tests/release_tasks.rs:1671 — "assert_eq!(sums, format!("{} *{file}\\n", sum.expect("a checksum")));" |  | 3 |
| Each file for a user has a proof of its origin | MET | mise.toml:622 — "cosign sign-blob --yes --bundle "$bundle" "target/distrib/$file" < /dev/null \|\| refuse "cosign cannot sign $file""; mise.toml:619 — "identity="https://github.com/$GITHUB_REPOSITORY/.github/workflows/release-build.yml@$GITHUB_REF""; crates/mu-cli/tests/release_tasks.rs:1757 — "assert_eq!(calls.len(), 2 * PROVED.len());"; crates/mu-cli/tests/release_tasks.rs:1794 — "fails_naming(&prove(&tools), &[file]);" |  | 3 |
| GitHub attests a release only | MET | .github/workflows/release.yml:228 — "artifacts/*"; .github/workflows/release.yml:172 — "needs.plan.outputs.publishing == 'true'"; .github/workflows/release-build.yml:122 — "if: github.event.inputs.tag != 'dry-run'"; crates/mu-cli/tests/repo_config.rs:3237 — "assert!(at < publish, "the attestation comes first");"; crates/mu-cli/tests/repo_config.rs:3269 — "assert_eq!(attested, expected);"; crates/mu-cli/tests/repo_config.rs:3023 — "assert_eq!(conditions(BUILD_WORKFLOW), vec![attest; 3]);" |  | 3 |
| Each binary has a list of its crates | MET | mise.toml:335 — "printf '%s\\n' "$all" \| awk '$1 ~ /-src$/'"; mise.toml:415 — "refuse "The SBOM does not list exactly the crates of the program: $wrong""; mise.toml:418 — "if grep -Fq -e "$PWD" -e file:// "$new/sbom"; then"; packaging/sbom/filter.jq:4 — "\| .components \|= map(select($inside["\\(.name) \\(.version)"]))"; crates/mu-cli/tests/release_tasks.rs:664 — "assert_eq!(fs::read_to_string(list).expect("the list"), CRATES);"; crates/mu-cli/tests/release_tasks.rs:858 — "["mu-core 0.2.0", "serde 1.0.2", "luau0-src 0.24.1+luau748"]"; crates/mu-cli/tests/release_tasks.rs:873 — "fails_naming(&output, &["luau0-src 0.24.1+luau748"]);"; crates/mu-cli/tests/release_tasks.rs:904 — "fails_naming(&output, &["a path of this machine"]);" |  | 3 |
| Each archive holds the license texts of its crates | PARTIAL | crates/mu-cli/dist.toml:9 — "include = ["../../target/licenses/THIRD-PARTY-LICENSES.txt"]"; mise.toml:363 — "refuse "The license texts leave out these crates: $missing""; mise.toml:682 — "./$name/mu" ] \|\| refuse "The archive does not hold exactly its five files: $files""; crates/mu-cli/tests/repo_config.rs:2773 — "assert_eq!(texts, policy);"; crates/mu-cli/tests/release_tasks.rs:502 — "fails_naming(&missing.pack().verify(&[]), &["exactly its five files"]);"; crates/mu-cli/tests/release_tasks.rs:1094 — "fails_naming(&archive.pack().verify(&[]), &["leave out", name]);" | The scenario The file is missing or empty says: 'THEN the script fails and names the file'. For an archive with no THIRD-PARTY-LICENSES.txt, release:verify prints only the four files that are there, so its message does not name the missing file. No test removes this file. The other scenarios hold and have tests. | 3 |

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
| One run for each target | crates/mu-cli/tests/repo_config.rs: each_target_has_one_run | covered | pass | 3 |
| A good archive | crates/mu-cli/tests/release_tasks.rs: a_good_archive | covered | pass | 3 |
| A bad archive | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | covered | pass | 3 |
| A wrong build | crates/mu-cli/tests/release_tasks.rs: a_wrong_build | covered | pass | 3 |
| A Linux binary that is not static | crates/mu-cli/tests/release_tasks.rs: a_linux_binary_that_is_not_static | covered | pass | 3 |
| A server that does not work | crates/mu-cli/tests/release_tasks.rs: a_server_that_does_not_work | covered | pass | 3 |
| No other server is touched | crates/mu-cli/tests/release_tasks.rs: verify_names_its_own_server | covered | pass | 3 |
| A release signs the program | crates/mu-cli/tests/release_tasks.rs: a_release_signs_the_program | covered | pass | 3 |
| A dry run signs with no certificate | crates/mu-cli/tests/release_tasks.rs: a_dry_run_signs_with_no_certificate | covered | pass | 3 |
| A secret is missing | crates/mu-cli/tests/release_tasks.rs: a_secret_is_missing | covered | pass | 3 |
| A release from a branch | crates/mu-cli/tests/release_tasks.rs: a_release_from_a_branch | covered | pass | 3 |
| A signature that fails | crates/mu-cli/tests/release_tasks.rs: a_signature_that_fails (the signing), a_proof_that_fails (cosign) | covered | pass | 3 |
| The check refuses a wrong signature | crates/mu-cli/tests/release_tasks.rs: the_check_refuses_a_wrong_signature | partial | pass | 3 |
| The check gets no tag | crates/mu-cli/tests/release_tasks.rs: the_check_gets_no_tag | covered | pass | 3 |
| The content of the package | crates/mu-cli/tests/release_tasks.rs: the_content_of_the_package | covered | pass | 3 |
| The layout of the package | crates/mu-cli/tests/repo_config.rs: the_layout_of_the_package | covered | pass | 3 |
| The package holds another program | crates/mu-cli/tests/release_tasks.rs: the_package_holds_another_program | covered | pass | 3 |
| The checksum of the package is wrong | crates/mu-cli/tests/release_tasks.rs: the_checksum_of_the_package_is_wrong | covered | pass | 3 |
| Apple accepts | crates/mu-cli/tests/release_tasks.rs: apple_accepts | covered | pass | 3 |
| Apple refuses | crates/mu-cli/tests/release_tasks.rs: apple_refuses | covered | pass | 3 |
| No answer from Apple | crates/mu-cli/tests/release_tasks.rs: no_answer_from_apple | covered | pass | 3 |
| A dry run asks for the tools only | crates/mu-cli/tests/release_tasks.rs: a_dry_run_asks_for_the_tools_only | covered | pass | 3 |
| One job names the secrets | crates/mu-cli/tests/repo_config.rs: one_job_names_the_secrets | covered | pass | 3 |
| The signing job builds nothing | crates/mu-cli/tests/repo_config.rs: the_signing_job_builds_nothing | covered | pass | 3 |
| Nothing stays behind | crates/mu-cli/tests/release_tasks.rs: the_signing_leaves_nothing_behind | covered | pass | 3 |
| New checksums | crates/mu-cli/tests/release_tasks.rs: new_checksums | covered | pass | 3 |
| The unsigned files are not published | crates/mu-cli/tests/repo_config.rs: the_unsigned_files_are_not_published | covered | pass | 3 |
| Each file gets a signature | crates/mu-cli/tests/release_tasks.rs: each_file_gets_a_signature | covered | pass | 3 |
| A file is missing | crates/mu-cli/tests/release_tasks.rs: a_file_is_missing, a_file_in_the_wrong_upload | covered | pass | 3 |
| The attestation of the files | crates/mu-cli/tests/repo_config.rs: the_attestation_of_the_files | covered | pass | 3 |
| The attestation of the SBOMs | crates/mu-cli/tests/repo_config.rs: the_attestation_of_the_sboms, the_publishing_waits_for_the_builds | covered | pass | 3 |
| Only the crates of the binary | crates/mu-cli/tests/release_tasks.rs: only_the_crates_of_the_binary | covered | pass | 3 |
| A crate with C or C++ sources | crates/mu-cli/tests/release_tasks.rs: the_crates_of_the_program, only_the_crates_of_the_binary | covered | pass | 3 |
| A crate is missing | crates/mu-cli/tests/release_tasks.rs: a_crate_is_missing_from_the_sbom | covered | pass | 3 |
| No path of the machine | crates/mu-cli/tests/release_tasks.rs: no_path_of_the_machine | covered | pass | 3 |
| The settings of the archive | crates/mu-cli/tests/repo_config.rs: settings_name_the_archives | covered | pass | 3 |
| One policy for the licenses | crates/mu-cli/tests/repo_config.rs: one_policy_for_the_licenses | covered | pass | 3 |
| A crate with no license text | crates/mu-cli/tests/release_tasks.rs: a_crate_with_no_license_text | covered | pass | 3 |
| The file is missing or empty | crates/mu-cli/tests/release_tasks.rs: a_bad_archive | partial | pass | 3 |
| The texts name the bundled code | crates/mu-cli/tests/release_tasks.rs: the_texts_name_the_bundled_code | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --locked && RELEASE_TARGET=aarch64-apple-darwin mise run release:sbom` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 3)
- exit 0: `mise install && mise exec -- cargo-about --version && mise exec -- cosign version` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `mise run lint:release` (round 3)
- exit 0: `mise run lint:release && mise run lint:actions && cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked` (round 3)
- exit 0: `mise run lint:release && mise run lint:actions && cargo nextest run -p mu-cli --test repo_config --locked` (round 3)
- exit 0: `PR_TITLE="feat: sign the builds of a release" mise run lint:change-note` (round 3)
- exit 0: `RELEASE_TARGET=aarch64-apple-darwin mise run release:licenses && RELEASE_TARGET=x86_64-unknown-linux-musl mise run release:licenses && cargo nextest run -p mu-cli --test repo_config --test release_tasks --locked` (round 3)
- exit 0: `mise run check && mise run hooks:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_bad_archive)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_crate_is_missing_from_the_sbom)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_crate_with_no_license_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_dry_run_asks_for_the_tools_only)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_dry_run_signs_with_no_certificate)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_file_in_the_wrong_upload)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_file_is_missing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_good_archive)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_hook_step_checks_the_release_workflow)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_linux_binary_that_is_not_static)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_proof_that_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_pull_request_is_a_dry_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_file_starts_a_dry_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_from_a_branch)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_release_signs_the_program)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_secret_is_missing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_server_that_does_not_work)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_signature_that_fails)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_version_tag_starts_a_release)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=a_wrong_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=apple_accepts)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=apple_refuses)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_action_of_a_release_has_a_commit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_file_gets_a_signature)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=each_target_has_one_run)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=lint_release_compares_the_workflow_with_the_settings)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=new_checksums)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_answer_from_apple)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=no_path_of_the_machine)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_build_for_each_target)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_job_names_the_secrets)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_policy_for_the_licenses)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=one_release_of_dist)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=only_the_crates_of_the_binary)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=renovate_reads_the_release_settings)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=settings_name_the_archives)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_attestation_of_the_files)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_attestation_of_the_sboms)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_check_gets_no_tag)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_check_refuses_a_wrong_signature)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_checksum_of_the_package_is_wrong)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_content_of_the_package)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_crates_of_the_program)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_layout_of_the_package)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_package_holds_another_program)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_publishing_waits_for_the_builds)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_runners_of_a_release)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_signing_job_builds_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_signing_leaves_nothing_behind)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_texts_name_the_bundled_code)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=the_unsigned_files_are_not_published)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test release_tasks --test repo_config --locked -E 'test(=verify_names_its_own_server)'` (round 3)

## Dropped

None.

## Lens notes

- verify: The scenario heading `A signature that fails` stands under two requirements of this batch. One matrix row names the test of each: a_signature_that_fails for release:sign and a_proof_that_fails for release:prove.
- verify: The seven read checks of task 4.1 hold: each document makes its statement.
- verify: The test a_release_signs_the_program looks for a team id and a certificate hash in the script of release:sign only, while the scenario names the whole mise.toml. No such value is in mise.toml at head.
- verify: docs/src/content/docs/decisions/releases.md says that GitHub attests each archive and the package. The generated workflow attests each file of the release.
- verify: The tests of repo_config.rs read the settings and the workflows of the project, which are the code of its release. So they do not count as not-our-code.
- verify: The local result of release:sbom for macOS holds a serialNumber, and a search found no path of the machine in it.
- verify: This batch did not judge the read checks of tasks.md, which batch 1 owns. Batch 1 can report the open task 4.2 too.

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
| R-8 | 1 | 3 | blocker | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: The check refuses a wrong signature"],"the program or the package does not pass the check of its signature"] | fixed | 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | D5 adds about ten separate checks for macOS, and the plan asks for one failure of the program or the package. The wrong checksum of the package has no scenario at all. If the script loses the check of the runtime flag, of the identifier, of the ticket or of the package checksum, the planned tests can still pass. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/release/spec.md","Scenario: No path of the machine"],"the SBOM tool writes the path of the checkout into a name or an address"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The scenario puts the path of the checkout into a name or an address, but cargo-cyclonedx writes it elsewhere. In the author's scratch output, the path stands in the `bom-ref` of the root in `metadata`, in the `bom-ref` of ten workspace crates and in the entries of `dependencies`. The final comparison of D7 reads names, versions and licenses only, so a path that stays passes. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/release/spec.md","Requirement: The checksums belong to the signed files"],"The checksum files and the manifest SHALL then hold the checksums of the new archive and of the finished package."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  | severity? blocker 0.65 | No step compares `sha256.sum` with the signed files. `dist` writes it from the manifest that `release:sign` corrects, and the planned test uses a manifest that the test itself writes. `release:verify` reads the single checksum files only, and task 4.2 does not name `sha256.sum`. So a wrong field in the manifest publishes the checksum of an unsigned file. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `verify_refuses_an_unsigned_release`."] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | Only stand-ins prove that a program with no Developer ID certificate is refused. A stand-in for `codesign` fails because the test tells it to, whatever requirement text the script gives. If that text is too weak, `verify_refuses_an_unsigned_release` passes, and the first signed release passes too. The real refusal is never seen. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["path","mise.toml",78] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | release:sign and release:verify write the signing identifier again, beside the one in the task build. The design follows the build call by copy and names no single source for the value. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D1: The project builds the archives, and dist does the rest"],"identifier = \\"io.github.mu-portal.mu-portal.pkg\\""] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package identifier is written in the dist settings, the layout file and the pkgbuild call of release:sign. The planned comparison covers the first two only, not the one that builds the package. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path",".github/workflows/release.yml",152] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The build job and release:build replace the generated build job of dist, but Reuse does not name it. D2 drops its tag flag and its upload list from the manifest, with no reason. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D4: The package"],"with the identifier `io.github.mu-portal.mu-portal.pkg` and the version of the release"] | resolved | resolved in round 3 from fixed ce518245157bc9d4fe8e791f854c610626e55f4b | 1 |  |  | The package version in a dry run is not defined. D4 gives `pkgbuild` the version of the release, but the signing step gets only the secrets, `RELEASE_TAG` and `GITHUB_REF`, and `RELEASE_TAG` is `dry-run` there. No scenario names the package version for a release either. |
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","4. The documentation and the proof on GitHub"],"- [ ] 4.2 Prove the workflow on GitHub before the merge."] | fixed | 4bb17036de3cf928c74f6bc64a6041156d768ccf | 3 |  | severity? should-fix 0.66 | ver-1.2: Task 4.2 is not done. It is no post-merge task: it proves the workflow on GitHub with a dry run before the merge, and design.md leaves four unchecked facts about the runner, the environment and the tag to it.; ver-2.3: Task 4.2 is not done. It is no proof task under Post-merge and not the review: it asks for the dry run on GitHub before the merge, and for a check of its files. |
| R-17 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","mise.toml",682] | fixed | 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  | severity? should-fix 0.78 | For an archive with no THIRD-PARTY-LICENSES.txt, release:verify fails but does not name that file. The message prints the files that are there, so the missing one is the one name it leaves out. No test removes this file: a_bad_archive removes LICENSE only, and asserts only the words 'exactly its five files'. |
| R-18 | 3 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D8: The license texts"],"The template holds a fixed part for the code that is no crate (F36):"] | fixed | 6254ef293373fbae3fe5cc9566b93201be5ac5a6 | 3 |  |  | D8 says that the template holds a fixed part for the code that is no crate, with three parts. The template holds none. The task release:licenses appends the texts from the files of the Rust toolchain and of zig, and for Linux it adds three more parts (the C++ runtime, the unwinder and the runtime of zig). design.md records no deviation. |
| R-19 | 3 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["review","absent-row"],"A signature that fails"] | accepted | ticket: none; reason: Two requirements use the same scenario title. The test a_signature_that_fails covers the one of the signing, and the test a_proof_that_fails covers the one of the proofs. |  |  |  | delta scenario 'A signature that fails' has 1 matrix rows for 2 requirements |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The macOS program of a release has a signature"] | fixed | 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | the requirement 'The macOS program of a release has a signature' is PARTIAL: The code holds. The scenario `The check refuses a wrong signature` asks that each check fails alone. Its only test lets each call of codesign fail, so it still passes if `codesign --verify --strict` of mise.toml line 705 is removed (ver-1). |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Each archive holds the license texts of its crates"] | fixed | 9bcb194a4905d2ef426f3eb11c7d28a9b06d3667 | 3 |  |  | the requirement 'Each archive holds the license texts of its crates' is PARTIAL: The scenario The file is missing or empty says: 'THEN the script fails and names the file'. For an archive with no THIRD-PARTY-LICENSES.txt, release:verify prints only the four files that are there, so its message does not name the missing file. No test removes this file. The other scenarios hold and have tests. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261223-185203.435.yaml | b619ca6b1465f9c16b39a943ee968f9f1d401cce | sha256:157fb310eac712f12b92ef5d1e47d2c20647caa469f66da513217f6a33c0666f |
| .github/build-setup.yml | absent | sha256:bd7bb482fcdea905440541f68607cccb130df6a3afecc48af5e404089ed1211d |
| .github/workflows/release-build.yml | 9f507bc87317b0015b65ec7afd9b78375c44371a | sha256:905e4a7e5c3092ebc45aebfb9dafff78256b83b1152582ec7fd8388c89ba7321 |
| .github/workflows/release-start.yml | 1e67e02d2a6dc16a3e62f3abdf5f34375388229a | sha256:f0c5adf3b0de974c4fce5dddcaec72796b48c00963e9878dae0756fc104dc933 |
| .github/workflows/release-verify.yml | ad1419b0260eb027ed602a42a41dce44358600a9 | sha256:8c03ef938932d1f3024532266f11ffb0d65741f4124887d96731dca0ceaa8202 |
| .github/workflows/release.yml | 20f55987fa819b623aac232f1c18c3395ad4f347 | sha256:6e94f269ad7c0c0368a95e9329729127b8dcc2ad22b0e1e5785c58cbc0788ea2 |
| CONTRIBUTING.md | 7b8cd8423aae716da47a6ed85b6b4a31881c61ee | sha256:4261eba71b1010b86d2b9c3f30569a5571884a97f20efff00160d25b8287bb33 |
| SECURITY.md | cc828f7c72a7f2137df4ae4cd117ff0a8a2bc1ed | sha256:523d22912aca1ab7e7c25ebf11ed6e1b843222aa1e0a35f3d2020a432f76e897 |
| crates/mu-cli/dist.toml | 681903ce827e7ac5c12b1aefe85f78e74f5ec9ad | sha256:173192d18ec967b8ff18140fe82ee737391ed26231a3a06185f46ad74d56f692 |
| crates/mu-cli/tests/build_task.rs | c97810beab2bac6ce60cc3bb86005626509135e8 | sha256:70565710e560955d801aa3b0418e52c227463b398ca6e696c0d37862fd66ef39 |
| crates/mu-cli/tests/release_tasks.rs | 5278549a0c487bbed82f45c31d01060cdbfe4d85 | sha256:c8bb373a7938b8a259e6fd1b45f6cdf76e07e621002742d095fa527a583d4963 |
| crates/mu-cli/tests/repo_config.rs | 7e033a3df83a2967138b74e08e3bd728ff26f455 | sha256:2554d3a7e61296263c7f4f7f62368eafd29186166ccec4a7e46c0f361e7f7518 |
| crates/mu-cli/tests/support/mod.rs | 8f4183555cc8c8bb3380ce67db2efd5f858b769c | sha256:2d5887b62f4c0f9bdb496c594762ac656832c845763841e784e86845aef7efea |
| dist-workspace.toml | c541d578612319f06051911031721fa875bc4c31 | sha256:e2165617763db7b3e2cf2575d30ad420226193daaa8fb2b7b8a0e7db44b4f595 |
| docs/src/content/docs/contributing/changelog.md | 0f92fc1ca4b11df20a0bc7fa28ccfa6db8daec2d | sha256:393db0acaa6da7806ab263cfa142fe4c9abbc479d6dde7a212b98fd15df6e6d9 |
| docs/src/content/docs/contributing/release-signing.md | 91fd5652d4b9fa6761240e49204b071955f40d01 | sha256:8a288c70955af5e99e14c39a48bc7c7f70a312c5a92a7d44c343cb63b697060f |
| docs/src/content/docs/decisions/code-signature.md | 7342068447713c0fefbee40b03f6ef8e10c712f2 | sha256:f78c67da390a7f269458418d97431fcaa7d907a23d2048556bc060599cfa956b |
| docs/src/content/docs/decisions/releases.md | 61bbf7200877df554be86a11a5ecd2511a77c708 | sha256:0bd65f60c52668aa95ec936e2f16f4a81f5f5e2d8bcab2321f099d77cee26ea7 |
| docs/src/content/docs/guides/check-a-download.md | 166ad9541857ed359feb6fb9fc47b8f0d811f096 | sha256:9001790de3aa4e3034420c959a1ad65ad72c7bc2203f841dffdc8126e5b3cc34 |
| docs/src/content/docs/guides/secrets.md | 07c3ecb6ecd4a8303eac8a08bd48b75ffbb88bcd | sha256:809300f1c68cdfd300dce33de2abae516658829c13e095e89cc8bbaec99cf424 |
| hk.pkl | 65d5499fcca94ec0af0fffa7c96890c0d9cf837a | sha256:d4ec84f878840715c56d901668488309efc842c26ea4831f8887b26ef9ae0e7a |
| mise.toml | 9fc32e1e72419a6faaec5e6b95f0811a38c2571b | sha256:914364feac535ae0e887f12e217afdff6fd796052e8f8b5600dfdb6b035b639e |
| openspec/changes/release-signing/.openspec.yaml | 1391c805bb905833100723951a4e75dd228b01d1 |  |
| openspec/changes/release-signing/clarify.md | 505e552bcebd8650749b69cc3d51ee22b9b46650 |  |
| openspec/changes/release-signing/design.md | fa1e1fc65ab5f0ec61054a3c5849dcf46407586a |  |
| openspec/changes/release-signing/explore.md | c6a9e07cebe219206b7c1f8c4282b7bd5fa88dd0 |  |
| openspec/changes/release-signing/proposal.md | 08583dcbac9b4187c22793e0cc5c44ad7e6f6305 |  |
| openspec/changes/release-signing/specs/release/spec.md | abcc29f7580c477bd4671d82111bbefabe8c7abb |  |
| openspec/changes/release-signing/tasks.md | sha256:9b72e54e6b3c2a7c06cdce429c1182f364610e09889c621b376064a8a336af5e |  |
| openspec/review.json | absent |  |
| packaging/licenses/about.hbs | 09bd060da9a7f4f4a642bab20e5aac9dc864fcd3 | sha256:4890ae9b8bc541202407c4745259a72851c6cbc36b1a8470cda95f7c7da1226e |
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
