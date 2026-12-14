# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: BeipMU does not verify TLS certificates by default, and mu always does. What does the import do for a TLS game whose certificate fails verification?

**Answer:** Ask to pin it. The import connects once to each such game, shows the certificate
fingerprint and asks yes or no. On yes it writes the pin.

### Q2: Does the design cover the mapping of BeipMU triggers to mu rules, or only a parse that keeps them?

**Answer:** It covers the mapping. The goal says that the design covers both connections and
rules or triggers, and that the work starts with connections. The author read the answer from
the goal.

### Q3: Does the pin question take `Y` and `YES`?

**Answer:** No. Only `y` and `yes` pin, so each other line leaves no pin. The author chose it.
