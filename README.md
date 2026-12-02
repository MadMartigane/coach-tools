# coach-tools

A small web application that groups the tools and utilities a sports coach uses. It opens on a home page where each tool is a tile with its icon and title. It installs as one Progressive Web App named coach-tools, with a whistle icon.

## Tools

### TABATA TIMER

An interval timer that runs fully offline in a phone browser.

- Save as many named timers as needed.
- Each timer defines, in order: preparation, work, rest, cycles per set, sets, rest between sets, cool-down.
- Portrait layout, large countdown, phase title and background colour per phase.
- Bottom progress bar: current phase, total cycles, elapsed time, remaining time, total duration.
- Sound cues: three beeps then a whistle lead into every work cycle; one beep then a whistle blast ends each work cycle but the last, which ends with three blasts; the cool-down ends with two blasts.
- The screen stays on during the whole session, pauses included, while the browser allows it.
- A Reset button above Stop takes the running or paused timer back to its first phase at full length, after a confirming second tap, without leaving the session screen.
- Interface in French and English: the first launch follows the browser language (French otherwise), a selector on the home page switches it, and the choice is saved on the device.

## Technology

Rust compiled to WebAssembly, served as a static Progressive Web App. The UI uses Leptos 0.8 and Trunk.

## Development setup

Install these tools per user. They need no `sudo`.

1. Install [rustup](https://rustup.rs). Inside the repository, rustup reads `rust-toolchain.toml` and installs the pinned Rust version, its components and the `wasm32-unknown-unknown` target.
2. Install Trunk 0.22.1 from its [release page](https://github.com/trunk-rs/trunk/releases). Place the binary in `~/.cargo/bin`.
3. Check the setup: `rustc --version` and `trunk --version`.
4. Install the task runner once with `cargo install --locked just`. Run `just` to list the recipes in `justfile`.
5. Install the dependency auditor once with `cargo install --locked --version 0.20.2 cargo-deny`.
6. Enable the Git hooks once with `git config core.hooksPath .githooks`. The pre-commit hook runs `just audit` (cargo-deny: security advisories, licenses, duplicate crates, sources); it fetches the RustSec advisory database, so committing needs network access.
7. Run the app with `just dev`, then open the URL Trunk prints. The production bundle is built with `just build` into `app/dist/`.
8. Run `just check` before every commit: formatting, the host and browser lints, then the tests.

## Status

The coach-tools home page and TABATA TIMER, its only tool, are implemented. The app runs offline in the browser once it has been loaded once.

## Branches

- `main`: stable branch. It also receives the release commits `chore(release): vX.Y.Z` that the production deploy creates, tags and pushes; after each production deploy, open a pull request `main` -> `develop` (the deploy prints its link). Never edit the version in `Cargo.toml` by hand.
- `develop`: integration branch. Small changes are committed here directly.
- `feat/<name>`: branch for an important feature, merged into `develop`.

Commits follow [Conventional Commits](https://www.conventionalcommits.org/).

## Limits by platform

- iOS does not lock the screen orientation. The app works in both orientations on iPhone.
- The browser releases the screen wake lock when the page is hidden or the phone locks.
- Sounds need one tap on Start before they can play.

## License

MIT. See [LICENSE](LICENSE).

## Deployment

The deploy scripts run on the production machine only. See [docs/deploy.md](docs/deploy.md) for the first-time setup and the `just prod` and `just pre-prod` recipes. `just prod` bumps the SemVer version (patch by default), commits, tags and pushes it to GitHub before publishing, and the home screen shows the version.
