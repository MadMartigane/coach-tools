//! The session screen: the timer stopped on the ready screen until the hero
//! Start starts it, then the countdown of the current phase, the hero
//! Pause/Resume, the two-tap Reset and Stop controls, and the progress strip.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use leptos::prelude::*;
use timer_core::{
    Phase, PhaseKind, PhaseView, Session, SessionState, Timer, format_duration, format_mm_ss,
};
use web_sys::VisibilityState;

use crate::locale::{Locale, phase_label};
use crate::platform::audio::SoundPlayer;
use crate::platform::clock::BrowserClock;
use crate::platform::theme::{
    THEME_BG, phase_color_token, set_theme_color, theme_color_for_session,
};
use crate::state::AppContext;
use crate::ui::arm_confirmation;
use crate::ui::icons::{IconPause, IconPlay, IconRotateCcw, IconSquare, LogoMark};

/// How often the session is sampled, so cues and the countdown stay current.
const TICK_INTERVAL_MILLIS: u64 = 250;

/// The cycle number shown during the preparation, which precedes cycle 1.
const FIRST_CYCLE: u32 = 1;

/// Reactive copy of the session state, refreshed on every tick.
#[derive(Clone, Copy)]
struct SessionSignals {
    state: RwSignal<SessionState>,
    phase_view: RwSignal<Option<PhaseView>>,
    elapsed: RwSignal<u64>,
    remaining_total: RwSignal<u64>,
}

