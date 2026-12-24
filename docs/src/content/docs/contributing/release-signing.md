---
title: The signature of a release
description: The steps of the owner for the certificates and the secrets of a release, for the first setup, for an expired certificate and for a leak.
sidebar:
  order: 12
---

This page is for the owner of the repository. It gives the steps for the certificates of the macOS files: the first setup, the renewal and the answer to a leak. A contributor needs none of this, because a dry run signs with no certificate.

The page [Releases](/decisions/releases/) gives the reasons.

## What the workflow needs

The workflow signs the program and the package with two certificates. Then it sends the package to Apple with an API key, and Apple checks it for malware. The workflow reads five secrets from the environment `release` of the repository. An environment is a set of secrets with a rule for the runs that get them. This one gives its secrets only to a run on a version tag.

| Secret | What it holds |
|---|---|
| `MACOS_CERTIFICATES` | Both certificates with their private keys, as one `.p12` file in base64 |
| `MACOS_CERTIFICATES_PASSWORD` | The password of that file |
| `MACOS_NOTARY_KEY` | The API key of App Store Connect, the `.p8` file in base64 |
| `MACOS_NOTARY_KEY_ID` | The id of that key |
| `MACOS_NOTARY_ISSUER_ID` | The id of the issuer of that key |

You need a paid membership of the Apple Developer Program, and you must be its Account Holder.

Make new certificates for the releases only. If one of them leaks, Apple revokes it, and each program with that certificate stops. With certificates of their own, only the releases of `mu` stop.

Take the same team as for your signed local builds. Then a release can read the Keychain items of a local build that has a certificate of the kind Developer ID Application.

## Make the certificates

Run the commands of this page on a Mac, in one terminal, in the shell `bash`. They show no secret, and the history of the shell holds none. While some of the commands run, another program on the same Mac can read the password of the file. So take a Mac that only you use.

1. Make a private directory for the files:

   ```bash
   umask 077
   mkdir ~/mu-release-signing
   tmutil addexclusion ~/mu-release-signing
   cd ~/mu-release-signing
   ```

   The third command keeps the directory out of the backups of Time Machine.

2. Make a private key and a request for each certificate:

   ```bash
   for kind in application installer; do
     openssl req -new -newkey rsa:2048 -nodes -keyout "$kind.key" -out "$kind.csr" -subj "/CN=mu releases"
   done
   ```

