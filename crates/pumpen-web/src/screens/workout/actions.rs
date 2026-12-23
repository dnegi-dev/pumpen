//! What the main button does: log, start and stop a set, undo, and finish or discard. A set is
//! always built from the person, step and values on the screen at the moment of the tap, before
//! anything is awaited, so it cannot end up with another person.

use super::*;

/// A second press of the main button within this time does nothing.
const LOCK_MS: i64 = 800;
/// A timed set that is stopped before this is not kept.
const SHORT_MS: i64 = 5_000;

/// Whether a press at `now` counts, after the last one that did.
pub(super) fn press_allowed(last: Option<Timestamp>, now: Timestamp) -> bool {
    last.is_none_or(|last| now.0 - last.0 >= LOCK_MS || now.0 < last.0)
}

/// Whether a timed set that ran `ms` is thrown away.
pub(super) fn too_short(ms: i64) -> bool {
    ms < SHORT_MS
}

/// What Undo takes back.
pub(super) struct Undo {
    set: LoggedSet,
    reps: u32,
    load: Option<Load>,
    cursor: Option<RecordId>,
    adjust: Option<i64>,
    selected: usize,
}

/// The values the screen showed for a set.
#[derive(Clone, Copy)]
struct Shown {
    reps: u32,
    load: Option<Load>,
}

/// What a set is logged for, read in one go when the button is pressed.
struct Target {
    snap: Snap,
    step: Step,
    shown: Shown,
    measure: Measure,
    snapshot: SettingSnapshot,
}

impl Ctx {
    /// Runs `run` unless the press is the second one of a double tap. A value that is still
    /// being typed is taken over first.
    pub(super) fn press(&self, run: impl FnOnce(&Ctx)) {
        self.message.set(None);
        commit_typing();
        if self.message.get_untracked().is_some() || self.busy.get_untracked() {
            return;
        }
        let now = self.state.clock.now();
        if !press_allowed(self.last_press.get_value(), now) {
            return;
        }
        self.last_press.set_value(Some(now));
        if self.sound_on() {
            audio_unlock();
        }
        run(self);
    }

    pub(super) fn show_note(&self, text: String, undo: bool, tone: ToastTone) {
        self.toast_action
            .set(if undo { "Undo" } else { "" }.to_string());
        self.toast_tone.set(tone);
        self.toast.set(Some(text));
    }

