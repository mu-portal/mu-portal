# Spec Delta

## ADDED Requirements

### Requirement: The scroll parts have a style
The theme SHALL have the part `title-scroll`, for the name in the title row of a pane that has the scroll keys, and the part `scroll-unseen`, for the mark of newer lines in the scroll bar.

#### Scenario: The theme sets the scroll parts
- **GIVEN** `clients/global.toml` holds `[theme.title-scroll]` with `fg = "green"` and `[theme.scroll-unseen]` with `fg = "red"`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.title-scroll.fg = "green"` and `theme.scroll-unseen.fg = "red"`, each with the source `clients/global.toml`

### Requirement: The built-in styles of the scroll parts
The built-in theme SHALL set `title-scroll` to `fg = "#61afef"`, `bold = true` and `reverse = true`, and `scroll-unseen` to `fg = "#e5c07b"` and `bold = true`.

#### Scenario: The defaults of the scroll parts
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `theme.title-scroll.reverse = true` and `theme.scroll-unseen.fg = "#e5c07b"`, each with the source `default`
