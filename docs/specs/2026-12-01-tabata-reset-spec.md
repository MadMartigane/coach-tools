# Implementation Plan: Tabata timer reset button

Date: 2026-12-01. Brief: [`2026-12-01-tabata-reset-brief.md`](2026-12-01-tabata-reset-brief.md). Base: `origin/develop` at `5377095`. Architecture reference: [`docs/design.md`](../design.md). Decision log: [`DECISIONS.md`](../../DECISIONS.md).

## Summary

The coach can reset a running or paused TABATA TIMER session to zero from the session screen. A Reset button sits directly above Stop. Two taps reset the session: the screen returns to the ready state it opened in ("PRÊT", hero "Démarrer"), on the first phase at its full length, with elapsed time zero and every cue pending again. The coach never leaves the session screen.

### Task order

- Wave 1, in parallel (four agents): T1 `timer-core` reset, T2 catalogue labels, T3 styles, T4 design-system and README.
- Wave 2: T5 session screen wiring (needs T1 and T2).
- Wave 3: T6 verification (needs T1 to T5; changes no file).

### Session decisions

- Reset sits directly above Stop and returns to the first phase at full countdown on the same screen. Source: Mad's brief.
- Stop and its label pattern ("Arrêter", then "Confirmer l'arrêt" for 3 s) stay unchanged. Source: Mad's brief.
- No other interruption scenario. Source: Mad's brief.
- Branch `feat/tabata-reset` from `develop`, one pull request into `develop`, Conventional Commits, version untouched. Source: `AGENTS.md`, sections Branches, Commits and Versioning.

### Architectural decisions

- **AD1. Reset lives in `timer-core`.** `Session::reset(&mut self)` sets the paused offset to the current clock reading and pauses there, and rewinds the cue cursor. Session time is then exactly zero, and every existing invariant (timestamps, no tick counting) holds. The UI never rebuilds the session or the clock. See DECISIONS.md D-2026-12-01-1.
- **AD2. Reset lands on the ready screen.** The screen returns to the state `SessionScreen` opens in: `started` false, title `ready_title`, hero `start`, shell colours, tick and `visibilitychange` listener removed, wake lock released. The next Start tap runs the unchanged first-start path (audio unlock, wake lock, tick, listener). See D-2026-12-01-2.
- **AD3. Two-tap confirm.** Reset reuses `arm_confirmation` (`app/src/ui/mod.rs:19`) with its own armed signal and its own timeout handle, like Stop. See D-2026-12-01-3.
- **AD4. No cue fires on reset.** Reset publishes the session state without polling cues. A cue due at session second 0 (the whistle of a timer with no preparation) plays on the first tick after the next Start. See D-2026-12-01-4.
- **AD5. Disabled before Start.** On the ready screen the Reset button is rendered disabled (`disabled` and `aria-disabled="true"`), so the layout does not move when the session starts. See D-2026-12-01-5.
- **AD6. Landscape layout.** Portrait: Reset is a full-width secondary button between the hero and Stop. Landscape from 341 px to 500 px high: Reset and Stop share one row under the hero, Reset first, icon above label, so the controls keep today's height. Landscape up to 340 px high (568x320): Reset is hidden, because three controls do not fit without scrolling. See D-2026-12-01-6.
- **AD7. Copy.** French `Réinitialiser` / `Confirmer`, English `Reset` / `Confirm reset`, icon Lucide `rotate-ccw` (`IconRotateCcw`, already in `app/src/ui/icons.rs` for Rejouer). See D-2026-12-01-7.

### Open questions

None - ready to execute. Points for Mad to confirm in review, each already decided and reversible:

1. Two-tap confirm on Reset (AD3), or one tap.
2. French copy `Réinitialiser` / `Confirmer` (AD7).
3. Reset hidden on 320 px tall landscape screens (AD6).
4. The brief says Stop reads "quit" when stopped. The code has no "quit" label: Stop reads `Arrêter`, then `Confirmer l'arrêt` for 3 s (`app/src/locale.rs`, keys `stop` and `confirm_stop`). Nothing changes there.

### Unknowns