/// Shows `timer` stopped on the ready screen; the hero Start button runs it.
#[component]
pub fn SessionScreen(timer: Timer) -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let session = Rc::new(RefCell::new(
        Session::new(&timer, BrowserClock::new()).expect("saved timers are validated on load"),
    ));
    // The session stays frozen at zero until the user taps Start.
    session.borrow_mut().pause();
    let phases: Vec<Phase> = session.borrow().timeline().phases().to_vec();
    let total_duration = timer.total_duration();
    let cycles_per_set = timer.cycles_per_set;
    let sets = timer.sets;
    let title = timer.name.clone();

    let signals = SessionSignals {
        state: RwSignal::new(SessionState::Paused),
        phase_view: RwSignal::new(None),
        elapsed: RwSignal::new(0),
        remaining_total: RwSignal::new(total_duration),
    };
    let interval = StoredValue::new(None::<IntervalHandle>);
    let visibility_listener = StoredValue::new(None::<WindowListenerHandle>);
    let pending_stop_reset = StoredValue::new(None::<TimeoutHandle>);
    let confirm_stop = RwSignal::new(false);
    let pending_reset_disarm = StoredValue::new(None::<TimeoutHandle>);
    let confirm_reset = RwSignal::new(false);
    let started = RwSignal::new(false);

    let tick = {
        let session = Rc::clone(&session);
        let ctx = ctx.clone();
        let timer = timer.clone();
        Rc::new(move || {
            if advance(&session, &ctx.sound, signals) == SessionState::Finished {
                clear_handle(interval);
                ctx.finish_session(timer.clone(), total_duration);
            }
        })
    };

    if advance(&session, &ctx.sound, signals) == SessionState::Finished {
        ctx.finish_session(timer.clone(), 0);
    } else {
        // The ready screen keeps the shell theme; the Start tap starts the
        // clocks and the session takes the phase colours from there.
        set_theme_color(THEME_BG);
    }

    let hero_click = {
        let session = Rc::clone(&session);
        let ctx = ctx.clone();
        let tick = Rc::clone(&tick);
        move |_| {
            if !started.get_untracked() {
                // Web Audio needs a user gesture: unlock inside this tap, keep
                // the screen awake for the run and start the clocks.
                ctx.sound.unlock();
                ctx.wake_lock.acquire();
                session.borrow_mut().resume();
                started.set(true);

                let tick_on_interval = Rc::clone(&tick);
                let handle = set_interval_with_handle(
                    move || tick_on_interval(),
                    Duration::from_millis(TICK_INTERVAL_MILLIS),
                )
                .ok();
                interval.set_value(handle);

                let tick_on_visible = Rc::clone(&tick);
                let wake_lock_ctx = ctx.clone();
                let listener = window_event_listener_untyped("visibilitychange", move |_| {
                    let visible = document().visibility_state() == VisibilityState::Visible;
                    if visible && signals.state.get_untracked() != SessionState::Finished {
                        wake_lock_ctx.wake_lock.acquire();
                        tick_on_visible();
                    }
                });
                visibility_listener.set_value(Some(listener));
                tick();
            } else {
                let is_paused = session.borrow().state() == SessionState::Paused;
                if is_paused {
                    ctx.sound.unlock();
                    session.borrow_mut().resume();
                } else {
                    session.borrow_mut().pause();
                }
                tick();
            }
        }
    };

    let stop = {
        let ctx = ctx.clone();
        move |_| {
            if confirm_stop.get_untracked() {
                ctx.exit_to_list();
            } else {
                arm_confirmation(confirm_stop, pending_stop_reset);
            }
        }
    };

    let reset = {
        let session = Rc::clone(&session);
        let ctx = ctx.clone();
        move |_| {
            if !started.get_untracked() {
                return;
            }
            if confirm_reset.get_untracked() {
                // Back to the ready screen the session opened on: clocks
                // stopped, wake lock released, first phase at full length.
                // The next Start tap runs the first-start path again.
                confirm_reset.set(false);
                clear_timeout(pending_reset_disarm);
                clear_handle(interval);
                remove_listener(visibility_listener);
                ctx.wake_lock.release();
                session.borrow_mut().reset();
                started.set(false);
                publish(&session.borrow(), signals);
                set_theme_color(THEME_BG);
            } else {
                arm_confirmation(confirm_reset, pending_reset_disarm);
            }
        }
    };

    on_cleanup(move || {
        clear_handle(interval);
        remove_listener(visibility_listener);
        clear_timeout(pending_stop_reset);
        clear_timeout(pending_reset_disarm);
        set_theme_color(THEME_BG);
    });

    let locale = ctx.locale;
    let phase_title_text = move || {
        phase_title(
            locale.get(),
            started.get(),
            signals.state.get(),
            signals.phase_view.get(),
        )
    };
    let phase_remaining = move || signals.phase_view.get().map_or(0, |view| view.remaining);
    let set_number = move || signals.phase_view.get().map_or(sets, |view| view.set);
    let cycle_number = move || current_cycle(signals.phase_view.get(), cycles_per_set);
    let marker_phases = phases.clone();

    view! {
        <main
            class=move || {
                screen_class(started.get(), signals.state.get(), signals.phase_view.get())
            }
        >
            <header class="session-header">
                <LogoMark />
                <span class="session-title">{title}</span>
                <span class="session-chip">{move || format!("Set {}/{}", set_number(), sets)}</span>
            </header>
            <div class="session-body">
                <div class="countdown-zone">
                    <p class="phase-title">{phase_title_text}</p>
                    <p class="countdown-digits">{move || format_mm_ss(phase_remaining())}</p>
                </div>
                <div class="session-controls">
                    <button type="button" class="btn-phase-hero" on:click=hero_click>
                        {move || {
                            let text = hero_text(locale.get(), started.get(), signals.state.get());
                            if started.get() && signals.state.get() != SessionState::Paused {
                                view! { <IconPause /><span>{text}</span> }.into_any()
                            } else {
                                view! { <IconPlay /><span>{text}</span> }.into_any()
                            }
                        }}
                    </button>
                    <button
                        type="button"
                        class="btn-phase-secondary btn-phase-reset"
                        on:click=reset
                        disabled=move || !started.get()
                        aria-disabled=move || (!started.get()).to_string()
                    >
                        {move || {
                            let text = reset_text(locale.get(), confirm_reset.get());
                            view! { <IconRotateCcw /><span>{text}</span> }
                        }}
                    </button>
                    <button type="button" class="btn-phase-secondary" on:click=stop>
                        {move || {
                            let catalog = locale.get().catalog();
                            if confirm_stop.get() {
                                view! { <IconSquare /><span>{catalog.confirm_stop}</span> }.into_any()
                            } else {
                                view! { <IconSquare /><span>{catalog.stop}</span> }.into_any()
                            }
                        }}
                    </button>
                </div>
            </div>
            <footer class="progress-strip">
                <div class="progress-row-top">
                    <span>{phase_title_text}</span>
                    <span>{move || format!("Cycle {}/{}", cycle_number(), cycles_per_set)}</span>
                    <span>{move || format!("Set {}/{}", set_number(), sets)}</span>
                </div>
                <div class="progress-track">
                    {phases
                        .into_iter()
                        .map(|phase| progress_segment(phase, signals.elapsed))
                        .collect_view()}
                    <div class="progress-marker" style=move || progress_marker_style(&marker_phases, signals.elapsed.get())></div>
                </div>
                <div class="progress-row-bottom">
                    <div>
                        <p class="progress-metric-value">{move || format_duration(signals.elapsed.get())}</p>
                        <p class="progress-metric-label">{move || locale.get().catalog().elapsed}</p>
                    </div>
                    <div>
                        <p class="progress-metric-value">{format_duration(total_duration)}</p>
                        <p class="progress-metric-label">{move || locale.get().catalog().total}</p>
                    </div>
                    <div>
                        <p class="progress-metric-value">{move || format_duration(signals.remaining_total.get())}</p>
                        <p class="progress-metric-label">{move || locale.get().catalog().remaining}</p>
                    </div>
                </div>
            </footer>
        </main>
    }
}

