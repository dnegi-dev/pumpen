//! The dock: rest or set time, reps and weight, and the one main button. It is built once per
//! navigation style, so the button stays where it is.

use super::*;
use pumpen_core::weights::WeightList;

/// The most minutes "Log 10 min" steps to.
const MINUTES_MAX: u32 = 180;

/// What decides which steppers the dock has.
#[derive(Clone, PartialEq)]
struct Fields {
    measure: Measure,
    weights: WeightList,
    running: bool,
}

impl Ctx {
    /// Everything `main_action` looks at, for the selected person.
    pub(super) fn main_now(&self, tracked: bool) -> Main {
        let now = if tracked {
            self.now.get()
        } else {
            self.state.clock.now()
        };
        let Some(snap) = self.snap(tracked) else {
            return Main::Finish;
        };
        let d = &snap.data;
        let wid = &d.workout.meta.id;
        let person = &snap.person.meta.id;
        let done = snap
            .step
            .as_ref()
            .map_or(0, |s| logged_on(&d.sets, wid, person, &s.id).len());
        let open_of = |id: &RecordId| {
            let seen = seen_by(&d.workout, id, &d.sets, &d.skips);
            current_step(&seen, id, &d.sets, &d.skips).map(|s| s.exercise.clone())
        };
        let next = open_of(person).map(|e| exercise_name(d, &e));
        let waiting = d
            .workout
            .active_participants()
            .into_iter()
            .filter(|id| *id != person)
            .filter(|id| open_of(id).is_some() || running_set(&d.sets, wid, id).is_some())
            .find_map(|id| {
                d.people
                    .iter()
                    .position(|p| &p.meta.id == id)
                    .map(|i| (i, d.people[i].name.clone()))
            });
        main_action(&MainInput {
            active: snap.active,
            has_steps: !d.workout.steps.is_empty(),
            on_step: snap.step.is_some(),
            running: snap
                .running
                .as_ref()
                .map(|set| (elapsed_ms(set, now), done + 1)),
            timed: snap.exercise.as_ref().map(|e| e.measure) == Some(Measure::Duration),
            one_tap: one_tap(d),
            done,
            target: snap.step.as_ref().map_or(0, |s| s.target_sets),
            next,
            waiting,
        })
    }

    /// The tap on the main button.
    fn main_press(&self) {
        match self.main_now(false) {
            Main::Log(_) => self.press(Ctx::log_now),
            Main::Start(_) | Main::StartTimer => self.press(Ctx::start),
            Main::Stop(_) | Main::StopTimer(_) => self.press(Ctx::stop),
            Main::Next(_) => self.press(Ctx::next),
            Main::SwitchTo(index, _) => self.press(|c| c.selected.set(index)),
            Main::AddExercise => self.press(|c| c.add_open.set(true)),
            Main::Join => self.press(|c| c.join(c.selected.get_untracked())),
            Main::Finish => self.press(Ctx::ask_finish),
        }
    }

    /// Up on the magic button: log, or start and stop.
    pub(super) fn up(&self) {
        match self.main_now(false) {
            Main::Stop(_) => self.say("A set is already running."),
            Main::StopTimer(_) => self.stop(),
            Main::StartTimer | Main::Start(_) => self.start(),
            Main::Log(_) => self.log_now(),
            _ => self.one_more(),
        }
    }

    /// One more set of the exercise, after the planned ones.
    pub(super) fn one_more(&self) {
        let Some(snap) = self.snap(false) else {
            return;
        };
        let timed = snap.exercise.as_ref().map(|e| e.measure) == Some(Measure::Duration);
        if timed || !one_tap(&snap.data) {
            self.start();
        } else {
            self.log_now();
        }
    }

    pub(super) fn dock(&self) -> AnyView {
        let c = self.clone();
        let message = move || c.message.get().map(|m| view! { <Banner message=m /> });
        let timer = self.time_bar();
        let top = ViewFn::from(move || {
            let timer = timer.clone();
            view! { {message} {timer} }
        });
        let fields = self.fields();
        let c = self.clone();
        let side = ViewFn::from(move || {
            let c = c.clone();
            move || {
                let c = c.clone();
                let empty = c
                    .data
                    .with(|d| d.as_ref().is_some_and(|d| d.workout.steps.is_empty()));
                (!empty).then(|| {
                    view! {
                        <Button
                            label="Exercises"
                            variant=ButtonVariant::Plain
                            on_press=Callback::new(move |()| c.open_sheet())
                        />
                    }
                })
            }
        });
        // The magic button does what the main button does, and lies where that would be.
        if self.state.nav_style.get_untracked() != NavStyle::Bar {
            return view! { <Dock top=top side=side floating=true>{fields}</Dock> }.into_any();
        }
        let c = self.clone();
        let label = Memo::new(move |_| {
            let main = c.main_now(true);
            let name = c.data.with(|d| {
                d.as_ref()
                    .filter(|d| d.people.len() > 1)
                    .and_then(|d| d.people.get(c.selected.get()))
                    .map(|p| p.name.clone())
            });
            main_label(&main, name.as_deref())
        });
        let c = self.clone();
        let primary = ViewFn::from(move || {
            let c = c.clone();
            view! {
                <Button
                    label="Log set"
                    large=true
                    live=Signal::from(label)
                    on_press=Callback::new(move |()| c.main_press())
                />
            }
        });
        view! { <Dock top=top side=side primary=primary>{fields}</Dock> }.into_any()
    }

