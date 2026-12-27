# Contributing

Bug reports and ideas are welcome as
[issues](https://github.com/Daedaleus/ROICalculator/issues). For larger code
changes please open an issue first so we can agree on the approach. Structure
and conventions are described in [CLAUDE.md](CLAUDE.md).

## Building

Tools and tasks come from [mise](https://mise.jdx.dev) (`mise.toml`), the same
on Windows, Linux and macOS and in CI. On Windows you also need the MSVC build
tools; Linux needs the usual egui packages (see `.github/workflows/ci.yml`).

```
mise trust
mise install
git config core.hooksPath .githooks
```

| Task | What it does |
|---|---|
| `mise run check` | Formatting, Clippy (warnings as errors), all tests |
| `mise run fmt` | Format the code |
| `mise run coverage` | Test coverage without the interface, fails below 90 % |
| `mise run audit` | Known vulnerabilities in the dependencies |
| `mise run build` | `check`, then the release build |
| `mise run install` | `build`, then install: on Windows into `dist/` with a desktop shortcut (a running instance is restarted), elsewhere into the Cargo bin directory |
| `mise run screenshot` | Save `docs/screenshot.png` with generated example data |
| `mise run changelog` | Preview of the next release notes |

`cargo run` starts a debug build.

## Commit messages

Conventional Commits with the matching icon after the colon, in English,
description in lower case without a full stop:

```
<type>(<optional scope>): <icon> <description>
feat(export): ✨ add the mean amplitude
```

| Type | Icon | Type | Icon |
|---|---|---|---|
| `feat` | ✨ | `perf` | ⚡️ |
| `fix` | 🐛 | `test` | ✅ |
| `docs` | 📝 | `build` | 📦️ |
| `style` | 🎨 | `ci` | 👷 |
| `refactor` | ♻️ | `chore` | 🔧 |
| `revert` | ⏪️ | Breaking | `!` before the colon |

## Pull requests

Every change goes through a pull request with one topic. It is squash-merged,
so the title becomes the commit message and follows the same format (checked by
[pr-title.yml](.github/workflows/pr-title.yml)). Before every commit:
`mise run check`.

## CI

[ci.yml](.github/workflows/ci.yml) checks and builds on Windows and Linux, for
pull requests also on macOS, measures the coverage and scans the programs for
malware. [audit.yml](.github/workflows/audit.yml) checks the dependencies
weekly. Renovate proposes updates of crates, actions and `mise.toml`.

## Releasing

1. Bump `version` in `Cargo.toml` in a pull request:
   `chore(release): 🔧 vX.Y.Z`.
2. Tag the merged commit with `vX.Y.Z` and push the tag.

CI then builds, scans and publishes the programs with checksums, attestation
and release notes ([cliff.toml](cliff.toml),
[release-notes.md](.github/release-notes.md)).