/// Delivers the cues that became due, then publishes the session state to
/// `signals` and to the browser theme color. Returns the state reached.
fn advance(
    session: &RefCell<Session<BrowserClock>>,
    sound: &SoundPlayer,
    signals: SessionSignals,
) -> SessionState {
    let mut session = session.borrow_mut();
    for event in session.poll_signals() {
        sound.play(event.signal);
    }
    publish(&session, signals)
}

/// Publishes the session state to `signals` and to the browser theme color
/// without delivering any cue. Returns the state published.
fn publish(session: &Session<BrowserClock>, signals: SessionSignals) -> SessionState {
    let state = session.state();
    let phase = session.current_phase();
    signals.state.set(state);
    signals.phase_view.set(phase);
    signals.elapsed.set(session.elapsed());
    signals.remaining_total.set(session.remaining());
    set_theme_color(theme_color_for_session(state, phase.map(|view| view.kind)));
    state
}

/// The root class of the session screen, which sets the phase colours. The
/// ready screen, before the first tap, uses the neutral shell colours.
fn screen_class(started: bool, state: SessionState, phase: Option<PhaseView>) -> &'static str {
    if !started {
        return "session-screen phase-ready";
    }
    match (state, phase.map(|view| view.kind)) {
        (SessionState::Paused, _) => "session-screen phase-paused",
        (SessionState::Finished, _) => "session-screen phase-done",
        (SessionState::Running, Some(PhaseKind::Preparation)) => "session-screen phase-prep",
        (SessionState::Running, Some(PhaseKind::Work)) => "session-screen phase-work",
        (SessionState::Running, Some(PhaseKind::Rest)) => "session-screen phase-rest",
        (SessionState::Running, Some(PhaseKind::RestBetweenSets)) => {
            "session-screen phase-rest-sets"
        }
        (SessionState::Running, Some(PhaseKind::CoolDown)) => "session-screen phase-cooldown",
        (SessionState::Running, None) => "session-screen",
    }
}

/// The title above the countdown: `ready_title` before the start, the phase
/// name while running, `paused_title` while paused.
fn phase_title(
    locale: Locale,
    started: bool,
    state: SessionState,
    phase: Option<PhaseView>,
) -> &'static str {
    if !started {
        return locale.catalog().ready_title;
    }
    match state {
        SessionState::Paused => locale.catalog().paused_title,
        _ => phase.map_or("", |view| phase_label(locale, view.kind)),
    }
}

/// The text of the hero button: `start` before the start, then `pause`
/// while running and `resume` while paused.
fn hero_text(locale: Locale, started: bool, state: SessionState) -> &'static str {
    let catalog = locale.catalog();
    if !started {
        catalog.start
    } else if state == SessionState::Paused {
        catalog.resume
    } else {
        catalog.pause
    }
}

