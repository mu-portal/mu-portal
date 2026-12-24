---
title: The Homebrew tap
description: The steps of the owner for the tap, the GitHub App and the environment of a release, for the first setup, for a new key and for a leak.
sidebar:
  order: 14
---

This page is for the owner of the repository. It gives the steps for the install with Homebrew: the first setup, a new key and the answer to a leak. A contributor needs none of this, because a dry run does not touch the tap.

The page [Releases](/decisions/releases/) gives the reasons.

## What the workflow needs

A tap is a repository that Homebrew reads. The one of the project is `mu-portal/homebrew-tap`, and users write it as `mu-portal/tap`. It holds one cask, a file that tells Homebrew where the archives are, which checksums they have and which program to link.

After each release, the workflow writes the new version and the new checksums into the cask, and pushes it to the tap. The push needs a GitHub App. An app is an account for programs, with its own key and its own rights. This app can write to the tap and to no other repository.

| Name in the environment `tap` | What it holds |
|---|---|
| The secret `TAP_APP_PRIVATE_KEY` | The private key of the app, a `.pem` file |
| The variable `TAP_APP_CLIENT_ID` | The client id of the app, which is not secret |

The tap has two branches. Users get `main`, and only a final version changes it. A test version goes to `test`, which no user gets. Each test version replaces the branch `test`, so keep no work there.

You must be an owner of the organization `mu-portal`. Run the commands of this page in the shell `bash`.

## Make the tap

1. Make the repository, and go into your copy of it:

   ```bash
   gh repo create mu-portal/homebrew-tap --public --add-readme --clone --description "Homebrew tap of mu-portal"
   cd homebrew-tap
   ```

2. Make the branch `test`, and a directory for the cask:

   ```bash
   git switch -c test
   mkdir Casks
   ```

3. Save this text as `Casks/mu-portal.rb`. The version and the checksums are placeholders, and the first release replaces them:

   ```ruby
   cask "mu-portal" do
     arch arm: "aarch64", intel: "x86_64"
     os macos: "apple-darwin", linux: "unknown-linux-musl"

     version "0.0.0"
     sha256 arm:          "0000000000000000000000000000000000000000000000000000000000000000",
            arm64_linux:  "1111111111111111111111111111111111111111111111111111111111111111",
            x86_64_linux: "2222222222222222222222222222222222222222222222222222222222222222"

     on_macos do
       depends_on arch: :arm64
     end

     url "https://github.com/mu-portal/mu-portal/releases/download/v#{version}/mu-portal-#{arch}-#{os}.tar.gz"
     name "mu-portal"
     desc "Server and terminal client for MUSH games"
     homepage "https://github.com/mu-portal/mu-portal"

     binary "mu-portal-#{arch}-#{os}/mu"

     caveats do
       if (HOMEBREW_PREFIX/"opt/mu").exist?
         <<~EOS
           The formula mu, a mail tool, has a command with the same name. To use this mu, run:
             brew unlink mu && brew link --cask mu-portal
         EOS
       end
     end
   end
   ```

4. Push the branch:

   ```bash
   git add Casks
   git commit -m "Add the cask"
   git push -u origin test
   ```

Do not put the cask on `main`. Until the first final version, a user who tries Homebrew then gets the clear answer that there is no such cask.

Then protect the history of `main`. This rule stops a push with force and the deletion of the branch, also for the app. After a leak of the key, the history then still shows each change:

```bash
gh api -X POST repos/mu-portal/homebrew-tap/rulesets --input - --jq .name <<'EOF'
{
  "name": "main-history",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/main"], "exclude": [] } },
  "rules": [{ "type": "non_fast_forward" }, { "type": "deletion" }]
}
EOF
```

Give the tap no other rule. The app pushes to `main` with no pull request, and it replaces the branch `test` with force.

