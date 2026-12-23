# Keeps the crates that are in the program, and removes the path of the checkout.
# $crates: one line `<name> <version>` for each crate. $root: the path of the checkout.
($crates | split("\n") | map(select(. != "")) | map({ key: ., value: true }) | from_entries) as $inside
| .components |= map(select($inside["\(.name) \(.version)"]))
| ([.metadata.component["bom-ref"], .components[]["bom-ref"]] | map({ key: ., value: true }) | from_entries) as $refs
| .dependencies |= (
    map(select($refs[.ref]))
    | map(if .dependsOn then .dependsOn |= map(select($refs[.])) else . end)
  )
| walk(
    if type == "string" then
      (split("?download_url=file://")[0] // "") | split("file://" + $root + "/") | join("")
    else . end
  )