/// The text of the Reset button: `reset`, then `confirm_reset` while the
/// first tap is armed.
fn reset_text(locale: Locale, armed: bool) -> &'static str {
    let catalog = locale.catalog();
    if armed {
        catalog.confirm_reset
    } else {
        catalog.reset
    }
}

/// Stops the repeating tick, if any.
fn clear_handle(interval: StoredValue<Option<IntervalHandle>>) {
    interval.update_value(|handle| {
        if let Some(handle) = handle.take() {
            handle.clear();
        }
    });
}

/// Removes the window listener, if any.
fn remove_listener(listener: StoredValue<Option<WindowListenerHandle>>) {
    listener.update_value(|listener| {
        if let Some(listener) = listener.take() {
            listener.remove();
        }
    });
}

/// Cancels the pending timeout, if any.
fn clear_timeout(pending: StoredValue<Option<TimeoutHandle>>) {
    pending.update_value(|pending| {
        if let Some(handle) = pending.take() {
            handle.clear();
        }
    });
}

/// The cycle shown in the progress row. Phases outside the work and rest
/// cycles show the first cycle during the preparation and the last cycle of
/// the set otherwise.
fn current_cycle(phase: Option<PhaseView>, cycles_per_set: u32) -> u32 {
    match phase {
        Some(PhaseView {
            cycle: Some(cycle), ..
        }) => cycle,
        Some(PhaseView {
            kind: PhaseKind::Preparation,
            ..
        }) => FIRST_CYCLE,
        _ => cycles_per_set,
    }
}

/// One flexible track segment, sized by the phase duration and dimmed once
/// the session has run past the end of the phase.
fn progress_segment(phase: Phase, elapsed: RwSignal<u64>) -> impl IntoView {
    let phase_end = phase.start + phase.duration;
    let class = move || {
        if elapsed.get() >= phase_end {
            "progress-segment progress-segment-past"
        } else {
            "progress-segment"
        }
    };
    let style = format!(
        "flex-grow: {}; background: var({});",
        phase.duration,
        phase_color_token(phase.kind)
    );
    view! { <div class=class style=style></div> }
}