    /// The rest, or the time of the running set, with "\u{2212}15 s" and "+15 s" for a rest.
    fn time_bar(&self) -> impl Fn() -> Option<AnyView> + Clone + Send + Sync + 'static {
        let c = self.clone();
        let spec = Memo::new(move |_| c.timer());
        let shown = Memo::new(move |_| spec.with(|s| s.as_ref().map(|s| s.adjustable)));
        let c = self.clone();
        let c = StoredValue::new(c);
        move || {
            let adjustable = shown.get()?;
            let of = move |f: fn(&TimerSpec) -> String| {
                Signal::derive(move || spec.with(|s| s.as_ref().map(f).unwrap_or_default()))
            };
            let actions = if adjustable {
                let (shorter, longer) = (c.get_value(), c.get_value());
                vec![
                    BarAction::new(
                        "\u{2212}15 s",
                        Callback::new(move |()| shorter.adjust_rest(-15_000)),
                    ),
                    BarAction::new("+15 s", Callback::new(move |()| longer.adjust_rest(15_000))),
                ]
            } else {
                Vec::new()
            };
            Some(
                view! {
                    <TimeBar
                        fraction=Signal::derive(move || spec.with(|s| s.as_ref().and_then(|s| s.fraction)))
                        value=of(|s| s.value.clone())
                        done=Signal::derive(move || spec.with(|s| s.as_ref().is_some_and(|s| s.done)))
                        done_text="Ready".to_string()
                        label=of(|s| s.label.clone())
                        actions=actions
                    />
                }
                .into_any(),
            )
        }
    }

    fn timer(&self) -> Option<TimerSpec> {
        let now = self.now.get();
        let (selected, cursor, adjust) =
            (self.selected.get(), self.cursor.get(), self.adjust.get());
        self.data.with(|d| {
            let d = d.as_ref()?;
            if !d.workout.is_running() {
                return None;
            }
            let person = &d.people.get(selected)?.meta.id;
            let step = step_of(d, person, &cursor)?;
            let wid = &d.workout.meta.id;
            let running = running_set(&d.sets, wid, person);
            let done = logged_on(&d.sets, wid, person, &step.id).len();
            let timed = measure_of(&d.exercises, &step.exercise) == Measure::Duration;
            let last_ms = if timed {
                last_time(person, &step.exercise, wid, &d.earlier_sets)
                    .get(done)
                    .map(|set| elapsed_ms(set, Timestamp(0)))
            } else {
                None
            };
            timer_spec(&TimerInput {
                has_sets: d
                    .sets
                    .iter()
                    .any(|s| !s.meta.is_deleted() && &s.workout == wid && &s.person == person),
                running: running.map(|set| (elapsed_ms(set, now), done + 1)),
                last_ms,
                rest_ms: rest_ms(&d.sets, wid, person, now),
                reminder: Self::reminder(d),
                adjust_ms: adjust.get(person).copied().unwrap_or(0),
            })
        })
    }

    /// The steppers of the exercise: reps and weight or level, or the minutes of a timed one.
    fn fields(&self) -> impl IntoView + use<> {
        let c = self.clone();
        let fields = Memo::new(move |_| {
            let snap = c.snap(true)?;
            if !snap.active || !snap.data.workout.is_running() {
                return None;
            }
            snap.step.as_ref()?;
            Some(Fields {
                measure: snap
                    .exercise
                    .as_ref()
                    .map_or(Measure::Weight, |e| e.measure),
                weights: weight_list(snap.machine.as_ref(), snap.exercise.as_ref()),
                running: snap.running.is_some(),
            })
        });
        let c = StoredValue::new(self.clone());
        move || {
            let fields = fields.get()?;
            let c = c.get_value();
            Some(match fields.measure {
                Measure::Duration if fields.running => ().into_any(),
                Measure::Duration => c.minutes_field(),
                measure => {
                    let values = c.values();
                    let load = load_stepper(measure, &fields.weights, values);
                    let reps = reps_stepper(values);
                    view! { {reps} {load} }.into_any()
                }
            })
        }
    }

    fn minutes_field(&self) -> AnyView {
        let minutes = self.minutes;
        let (edit, log) = (self.clone(), self.clone());
        let labels: Vec<String> = (1..=MINUTES_MAX).map(|n| n.to_string()).collect();
        view! {
            <Stepper
                labels=Signal::stored(labels)
                selected=Signal::derive(move || Some(minutes.get() as usize - 1))
                on_change=Callback::new(move |i: usize| minutes.set(i as u32 + 1))
                on_edit=Callback::new(move |text: String| match text.trim().parse::<u32>() {
                    Ok(n) if (1..=MINUTES_MAX).contains(&n) => minutes.set(n),
                    _ => edit.say("Enter the minutes as a whole number from 1 to 180."),
                })
                unit="min"
                inputmode="numeric"
                decrease_label="Fewer minutes"
                increase_label="More minutes"
            />
            {move || {
                let log = log.clone();
                view! {
                    <Button
                        label=format!("Log {} min", minutes.get())
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| log.press(Ctx::log_minutes))
                    />
                }
            }}
        }
        .into_any()
    }
}
