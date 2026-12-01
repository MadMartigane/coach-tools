# Decisions

The project memory: every structuring decision or refusal, with its date, its reason and its source. Newest first. Entries marked *inferred from the repository* record choices that were already in the code before this file existed; their date is the day they were written down, and their source is the code or document that shows them.

Format: `D-<date>-<n>`, title, then Decision, Why, Alternatives rejected, Source.

---

## 2026-12-01: Tabata timer reset button

Spec: [`docs/specs/2026-12-01-tabata-reset-spec.md`](docs/specs/2026-12-01-tabata-reset-spec.md).

### D-2026-12-01-1. Reset is a `timer-core` operation

- **Decision.** Add `Session::reset(&mut self)`: it sets `paused_seconds` and `pause_started_at` to the current clock reading and `next_signal` to 0.
- **Why.** Session time stays computed from timestamps (`AGENTS.md`: never count ticks), so the reset is exact and testable with `SimulatedClock`. The UI keeps one session and one clock for the whole screen.
- **Alternatives rejected.** Rebuilding the `Session` and a new `BrowserClock` in the UI: it duplicates the setup, needs a mutable owner for the session, and leaves the rule untested on the host. Re-opening the screen through `AppContext::open_session`: Leptos would rebuild the whole screen, and the brief asks to stay inside the current timer.
- **Source.** Brief; `timer-core/src/session.rs` (`session_time`); `AGENTS.md`, Verification.

### D-2026-12-01-2. Reset lands on the ready screen and releases the wake lock

- **Decision.** After reset the screen is in the state it opens in: `started` false, "PRÊT", hero "Démarrer", shell colours, no tick, no `visibilitychange` listener, wake lock released. The next Start runs the existing first-start path.
- **Why.** The ready screen is the truthful state of a session at second 0 that has not started. One start path means no duplicate interval, listener or wake lock sentinel. The audio unlock and wake lock acquisition already happen in that tap.
- **Alternatives rejected.** Staying paused at second 0 ("PAUSE", hero "Reprendre"): it labels a session as paused before it started. Keeping the wake lock held through reset: `WakeLockGuard::acquire` does not release an earlier sentinel, so the next Start would leak one.
- **Source.** Brief; `app/src/ui/session.rs` (first-start branch of the hero tap); `app/src/platform/wake_lock.rs`.

### D-2026-12-01-3. Reset needs two taps

- **Decision.** Reset uses `arm_confirmation`: first tap arms (label `Confirmer` / `Confirm reset`), a second tap within 3 s resets.
- **Why.** Reset throws away the progress of the session. The design system requires two taps for anything destructive or session-ending.
- **Alternatives rejected.** One tap: faster, but a mistaken tap during a session cannot be undone.
- **Source.** `docs/design-system.md`, section 7 and checklist item 10; `app/src/ui/mod.rs`. To be confirmed by Mad in review.

### D-2026-12-01-4. No cue plays on reset

- **Decision.** Reset publishes the session state without polling cues; cues due at second 0 play on the first tick after the next Start.
- **Why.** The audio is unlocked by then, so a reset would otherwise sound the whistle of a timer with no preparation while the screen says "PRÊT".
- **Alternatives rejected.** Polling on reset like the screen does on mount: it plays or swallows the second-0 cues at the wrong moment.
- **Source.** `timer-core/src/timeline.rs` (`push_work_cycle_cues` puts a whistle at second 0 when the preparation is 0).

### D-2026-12-01-5. Reset is disabled before Start

- **Decision.** On the ready screen the Reset button is rendered with `disabled` and `aria-disabled="true"`.
- **Why.** There is nothing to reset at second 0, and keeping the button in place stops the controls from moving when the session starts.
- **Alternatives rejected.** Hiding it until Start: the Stop button would jump down at the first tap.
- **Source.** `docs/design-system.md`, Buttons (disabled state).

### D-2026-12-01-6. Placement and landscape layout

- **Decision.** Portrait: hero, then Reset, then Stop, all full width, Reset at `--size-ghost`. Landscape 341 to 500 px high: Reset and Stop share one row under the hero, Reset first, icon above label. Landscape up to 340 px high (`--landscape-compact-max-height`): Reset is hidden.
- **Why.** The brief puts Reset directly above Stop. Measured in headless Chrome: in landscape the three stacked controls (72 + 56 + 56 px plus gaps) do not fit between the header and the progress strip (139 px at 568x320, about 188 px at 844x390 with the iPhone bottom inset), and the session screen must never scroll. The shared row keeps today's height. At 320 px tall no layout fits a third control with the French labels at `--text-md`.
- **Alternatives rejected.** Stacking in landscape: overflows. Icon-only Reset: forbidden by the design system. Smaller text or buttons: below the tokens.
- **Source.** Brief; `docs/design-system.md`, sections 4, 6 and 8; measurements in the pull request.

### D-2026-12-01-7. Copy and icon

