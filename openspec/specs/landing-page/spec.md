# landing-page Specification

## Purpose
Help developers evaluate how Lazel runs tasks across languages and install the CLI for their platform.

## Requirements

### Requirement: Evaluate Lazel
The landing page SHALL explain task ordering and opt-in local caching across languages and link to the source and documentation.

#### Scenario: Compare builds
- **WHEN** a visitor compares the first and repeat builds
- **THEN** the example shows the generator before the app and both cache hits on the repeat run

### Requirement: Install Lazel
The page SHALL expose the documented commands for Unix and Windows on desktop and mobile.

#### Scenario: Choose a platform
- **WHEN** a visitor selects a platform
- **THEN** they can read and copy its installer command without executing it on the site