- Real-device behaviour on iOS Safari (wake lock release and re-acquire after reset, safe-area insets in landscape) is not verifiable on the build machine. The layout was checked in headless Chrome with a simulated 21 px bottom inset.

### Risks

- Session screen height: in portrait at 360x640 the countdown zone reaches its floor (`min-height: 33.4dvh`, 214 px). Any later control added to the column will need a new layout.
- The landscape grid makes the two secondary buttons share the width; a longer label in a later change could wrap or overflow.

## Context

### Requirements

- **R1.** A Reset button appears on the session screen directly above the Stop button.
- **R2.** Reset is available while the session runs and while it is paused; on the ready screen it is disabled.
- **R3.** The first tap arms Reset: its label changes to the confirm label for 3 s. A second tap within the window resets. Without a second tap the button disarms itself.
- **R4.** After reset: the session time is 0, the countdown shows the first phase at its full length, `Set 1/m` and `Cycle 1/y` show, elapsed reads `00:00`, remaining equals the total, and the screen is the ready screen ("PRÊT" / "READY", hero "Démarrer" / "Start", shell colours).
- **R5.** The screen never leaves the session: no change of `Screen`.
- **R6.** No cue plays on reset. After the next Start every cue of the timeline plays exactly once, at its usual second.
- **R7.** Reset releases the wake lock and stops the tick and the `visibilitychange` listener; the next Start acquires them again.
- **R8.** Stop, Pause/Resume and the progress strip keep their current behaviour.
- **R9.** The control follows `docs/design-system.md`: tokens only, phase-inverted colours, `--size-ghost` height, focus ring, pressed and disabled states, two taps, French and English copy, no scroll on the verification matrix.

### Verified facts (on `origin/develop`)

- `Screen::Session { timer }` is the session screen; `AppContext::open_session` shows it (`app/src/state.rs:22`, `:110`). `exit_to_list` releases the wake lock and shows the list (`:123`).
- `SessionScreen` builds `Session::new(&timer, BrowserClock::new())` and pauses it at once (`app/src/ui/session.rs:44-48`). The first hero tap calls `ctx.sound.unlock()`, `ctx.wake_lock.acquire()`, `session.resume()`, sets `started`, starts `set_interval_with_handle` every `TICK_INTERVAL_MILLIS` (250 ms) and the `visibilitychange` listener (`:96-122`).
- `advance` polls the due cues, plays them, and publishes state, phase, elapsed and remaining to `SessionSignals` and the theme colour (`:253-270`).
- Stop: `arm_confirmation(confirm_stop, pending_stop_reset)`, then `ctx.exit_to_list()` on the second tap (`:136-145`); markup `.btn-phase-secondary` (`:207`).
- `Session` stores `pause_started_at`, `paused_seconds` and `next_signal`; `session_time` is `pause_started_at.unwrap_or(clock.now()) - paused_seconds` (`timer-core/src/session.rs:32-38`, `:135-138`). `pause` and `resume` are at `:65` and `:73`, `poll_signals` at `:112`.
- `Clock::now` returns whole seconds and must never decrease (`timer-core/src/clock.rs:11-14`); `SimulatedClock` drives the tests.
- The timeline puts a whistle at every work start, including second 0 when the preparation is 0 (`timer-core/src/timeline.rs:187-203`).
- `arm_confirmation` and `CONFIRM_WINDOW_MILLIS = 3000` (`app/src/ui/mod.rs:15-26`).
- `Catalog` holds 42 keys in `FRENCH` and `ENGLISH`; `every_locale_defines_every_key` checks the count `CATALOG_KEY_COUNT` (`app/src/locale.rs:290`).
- Styles: `.session-controls` column (`app/styles/main.css:613`), `.btn-phase-secondary` with `--size-ghost` and inverted phase colours (`:628`), `button:disabled` opacity rule (`:388`), landscape media query `max-height: 500px` (`:721`).
- PR #9 (i18n, head `feat/console`, base `main`) is still open, but its single commit `316280b` is already on `develop` through PR #10. This change builds on that catalogue.

### Dependency on PR #9

The new labels are two new `Catalog` keys. Both orderings are safe:

