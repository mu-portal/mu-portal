# Spec Delta

## Purpose

The brand of mu-portal: its sources and the files that a script exports from them. The capability also covers the checks that keep the exports equal to the sources and inside the palette. It covers the brand on the docs site and the skill that checks later work against the brand.

## ADDED Requirements

### Requirement: Brand sources
The repository SHALL hold the sources of the brand in `docs/brand/`. The sources SHALL be the pixel grids of the door and of the mu, and the palette in light and dark mode. The font file of the wordmark and its OFL license text SHALL also be sources.

#### Scenario: The sources are in one folder
- **WHEN** a person lists `docs/brand/`
- **THEN** it holds the grid of the door, the grid of the mu, the palette, the font file and the license of the font

### Requirement: One script exports every file
The repository SHALL hold one script that writes every exported file of the brand from the sources. The exports SHALL be the mark, the favicons, the touch icon and the web app icons. The wordmark, the social image, the app-icon master and the CSS of the site colors SHALL also be exports.

#### Scenario: A fresh run writes each export
- **WHEN** the script runs on a checkout with no exported file
- **THEN** it writes each file of this list:
  - `mark.svg`, `favicon.svg` and `favicon.ico`
  - `apple-touch-icon.png`, `icon-192.png` and `icon-512.png`
  - `wordmark.svg`, `social.svg` and `social.png`
  - `app-icon-1024.png`, `site.webmanifest` and the CSS file of the site colors

#### Scenario: A second run changes nothing
- **WHEN** the script runs two times with no change to a source
- **THEN** each exported file has the same bytes after the second run as after the first

### Requirement: Sizes of the exported images
Each exported PNG SHALL have the size that its name and its use state. `favicon.ico` SHALL hold a 16 px and a 32 px image.

#### Scenario: Each PNG has its size
- **WHEN** a test reads the exported PNG files
- **THEN** each file has this size in pixels:
  - `apple-touch-icon.png`: 180 by 180
  - `icon-192.png`: 192 by 192
  - `icon-512.png`: 512 by 512
  - `social.png`: 1280 by 640
  - `app-icon-1024.png`: 1024 by 1024

#### Scenario: The ICO holds two sizes
- **WHEN** a test reads `favicon.ico`
- **THEN** it holds one image of 16 by 16 and one of 32 by 32

### Requirement: The mu shows only from 32 px
The 16 px image of the favicon SHALL show the door, its light and its step, with no mu. Each image of 32 px or more SHALL show the pixel mu in the light.

#### Scenario: No mu at 16 px
- **WHEN** a test reads the 16 px image of `favicon.ico`
- **THEN** each pixel inside the light has the light color

#### Scenario: The mu at 32 px
- **WHEN** a test reads the 32 px image of `favicon.ico`
- **THEN** the pixels at the cells of the mu grid have the frame color, and the other pixels inside the light have the light color

### Requirement: One grid cell is one pixel at 16 px
The 16 px favicon SHALL map each cell of the grid of the door to one pixel. No pixel SHALL blend two colors.

#### Scenario: Each pixel has a palette color
- **WHEN** a test reads each pixel of the 16 px image of `favicon.ico`
- **THEN** each pixel is fully transparent, or it has the exact frame, light or step color of the palette

### Requirement: The SVG favicon follows the color scheme
The SVG favicon SHALL hold a `prefers-color-scheme: dark` rule that sets the dark colors of the mark. Without the rule's condition, it SHALL use the light colors.

#### Scenario: The favicon has both color sets
- **WHEN** a test reads `favicon.svg`
- **THEN** it holds the light colors of the mark, and a `prefers-color-scheme: dark` rule with the dark colors

### Requirement: The wordmark needs no installed font
The exported wordmark and the social image SHALL draw each letter as a path. They SHALL hold no `text` element and name no font.

#### Scenario: No text element in the wordmark
- **WHEN** a test reads `wordmark.svg` and `social.svg`
- **THEN** neither file holds a `<text` element or a `font-family` value

### Requirement: The app-icon master is full bleed
The app-icon master SHALL give each of its pixels an opaque color. A platform can then apply its own mask.

#### Scenario: No transparent pixel in the master
- **WHEN** a test reads each pixel of `app-icon-1024.png`
- **THEN** each pixel has an alpha value of 255

### Requirement: The palette passes WCAG 2 AA
IF a text pair of the palette has a contrast ratio below 4.5:1 in a mode, THEN the script SHALL write no file and SHALL exit with a non-zero status. On stderr, it SHALL name the pair, the mode and the ratio. The text pairs SHALL be text on background, muted text on background, accent on background, and high accent on low accent.

