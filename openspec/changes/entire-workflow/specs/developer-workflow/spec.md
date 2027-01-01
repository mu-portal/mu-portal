# Spec Delta

## ADDED Requirements

### Requirement: The tracking audit reports an issue in work that no trail names
The tracking audit SHALL read each page of the trails of the project of Entire. A trail runs while its phase is not `complete` and not `closed`. A trail names an issue with a first line of its intent of the form `Issue: #<number>`, and in no other way. The audit SHALL report each issue with the status In progress that no running trail names. A trail that names no issue SHALL cause no line.

#### Scenario: An issue in work has no trail
- **GIVEN** issue 746 with the title `Terminal client lane` and the status In progress
- **AND** one trail with the number 12, the phase `building` and the intent `Build the editor`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `in-progress-without-trail #746 Terminal client lane`

#### Scenario: A running trail names the issue in work
- **GIVEN** issue 746 with the status In progress
- **AND** one trail with the number 12, the phase `building` and an intent whose first line is `Issue: #746`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds no line that names issue 746 or trail 12

#### Scenario: A finished trail does not count
- **GIVEN** issue 746 with the title `Terminal client lane` and the status In progress
- **AND** one trail with the number 12, the phase `complete` and an intent whose first line is `Issue: #746`
- **AND** one trail with the number 13, the phase `closed` and an intent whose first line is `Issue: #746`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `in-progress-without-trail #746 Terminal client lane`

#### Scenario: Another form of the first line names no issue
- **GIVEN** issue 1162 with the title `Device settings` and the status In progress
- **AND** one trail with the number 31, the phase `building` and an intent whose first line is `Issue 1162: the three verbs`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `in-progress-without-trail #1162 Device settings`
- **AND** it holds no line that names trail 31

#### Scenario: The trail of the issue is on the second page
- **GIVEN** issue 746 with the status In progress
- **AND** a stand-in for `entire` whose first answer holds no trail and the value `t2` for `nextPageToken`
- **AND** whose answer to a call with `--page-token t2` holds trail 12 with the phase `building` and an intent whose first line is `Issue: #746`
- **WHEN** the audit runs
- **THEN** its report holds no line that starts with `in-progress-without-trail`

### Requirement: The tracking audit reports a trail whose issue is not in work
The tracking audit SHALL report each running trail that names an issue whose status is not In progress, not In review and not Done. It SHALL report each issue that two or more running trails name. A trail runs while its phase is not `complete` and not `closed`, and it names an issue with a first line of its intent of the form `Issue: #<number>`.

#### Scenario: A running trail names an issue that is not in work
- **GIVEN** issue 981 with the status Next
- **AND** one trail with the number 40, the phase `building` and an intent whose first line is `Issue: #981`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `trail-issue-not-in-work trail 40 names #981, which is Next`

#### Scenario: A running trail names an issue that is not on the board
- **GIVEN** no item of the Project for issue 5000
- **AND** one trail with the number 41, the phase `building` and an intent whose first line is `Issue: #5000`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `trail-issue-not-in-work trail 41 names #5000, which is not on the board`

#### Scenario: A running trail names an issue in review
- **GIVEN** issue 981 with the status In review
- **AND** one trail with the number 40, the phase `building` and an intent whose first line is `Issue: #981`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds no line that names issue 981 or trail 40

#### Scenario: The branch of an archive runs on the trail of a Done issue
- **GIVEN** issue 746 with the status Done
- **AND** one trail with the number 12, the phase `building` and an intent whose first line is `Issue: #746`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds no line that names issue 746 or trail 12

#### Scenario: Two running trails name one issue
- **GIVEN** issue 746 with the status In progress
- **AND** two trails with the numbers 12 and 15, each with the phase `building` and an intent whose first line is `Issue: #746`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds the line `issue-with-two-trails #746 trails 12 15`

#### Scenario: A finished trail and a running trail are one trail
- **GIVEN** issue 746 with the status In progress
- **AND** trail 12 with the phase `complete` and trail 15 with the phase `building`, each with an intent whose first line is `Issue: #746`
- **WHEN** the audit compares the trails with the Project
- **THEN** its report holds no line that names issue 746, trail 12 or trail 15

### Requirement: The tracking audit reports trails that it cannot read
The tracking audit SHALL read the name of the project of Entire from the variable `MU_ENTIRE_PROJECT`, and SHALL use `gh/mu-portal` where the variable is not set. IF the command that lists the trails fails, or its output is no JSON, or the JSON holds no list of trails, THEN the audit SHALL report one line that starts with `trails-not-read`, SHALL still report the gaps of its other checks, and SHALL exit with status 1.

#### Scenario: The list command fails
- **GIVEN** a stand-in for `entire` that prints `not logged in` on standard error and exits with status 1
- **AND** a Project, issues and change folders with no gap
- **WHEN** the audit runs
- **THEN** its report holds the line `trails-not-read not logged in`
- **AND** the audit exits with status 1

#### Scenario: The command is not installed
- **GIVEN** a `PATH` with no command `entire`
- **AND** a Project with issue 7 that is open and has the status Done
- **AND** a folder `openspec/changes/empty` with no proposal
- **WHEN** the audit runs
- **THEN** its report holds the line `trails-not-read entire is not installed`
- **AND** it still holds the line of the gap `open-but-done` for issue 7
- **AND** it still holds the line `change-without-proposal openspec/changes/empty`

#### Scenario: The output is no JSON
- **GIVEN** a stand-in for `entire` that prints `oops` on standard output and exits with status 0
- **WHEN** the audit runs
- **THEN** its report holds the line `trails-not-read no JSON`

#### Scenario: The JSON holds no list of trails
- **GIVEN** a stand-in for `entire` that prints `{}` on standard output and exits with status 0
- **WHEN** the audit runs
- **THEN** its report holds the line `trails-not-read unknown JSON`

#### Scenario: The second page fails
- **GIVEN** a stand-in for `entire` whose first answer holds the value `t2` for `nextPageToken`
- **AND** whose call with `--page-token t2` prints `timeout` on standard error and exits with status 1
- **WHEN** the audit runs
- **THEN** its report holds the line `trails-not-read timeout`

#### Scenario: The variable names another project
- **GIVEN** the variable `MU_ENTIRE_PROJECT` with the value `gh/example`
- **AND** a stand-in for `entire` that records its arguments
- **WHEN** the audit runs
- **THEN** the stand-in gets the arguments `--project` and `gh/example`

#### Scenario: The variable is not set
- **GIVEN** an environment with no variable `MU_ENTIRE_PROJECT`
- **AND** a stand-in for `entire` that records its arguments
- **WHEN** the audit runs
- **THEN** the stand-in gets the arguments `--project` and `gh/mu-portal`

## MODIFIED Requirements

### Requirement: The OpenSpec context and apply guidance point to the pages
The `context` of `openspec/config.yaml` SHALL say that one server serves several surfaces and that the Mac app and the client core are planned, and name the target architecture page. It SHALL name the page on stored data for safety. The `apply` guidance SHALL name `changie new`, the label `kind:change`, the sub-issue of the phase plan, the OpenSpec page and the page for Entire.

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
