# Spec Delta

## MODIFIED Requirements

### Requirement: The OpenSpec context and apply guidance point to the pages
The `context` of `openspec/config.yaml` SHALL say that one server serves several surfaces, that the crate `mu-model` holds the screen rules of the client core and that the Mac app is planned, and it SHALL name the target architecture page. It SHALL name the page on stored data for safety. The `apply` guidance SHALL name `changie new`, the label `kind:change`, the sub-issue of the phase plan, the OpenSpec page and the page for Entire.

#### Scenario: The context names the direction and the safety page
- **WHEN** a reviewer reads the `context` of `openspec/config.yaml`
- **THEN** it holds the texts `surfaces`, `client core` and `architecture/target`
- **AND** it holds the texts `made-up names` and `contributing/stored-data`

#### Scenario: The apply guidance names the note and the plan
- **WHEN** a reviewer reads the `operations.apply.guidance` list in `openspec/config.yaml`
- **THEN** it holds `changie new`, `kind:change`, `sub-issue` and `contributing/openspec`

#### Scenario: The apply guidance names the page for Entire
- **WHEN** a reviewer reads the `operations.apply.guidance` list in `openspec/config.yaml`
- **THEN** it holds `contributing/entire`
