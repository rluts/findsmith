# Changelog

All notable changes to FindSmith are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Typo fixing with the wiki's `Project:AutoWikiBrowser/Typos` list, as in AutoWikiBrowser's RegExTypoFix. Turn it on in **Options** with "Fix typos with the wiki's AutoWikiBrowser typo list"; it is off by default. It runs after the replacement rules, skips templates, links, quotations, italics, comments and references the same way, and adds AWB's "typos fixed: …" text to the suggested edit summary. The typo lists are written for .NET regular expressions and run with .NET behaviour.
- A **Typos** tab beside the current page shows which typo rules matched, and the rules from the list that could not be used.
- Skip option "Skip pages where no typo is fixed".
- A **History** tab beside the current page in a review lists the page's latest 50 revisions, like AWB's History tab: the date with a link to the diff, the user with a link to their contributions, the size change, minor edits, and the edit summary. A link opens the full history on the wiki.
- A **What links here** tab beside the current page in a review lists the first 100 pages that link to it, in any namespace, and marks redirects. A link opens Special:WhatLinksHere on the wiki.
- A **Logs** tab beside the current page in a review lists the latest 50 log entries about the page, such as moves, protections, and deletions, with the wiki's own log names in the interface language. A link opens Special:Log for the page on the wiki.

### Changed

- Regex replacement rules and regex skip conditions now use .NET regular-expression syntax, as in AutoWikiBrowser, so AWB find-and-replace settings work unchanged. This adds lookbehind of any length, backreferences, character-class subtraction, and `$1a`-style replacements. Rules written for Rust syntax may need updating: `(?P<name>…)` becomes `(?<name>…)`, `\pL` becomes `\p{L}`, `[[:alpha:]]` and `&&`/`--` class operations are not supported, and `$` also matches before a final newline. A rule that runs too long on a page now stops with an error instead of hanging.

## [0.1.3] - 2026-12-24

### Changed

- Localisation updates from translatewiki.net

### Fixed

- The arrow in saved rule tooltips now points from the original text to the replacement in right-to-left languages.

## [0.1.2] - 2026-12-22

### Added

- The footer now links to the changelog.
- The home page now offers two ways to report a bug, below the translation link: Phabricator and emailing the developer.

### Changed

- Localisation updates from translatewiki.net

### Fixed

- Diffs, wikitext, page titles, and edit summaries now use the wiki's text direction instead of the interface's, and regular expressions are always left to right.
- The rendered preview now uses the wiki's language and text direction.
- Borders, indents, and checkbox spacing now mirror correctly in right-to-left languages.

## [0.1.1] - 2026-12-20

### Changed

- The home page now shows a notice about user responsibility and Wikipedia policies instead of the alpha and beta version notices.

### Fixed

- Trailing commas in Project:AutoWikiBrowser/CheckPageJSON no longer prevent adding a wiki or checking access (see mkwiki).

## [0.1.0] - 2026-12-18

First stable release. No changes since 0.1.0-beta.6.

## [0.1.0-beta.6] - 2026-12-18

### Changed

- Localisation updates from translatewiki.net

## [0.1.0-beta.5] - 2026-12-10

### Changed

- Localisation updates from translatewiki.net

## [0.1.0-beta.4] - 2026-12-03

### Fixed

- The error of a failed page list build is hidden once the project's page sources have changed. Before, it stayed after the failing source was removed.

## [0.1.0-beta.3] - 2026-11-30

### Fixed

- The language menu shows languages added in a new version right after it is deployed. Before, the browser could keep showing the old list for up to 5 minutes.

## [0.1.0-beta.2] - 2026-11-30

### Changed

- Saves marked as bot edits need to be only 2 seconds after the account's previous save instead of 5. Other saves still wait 5 seconds.
- The **Watchlist** page source is hidden for now, because FindSmith's OAuth consumer does not yet have the "View your watchlist" grant. Loading a watchlist failed with `permissiondenied`. It will return in a later version.
- Pages are not skipped automatically, and pre-parse skips no pages, while the project has no enabled rules. Before, every page was skipped as unchanged.

## [0.1.0-beta.1] - 2026-11-26

### Added

- A **Use this summary for all pages** button under the edit summary uses the current summary on every page of the queue instead of each page's suggested summary. **Use suggested summaries** turns it off.

### Changed

- FindSmith is now in beta. The help no longer says it is under development and not ready for production use.

## [0.1.0-alpha.7] - 2026-11-25

### Changed

- The suggested edit summary describes what the rules changed on the current page, like AWB's "Add replacements to edit summary". It lists each rule that changed the page, in order, showing each rule's first actual change (for example `colour -> color`) instead of its pattern and the number of changes when there is more than one. Rules that changed nothing, replacements that leave the text unchanged, and rules that do not fit in 500 characters are left out. A new message, `findsmith-edit-summary-list`, joins the rules.
- The suggested edit summary starts with a `/* Section */` link when only one section of the page changed. There is no section link when the summary includes a category rule or appended or prepended text.
- The edit summary attribution links to `[[toolforge:findsmith]]` instead of `[[User:RLuts/FS|Findsmith]]`.
- Localisation updates from translatewiki.net

## [0.1.0-alpha.6] - 2026-11-24

### Changed

