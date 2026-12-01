# coach-tools design

This document describes the architecture of coach-tools: the crates, the screens, the shared state, the browser layer and the timer engine, with the reason for each choice. Visual rules live in [`design-system.md`](design-system.md); deployment lives in [`deploy.md`](deploy.md); the dated decision log is [`DECISIONS.md`](../DECISIONS.md). Choices marked *inferred* are read from the code; they were not written down before this document.

## 1. Overview

coach-tools is a static, offline Progressive Web App for sports coaches. It opens on a home screen with one tile per tool; the only tool today is TABATA TIMER. The whole app is Rust compiled to WebAssembly, rendered with Leptos 0.8 in client-side rendering (CSR) and bundled by Trunk 0.22.1. There is no server code: the bundle in `app/dist/` is served as static files, and a service worker (`app/public/sw.js`) keeps it available offline.

## 2. Crates

| Crate | Path | Role | Web dependencies |
|---|---|---|---|
| `timer-core` | `timer-core/` | Pure session logic: timer program, timeline of phases and cues, session engine, clock trait, formatting | None (`serde` only) |
| `app` | `app/` | The Leptos app: screens, shared state, browser services, catalogue | `leptos` (csr), `web-sys`, `js-sys`, `wasm-bindgen` |
| `bump-version` | `bump-version/` | Prints the next SemVer version for `scripts/deploy.sh prod` | None |

Why this split (*inferred*): all timing rules sit in a crate that compiles and tests on the host, with a simulated clock, so `cargo test` covers them without a browser. The app crate only translates engine state into views and browser calls. All crates share the workspace version (`[workspace.package] version`), which only the production deploy bumps.

## 3. timer-core

```
Timer --build--> Timeline { phases, signals } --run by--> Session<C: Clock>
```

- `Timer` (`timer.rs`): the saved program (name, preparation, work, rest, cycles per set, sets, rest between sets, cool-down), with `validate()` and `total_duration()`.
- `Timeline` (`timeline.rs`): built once from a timer. `phases()` is the ordered list of `Phase { kind, start, duration, set, cycle }` with zero-length phases skipped; `signals()` is the time-sorted list of `SignalEvent { signal, at }` (countdown beeps, whistle, bell, triple bell, double bell).
- `Clock` (`clock.rs`): `now()` returns whole seconds since the session started and never decreases. `SimulatedClock` is moved by hand in tests; the app provides `BrowserClock` on `performance.now()`.
- `Session<C: Clock>` (`session.rs`): runs a timeline against a clock. Public interface:

| Method | Behaviour |
|---|---|
| `new(&Timer, C) -> Result<Session, InvalidTimer>` | Session at time 0, running |
| `state() -> SessionState` | `Running`, `Paused` or `Finished` |
| `pause()` / `resume()` | Freeze and continue session time |
| `reset()` | Back to time 0, paused, every cue pending again (added by the tabata-reset spec) |
| `current_phase() -> Option<PhaseView>` | Phase kind, seconds left, set, cycle |
| `elapsed()` / `remaining()` | Whole seconds of the whole session |
| `poll_signals() -> Vec<SignalEvent>` | Cues due since the last poll, each delivered once |
| `timeline() -> &Timeline` | The phases and cues |

Session time is `clock.now()` (or the pause instant) minus the seconds spent paused. Nothing counts ticks. Why: browsers throttle timers in hidden pages (`AGENTS.md`, platform constraints), so only timestamps give the right remaining time after the phone wakes up. `reset()` keeps that model: it sets the paused offset to the current clock reading, so session time is exactly zero, and rewinds the cue cursor.

## 4. App

### 4.1 Screens and navigation

`Screen` (`app/src/state.rs`) is the single navigation state; `App` in `app/src/main.rs` matches on it and renders one screen component. There is no URL router.

| Variant | Component | Purpose |
|---|---|---|
| `Home` | `HomeScreen` (`ui/home.rs`) | Tool tiles, language selector, version line |
| `TimerList` | `TimerListScreen` (`ui/timer_list.rs`) | Saved timers, the Tabata root screen |
| `Editor { index, draft }` | `EditorScreen` (`ui/editor.rs`) | Create or edit a timer |
| `Session { timer }` | `SessionScreen` (`ui/session.rs`) | Run a timer |
| `Done { timer, total_duration }` | `DoneScreen` (`ui/done.rs`) | Completed session, Rejouer and Mes timers |

Why an enum instead of a router (*inferred*, stated in `AGENTS.md`): the app is offline, has a handful of screens, and each screen needs typed data (a `Timer`, an index). A new tool adds variants and a home tile.

### 4.2 Shared state: `AppContext`

`AppContext` (`app/src/state.rs`) is provided as Leptos context to every screen:

