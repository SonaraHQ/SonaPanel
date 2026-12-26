# Copilot instructions

The full instructions for coding agents are in [AGENTS.md](../AGENTS.md) at the repository root. Read it before you change anything. The rules that matter most:

- Base your branch on `dev` and open the PR against `dev`: every change is tested there before a release.
- Passwords stay in the credential store of the system. Never write them to a file, a log or an error message.
- The window is drawn with egui. Don't add a web engine. The version for the browser is apart, in `web/`.
- Every sentence goes through `app/src/text/`, in all eight languages.
- `unsafe`, `unwrap`, `expect`, `panic!` and `as` are refused by the lints.
- Check with `cargo fmt --check`, `cargo clippy --locked --all-targets` and `cargo test --locked`, then start the app.
- Change only what the task needs. Commits use Conventional Commits (`fix: ...`, `feat: ...`). Leave the version to the maintainers.
- A person reviews and runs the change before a PR goes up, and the PR description says that AI helped.
