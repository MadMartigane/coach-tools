# Brief: Tabata timer reset button

Date: 2026-12-01. Source: Mad, spoken brief relayed on a voice call. Mode: full workflow (the change touches several files: `timer-core`, the session screen, the catalogue, the styles and the design system), with the spec, design and decisions documents committed in the same pull request.

## Goal

During a TABATA TIMER session the coach gets interrupted (a kid asks a question, a kid gets hurt), pauses, and sometimes wants to start the timer again from the beginning because the session started badly. Today the only way is to leave the session and open the timer again. Add a Reset button that returns the current timer to zero without leaving the session screen.

## Scope / affected areas

- In scope:
  - A Reset control on the session screen, placed above the existing Stop control.
  - Reset returns the current timer to zero: first phase, full countdown, elapsed time zero, all cues pending again, on the same session screen.
  - The French and English copy of the new control.
  - Tests for the new timer logic and the new copy.
  - The design-system rules for the new control.
- Out of scope:
  - Any change to the Stop control and its two-tap label pattern ("Arrêter", then "Confirmer l'arrêt"). Mad does not like the pattern, but it stays as is.
  - Any other interruption scenario (skip phase, go back one phase, add time, auto-pause).
  - Going back to the timer list or any other screen on reset.
  - The version in `Cargo.toml`, which only `scripts/deploy.sh prod` changes.

## Approach

The exploration of `origin/develop` (commit `5377095`) found:

- The session engine is `timer_core::Session` (`timer-core/src/session.rs`). It computes session time from a `Clock` timestamp minus the paused seconds (`session_time`, line 135), never from tick counts, as `AGENTS.md` requires. It has `pause` and `resume` but no way back to zero.
- The session screen is `SessionScreen` in `app/src/ui/session.rs`. It opens stopped on the ready screen ("PRÊT", hero "Démarrer"), and the first Start tap unlocks the audio, acquires the wake lock and starts the 250 ms tick and the `visibilitychange` listener (lines 96-122).
- The Stop control is a two-tap control built on `arm_confirmation` (`app/src/ui/mod.rs:19`), with a 3 s window.
- Every visible string lives in the typed `Catalog` of `app/src/locale.rs`, in French and English, added by the i18n work (PR #9, whose commit `316280b` is already on `develop` through PR #10).

The intent: add `Session::reset` to `timer-core`, and a Reset button on the session screen that brings the screen back to the exact state it opens in.

## Validation

- `timer-core` unit and property tests with `SimulatedClock` prove that reset returns to time zero, freezes there until resume, and replays every cue once.
- App unit tests pin the new labels in both languages.
- `just check` passes; `just build` produces the bundle.
- The session screen is checked on the design-system verification matrix in French and English, with no scroll and no clipped label.

## Decisions

- **Placement.** The Reset button sits directly above the Stop button. Source: Mad's brief.
- **What reset does.** Back to zero inside the current timer: first phase, full countdown, without leaving the session screen. Source: Mad's brief.
- **Stop unchanged.** The Stop control and its label behaviour stay as they are. Source: Mad's brief.
- **Two taps.** Reset discards the progress of the session, so it follows the design-system rule "Two-tap confirm for anything destructive or session-ending" (`docs/design-system.md`, section 7 and checklist item 10). Source: design system.

## Hypotheses

- **Reset lands on the ready screen.** After reset the screen shows "PRÊT" and the hero "Démarrer", exactly as when the session opened. A paused screen at 00:10 would read "PAUSE" for a session that has not started, which is false. Reversible: a later change can land on a paused state instead.
- **Reset releases the wake lock and stops the tick.** The ready screen does not hold them when the session opens, and the next Start tap acquires them again through the existing first-start path. Reversible.
- **Reset is disabled on the ready screen.** There is nothing to reset before the first Start; the button stays in place, so the layout does not jump when the session starts.

## Open questions

None blocking. The spec lists the points Mad may want to confirm in review (two-tap confirm, French copy, landscape layout).