- **#9 merged into `main` first (expected).** Nothing changes for this branch: `develop` already holds the same commit. The next `develop` -> `main` pull request carries the reset feature on top.
- **This pull request merged into `develop` first.** `develop` gains two keys; #9 targets `main` and does not touch them. When `develop` later reaches `main`, Git sees the #9 commit as already present. If #9 were rebased or changed before merging, the only overlap is the `Catalog` struct, the two tables and `CATALOG_KEY_COUNT`: resolve by keeping both sets of keys and setting the count to the sum.

## Tasks

### T1: `Session::reset` in `timer-core`

- Depends on: none
- Files: `timer-core/src/session.rs`
- Reuse: `SimulatedClock` and the existing proptest strategy `valid_timer` (`timer-core/src/session.rs`, test module; `proptest = "1.12"` in `timer-core/Cargo.toml`).
- Specification:
  - Add `pub fn reset(&mut self)` to `impl<C: Clock> Session<C>`, documented. It sets `pause_started_at = Some(now)`, `paused_seconds = now` and `next_signal = 0`, with `now = self.clock.now()` read once.
  - Effect: `session_time()` is 0, the state is `Paused` (or `Finished` for an all-zero timer), `resume` continues from 0.
  - No other public signature changes.
- Acceptance criteria:
  - From running at second 15 of the `walk_timer` fixture: state `Paused`, `current_phase() == Some(preparation_view(10))`, `elapsed() == 0`, `remaining() == 45`; after `clock.advance(100)` the same values and no cue.
  - From paused: the same values.
  - After reset, then resume and 10 s: the phase is work at 20 s and the cues are the beeps at 7, 8, 9 and the whistle at 10.
  - From finished: state `Paused` at the first phase.
  - All-zero timer: stays `Finished`, no phase, no cue.
  - Property: after any run, reset and any idle time, the session matches a fresh paused session, then stays equal to it step by step after resume (state, phase, elapsed, cues).
  - Property: after any run, reset, resume and the total duration, the cues delivered equal `timeline().signals()` exactly once.
- Validation strategy: `cargo test -p timer-core` passes, including the five unit tests `reset_*` / `resume_after_reset_*` and the properties `reset_behaves_like_a_fresh_session` and `every_cue_plays_once_after_a_reset`.

### T2: Catalogue labels

- Depends on: none
- Files: `app/src/locale.rs`
- Reuse: the typed `Catalog`, `FRENCH`, `ENGLISH` and the test `every_locale_defines_every_key` (`app/src/locale.rs`).
- Specification:
  - Add the fields `reset` and `confirm_reset` right after `confirm_stop` in `Catalog`, `FRENCH` and `ENGLISH`.
  - Values: French `"Réinitialiser"` and `"Confirmer"`; English `"Reset"` and `"Confirm reset"`.
  - Set `CATALOG_KEY_COUNT` to 44.
- Acceptance criteria: both tables define both keys with non-empty values; the key sets match.
- Validation strategy: `cargo test -p app locale` passes.

### T3: Styles

- Depends on: none
- Files: `app/styles/main.css`
- Reuse: `.btn-phase-secondary` (`app/styles/main.css:628`), `button:disabled` (`:388`), the landscape query (`:721`).
- Specification:
  - Shared interface with T5: the Reset button carries the classes `btn-phase-secondary btn-phase-reset`.
  - Add the token `--landscape-compact-max-height: 340px` beside `--landscape-max-height` (documentation value; media queries cannot read custom properties, so the queries repeat the number, as the existing 500 px query does).
  - `@media (orientation: landscape) and (max-height: 500px) and (min-height: 341px)`: `.session-controls` becomes a two-column grid (`1fr 1fr`); the hero spans both columns; `.btn-phase-secondary` stacks its icon above its label with `gap: var(--space-1)`, `padding: var(--space-1)`, centred text.
  - `@media (orientation: landscape) and (max-height: 340px)`: `.btn-phase-reset { display: none; }`.
  - Portrait needs no new rule: the existing column stacks hero, Reset, Stop.
- Acceptance criteria: no raw hex; px only in the token line and the media queries; the verification in T6 shows no scroll and no overlap.
- Validation strategy: `just build` succeeds; T6 matrix.