To change another part of the cask later, commit the change to `main` of the tap. Before the first final version, commit it to `test`. The next release keeps it, and installs the changed cask before it goes to the users. If the jobs of a release wait or failed at that time, [start the job `cask` again](/contributing/changelog/#the-update-of-the-homebrew-tap).

## Make the app

1. Open the [page for a new app of the organization](https://github.com/organizations/mu-portal/settings/apps/new), and fill in these fields:

   | Field | Value |
   |---|---|
   | GitHub App name | A free name, such as `mu-portal-tap`. The commits in the tap show it |
   | Homepage URL | `https://github.com/mu-portal/homebrew-tap` |
   | Webhook, Active | Off |
   | Repository permissions, Contents | Read and write |
   | Where can this GitHub App be installed? | Only on this account |

   GitHub adds the permission to read the metadata by itself. Give the app no other permission.

2. Make the app. Its page shows the client id. Copy it for the next part.
3. On the same page, generate a private key. The browser downloads a `.pem` file.
4. Open "Install App", and install the app on `mu-portal`. Choose "Only select repositories", and select `homebrew-tap` only.

## Make the environment

An environment is a set of secrets with a rule for the runs that get them. This one gives the key only to a run on a version tag. A version tag brings its own copy of the workflow, so a person who can push such a tag can read the key. The [rule for the version tags](/contributing/release-signing/#make-the-rules-and-the-secrets) lets only an administrator push one. Make sure that this rule exists.

1. Make the environment `tap`, with a rule that allows only tags that start with `v`:

   ```bash
   gh api -X PUT repos/mu-portal/mu-portal/environments/tap \
     -F "deployment_branch_policy[protected_branches]=false" \
     -F "deployment_branch_policy[custom_branch_policies]=true"
   gh api -X POST repos/mu-portal/mu-portal/environments/tap/deployment-branch-policies \
     -f "name=v*" -f type=tag
   ```

2. Look at the rule before you add the key. This command must print the name `v*` and the type `tag`, and no other rule:

   ```bash
   gh api repos/mu-portal/mu-portal/environments/tap/deployment-branch-policies --jq '.branch_policies[] | {name, type}'
   ```

3. Store the client id and the key. Write your values in the places of `<client id>` and `<file>`:

   ```bash
   gh variable set TAP_APP_CLIENT_ID --env tap --repo mu-portal/mu-portal --body "<client id>"
   gh secret set TAP_APP_PRIVATE_KEY --env tap --repo mu-portal/mu-portal < "<file>.pem"
   gh variable list --env tap --repo mu-portal/mu-portal
   gh secret list --env tap --repo mu-portal/mu-portal
   ```

   The last command shows the name of the secret and no value. Do not add the key to the whole repository, because then each workflow can read it.

4. Delete the `.pem` file. You need no copy, because you can always make a new key.

Now make a [test version](/contributing/changelog/#make-a-test-version). Its run must end with three jobs for the tap that pass. Then the branch `test` of the tap holds the cask with the new version, and `main` holds no cask.

## Replace the key

The key does not expire. To replace it, for example because you lost track of a copy:

1. Generate a new key on the [page of the app](https://github.com/organizations/mu-portal/settings/apps).
2. Store it with the command `gh secret set` of the last part.
3. Delete the old key on the page of the app. GitHub refuses to delete the only key, so make the new one first.

## If the key leaks

Start at once. A suspicion is enough. With the key, another person can change the tap. A cask is code that Homebrew runs with the rights of the user, so a changed cask can do anything on the machine of a user. The key gives no right to this repository, to its releases or to the certificates.

1. Open the [installed apps of the organization](https://github.com/organizations/mu-portal/settings/installations), configure the app, and suspend it. Then no key and no token of the app works.
2. Look at the history of `main` in the tap. The app makes one commit for each release, and that commit changes only the version and the checksums. Find each commit that no release or owner made. Compare the checksums with the file `sha256.sum` of the release.
3. Look at the rest of the tap: each other file, the branch `test`, each other branch, the tags and the releases. The key can change all of them. Before the first final version, a release takes the text of the cask from `test`. So a changed line there can reach the users later.
4. Take the bad commits on `main` back with `git revert`, and push. If `test` is wrong, replace it with the first cask of this page. Delete what does not belong to the tap.
5. Replace the key, as the last part tells.
6. End the suspension on the page of step 1.
7. If a wrong cask was on `main`, tell the users since when. The removal of `mu` is not enough then, because the code ran already. Tell what the code did, and what a user must do against it.

A key can leak through a run of a workflow. If you do not know how it leaked, also follow the part [If a secret leaks](/contributing/release-signing/#if-a-secret-leaks) for the certificates.
