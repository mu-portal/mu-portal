---
title: Check a download
description: Choose the file for your system, install or remove mu, and check the origin and the signature of a file.
sidebar:
  order: 12
---

This guide tells which file of a release is for your system, how to install `mu` from it, and how to check that the file comes from the project. The files are on the [release page](https://github.com/mu-portal/mu-portal/releases) of the project. Before the first final version, that page can be empty. Homebrew and mise take the right file by themselves, and the page [Install](/start/install/) tells how to use them.

## Choose a file

| Your system | File |
|---|---|
| macOS on Apple silicon, with an installer | `mu-portal-aarch64-apple-darwin.pkg` |
| macOS on Apple silicon, as an archive | `mu-portal-aarch64-apple-darwin.tar.gz` |
| Linux on x86-64 | `mu-portal-x86_64-unknown-linux-musl.tar.gz` |
| Linux on arm64 | `mu-portal-aarch64-unknown-linux-musl.tar.gz` |

The package and the archive for macOS hold the same program. If you are not sure, take the package. Apple checks each release, and the package holds the answer of Apple. So it also works on a Mac with no internet. An archive cannot hold that answer, so macOS asks Apple online at the first start.

Beside each of these files, a release holds files for the checks below:

| File | What it is |
|---|---|
| `<file>.sha256` | The checksum of one archive or package |
| `sha256.sum` | The checksums of all archives and of the package |
| `<file>.sigstore.json` | The proof of origin of one file |
| `mu-portal-<platform>.cdx.json` | The list of the crates in one program |

An early test version can lack the package and some of these files, because it is older than the signatures. Take a newer release then.

Compare the checksum and check the origin before you install the file. The commands of these two parts name the package for macOS. For another file, write its name in each place, also in front of `.sha256` and `.sigstore.json`.

## Compare the checksum

The checksum shows that the download is complete. Put the file and its `.sha256` file in one directory, and run this command there:

```bash
shasum -a 256 -c mu-portal-aarch64-apple-darwin.pkg.sha256
```

The answer ends with `OK`. A person who can replace the file can also replace its checksum. So the checksum alone does not show where the file comes from.

## Check the origin

A proof of origin shows that the release workflow of this repository built the file, and that nobody changed it since then. There are two ways to check it, and one of them is enough. You need no key of the project.

In each command, write the version of your release in the place of `<version>`.

The first way is the [GitHub CLI](https://cli.github.com), which asks GitHub for the proof:

```bash
gh attestation verify mu-portal-aarch64-apple-darwin.pkg \
  --repo mu-portal/mu-portal --source-ref "refs/tags/v<version>"
```

The second way is [cosign](https://docs.sigstore.dev/cosign/), a tool of the Sigstore project. It reads the proof from the file `<file>.sigstore.json`, so download that file too:

```bash
cosign verify-blob \
  --bundle mu-portal-aarch64-apple-darwin.pkg.sigstore.json \
  --certificate-identity "https://github.com/mu-portal/mu-portal/.github/workflows/release-build.yml@refs/tags/v<version>" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  mu-portal-aarch64-apple-darwin.pkg
```

If a command fails, do not use the file. Download it again from the release page. If it fails again, [report it in private](https://github.com/mu-portal/mu-portal/security).

The proof names the repository, the workflow and the tag. It does not say these things:

- that the code has no error
- that the project published the file, because the workflow makes the proof before its last checks
- that the file is the newest one for its tag, because the owner can replace a test version under the same tag

So take the file from the release page only.

## Install the package on macOS

Open the package, and follow the installer. It asks for the password of an administrator. It puts these files in place:

- the program at `/usr/local/bin/mu`
- the readme, the changelog, the license and the license texts in `/usr/local/share/doc/mu-portal`

To install it from a terminal instead:

```bash
sudo installer -pkg mu-portal-aarch64-apple-darwin.pkg -target /
```

To remove `mu` again, delete these files. The last command takes the package from the list of installed packages:

```bash
sudo rm -rf /usr/local/bin/mu /usr/local/share/doc/mu-portal
sudo pkgutil --forget io.github.mu-portal.mu-portal.pkg
```

These commands do not delete your worlds, your journal or your passwords.

## Install an archive

Unpack the archive, and copy the program to a directory of your `PATH`. For Linux on x86-64:

```bash
tar -xzf mu-portal-x86_64-unknown-linux-musl.tar.gz
sudo install mu-portal-x86_64-unknown-linux-musl/mu /usr/local/bin/mu
mu version
```

## Check the signature on macOS

macOS checks the signature by itself before it opens a file from a browser. To see the answer for the package:

```bash
pkgutil --check-signature mu-portal-aarch64-apple-darwin.pkg
spctl --assess --type install --verbose mu-portal-aarch64-apple-darwin.pkg
```

The first command names a certificate of the kind Developer ID Installer. The second one says `accepted`. For the installed program:

```bash
codesign --verify --strict --verbose /usr/local/bin/mu
codesign --verify --check-notarization --test-requirement "=notarized" /usr/local/bin/mu
```

The first command says `valid on disk`. If Apple accepted the program, the second one prints nothing.

## See what is in the program

The file `mu-portal-<platform>.cdx.json` is an SBOM (a list of the software in a program) in the CycloneDX format. It names each Rust crate in the program for that platform, with its version and its license. A tool that looks for known security problems can read it. To see the list yourself:

```bash
jq -r '.components[] | "\(.name) \(.version)"' mu-portal-aarch64-apple-darwin.cdx.json
```

The SBOM lists crates only. The file `THIRD-PARTY-LICENSES.txt` is in each archive and in the package. It holds the license text of each crate, each license file and notice that a crate brings, and the license of each part of the program that is no crate, such as the standard library of Rust. It also names some tools that only the build uses.