- The diff now shows two unchanged lines before and after each change instead of one.
- The edit summary field no longer accepts more text than fits in 500 characters together with the FindSmith attribution.
- Pages no longer have a separate "Reviewed" status. A page stays pending until it is saved or skipped.
- After a failed save the page list shows "Save failed", and the page can be saved again, skipped, or left with Previous. **Resume review** and stopping a list are removed.
- Interface text talks about the page list instead of a review.

### Removed

- The **Compare with titles** list tool.

### Fixed

- The P and S shortcuts work on non-Latin keyboard layouts.
- Automatic skipping no longer marks a page as done when it no longer matches a skip condition; the page stays pending.

## [0.1.0-alpha.5] - 2026-11-06

### Changed

- **Save and next** is now the primary review action. Skipped pages can still be saved, and their skip reason is kept.
- The diff updates automatically after the proposed wikitext is edited by hand.
- The review shows the page position and saved and skipped counts, plus a summary when the review is complete.
- The "Pre-parse queue" option is renamed to "Skip pages without changes".
- Project:AutoWikiBrowser/CheckPageJSON may now have any active edit protection (see testwiki, dewiki), from autoconfirmed up, instead of requiring sysop protection.
- CheckPageJSON errors in the project access notice are translated instead of showing raw message keys.


## [0.1.0-alpha.4] - 2026-11-05

### Added

- New skip option, on by default, for pages with an "in use" or "under construction" template. Each wiki's templates and their redirects are found through Wikidata.
- Registered wikis reload their namespaces and templates every 7 days in the background.
- Warnings about unsaved changes when navigating away or reloading the page.
- Recovery of queue builds that were interrupted or abandoned.
- `/readyz` database check, also available in owner-token mode, and graceful shutdown on SIGTERM.

### Changed

- Pages are skipped automatically only after the user starts reviewing.
- A project's wiki can no longer be changed after the project is created.
- Autosave keeps local settings and manually edited text more reliably.
- Almost 100 messages are now hard-coded in English instead of being translated, to make the catalogs easier to maintain.
- Updated dependencies, including `mwapi` and `mwbot` 0.8 release candidates, `parsoid` 0.11 release candidate, `mwoauth` 0.1 release candidate, and `reqwest` 0.13.

### Removed

- Unified diff view; the side-by-side diff remains.

### Fixed

- Replacement rules handle `$` correctly.
- Titles of templates and categories are normalized the way MediaWiki does it.
- Masking no longer treats markup inside tags such as `<nowiki>` and `<pre>` as parsed wikitext.
- Saves still in progress during a state change are recorded correctly, and revision history checks use SHA-1 hashes.
- The current job is determined by creation time.

## 0.1.0-alpha.3 - 2026-10-30

### Added

- Example `.env` file for local development.
- New interface text for alpha and beta versions.

### Changed

- Improved interface text, with separate "Add wiki" messages for the navigation and the submit button, and a clearer name for the check page.
- Reworked the local development scripts.

## [0.1.0-alpha.2] - 2026-10-29

### Added

- Per-project skip options: no change, redirects, pages the account cannot edit, pages outside the namespace filter, text or regex the page contains or does not contain, and minimum and maximum replacement counts.
- Skip reasons recorded in the queue, with automatic skipping during review and pre-parse. Missing pages are marked as missing.
- Pages whose `{{bots}}` or `{{nobots}}` templates exclude the account are skipped.
- Account checks for blocks and missing rights or grants before a review starts.
- Verify action that checks page history when an edit's outcome is unknown.
- Project autosave and project duplication.
- Notice when the latest review is outdated.

### Changed

- Saves by the same account are at least 5 seconds apart. A job stops after a policy-sensitive failure or 3 consecutive failed saves.
- MediaWiki clients set maxlag, retries, and connection and request timeouts.
- Aligned the skip option checkboxes and hint text.

### Removed

- Conditional rule groups.

## [0.1.0-alpha.1] - 2026-10-24

First tagged version.

### Added

- Find-and-replace projects with queue-based review of proposed changes, using Wikimedia OAuth sign-in and a MariaDB database.
- Page sources for building the queue, with sorting and pre-parsing.
- Structural rule operations through Parsoid, and reusable saved rules.
- Side-by-side diffs with inline highlighting, and rendered previews.
- Saving reviewed pages to the wiki with edit summaries, including after a review is complete.
- Registering Wikimedia wikis, with access checked against `Project:AutoWikiBrowser/CheckPageJSON`.
- React and TypeScript frontend built with Vite.
- Interface translation using the MediaWiki message format for translatewiki.net.
- The FindSmith logo and updated styles.

[0.1.3]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.3
[0.1.2]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.2
[0.1.1]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.1
[0.1.0]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0
[0.1.0-beta.6]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.6
[0.1.0-beta.5]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.5
[0.1.0-beta.4]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.4
[0.1.0-beta.3]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.3
[0.1.0-beta.2]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.2
[0.1.0-beta.1]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-beta.1
[0.1.0-alpha.7]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.7
[0.1.0-alpha.6]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.6
[0.1.0-alpha.5]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.5
[0.1.0-alpha.4]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.4
[0.1.0-alpha.2]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.2
[0.1.0-alpha.1]: https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/tags/0.1.0-alpha.1