3. Open the [certificates of your Apple account](https://developer.apple.com/account/resources/certificates/list), and make the two certificates of this table. If the page asks for an intermediary, select "G2 Sub-CA". Save each download in the directory under the name in the table:

   | Kind | Request | Name of the download |
   |---|---|---|
   | Developer ID Application | `application.csr` | `application.cer` |
   | Developer ID Installer | `installer.csr` | `installer.cer` |

4. Download the certificate that connects yours to the root certificate of Apple:

   ```bash
   curl -fO https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer
   ```

5. Put all of them into one file with a random password. The commands use a keychain of their own, so your login keychain does not change:

   ```bash
   openssl rand -hex 24 | tr -d '\n' > password
   security create-keychain -p "$(cat password)" "$PWD/export.keychain-db"
   security unlock-keychain -p "$(cat password)" "$PWD/export.keychain-db"
   for kind in application installer; do
     openssl x509 -inform der -in "$kind.cer" -out "$kind.pem"
     openssl pkcs12 -export -inkey "$kind.key" -in "$kind.pem" -out "$kind.p12" -passout file:password
     security import "$kind.p12" -k "$PWD/export.keychain-db" -f pkcs12 -P "$(cat password)" -A
   done
   security import DeveloperIDG2CA.cer -k "$PWD/export.keychain-db" -t cert
   security set-key-partition-list -S apple-tool:,apple: -s -k "$(cat password)" "$PWD/export.keychain-db" > /dev/null
   security export -k "$PWD/export.keychain-db" -t all -f pkcs12 -P "$(cat password)" -o certificates.p12
   ```

6. Look at the result, and delete the keychain:

   ```bash
   security find-identity "$PWD/export.keychain-db"
   for kind in application installer; do
     security verify-cert -c "$kind.pem" -c DeveloperIDG2CA.cer -p basic
   done
   security delete-keychain "$PWD/export.keychain-db"
   ```

   The first command must show two matching identities, one of each kind. It can also say that they are not trusted, and that no identity is valid. That is no error, because this command looks for the certificate of Apple in your normal keychains only. The command `verify-cert` gets the certificate of Apple as a file. It must say two times that the verification is successful. If one of these results is different, stop here. The signing task refuses a file with no valid certificate of a kind, or with more than one.

## Make the API key

1. Open the [team keys of App Store Connect](https://appstoreconnect.apple.com/access/integrations/api).
2. Make a key with the access "Developer".
3. Save the key in the directory of the last part, as `notary.p8`. Apple offers this download one time only.
4. Write the id of the key and the id of the issuer into two files. Both ids are on the same page. The terminal does not show what you type:

   ```bash
   read -rs -p "Key id: " id; printf '%s' "$id" > key-id; echo
   read -rs -p "Issuer id: " id; printf '%s' "$id" > issuer-id; echo
   ```

5. Make sure that Apple accepts the key. A new key has no history, so an empty list is a good answer:

   ```bash
   xcrun notarytool history --key notary.p8 --key-id "$(cat key-id)" --issuer "$(cat issuer-id)"
   ```

## Make the rules and the secrets

A version tag brings its own copy of the workflow. So a person who can push such a tag can read the secrets. The first step lets only an administrator of the repository push one.

1. Apply the rule for the version tags. The command must print `version-tags always`. The second word says that the rule does not stop you:

   ```bash
   gh api repos/mu-portal/mu-portal/contents/.github/rulesets/version-tags.json --jq .content | base64 -d |
     gh api -X POST repos/mu-portal/mu-portal/rulesets --input - --jq '"\(.name) \(.current_user_can_bypass)"'
   ```

2. Make the environment `release`, with a rule that allows only tags that start with `v`:

   ```bash
   gh api -X PUT repos/mu-portal/mu-portal/environments/release \
     -F "deployment_branch_policy[protected_branches]=false" \
     -F "deployment_branch_policy[custom_branch_policies]=true"
   gh api -X POST repos/mu-portal/mu-portal/environments/release/deployment-branch-policies \
     -f "name=v*" -f type=tag
   ```

3. Look at the rule before you add a secret. This command must print the name `v*` and the type `tag`, and no other rule:

   ```bash
   gh api repos/mu-portal/mu-portal/environments/release/deployment-branch-policies --jq '.branch_policies[] | {name, type}'
   ```

4. Send the five secrets from the files:

   ```bash
   base64 -i certificates.p12 | gh secret set MACOS_CERTIFICATES --env release --repo mu-portal/mu-portal
   gh secret set MACOS_CERTIFICATES_PASSWORD --env release --repo mu-portal/mu-portal < password
   base64 -i notary.p8 | gh secret set MACOS_NOTARY_KEY --env release --repo mu-portal/mu-portal
   gh secret set MACOS_NOTARY_KEY_ID --env release --repo mu-portal/mu-portal < key-id
   gh secret set MACOS_NOTARY_ISSUER_ID --env release --repo mu-portal/mu-portal < issuer-id
   gh secret list --env release --repo mu-portal/mu-portal
   ```

   The last command shows the five names and no value. Do not add these secrets to the whole repository, because then each workflow can read them.

5. Put `certificates.p12`, `password`, `notary.p8` and the two ids into a safe place, such as a password manager. Then delete the directory:

   ```bash
   cd ~ && rm -rf ~/mu-release-signing
   ```

Now make a [test version](/contributing/changelog/#make-a-test-version). It is the first run that uses the certificates, because a dry run does not get them.

## If a certificate expires

The page of your certificates gives the last day of each one. A program that was signed before that day still starts, because its signature holds the time from a trusted server. Two pages of Apple disagree about a package from before that day. If the installer refuses an old package, use the archive or a newer release.

With an expired certificate, the signing job fails and nothing goes out. Make both certificates again as this page tells, and replace the first two secrets. Take the same team. With another team, each user loses the access to the Keychain items of `mu`.

If the API key does not work, make a new key, and replace the last three secrets.

## If a secret leaks

Start at once. A suspicion is enough. With the certificates, another person can sign any program in your name.

1. Delete each secret, so that no workflow uses it: `gh secret delete <name> --env release --repo mu-portal/mu-portal`
2. Cancel each [run of a workflow](https://github.com/mu-portal/mu-portal/actions) on a version tag that is not finished, and wait until it stops. Such a run can hold the secrets already, and it can still publish a release.
3. Revoke the API key in App Store Connect. The published releases do not change.
4. Ask Apple to revoke the certificates, with a mail to `product-security@apple.com`. The page of your certificates cannot do this. Then macOS refuses each program and each package with these certificates, also one that is installed already.
5. Look at the runs of the workflows and at the releases, and find each release that you did not make.
6. Make new certificates and a new API key as this page tells. Then make a new release, and tell the users to install it.