    /// The person, step and values on the screen; `None` with a message when nothing can be
    /// logged.
    fn target(&self) -> Option<Target> {
        let mut snap = self.snap(false)?;
        if !snap.active {
            self.say(format!("{} is not in the workout.", snap.person.name));
            return None;
        }
        let Some(step) = snap.step.clone() else {
            self.say("There is no exercise left. Add one or finish the workout.");
            return None;
        };
        // Values that were filled for someone else or another exercise are never used.
        if self.values_for.get_value() != Some((snap.person.meta.id.clone(), step.id.clone())) {
            self.refresh_prefill();
            snap = self.snap(false)?;
        }
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let person = snap.person.meta.id.clone();
        let resolved: Vec<_> = snap
            .machine
            .as_ref()
            .map(|machine| {
                machine
                    .setting_fields
                    .iter()
                    .filter(|f| !f.is_deleted())
                    .map(|f| pumpen_core::settings::ResolvedValue {
                        field: f.id.clone(),
                        value: self.effective(&person, machine, &step.exercise, &f.id),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Target {
            step,
            shown: Shown {
                reps: self.reps.get_untracked(),
                load: self.load.get_untracked(),
            },
            measure,
            snapshot: snapshot(&resolved),
            snap,
        })
    }

    /// The machine of the step. An exercise on a machine that has none here gets one, saved
    /// without asking; `Err` when a write failed.
    async fn machine_of_step(
        &self,
        step: &Step,
        exercise: Option<&Exercise>,
    ) -> Result<Option<RecordId>, ()> {
        if step.machine.is_some() {
            return Ok(step.machine.clone());
        }
        let Some(exercise) = exercise.filter(|e| e.kind == ExerciseKind::Machine) else {
            return Ok(None);
        };
        let Some(data) = self.data.get_untracked() else {
            return Err(());
        };
        let gym = data.workout.gym.clone();
        let id = match ensure_machine(
            exercise,
            &gym,
            &data.machines,
            &self.state.ids,
            &self.state.clock,
        ) {
            Some(machine) => {
                if let Err(e) = self.state.repository::<Machine>().put(&machine).await {
                    self.say(format!("The machine could not be saved: {e}"));
                    return Err(());
                }
                let id = machine.meta.id.clone();
                self.data.update(|d| {
                    if let Some(d) = d {
                        upsert(&mut d.machines, machine);
                    }
                });
                id
            }
            None => data
                .machines
                .iter()
                .find(|m| {
                    !m.meta.is_deleted() && m.gym == gym && m.exercises.contains(&exercise.meta.id)
                })
                .map(|m| m.meta.id.clone())
                .ok_or(())?,
        };
        let mut workout = data.workout;
        if let Some(slot) = workout.steps.iter_mut().find(|s| s.id == step.id) {
            slot.machine = Some(id.clone());
        }
        workout.meta.touch(self.state.clock.now());
        if self.put_workout(workout).await {
            Ok(Some(id))
        } else {
            Err(())
        }
    }

    /// Logs a finished set with the shown values; `length_ms` only for a timed set.
    fn log(&self, length_ms: i64) {
        let Some(t) = self.target() else {
            return;
        };
        let person = t.snap.person.meta.id.clone();
        let selected = self.selected.get_untracked();
        let cursor = self.cursor.with_untracked(|c| c.get(&person).cloned());
        let adjust = self.adjust.with_untracked(|a| a.get(&person).copied());
        let question = t
            .snap
            .machine
            .as_ref()
            .and_then(|machine| self.question(&person, machine, &t.step));
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Ok(machine) = this
                .machine_of_step(&t.step, t.snap.exercise.as_ref())
                .await
            else {
                this.busy.set(false);
                return;
            };
            let Some(data) = this.data.get_untracked() else {
                return;
            };
            let values = SetValues {
                reps: (t.measure != Measure::Duration).then_some(t.shown.reps),
                load: t.shown.load.filter(|_| t.measure != Measure::Duration),
                length_ms,
            };
            let logged = log_set_now(
                &data.workout,
                &person,
                &t.step.id,
                &t.step.exercise,
                machine,
                t.snapshot,
                t.measure,
                values,
                &data.sets,
                &this.state.ids,
                &this.state.clock,
            );
            let set = match logged {
                Ok(set) => set,
                Err(e) => {
                    this.say(e.to_string());
                    this.busy.set(false);
                    return;
                }
            };
            this.cursor.update(|c| {
                c.insert(person.clone(), t.step.id.clone());
            });
            this.adjust.update(|a| {
                a.remove(&person);
            });
            if this.put_set(set.clone()).await {
                this.undo.set_value(Some(Undo {
                    set: set.clone(),
                    reps: t.shown.reps,
                    load: t.shown.load,
                    cursor,
                    adjust,
                    selected,
                }));
                this.after_set(&set, &person, &t.step.id, question);
            }
            this.busy.set(false);
        });
    }

    /// The toast, the question about changed settings and the turn to the next person.
    fn after_set(
        &self,
        set: &LoggedSet,
        person: &RecordId,
        step: &RecordId,
        question: Option<Ask>,
    ) {
        let (number, name) = self.data.with_untracked(|d| {
            d.as_ref().map_or((0, None), |d| {
                let number = logged_on(&d.sets, &d.workout.meta.id, person, step).len();
                let name = (d.people.len() > 1)
                    .then(|| d.people.iter().find(|p| &p.meta.id == person))
                    .flatten()
                    .map(|p| p.name.clone());
                (number, name)
            })
        });
        let note = match self.good_word(set) {
            Some(word) => (named(word, name.as_deref()), ToastTone::Reward),
            None => (logged_text(number, name.as_deref()), ToastTone::Plain),
        };
        match question {
            Some(_) => self.held_note.set_value(Some((note.0, true, note.1))),
            None => self.show_note(note.0, true, note.1),
        }
        self.ask.set(question);
        self.turn_to_next(person);
    }

    /// Takes the last logged set back, with the values and the rest from before it.
    pub(super) fn take_back(&self) {
        let Some(undo) = self.undo.try_update_value(Option::take).flatten() else {
            return;
        };
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        if !data.workout.is_running() {
            return;
        }
        let Some(mut set) = data
            .sets
            .iter()
            .find(|s| s.meta.id == undo.set.meta.id && !s.meta.is_deleted())
            .cloned()
        else {
            return;
        };
        remove_set(&mut set, &self.state.clock);
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let (person, step) = (set.person.clone(), set.step.clone());
            this.pending
                .set_value(Some((person.clone(), step.clone(), undo.reps, undo.load)));
            if this.put_set(set).await {
                this.adjust.update(|a| {
                    if let Some(ms) = undo.adjust {
                        a.insert(person.clone(), ms);
                    }
                });
                this.cursor.update(|c| {
                    c.insert(person, undo.cursor.unwrap_or(step));
                });
                this.selected.set(undo.selected);
                this.show_note("Set removed".to_string(), false, ToastTone::Plain);
            }
            this.busy.set(false);
        });
    }

    /// One tap: a finished set.
    pub(super) fn log_now(&self) {
        self.log(0);
    }

    /// "Log 10 min": a timed set without the timer.
    pub(super) fn log_minutes(&self) {
        self.log(i64::from(self.minutes.get_untracked()) * 60_000);
    }

    /// Starts a set for the selected person.
    pub(super) fn start(&self) {
        let Some(t) = self.target() else {
            return;
        };
        let person = t.snap.person.meta.id.clone();
        // What Undo puts back after "Stop set".
        let cursor = self.cursor.with_untracked(|c| c.get(&person).cloned());
        let adjust = self.adjust.with_untracked(|a| a.get(&person).copied());
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Ok(machine) = this
                .machine_of_step(&t.step, t.snap.exercise.as_ref())
                .await
            else {
                this.busy.set(false);
                return;
            };
            let Some(data) = this.data.get_untracked() else {
                return;
            };
            let started = start_set(
                &data.workout,
                &person,
                &t.step.id,
                &t.step.exercise,
                machine,
                t.snapshot,
                &data.sets,
                &this.state.ids,
                &this.state.clock,
            )
            .and_then(|mut set| {
                let timed = t.measure == Measure::Duration;
                let reps = (!timed).then_some(t.shown.reps);
                let load = t.shown.load.filter(|_| !timed);
                update_values(&mut set, t.measure, reps, load, &this.state.clock)?;
                Ok(set)
            });
            match started {
                Ok(set) => {
                    this.cursor.update(|c| {
                        c.insert(person.clone(), t.step.id.clone());
                    });
                    this.started
                        .set_value(Some((set.meta.id.clone(), cursor, adjust)));
                    this.adjust.update(|a| {
                        a.remove(&person);
                    });
                    this.put_set(set).await;
                }
                Err(e) => this.say(e.to_string()),
            }
            this.busy.set(false);
        });
    }

    /// Stops the running set of the selected person.
    pub(super) fn stop(&self) {
        let Some(snap) = self.snap(false) else {
            return;
        };
        let Some(mut set) = snap.running.clone() else {
            self.say("There is no running set to stop.");
            return;
        };
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        let person = snap.person.meta.id.clone();
        let step = set.step.clone();
        let short =
            measure == Measure::Duration && too_short(elapsed_ms(&set, self.state.clock.now()));
        if short {
            remove_set(&mut set, &self.state.clock);
        } else {
            let reps = (measure != Measure::Duration).then(|| self.reps.get_untracked());
            let load = self.load.get_untracked();
            let result = update_values(&mut set, measure, reps, load, &self.state.clock)
                .and_then(|()| stop_set(&mut set, measure, &self.state.clock));
            if let Err(e) = result {
                self.say(e.to_string());
                return;
            }
        }
        let question = snap
            .machine
            .as_ref()
            .zip(snap.step.as_ref())
            .and_then(|(machine, step)| self.question(&person, machine, step));
        // After a reload the place from before the start is not known; the step is.
        let (cursor, adjust) = match self.started.try_update_value(Option::take).flatten() {
            Some((id, cursor, adjust)) if id == set.meta.id => (cursor, adjust),
            _ => (Some(step.clone()), None),
        };
        let undo = Undo {
            set: set.clone(),
            reps: self.reps.get_untracked(),
            load: self.load.get_untracked(),
            cursor,
            adjust,
            selected: self.selected.get_untracked(),
        };
        self.busy.set(true);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_set(set.clone()).await {
                if short {
                    this.show_note("Too short, not logged".to_string(), false, ToastTone::Plain);
                } else {
                    this.undo.set_value(Some(undo));
                    this.after_set(&set, &person, &step, question);
                }
            }
            this.busy.set(false);
        });
    }

    /// Ends a workout without any logged set by removing it.
    pub(super) fn discard(&self) {
        self.confirm_end.set(false);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let wid = data.workout.meta.id.clone();
        if data
            .sets
            .iter()
            .any(|s| !s.meta.is_deleted() && s.workout == wid && !s.is_running())
        {
            self.say("A set is logged. Finish the workout instead.");
            return;
        }
        let now = self.state.clock.now();
        let running: Vec<LoggedSet> = data
            .sets
            .iter()
            .filter(|s| !s.meta.is_deleted() && s.workout == wid)
            .cloned()
            .map(|mut s| {
                remove_set(&mut s, &self.state.clock);
                s
            })
            .collect();
        let mut workout = data.workout;
        if let Err(e) = workout.end_at(now, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        workout.meta.soft_delete(now);
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            for set in running {
                if !this.put_set(set).await {
                    return;
                }
            }
            if this.put_workout(workout).await {
                this.state.active_workout.set(None);
                show_toast("Workout discarded");
                replace(Screen::Home);
            }
        });
    }
}

/// A good word, with the name when the phone has more than one person.
pub(super) fn named(word: String, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("{name} \u{b7} {word}"),
        None => word,
    }
}

/// "Set 2 logged", with the name when the phone has more than one person.
pub(super) fn logged_text(number: usize, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("Set {number} logged for {name}"),
        None => format!("Set {number} logged"),
    }
}
