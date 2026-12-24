# AGENTS.md

Notes for AI coding agents working on SonaPanel. Humans are welcome to read it too. If the person you're working for or a maintainer tells you something different, do what they say.

Codex, Cursor, Windsurf, Zed, Jules and most other agents read this file directly. `CLAUDE.md` (Claude Code), `GEMINI.md` (Gemini CLI) and `.github/copilot-instructions.md` (GitHub Copilot) point here. Keep the rules in this file so they don't drift apart.

## What SonaPanel is

SonaPanel is a native app for Windows and Linux that shows and changes the [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings of Lavalink nodes while they play. It is written in Rust with [egui](https://github.com/emilk/egui), and talks to one route of each node: `/v4/sonara/config`.

- `src/node.rs`: the list of nodes on disk, their passwords, and the requests.
- `src/config.rs`: the settings a node answers, and the changes typed on top of them.
- `src/fields.rs`: the order, the labels and the hints of the settings.
- `src/panel.rs` and `src/board.rs`: the page, and the cards of a node.
- `src/widgets.rs` and `src/theme.rs`: the controls and the palette.
- `src/text.rs` and `src/text/`: every sentence, in eight languages.

## Before you start

- Base your branch on current `dev`, and open the PR against `dev`. It's kept up to date with `main`, and every change is tested there. Maintainers merge it into `main` when they release.
- Check open issues and PRs first. If someone is already working on the same thing, say so instead of building a second version.
- Look at the working tree. Changes you didn't make belong to someone else: don't commit, reformat or discard them.

## Rules that matter here

- **Passwords stay in the credential store of the system.** Never write them to a file, a log or an error message, and send them only to the node they belong to. That is why the app doesn't follow redirects.
- **A secret is never shown.** The node only says whether it is set, and the app shows no more than that.
- **No web engine.** The window is drawn with egui. Don't add Tauri, WebView2 or anything that renders HTML.
- **Every sentence goes through `src/text.rs`**, in all eight languages. One that is missing doesn't compile.
- **The node decides which settings exist.** One that `src/fields.rs` doesn't know still shows, under its own name. Give a new one its place and its label there.
- **Windows and Linux both work.** Say which one you tested.
- **The lints stay on.** `unsafe`, `unwrap`, `expect`, `panic!` and `as` are refused: return a `Failure` or handle the case.
- **Dependencies are few**, with only the features the app uses. Explain a new one in the PR.

## Checking your work

`rust-toolchain.toml` picks the Rust version. The [README](README.md#build) lists what else your system needs.

```bash
rustup component add clippy rustfmt
cargo fmt --check
cargo clippy --locked --all-targets
cargo test --locked
```

No GitHub workflow runs these for you. Then start the app and use what you changed, on a node with SonaraSrc 1.5.0 or later. If you couldn't do that, say which parts you didn't test.

The app keeps its nodes in `%APPDATA%\dev.sonarahq.sonapanel` on Windows and `~/.config/dev.sonarahq.sonapanel` on Linux. Set `APPDATA` or `XDG_CONFIG_HOME` to an empty folder to leave the real ones alone. The passwords of your test nodes still go to the real credential store: remove those nodes in the app when you are done.

## Commits and pull requests

- Commit messages use [Conventional Commits](https://www.conventionalcommits.org/) (`fix: ...`, `feat: ...`, `docs: ...`), short and plain.
- Change what the task needs and nothing else, with one fix or feature per PR. Mention unrelated bugs you notice instead of fixing them in the same diff.
- Leave the version to the maintainers. They build and publish the releases.
- **The person you work for is responsible for the PR.** Before it goes up, they should have read the diff, run the change and be able to answer review questions about it. Only open a PR, or post comments and reviews, when they ask you to.
- **Say that AI helped.** Add one line at the top of the PR description, for example: `Written with help from <tool and model>.`
- In the description, say what changed, why, and how it was tested. Keep it short, and add a screenshot when the page changes, without the address of a real node.
