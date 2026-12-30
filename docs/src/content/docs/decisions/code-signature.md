---
title: Code signature
description: Each signed build of mu for macOS has one identifier, a Developer ID Application certificate and the hardened runtime.
sidebar:
  order: 30
---

## Decision

Each signed build of `mu` for macOS has the same three properties. This holds for a build on the machine of a contributor and for a released build.

- The signing identifier is `io.github.mu-portal.mu-portal`.
- The certificate is of the kind Developer ID Application.
- The hardened runtime is on, with no entitlement (an exception from its rules).

The signature keeps the default designated requirement. That is the rule by which macOS decides that two builds are the same program.

Only the task `build` signs a local build. The tests and the checks sign nothing. The repository holds no name of a certificate, no team and no hash.

The release workflow signs a released build, in a job of its own. It uses a certificate for the releases only, of the same team as the local builds of the owner. The page [Releases](/decisions/releases/) tells what else a release gets.

## Reason

The server keeps passwords in the Keychain. macOS gives an item to the program that made it, and it knows the program by its designated requirement. With no certificate, the requirement is the hash of the one file, so each new build loses its access.

For a Developer ID Application certificate, the requirement names the identifier, the kind of the certificate and the team. It does not name the one certificate. So a new build keeps its access, and so does a build with a renewed certificate of the same team.

An Apple Development certificate also keeps the access from one build to the next. But its requirement names that kind of certificate and the person. A released build needs a Developer ID Application certificate for the notarization (the malware check by Apple). So a user who changes from a local build to a released build of the same team loses the access with an Apple Development certificate. With a Developer ID Application certificate, the user keeps it.

The task sets the identifier, because `codesign` takes it from the file name by default. Then a new name of the binary makes a new program in the view of macOS, and the access is gone. The identifier of this decision stays the same if the binary gets another name.

The hardened runtime is a protection of macOS against foreign code in a program. Without it, another program of the same user can start the signed `mu` with a library of its own. That library can then read the Keychain items of mu with no dialog. All signed builds share one identity, so one build without the protection opens the items of every build.

A certificate for the releases alone limits the harm of a leak. If Apple revokes it, the local builds and the other programs of the owner go on. The Keychain does not see a difference, because the requirement names the team and not the one certificate.

A check that signs uses the private key of a person in each test run. No test needs the signature, so the checks do not sign.

## Limits

The signature does not protect the items from each program of the same user. Two ways stay open:

- A program that can use the private key can sign itself as `mu`. "Always Allow" for `codesign` gives each program of the user that power.
- A program can start `mu` with a configuration directory of its own. That configuration names the program for 1Password, and the server gives its 1Password token to that program.

## Consequences

- The identifier is for `mu` alone. Another program with the same identifier and the same team gets the access to the items.
- A debugger cannot attach to a signed build. To debug `mu`, build it as [Sign your builds on macOS](/contributing/build/#sign-your-builds-on-macos) says.
- A change of the identifier or of the kind of the certificate takes the access from each existing Keychain item. Each user must then make the items again.
- Each build with the signature can read all Keychain items of mu. A contributor must trust the code before a signed build.
- A dry run of a release has a signature with no certificate. The check of a release refuses such a program.
- A contributor with no certificate can build and test the whole project. Only the access to the Keychain items does not last.
