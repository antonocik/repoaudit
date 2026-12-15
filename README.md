# repoaudit

[![CI](https://github.com/antonocik/repoaudit/actions/workflows/ci.yml/badge.svg)](https://github.com/antonocik/repoaudit/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/antonocik/repoaudit)](https://github.com/antonocik/repoaudit/releases)
[![license](https://img.shields.io/github/license/antonocik/repoaudit)](./LICENSE)

**Your GitHub profile is a portfolio. This tool reads it like a hiring manager would.**

Point it at any username. It counts the repos with no code, the ones with no
description, the ones untouched since 2021, and the ones named after famous
projects to look busy — then gives you a score and the fixes in priority order.

```
$ repoaudit antonocik
antonocik  61 public repos, 53 graded, 7 forks, 1 archived

   91 / 100   portfolio

  code        25/25  ████████████████████  53/53
  description 20/20  ████████████████████  53/53
  topics      13/15  █████████████████░░░  45/53
  license      3/10  ██████░░░░░░░░░░░░░░  17/53
  freshness   15/15  ████████████████████  53/53
  naming      15/15  ████████████████████  53/53

  languages: HTML 15, JavaScript 12, Python 10, Rust 6

fix these first
  1. 36 repos have no license   +7 pts
     antonocik, sumber-belajar-developer, voltra-ev, tv-word-online, +32 more
     without a license nobody may legally reuse your code
  2. 8 repos have no topics   +2 pts
     voltra-ev, tv-word-online, youtube-auto-clipper, sahabat-belajar-ai, +4 more
     3 to 6 topics make a repo findable in search
```

Read-only. No token required. Nothing is written to your account.

## Why

Anyone can have 60 repos. Almost nobody can answer "which of these did you
write, what does it do, and can I use it?" That is the question a recruiter,
a collaborator, or a stranger landing on your profile is actually asking.

The failure modes are predictable:

- Repos created to fill the grid, with nothing pushed into them.
- Repos named `react`, `linux`, `tensorflow` that contain a README and a link.
- One description copy-pasted across a dozen repos.
- Real work with no license, so nobody may legally use it.
- Ten years of repos and no idea which ones are still worth showing.

`repoaudit` finds those in one request and tells you what to do first.

## Install

Prebuilt binaries for Linux and Windows are attached to every
[release](https://github.com/antonocik/repoaudit/releases). Unpack, put
`repoaudit` on your `PATH`, done. On macOS use cargo below: the release workflow
skips it because no macOS runner was ever assigned to the job.

Or with cargo:

```bash
cargo install --git https://github.com/antonocik/repoaudit
```

Or build from a clone:

```bash
git clone https://github.com/antonocik/repoaudit
cd repoaudit && cargo build --release
```

## Usage

```bash
repoaudit <user>                    # the report above
repoaudit <user> --json             # machine-readable, for scripts
repoaudit <user> --badge > s.svg    # shields-style badge for your README
repoaudit <user> --fail-under 80    # exit 1 when the profile slips, for CI
```

`GITHUB_TOKEN` is optional. Without it you get 60 requests an hour, which is
plenty: a profile is one request per 100 repos.

## What is scored

| Part | Weight | Passes when |
| :--- | ---: | :--- |
| code | 25 | GitHub reports bytes or a detected language |
| description | 20 | at least 15 characters, written by a human |
| topics | 15 | at least one topic, so the repo is findable |
| license | 10 | any license, so the code is usable |
| freshness | 15 | pushed in the last two years |
| naming | 15 | the name is not a famous project's name |

Forks and archived repos are counted but not graded: they are not your work.
The score is the weighted sum, so it is a percentage of a portfolio you could
have, not a grade of your talent.

## Put the score on your profile

```bash
repoaudit yourname --badge > profile-score.svg
```

Commit the SVG next to your profile README and reference it relatively:

```markdown
[![profile score](./profile-score.svg)](https://github.com/yourname/repoaudit)
```

Because the badge links to this tool, every profile that shows one is a small
signpost back here. That is the whole growth plan.

## Keep it honest in CI

```yaml
name: profile
on:
  schedule: [{ cron: "0 6 * * 1" }]
  workflow_dispatch:
jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo install --git https://github.com/antonocik/repoaudit
      - run: repoaudit ${{ github.repository_owner }} --fail-under 80
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## What it does not do

- **No star or traffic analytics.** It judges whether a profile is *legible*, not
  whether it is popular.
- **No README detection.** Checking for a README per repo costs one request each;
  the size field and the language GitHub reports are good enough proxies.
- **The empty-repo check is a heuristic.** A repo containing only a README can
  pass, because GitHub still reports Markdown as a language.
- **The famous-name check is a heuristic too.** It fires on names like `linux` or
  `react` only when the repo has fewer than 1000 stars, so the real
  `torvalds/linux` is left alone — but a genuinely good project that happens to
  share a common name will be flagged. Rename it, or fork the original instead.
- **No writing.** There is no `--fix`. Metadata changes belong to a human who
  knows what the repo is.
- **No opinion on code quality.** It never reads your source.

## Design

- One dependency-free JSON reader, one HTTP client, no async runtime.
- The scoring is pure: `audit(user, repos, today) -> Audit`, so every rule is
  tested without a network.
- Fixtures under `tests/data/` let the CLI tests run offline.

```
src/github.rs   API client and repo model
src/audit.rs    rules, scoring, date arithmetic
src/report.rs   terminal report, JSON, SVG badge
src/main.rs     CLI
```

## Tests

```bash
cargo test
```

31 tests: parsing a real API payload, every scoring rule, the star threshold that
protects the canonical upstream, plural agreement in the report, valid JSON, a
self-contained SVG, and the exit code of `--fail-under`.

## License

MIT.