### T4: Design system and README

- Depends on: none
- Files: `docs/design-system.md`, `README.md`
- Reuse: NONE (verified: no reset rule exists in `docs/design-system.md`).
- Specification:
  - Design system: list Réinitialiser among the phase-screen controls; add a "Reset (session screen)" rule (placement above Stop, `--size-ghost`, inverted phase colours, `IconRotateCcw`, two taps `Réinitialiser` -> `Confirmer` within 3 s, disabled on the ready screen, lands on the ready screen); list Reset under `--size-ghost`; describe the landscape row and the compact landscape rule with `--landscape-compact-max-height`.
  - README: one bullet under TABATA TIMER describing Reset.
- Acceptance criteria: the documents match the behaviour of T3 and T5.
- Validation strategy: review in the pull request.

### T5: Session screen wiring

- Depends on: T1, T2
- Files: `app/src/ui/session.rs`
- Reuse: `Session::reset` (T1), `Catalog::reset` / `confirm_reset` (T2), `arm_confirmation` (`app/src/ui/mod.rs:19`), `IconRotateCcw` (`app/src/ui/icons.rs`).
- Specification:
  - New state: `confirm_reset: RwSignal<bool>` and `pending_reset_disarm: StoredValue<Option<TimeoutHandle>>`.
  - Split `advance` into polling plus a new `fn publish(session: &Session<BrowserClock>, signals: SessionSignals) -> SessionState` that publishes without polling cues; `advance` calls `publish` after playing the cues.
  - Helpers `clear_handle` (interval), `remove_listener` (window listener) and `clear_timeout` (timeout), used by `on_cleanup`, the finished tick and reset.
  - Reset handler: ignore the tap when `started` is false. First tap: `arm_confirmation(confirm_reset, pending_reset_disarm)`. Second tap: disarm (`confirm_reset` false, timeout cleared), clear the interval, remove the visibility listener, `ctx.wake_lock.release()`, `session.borrow_mut().reset()`, `started.set(false)`, `publish(...)`, `set_theme_color(THEME_BG)`.
  - Markup: between the hero and Stop, `<button type="button" class="btn-phase-secondary btn-phase-reset">` with `disabled` and `aria-disabled` bound to `!started`, content `<IconRotateCcw />` plus the label from `fn reset_text(locale: Locale, armed: bool) -> &'static str`.
  - `on_cleanup` also clears `pending_reset_disarm`.
  - Stop, the hero and the progress strip stay unchanged.
- Acceptance criteria: R1 to R8; the unit test `reset_button_asks_for_a_second_tap` pins the four labels.
- Validation strategy: `cargo test -p app` passes; `cargo clippy --workspace --target wasm32-unknown-unknown -- -D warnings` is clean; T6.

### T6: Verification

- Depends on: T1, T2, T3, T4, T5
- Files: none
- Reuse: `just check`, `just build`, `just audit` (`justfile`).
- Specification: run the checks below and report each result. A failing check returns to the review/fix loop.
- Acceptance criteria: every `[auto]` check passes; `[manual]` checks are listed in the pull request.
- Validation strategy: as listed in Verification.

## Verification

- [auto] `just check`: format, host and wasm lints, all tests.
- [auto] `just build`: release bundle in `app/dist/`.
- [auto] `just audit`: cargo-deny (needs network).
- [auto] Headless Chrome on the built bundle, French and English, viewports 360x640, 360x800, 390x844, 430x932, 568x320, 667x375, 844x390, 932x430, plus the landscape ones with a 21 px bottom inset: open a timer, Start, Pause, arm Stop, wait 3 s, arm and confirm Reset, Start again. Expect no scroll, controls above the progress strip, no horizontal overflow in any button, after reset `PRÊT`/`READY`, `00:10`, elapsed `00:00`, still on the session screen, and the countdown running again after Start.
- [manual] On an iPhone: reset while running and while paused; the screen stays on after the next Start; sounds play after the next Start, including the first whistle of a timer with no preparation.
- [manual] Design-system pre-merge checklist, items 1 to 13.
