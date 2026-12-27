# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Is issue #883 one change or several, and in which order?

**Answer:** Five changes, with the world first. This change holds the rule and the words, and it moves no stored data. #904 gives the code and the API the word `name`. #905 gives a world its id. #906 gives a device its id and `mu device rename`. #907 gives a block its id. The surface, #751, can start after #906.

### Q2: Which form does an id have?

**Answer:** A ULID of 26 characters in upper case. The short form for a person is its last 8 characters. The id of a world is the key that the journal holds today, so the journal needs no new format.

### Q3: Does a person see an id?

**Answer:** Only on request. mu shows names in each place. An id is only in machine output, such as `--json`, and in the backup file. No command takes an id. A thing with no name, such as a surface, shows the short form.

### Q4: Do the identifiers that hold a name change with the words?

**Answer:** Yes, but not in this change. #904 renames them: `WorldName`, `BlockName`, and `name` in the API with the same field numbers, in the client model and in the JSON output. Lua gets `mu.world.name`, and `mu.world.id` keeps the name for now. This change leaves each machine key and each identifier as it is.

### Q5: The texts also say "id" for the name of a line rule and of a script. Does this change cover those two?

**Answer:** Yes. This change covers the name of a world, of a block, of a line rule and of a script.
