# Spec Delta

## MODIFIED Requirements

### Requirement: The site uses the brand
The built docs site SHALL link the SVG favicon, `favicon.ico` and the touch icon in the head of each page. Each page SHALL name the social image in its `og:image` meta. The header SHALL show the logo file of the mode, which holds the mark and the wordmark. The home page SHALL show a hero with a headline, a tagline and a link to the part of the page that holds the install commands. The home page SHALL show the picture of the hero below the hero. The site colors SHALL come from the CSS of the site colors, in light and dark mode.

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

#### Scenario: The header shows the logo
- **WHEN** a test reads a page of the built site
- **THEN** its header holds an image of the light logo and one of the dark logo, and each logo file holds the cells of the door and the paths of the wordmark

#### Scenario: The home page shows the hero
- **WHEN** a reader opens the home page of the built site
- **THEN** its hero holds a headline, a tagline and a link to `#get-mu`
- **AND** the page holds the install commands in an element with the id `get-mu`

#### Scenario: The home page shows the picture of the hero
- **WHEN** a test reads the home page of the built site
- **THEN** the page holds an image made from `hero.png`, with alt text, below the hero

#### Scenario: The stock icon is gone
- **WHEN** a test reads `favicon.svg` of the built site
- **THEN** its bytes equal the brand export, and not the stock Starlight icon