#### Scenario: A pair below AA stops the script
- **WHEN** the script runs with a palette whose muted text on the dark background has a ratio of 3:1
- **THEN** it exits with a non-zero status, names `muted on bg`, `dark` and the ratio on stderr, and writes no file

#### Scenario: The committed palette passes
- **WHEN** the script runs with the committed palette
- **THEN** it exits with status 0

### Requirement: Exports stay equal to the sources
The repository SHALL provide a check that runs the script into a temporary folder and compares each export with the committed file. An SVG, CSS or JSON export SHALL be equal in bytes. A PNG or ICO image drawn from a grid SHALL be equal in pixels. `social.png` SHALL differ in at most 1% of its pixels, each by at most 8 of 255 per channel.

#### Scenario: Font rendering inside the tolerance passes
- **WHEN** `social.png` differs from a fresh render in 0.5% of its pixels, by at most 4 of 255
- **THEN** the check passes the file

### Requirement: A stale export fails the check
IF a committed export differs from a fresh run more than its kind allows, or is missing, THEN the check SHALL name the file and SHALL fail. The `docs:check` task SHALL run the check.

#### Scenario: A stale export fails the check
- **WHEN** a source changes and the committed exports do not
- **THEN** the check names each export that differs and fails

#### Scenario: A missing export fails the check
- **WHEN** an exported file is deleted from the checkout
- **THEN** the check names the file and fails

#### Scenario: CI runs the check
- **WHEN** a person reads the `docs:check` task in `mise.toml`
- **THEN** it runs the brand check

### Requirement: Only palette colors in the brand files
Each color in an exported SVG and in the CSS of the site colors SHALL be a value of the palette. IF a file holds another color, THEN the check SHALL name the file and the color and SHALL fail.

#### Scenario: A stray color fails the check
- **WHEN** the CSS of the site colors holds `#ff0000` and the palette does not
- **THEN** the check names the CSS file and `#ff0000` and fails

### Requirement: The site uses the brand
The built docs site SHALL link the SVG favicon, `favicon.ico` and the touch icon in the head of each page. Each page SHALL name the social image in its `og:image` meta. The header SHALL show the mark and the wordmark. The site colors SHALL come from the CSS of the site colors, in light and dark mode.

#### Scenario: The head of a page links the icons
- **WHEN** a test reads a page of the built site
- **THEN** its head links `favicon.svg` with type `image/svg+xml`, `favicon.ico`, and `apple-touch-icon.png` as `apple-touch-icon`
- **AND** it links `site.webmanifest` as `manifest`

#### Scenario: The manifest names the app icons
- **WHEN** a test reads `site.webmanifest`
- **THEN** it names `icon-192.png` with size `192x192` and `icon-512.png` with size `512x512`

#### Scenario: A page names the social image
- **WHEN** a test reads a page of the built site
- **THEN** its head holds an `og:image` meta whose URL ends with `social.png`

#### Scenario: The stock icon is gone
- **WHEN** a test reads the built site
- **THEN** no page links the stock Starlight favicon

### Requirement: Brand-compliance skill
The repository SHALL hold a project skill, `brand-compliance`, in `.agents/skills/brand-compliance/`, with a link in `.claude/skills/`. The skill SHALL apply the rubric of the brand to a branch. It SHALL change no file and post nothing.

#### Scenario: The skill is listed
- **WHEN** a person reads `AGENTS.md`
- **THEN** it lists `brand-compliance` under the project skills

### Requirement: The rubric script reports each mechanical row
The skill SHALL hold a script that runs each mechanical row of the rubric. The script SHALL print one line for each row, with the row id and `pass` or `fail`. For a judgment row, it SHALL print `needs-review`. IF a row fails, THEN the script SHALL exit with status 1.

#### Scenario: All mechanical rows pass
- **WHEN** the script runs on a checkout whose exports, colors and name spellings follow the brand
- **THEN** it prints `pass` for each mechanical row, `needs-review` for each judgment row, and exits with status 0

#### Scenario: A failed row sets the exit status
- **WHEN** one exported file is stale
- **THEN** the script prints `fail` for the export row and exits with status 1

### Requirement: Spelling of the name
The rubric script SHALL read the Markdown files of `docs/src/content/docs/`, `README.md` and `CONTRIBUTING.md`. It SHALL report each place where prose spells the name in another way than `mu-portal`. Text in a code span or a code block SHALL not count.

#### Scenario: A wrong spelling fails the row
- **WHEN** a docs page says "Mu-Portal is a client"
- **THEN** the script names the file and the line, prints `fail` for the name row, and exits with status 1

#### Scenario: A code span does not count
- **WHEN** a docs page holds `` `MU_PORTAL_HOME` `` in a code span
- **THEN** the name row passes
