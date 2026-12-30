---
paths:
  - "openspec/**"
---

# OpenSpec artifacts and specs

The file `openspec/config.yaml` holds the context for every artifact and the rules for each kind of artifact. The command `openspec instructions <artifact> --change <name>` prints both for one artifact of a change.

Before you write or change a file under `openspec/`, read the context and the rules for its kind. The kinds are `explore.md`, `proposal.md`, `clarify.md`, a delta spec under `specs/`, `design.md` and `tasks.md` of a change, and a spec under `openspec/specs/`. Do this for a small edit, a sync and an archive too, because no skill prints the rules there.

A requirement or a scenario follows the `specs` rules in each file that states one, also in a proposal or in `clarify.md`.
