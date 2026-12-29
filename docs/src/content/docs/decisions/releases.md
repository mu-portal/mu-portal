---
title: Releases
description: dist publishes each release of mu for three platforms, with a signature for macOS, a proof of origin for each file and an update of the Homebrew cask.
sidebar:
  order: 38
---

## Decision

The tool [dist](https://axodotdev.github.io/cargo-dist/) builds and publishes each release of `mu` on GitHub. It also writes the workflow that publishes, from the settings in the repository. A second workflow of the project builds and signs the files, and the first one calls it.

A release holds one archive for each of three platforms, and an installer package for macOS:

| Platform | File |
|---|---|
| macOS on Apple silicon | `mu-portal-aarch64-apple-darwin.pkg` |
| macOS on Apple silicon | `mu-portal-aarch64-apple-darwin.tar.gz` |
| Linux on x86-64 | `mu-portal-x86_64-unknown-linux-musl.tar.gz` |
| Linux on arm64 | `mu-portal-aarch64-unknown-linux-musl.tar.gz` |

Beside them, a release holds these files:

- `<file>.sha256`: the SHA-256 checksum of one archive or package. The file `sha256.sum` holds all of them.
- `mu-portal-<platform>.cdx.json`: an SBOM (a list of the software in a program) in the CycloneDX format, one for each program. It names each crate with its version and its license.
- `<file>.sigstore.json`: the proof of origin of one archive, package or SBOM.
- `dist-manifest.json`: a description of the release for other tools.

These rules hold for the files:

- An archive holds `mu`, the readme, the changelog, the license, and the file `THIRD-PARTY-LICENSES.txt` with the license texts of the bundled code. There is no install script.
- The package puts the same files in place, with `mu` at `/usr/local/bin/mu`.
- The macOS program and the package have a signature with a certificate of Apple, and Apple checked both for malware.
- The Linux binary is static, so it uses no library of the system.
- A Mac with an Intel processor, Windows and each other platform get no binary. A user of such a system can try to build `mu` from the source.

The macOS archive is built on the macOS machine of the project, and the Linux archives on machines of GitHub.

Two things start a release: a pushed tag `v<version>`, and a button in GitHub that asks for a tag. The button makes a dry run by default, which publishes nothing. A dry run signs with no certificate.

One job signs the macOS files, and only this job gets the certificates. Nobody must approve it.

The proofs of origin have two forms. A second job signs each archive, package and SBOM with Sigstore, a public service for signatures with no key of the project. The other form is an attestation, which is a signed statement that GitHub records. The job that publishes makes one about the origin of each file. The second job also links each archive and the package to its SBOM.

Each binary runs on its own platform before the release goes out. On macOS, the check first makes sure that the signature, the answer of Apple and the package are right. A check refuses a final version from a commit that is not on `main` or that did not pass its checks. The page [Changelog and versions](/contributing/changelog/) gives the steps.

After the release is out, the workflow updates the cask in the Homebrew tap of the project. A cask is a file that tells Homebrew which archive to load and which program to link. Three jobs do this:

1. The first job writes the new version and the new checksums into the cask.
2. The second job installs that cask on macOS and on Linux, and runs the installed `mu`.
3. The third job pushes the cask to the tap. It uses a GitHub App that can write to the tap only.

A final version changes the branch `main` of the tap, which the users get. A test version changes only the branch `test`. For mise, a release needs no extra step, because mise finds the right archive by its name.

## Reason

`dist` is made for Rust programs. It reads the packages and the version from Cargo, and it builds the archives, the checksums and the release. A workflow of our own would repeat that work.

A Linux binary that uses the C library of the system runs only where that library is new enough. A static binary has no such limit, so one file runs on each distribution, also on one with another C library.

The archives have the name of the project, because the name `mu` is short and other programs use it. The platform in the name lets an install tool find the right file.

A pushed tag alone cannot test the release before it exists. With the button, a contributor can try the whole build on a branch. `dist` starts from a tag or from the button, and not from both. So a small workflow of the project presses the button for a pushed tag.

A build can pass and still give a binary that does not start. So the check runs the binary itself, and not only the build.

GitHub offers macOS machines too, but often none is free, and a job that waits too long fails. The machine of the project gives each job a new virtual machine.

Apple sells no more Macs with an Intel processor, and Homebrew does not support them. So a binary for them would serve few users for a short time.

macOS warns about a downloaded program with no signature, or refuses to open it. Without the signature, a user must turn off a protection of the system.

A build runs code of many crates. So the job with the certificates builds nothing, installs no tool except `mise`, and does not start `mu`. It also refuses a link in the files of the build. No job of a release reads the cache of tools that the other workflows share, because a program in that cache could come from bad code. So a crate with bad code cannot read a certificate there.

The releases have certificates of their own, of the same team as the signed local builds. If a certificate leaks, Apple revokes it, and each program with it stops. Then only the releases of `mu` stop, and no other program of the owner.

A step that approves each signature adds little. Only the owner pushes a version tag, and the push is already the decision to make a release.

A single program cannot hold the answer of Apple, so macOS asks Apple online at the first start. A package can hold it. So the package works on a Mac with no internet, and a release has both forms.

The two proofs of origin serve different users. The attestation needs the GitHub CLI and asks GitHub. The Sigstore file works with an open tool and with a copy of the release in another place. A dry run makes no attestation, because the check of an attestation can pass for each workflow of the repository.

Homebrew has two forms for a program: a formula, which builds it, and a cask, which installs a finished one. A release has finished programs with a signature, so the cask is the form that fits. `dist` can write a formula only. The cask lives in the tap and nowhere else, so there is no second copy that can differ.

The update of the cask uses the tool of Homebrew. The job compares its checksums with the files that the run checked. So a file that somebody replaced on the release page does not reach the users of Homebrew.

The owner can change the cask in the tap, and a second run of a job can be much later than the first one. So the push compares the commits of the tap with the ones that the first job read. If they differ, it refuses the cask, because it lacks a change.

A cask can be right in its text and still not install. So a person gets it only after it worked on two systems. The macOS run uses a machine of GitHub, because those machines have Homebrew. If none is free, only the tap waits, because the release is out already.

The push needs a right to another repository. A token of a person can do more than that, and it ends with the account or on a fixed day. The token of the app is good for one repository and for one hour at most. The job with the key of the app starts no `mu`, no Homebrew and no package, so code from there cannot read the key.

A test version takes the same way as a final one, but to another branch. So each step has a proof before the first user depends on it.

The licenses of the bundled code ask for their texts beside the program. Some crates also bring a notice about code that they took from another project. The tool that collects the texts leaves such a notice out. So the file holds the text for each license, and then each license file and notice that a crate brings. The SBOM lets a user see whether a release holds a crate with a known security problem.

## Limits

- The checks of a release stop mistakes. They do not stop a person who can write to the repository, because that person can change them on a branch.
- If the macOS machine of the project is off, a release waits for it.
- The static binary finds a host name with the DNS and the file `/etc/hosts` only. A name that needs a plug-in of the system, such as a `.local` name, can fail on Linux.
- Each person who can push a version tag can read the certificates, because the tag brings its own copy of the workflow. A rule of the repository lets only an administrator make such a tag.
- The jobs of a release install a fixed release of `mise`, also the two jobs with a secret. A person merges each update, but no check of a pull request runs the push to the tap with the new release.
- A signature and a proof name the origin of a file. They do not say that the code is good.
- A proof does not show that a file was published, because the workflow makes it before the last checks. It also stays good for a test version that another one with the same tag replaced.
- The Linux programs have a proof of origin, but no signature that the system checks by itself.
- A person who can push a version tag can also read the key of the app for the tap. The same rule for the tags protects it.
- The workflow installs the cask on macOS and on Linux with x86-64. For Linux on arm64, it compares the checksum only.
- Homebrew also has a mail tool with the command `mu`. With both, the user chooses which one the command starts.
- The signing needs Apple, and the proofs need Sigstore and GitHub. If one of them does not answer, the release stops and publishes nothing.
- The records of Sigstore are public and stay forever. They name the repository, the workflow and the branch or tag, also for a dry run.
- The SBOM lists crates only. It does not name the standard library of Rust or the C library of the Linux programs. The file with the license texts names them.
- The project publishes test versions only, until a test version with a signature passed on a Mac.

## Consequences

- The names of the archives are fixed. Links and install tools depend on them.
- The cask depends on the names of the archives and of the directory in them. If a name changes, the cask in the tap needs the same change.
- If the update of the tap fails, the release stays, and the users of Homebrew keep the version before until the jobs pass.
- The generated workflow does not follow the rule that each step runs a task of `mise.toml`. A check compares it with its settings instead.
- A crate with a license that the project does not accept stops a release. The check of a pull request finds it first.
- A crate with no license in its SBOM entry, or with no license text, stops a release too. A pull request that updates only the crates starts no dry run, so the next dry run or release finds it.
- `dist` and the actions of the workflow have fixed versions. An update needs a new workflow from the same pull request.
