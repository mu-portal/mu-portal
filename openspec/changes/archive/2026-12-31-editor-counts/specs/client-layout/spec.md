# Spec Delta

## MODIFIED Requirements

### Requirement: A rule lies between each two panes
The client SHALL draw a rule of one column of `│` between two parts of a split of columns, and a rule of one row of `─` between two parts of a split of rows. Where two rules meet, it SHALL draw the box character that joins them. It SHALL draw no rule on the outer edge of the screen. Each rule SHALL take its row or its column from the parts beside it. The readout of an editor SHALL cover the cells of a rule that it takes, also a joined box character.

#### Scenario: The joins of a rule
- **GIVEN** the layout in use holds the lines `output`, `tabs above main`, `editor below main`, `statusline below editor` and `output as notices right of main, 30%`, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** row 2 holds `─` in each column and `┬` in column 56
- **AND** the rule above the editor holds `┴` in column 56, and column 56 holds `│` in each row between

#### Scenario: No rule on the outer edge
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 24 rows
- **THEN** column 1 and column 80 hold no `│`, and row 1 and row 24 hold no `─`

#### Scenario: A readout covers a join
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as notices right of main, 25%`, and a server has the fake world `alpha/aria`
- **WHEN** the user types `hello world` in `mu client`, in a terminal of 80 columns and 24 rows
- **THEN** row 23 ends with ` 11 chars · 2 words · 1 line · <1% of 1 MiB ─`
- **AND** row 23 holds no `┴`