- `timers: RwSignal<Vec<Timer>>`, loaded from and saved to `localStorage` by `platform::storage`;
- `screen: RwSignal<Screen>`;
- `locale: RwSignal<Locale>`, saved under `coach-tools.locale`;
- `sound: SoundPlayer` and `wake_lock: WakeLockGuard`, the browser services a session needs.

Navigation goes through its methods: `open_home`, `open_timer_list`, `open_new_editor`, `open_edit_editor`, `save_editor`, `delete_timer`, `open_session`, `finish_session` (releases the wake lock, shows Done) and `exit_to_list` (releases the wake lock, shows the list).

### 4.3 Session screen

`SessionScreen` owns one `Rc<RefCell<Session<BrowserClock>>>` for the life of the screen and a set of reactive copies (`SessionSignals`: state, phase view, elapsed, remaining).

- **Ready.** The session is built and paused at time 0; `started` is false; the screen shows "PRÊT" and the hero "Démarrer" on shell colours.
- **First Start tap.** Unlocks audio (`SoundPlayer::unlock`), acquires the wake lock, resumes the session, sets `started`, starts a 250 ms interval and a `visibilitychange` listener. Why inside the tap: Web Audio needs a user gesture.
- **Tick.** `advance` polls the due cues, plays them, then `publish` copies the engine state to the signals and to the browser theme colour. When the session finishes, the interval stops and `finish_session` shows Done.
- **Pause / Resume.** The hero toggles `pause()` and `resume()`; Resume unlocks audio again.
- **Reset** (tabata-reset spec). Two taps on the Reset button above Stop. The second tap stops the interval and the listener, releases the wake lock, calls `Session::reset()`, sets `started` to false and publishes without polling, so the screen is back to Ready on the first phase at full length. The next Start runs the first-start path again.
- **Stop.** Two taps (`Arrêter`, then `Confirmer l'arrêt` within 3 s) call `exit_to_list`.
- **Cleanup.** `on_cleanup` clears the interval, the listener, both confirmation timeouts and resets the theme colour.

Two-tap controls share `arm_confirmation` (`app/src/ui/mod.rs`): the first tap sets an armed signal and schedules its disarm after `CONFIRM_WINDOW_MILLIS` (3000 ms).

Controls, top to bottom in portrait: hero (Démarrer / Pause / Reprendre), Reset, Stop. In landscape the hero is on top and Reset and Stop share one row; on 320 px tall landscape screens Reset is hidden. `design-system.md` holds the exact rules.

### 4.4 Platform layer

`app/src/platform/` wraps every browser API so screens never touch `web-sys` directly:

| Module | Interface | Notes |
|---|---|---|
| `clock` | `BrowserClock: timer_core::Clock` | `performance.now()`, falls back to `Date.now()` |
| `audio` | `SoundPlayer::{new, unlock, play(Signal)}` | Oscillator tones, no audio files; `play` is silent before `unlock` |
| `wake_lock` | `WakeLockGuard::{acquire, release}` | Screen Wake Lock through `Reflect`; unsupported browsers are ignored; re-acquired on `visibilitychange` |
| `storage` | `load_timers`, `save_timers` | Versioned JSON under `coach-tools.tabata.timers.v1` |
| `theme` | `set_theme_color`, `phase_color_token`, `theme_color_for_session` | `<meta name="theme-color">` follows the phase |

Why a wrapper layer (*inferred*): it keeps the screens testable as pure functions (labels, classes, positions) and isolates the browser quirks listed in `AGENTS.md` (iOS orientation, wake lock release on hide, audio gesture, timer throttling).

### 4.5 Copy and languages

`app/src/locale.rs` holds `Locale { Fr, En }` and the typed `Catalog` with the `FRENCH` and `ENGLISH` tables; a test checks that both define every key. Why a typed table instead of `leptos_i18n`: the library failed `cargo deny` (licences and an advisory), see PR #9. The reset spec adds the keys `reset` and `confirm_reset`.

## 5. Build, quality gates and delivery

- `just dev`, `just build` (Trunk), `just check` (fmt, clippy for host and `wasm32-unknown-unknown` with `-D warnings`, tests), `just audit` (cargo-deny, run by the pre-commit hook).
- Toolchain pinned in `rust-toolchain.toml`; exact versions pinned for `leptos` and the wasm crates in `app/Cargo.toml`.
- Branches: `main` stable, `develop` integration, `feat/<name>` for important features; Conventional Commits; the version changes only through `scripts/deploy.sh prod`.
- Feature specs live in `docs/specs/` (`<date>-<slug>-brief.md`, `<date>-<slug>-spec.md`); decisions in `DECISIONS.md`.