/// The inline `left` of the progress marker. Segments share the track width
/// minus one gutter per boundary in proportion to their durations, so the
/// elapsed share of that width plus one gutter per boundary already crossed
/// gives the position; half the marker width centres the marker on it.
fn progress_marker_style(phases: &[Phase], elapsed: u64) -> String {
    let gutters = phases.len().saturating_sub(1);
    let total: u64 = phases.iter().map(|phase| phase.duration).sum();
    let ratio = if total == 0 {
        0.0
    } else {
        elapsed as f64 / total as f64
    };
    let index = phases
        .iter()
        .position(|phase| phase.start + phase.duration > elapsed)
        .unwrap_or(phases.len().saturating_sub(1));
    format!(
        "left: calc((100% - {gutters} * var(--border-thin)) * {ratio:.4} + {index} * var(--border-thin) - var(--size-progress-marker) / 2)"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::{ENGLISH_CODE, FRENCH_CODE, locale_from_code};

    /// A 20 s work phase followed by a 10 s rest phase, 30 s in total.
    fn work_then_rest_phases() -> [Phase; 2] {
        [
            Phase {
                kind: PhaseKind::Work,
                start: 0,
                duration: 20,
                set: 1,
                cycle: Some(1),
            },
            Phase {
                kind: PhaseKind::Rest,
                start: 20,
                duration: 10,
                set: 1,
                cycle: Some(1),
            },
        ]
    }

    #[test]
    fn progress_marker_sits_inside_the_current_segment() {
        assert_eq!(
            progress_marker_style(&work_then_rest_phases(), 25),
            "left: calc((100% - 1 * var(--border-thin)) * 0.8333 + 1 * var(--border-thin) - var(--size-progress-marker) / 2)"
        );
    }

    #[test]
    fn progress_marker_moves_past_the_gutter_at_a_boundary() {
        assert_eq!(
            progress_marker_style(&work_then_rest_phases(), 20),
            "left: calc((100% - 1 * var(--border-thin)) * 0.6667 + 1 * var(--border-thin) - var(--size-progress-marker) / 2)"
        );
    }

    #[test]
    fn progress_marker_clamps_to_the_track_end_at_total() {
        assert_eq!(
            progress_marker_style(&work_then_rest_phases(), 30),
            "left: calc((100% - 1 * var(--border-thin)) * 1.0000 + 1 * var(--border-thin) - var(--size-progress-marker) / 2)"
        );
    }

    #[test]
    fn progress_marker_starts_at_the_track_start() {
        assert_eq!(
            progress_marker_style(&work_then_rest_phases(), 0),
            "left: calc((100% - 1 * var(--border-thin)) * 0.0000 + 0 * var(--border-thin) - var(--size-progress-marker) / 2)"
        );
    }

    #[test]
    fn progress_marker_without_phases_has_no_nan() {
        assert_eq!(
            progress_marker_style(&[], 0),
            "left: calc((100% - 0 * var(--border-thin)) * 0.0000 + 0 * var(--border-thin) - var(--size-progress-marker) / 2)"
        );
    }

    #[test]
    fn ready_screen_shows_start_and_the_neutral_shell() {
        let french = locale_from_code(FRENCH_CODE).expect("French code is a known locale code");
        let english = locale_from_code(ENGLISH_CODE).expect("English code is a known locale code");
        assert_eq!(hero_text(french, false, SessionState::Paused), "Démarrer");
        assert_eq!(
            phase_title(french, false, SessionState::Paused, None),
            "PRÊT"
        );
        assert_eq!(hero_text(english, false, SessionState::Paused), "Start");
        assert_eq!(
            phase_title(english, false, SessionState::Paused, None),
            "READY"
        );
        assert_eq!(
            screen_class(false, SessionState::Paused, None),
            "session-screen phase-ready"
        );
    }

    #[test]
    fn started_screen_switches_between_pause_and_resume() {
        let french = locale_from_code(FRENCH_CODE).expect("French code is a known locale code");
        let english = locale_from_code(ENGLISH_CODE).expect("English code is a known locale code");
        assert_eq!(hero_text(french, true, SessionState::Running), "Pause");
        assert_eq!(hero_text(french, true, SessionState::Paused), "Reprendre");
        assert_eq!(
            phase_title(french, true, SessionState::Paused, None),
            "PAUSE"
        );
        assert_eq!(hero_text(english, true, SessionState::Running), "Pause");
        assert_eq!(hero_text(english, true, SessionState::Paused), "Resume");
        assert_eq!(
            phase_title(english, true, SessionState::Paused, None),
            "PAUSED"
        );
        assert_eq!(
            screen_class(true, SessionState::Paused, None),
            "session-screen phase-paused"
        );
    }

    #[test]
    fn reset_button_asks_for_a_second_tap() {
        let french = locale_from_code(FRENCH_CODE).expect("French code is a known locale code");
        let english = locale_from_code(ENGLISH_CODE).expect("English code is a known locale code");
        assert_eq!(reset_text(french, false), "Réinitialiser");
        assert_eq!(reset_text(french, true), "Confirmer");
        assert_eq!(reset_text(english, false), "Reset");
        assert_eq!(reset_text(english, true), "Confirm reset");
    }

    #[test]
    fn running_screen_shows_the_phase_label() {
        let french = locale_from_code(FRENCH_CODE).expect("French code is a known locale code");
        let english = locale_from_code(ENGLISH_CODE).expect("English code is a known locale code");
        let rest_between_sets = Some(PhaseView {
            kind: PhaseKind::RestBetweenSets,
            remaining: 5,
            set: 1,
            cycle: None,
        });
        assert_eq!(
            phase_title(french, true, SessionState::Running, rest_between_sets),
            "Repos entre sets"
        );
        assert_eq!(
            phase_title(english, true, SessionState::Running, rest_between_sets),
            "Rest between sets"
        );
    }
}