- **Decision.** French `Réinitialiser` / `Confirmer`, English `Reset` / `Confirm reset`, icon Lucide `rotate-ccw` (`IconRotateCcw`).
- **Why.** `Réinitialiser` is the plain French word for reset. A French confirm label in the pattern of `Confirmer l'arrêt` is too long for the landscape half-width buttons (115 to 168 px): `Confirmer la remise à zéro` measures 263 px at `--text-md` in headless Chrome, and `Confirmer la réinitialisation` is longer, so either would wrap onto three lines and push the controls over the progress strip. The icon already exists in the app (Rejouer), so no new asset or licence.
- **Alternatives rejected.** `Remettre à zéro` / `Confirmer la remise à zéro`: too long. `Recommencer`: suggests the timer starts again by itself.
- **Source.** `app/src/locale.rs`; `app/src/ui/icons.rs`. To be confirmed by Mad in review.

### D-2026-12-01-8. Spec workflow artefacts

- **Decision.** Each feature gets `docs/specs/<date>-<slug>-brief.md` and `docs/specs/<date>-<slug>-spec.md`, committed in the feature pull request, plus entries here. The architecture lives in `docs/design.md`.
- **Why.** Mad's workflow keeps the brief, the spec and the decisions versioned and reviewed with the code.
- **Source.** Mad's BB8 workflow document; `AGENTS.md` (documentation in English).

---

## 2026-12-01: Foundational choices (inferred from the repository)

### D-2026-12-01-F1. Rust compiled to WebAssembly, Leptos 0.8 CSR, Trunk

- **Decision.** The app is Rust compiled to `wasm32-unknown-unknown`, with Leptos 0.8 in client-side rendering, built by Trunk 0.22.1.
- **Why.** The project also explores WebAssembly with Rust; CSR fits a static offline PWA with no server.
- **Source.** `AGENTS.md`, Project; `README.md`, Technology; `app/Cargo.toml` (`leptos = "=0.8.22"`, feature `csr`).

### D-2026-12-01-F2. Pure timer engine in its own crate

- **Decision.** All session rules live in `timer-core`, with no web dependency, behind a `Clock` trait.
- **Why.** The rules are tested on the host with a simulated clock, as `AGENTS.md` requires for timer logic.
- **Source.** `timer-core/src/lib.rs`; `timer-core/Cargo.toml`; `AGENTS.md`, Verification.

### D-2026-12-01-F3. Time from timestamps, never from ticks

- **Decision.** Remaining time is computed from clock timestamps minus paused time; the 250 ms interval only samples it.
- **Why.** Hidden pages throttle timers.
- **Source.** `AGENTS.md`, Platform constraints; `timer-core/src/session.rs`; `app/src/platform/clock.rs`.

### D-2026-12-01-F4. Navigation by a `Screen` enum, no router

- **Decision.** One `Screen` enum in `AppContext`; a new tool adds variants and a home tile.
- **Why.** A handful of typed screens, offline, no URLs to share.
- **Source.** `AGENTS.md`, Project; `app/src/state.rs`; `app/src/main.rs`.

### D-2026-12-01-F5. Browser services behind a platform layer

- **Decision.** Audio, wake lock, storage, clock and theme colour are wrapped in `app/src/platform/`.
- **Why.** Screens stay simple and testable, and each browser quirk (audio gesture, wake lock release on hide, iOS orientation) is handled in one place.
- **Source.** `app/src/platform/mod.rs`; `AGENTS.md`, Platform constraints.

### D-2026-12-01-F6. Synthesized sounds, no audio files

- **Decision.** Every cue is built from Web Audio oscillators.
- **Why.** Offline bundle with no assets to cache or license.
- **Source.** `docs/design-system.md`, section 9; `app/src/platform/audio.rs`.

### D-2026-12-01-F7. Typed catalogue instead of `leptos_i18n`

- **Decision.** French and English copy live in a typed `Catalog` in `app/src/locale.rs`.
- **Why.** `leptos_i18n` 0.6.3 failed `cargo deny` on licences and on RUSTSEC-2024-0449.
- **Source.** PR #9 description; `app/src/locale.rs`.

### D-2026-12-01-F8. Design tokens as the only source of visual values

- **Decision.** Colours, sizes, radii and durations come from the tokens in `docs/design-system.md`, defined once in `:root`.
- **Why.** Contrast and touch-target rules stay checkable in under a minute per item.
- **Source.** `docs/design-system.md`; `AGENTS.md`, UI conventions.

### D-2026-12-01-F9. Branches, commits and versioning

- **Decision.** `main` stable, `develop` integration, `feat/<name>` from `develop`; Conventional Commits; the SemVer version changes only through `scripts/deploy.sh prod`.
- **Why.** Releases are reproducible and tagged by the deploy script.
- **Source.** `AGENTS.md`, Branches, Commits and Versioning; `docs/deploy.md`.

### D-2026-12-01-F10. Dependency audit before every commit

- **Decision.** The pre-commit hook runs `just audit` (cargo-deny: advisories, licences, bans, sources).
- **Why.** Supply-chain and licence checks on every change.
- **Source.** `.githooks/pre-commit`; `deny.toml`; `README.md`, Development setup.
