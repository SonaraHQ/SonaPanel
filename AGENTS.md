# AGENTS.md

Notes for AI coding agents working on SonaPanel. Humans are welcome to read it too. If the person you're working for or a maintainer tells you something different, do what they say.

Codex, Cursor, Windsurf, Zed, Jules and most other agents read this file directly. `CLAUDE.md` (Claude Code), `GEMINI.md` (Gemini CLI) and `.github/copilot-instructions.md` (GitHub Copilot) point here. Keep the rules in this file so they don't drift apart.

## What SonaPanel is

SonaPanel is a native app for Windows and Linux that shows the metrics of Lavalink nodes, and shows and changes their [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings while they play. It is written in Rust with [egui](https://github.com/emilk/egui), and talks to two routes of each node: `/v4/stats`, every 30 seconds, and `/v4/sonara/config`.

The app is in `app/` and the version for the browser in `web/`. What both need, such as the Rust version, stays at the root.

- `app/src/node/`: the list of nodes on disk, their passwords and the requests, then the settings a node answers (`config.rs`), their order, labels and hints (`fields.rs`), and its metrics of the last hour (`stats.rs`).
- `app/src/ui/`: the page (`panel.rs`), the settings of a node (`board.rs`), its charts (`metrics.rs`), the controls (`widgets.rs`) and the palette (`theme.rs`).
- `app/src/text/`: every sentence, in eight languages.
- `web/`: the version for the browser, a Rust project of its own. See [below](#the-browser-version).

## Before you start

- Base your branch on current `dev`, and open the PR against `dev`. It's kept up to date with `main`, and every change is tested there. Maintainers merge it into `main` when they release.
- Check open issues and PRs first. If someone is already working on the same thing, say so instead of building a second version.
- Look at the working tree. Changes you didn't make belong to someone else: don't commit, reformat or discard them.

## Rules that matter here

- **Passwords stay in the credential store of the system.** Never write them to a file, a log or an error message, and send them only to the node they belong to. That is why the app doesn't follow redirects.
- **A secret is never shown.** The node only says whether it is set, and the app shows no more than that.
- **No web engine in the app.** The window is drawn with egui. Don't add Tauri, WebView2 or anything that renders HTML.
- **Every sentence goes through `app/src/text/`**, in all eight languages. One that is missing doesn't compile.
- **The node decides which settings exist.** One that `app/src/node/fields.rs` doesn't know still shows, under its own name. Give a new one its place and its label there.
- **Windows and Linux both work.** Say which one you tested.
- **The lints stay on.** `unsafe`, `unwrap`, `expect`, `panic!` and `as` are refused: return a `Failure` or handle the case.
- **Dependencies are few**, with only the features the app uses. Explain a new one in the PR.

## The browser version

`web/` is a server that people run next to their nodes. It has its own `Cargo.toml`, and shares no code with the app: keep it that way. `src/node/` and `src/text/` do the same work as in the app, so a new setting goes in both. `src/door.rs` is the password and the sessions, and `src/pages/` the pages, their routes and their files. The server itself asks each node for its metrics every 30 seconds and keeps a day of them in memory (`src/node/stats.rs`), then draws the charts as SVG (`src/pages/metrics.rs`).

- **Passwords:** they come from `web/sonapanel.toml`, which Git and Docker ignore. Never put one in a page, a log or an error message.
- **Only the touched fields are sent.** The form carries the value the page showed, and the server compares. Otherwise "Apply to all nodes" would copy a whole node onto the others.
- **Every page behind the password takes a `SignedIn`**, so that one that forgets the check doesn't compile.
- **The panel works without its script**, which only hides the buttons while there is nothing to apply, renews the metrics and shows the numbers under the pointer.
- **The image** `ghcr.io/sonarahq/sonapanel-web` comes from `.github/workflows/docker.yml`: `dev` from the `dev` branch, the version and `latest` from a tag.

## Checking your work

`rust-toolchain.toml` picks the Rust version. The [README](README.md#build) lists what else your system needs.

In `app/`:

```bash
rustup component add clippy rustfmt
cargo fmt --check
cargo clippy --locked --all-targets
cargo test --locked
```

Run them in `web/` too when you change it. No GitHub workflow runs these for you. Then start the app and use what you changed, on a node with SonaraSrc 1.5.0 or later. If you couldn't do that, say which parts you didn't test.

The app keeps its nodes in `%APPDATA%\dev.sonarahq.sonapanel` on Windows and `~/.config/dev.sonarahq.sonapanel` on Linux. Set `APPDATA` or `XDG_CONFIG_HOME` to an empty folder to leave the real ones alone. The passwords of your test nodes still go to the real credential store: remove those nodes in the app when you are done.

## Commits and pull requests

- Commit messages use [Conventional Commits](https://www.conventionalcommits.org/) (`fix: ...`, `feat: ...`, `docs: ...`), short and plain.
- Change what the task needs and nothing else, with one fix or feature per PR. Mention unrelated bugs you notice instead of fixing them in the same diff.
- Leave the version to the maintainers. They build and publish the releases.
- **The person you work for is responsible for the PR.** Before it goes up, they should have read the diff, run the change and be able to answer review questions about it. Only open a PR, or post comments and reviews, when they ask you to.
- **Say that AI helped.** Add one line at the top of the PR description, for example: `Written with help from <tool and model>.`
- In the description, say what changed, why, and how it was tested. Keep it short, and add a screenshot when the page changes, without the address of a real node.
