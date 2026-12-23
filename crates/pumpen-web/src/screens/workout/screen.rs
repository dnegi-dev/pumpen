//! The workout page: who is training, the exercise, its set rows and the dialogs. Everything
//! that is tapped often sits in the dock below.

use super::*;

/// What makes the middle of the page be built anew.
#[derive(Clone, PartialEq)]
struct Key {
    person: RecordId,
    active: bool,
    running_workout: bool,
    step: Option<(RecordId, RecordId)>,
    machine: Option<RecordId>,
    done: usize,
    running: bool,
    steps: usize,
    plan: Option<Timestamp>,
}

/// The Workout screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let workout_id = match expect_context::<Nav>().screen().get_untracked() {
        Screen::Workout(id) => id,
        _ => RecordId::new(""),
    };
    let c = Ctx::new(state.clone());
    let load_error = RwSignal::new(None::<String>);

    {
        let c = c.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match load(&c.state, &workout_id).await {
                Ok(data) => c.init(data),
                Err(e) => load_error.set(Some(e)),
            }
        });
    }

    let key = {
        let c = c.clone();
        Memo::new(move |_| {
            c.snap(true).map(|s| {
                let done = s.step.as_ref().map_or(0, |st| {
                    logged_on(
                        &s.data.sets,
                        &s.data.workout.meta.id,
                        &s.person.meta.id,
                        &st.id,
                    )
                    .len()
                });
                Key {
                    person: s.person.meta.id,
                    active: s.active,
                    running_workout: s.data.workout.is_running(),
                    step: s.step.map(|st| (st.id, st.exercise)),
                    machine: s.machine.map(|m| m.meta.id),
                    done,
                    running: s.running.is_some(),
                    steps: s.data.workout.steps.len(),
                    plan: s.data.plan.map(|p| p.meta.updated_at),
                }
            })
        })
    };

    // The values of the set follow the person and their exercise, and so do the folded rows.
    {
        let c = c.clone();
        let shown = StoredValue::new(None::<(RecordId, Option<RecordId>)>);
        Effect::new(move |_| {
            let _ = key.get();
            let Some(snap) = c.snap(false) else {
                return;
            };
            c.fill_values(&snap);
            let now_shown = (
                snap.person.meta.id.clone(),
                snap.step.as_ref().map(|s| s.id.clone()),
            );
            if shown.get_value().as_ref() != Some(&now_shown) {
                shown.set_value(Some(now_shown));
                c.machine_open.set(c.needs_options(&snap));
            }
            c.state.set_active_person(Some(snap.person));
        });
    }

    // The place survives leaving the screen and a reload.
    {
        let c = c.clone();
        Effect::new(move |_| {
            let (selected, cursor) = (c.selected.get(), c.cursor.get());
            c.data.with(|d| {
                if let Some(d) = d {
                    keep_place(&place_text(
                        &d.workout.meta.id,
                        d.people.get(selected).map(|p| &p.meta.id),
                        &cursor,
                    ));
                }
            });
        });
    }

    // One clock for the screen: it ticks every second while the page is visible and is read
    // again when the page comes back, so a locked phone shows the right time at once. Every
    // time shown is computed from timestamps.
    {
        let clock = c.state.clone();
        let now = c.now;
        now.set(clock.clock.now());
        let tick = move || {
            if !web_sys::window()
                .and_then(|w| w.document())
                .is_some_and(|d| d.hidden())
            {
                now.set(clock.clock.now());
            }
        };
        let on_visible = tick;
        if let Ok(handle) =
            leptos::leptos_dom::helpers::set_interval_with_handle(tick, Duration::from_secs(1))
        {
            on_cleanup(move || handle.clear());
        }
        let listener = window_event_listener(leptos::ev::visibilitychange, move |_| on_visible());
        on_cleanup(move || listener.remove());
    }

    // The phone vibrates once when a person's rest reaches the reminder (where the browser
    // allows it). Those who are ready when the screen opens do not count.
    {
        let c = c.clone();
        let sound = c.clone();
        let ready = Memo::new(move |_| c.ready_people());
        // `None` while the data loads, so the people who are ready at the start do not count.
        Effect::new(move |previous: Option<Option<Vec<RecordId>>>| {
            let current = ready.get();
            if let (Some(Some(before)), Some(now)) = (&previous, &current)
                && now.iter().any(|id| !before.contains(id))
            {
                vibrate();
                if sound.sound_on() {
                    beep();
                }
            }
            current
        });
    }

    // The screen stays on during a running workout when the setting says so: the wake lock is
    // asked for again when the page becomes visible (the browser drops it when it is hidden)
    // and released when the workout ends or the screen is left.
    {
        let data = c.data;
        let keep_on = Memo::new(move |_| {
            data.with(|d| {
                d.as_ref().is_some_and(|d| {
                    d.workout.is_running()
                        && d.app
                            .as_ref()
                            .map_or(WorkoutScreen::default(), |a| a.screen)
                            == WorkoutScreen::KeepOn
                })
            })
        });
        Effect::new(move |_| {
            if keep_on.get() {
                wake_lock_request();
            } else {
                wake_lock_release();
            }
        });
        let listener = window_event_listener(leptos::ev::visibilitychange, move |_| {
            if keep_on.get_untracked() {
                wake_lock_request();
            }
        });
        on_cleanup(move || {
            listener.remove();
            wake_lock_release();
        });
    }

    // The moves of the magic button, where that is the navigation style.
    {
        let c = c.clone();
        Effect::new(move |_| {
            let c = c.clone();
            let one_tap = c.data.with(|d| d.as_ref().is_none_or(one_tap));
            let ended = c.data.with(|d| {
                d.as_ref()
                    .is_some_and(|d| at_end(&d.workout, &d.sets, &d.skips))
            });
            let spec = |direction, label: &str| MoveSpec {
                direction,
                label: label.to_string(),
            };
            // Nothing to log or to finish before the first exercise.
            let empty = c
                .data
                .with(|d| d.as_ref().is_some_and(|d| d.workout.steps.is_empty()));
            let mut moves = vec![spec(Direction::Left, "Back")];
            if empty {
                use_moves(moves, move |_| back_home());
                return;
            }
            if one_tap {
                moves.push(spec(Direction::Up, "Log set"));
            } else {
                moves.push(spec(Direction::Up, "Start set"));
                moves.push(spec(Direction::Down, "Stop set"));
            }
            moves.push(spec(
                Direction::Right,
                if ended {
                    "Finish workout"
                } else {
                    "Next exercise"
                },
            ));
            use_moves(moves, move |direction| match direction {
                Direction::Up => c.press(Ctx::up),
                Direction::Down => c.press(Ctx::stop),
                Direction::Right if ended => c.ask_finish(),
                Direction::Right => c.press(Ctx::next),
                _ => back_home(),
            });
        });
    }

    let content = {
        let c = c.clone();
        move || {
            let _ = key.get();
            match c.snap(false) {
                Some(snap) => c.content(snap),
                None => view! { <Text>"Loading"</Text> }.into_any(),
            }
        }
    };
    let caption = {
        let c = c.clone();
        move || c.header_text()
    };
    let loaded = Memo::new({
        let data = c.data;
        move |_| data.with(Option::is_some)
    });
    let faces = {
        let c = c.clone();
        move || loaded.get().then(|| c.faces()).flatten()
    };
    let toast = c.toast;
    let undo = {
        let c = c.clone();
        Callback::new(move |()| c.take_back())
    };
    let dock = {
        let c = c.clone();
        move || loaded.get().then(|| c.dock())
    };
    let sheet_view = {
        let c = c.clone();
        move || c.sheet_open.get().then(|| c.sheet())
    };
    let confirm_view = {
        let c = c.clone();
        move || c.confirm_end.get().then(|| c.finish_dialog())
    };
    let ask_view = {
        let c = c.clone();
        move || c.ask.get().map(|ask| c.ask_dialog(ask))
    };
    let exercise_view = {
        let c = c.clone();
        move || {
            c.choose_exercise
                .get()
                .map(|choice| c.exercise_dialog(choice))
        }
    };
    let add_view = {
        let c = c.clone();
        move || c.add_open.get().then(|| c.add_sheet()).flatten()
    };
    let pick_view = {
        let c = c.clone();
        move || c.pick_open.get().then(|| c.pick_dialog()).flatten()
    };
    let fix_view = {
        let c = c.clone();
        move || {
            c.fix.get().map(|target| {
                let (saved, close) = (c.clone(), c.clone());
                view! {
                    <FixSetDialog
                        target=target
                        on_saved=Callback::new(move |set| {
                            saved
                                .data
                                .update(|d| {
                                    if let Some(d) = d {
                                        upsert(&mut d.sets, set);
                                    }
                                });
                            saved.refresh_prefill();
                        })
                        on_close=Callback::new(move |()| close.fix.set(None))
                    />
                }
            })
        }
    };
    let stale_view = {
        let c = c.clone();
        move || c.stale.get().map(|last| c.stale_dialog(last))
    };
    let remove_view = {
        let c = c.clone();
        move || c.remove_ask.get().and_then(|id| c.remove_dialog(id))
    };
    let toast_action = c.toast_action;
    let toast_tone = c.toast_tone;

    view! {
        <Page scroll=true>
            <Stack>
                <Row justify=Justify::Between>
                    <Button
                        label="\u{2039} Today"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(|()| back_home())
                    />
                    <Text variant=TextVariant::Caption>{caption}</Text>
                </Row>
                {move || load_error.get().map(|m| view! { <Banner message=m /> })}
                {faces}
                {content}
            </Stack>
            <Toast
                message=toast
                action_label=toast_action
                tone=toast_tone
                on_action=undo
            />
            {dock}
            {sheet_view}
            {ask_view}
            {exercise_view}
            {add_view}
            {pick_view}
            {remove_view}

            {fix_view}
            {stale_view}
            {confirm_view}
        </Page>
    }
}

impl Ctx {
    /// "Full body B \u{b7} 18 min".
    fn header_text(&self) -> String {
        let now = self.now.get();
        self.data.with(|d| {
            d.as_ref().map_or_else(String::new, |d| {
                let name = d.plan.as_ref().map_or("Free workout", |p| p.name.as_str());
                let minutes = (now.0 - d.workout.started_at.0).max(0) / 60_000;
                format!("{name} \u{b7} {minutes} min")
            })
        })
    }

    /// Shows the values the next set starts with, or the ones Undo put back.
    fn fill_values(&self, snap: &Snap) {
        let person = snap.person.meta.id.clone();
        let step = snap.step.as_ref().map(|s| s.id.clone());
        let (mut reps, mut load) = self.prefill(snap);
        if let Some((p, s, r, l)) = self.pending.get_value()
            && p == person
            && Some(&s) == step.as_ref()
            && logged_on(&snap.data.sets, &snap.data.workout.meta.id, &p, &s)
                .iter()
                .all(|set| !set.is_running())
        {
            (reps, load) = (r, l);
            self.pending.set_value(None);
        }
        self.reps.set(reps);
        self.load.set(load);
        self.values_for.set_value(step.map(|s| (person, s)));
        if snap.exercise.as_ref().map(|e| e.measure) == Some(Measure::Duration) {
            let minutes = snap.step.as_ref().and_then(|step| {
                last_time(
                    &snap.person.meta.id,
                    &step.exercise,
                    &snap.data.workout.meta.id,
                    &snap.data.earlier_sets,
                )
                .last()
                .map(|set| (elapsed_ms(set, Timestamp(0)) + 30_000) / 60_000)
                .or_else(|| step.planned_seconds().map(|s| (i64::from(s) + 30) / 60))
            });
            self.minutes
                .set(minutes.map_or(DEFAULT_MINUTES, |m| m.clamp(1, 180) as u32));
        }
    }

    /// The faces of the phone's people, when there is more than one: chips to tap in the bar
    /// style, the carousel with its swipes in the magic button styles.
    fn faces(&self) -> Option<AnyView> {
        if self
            .data
            .with(|d| d.as_ref().is_none_or(|d| d.people.len() < 2))
        {
            return None;
        }
        if self.state.nav_style.get_untracked() == NavStyle::Bar {
            let c = self.clone();
            // The people in the workout, by their place in the list.
            let shown = Memo::new(move |_| {
                c.data.with(|d| {
                    d.as_ref().map_or_else(Vec::new, |d| {
                        let active = d.workout.active_participants();
                        (0..d.people.len())
                            .filter(|i| active.contains(&&d.people[*i].meta.id))
                            .collect::<Vec<_>>()
                    })
                })
            });
            let c = self.clone();
            let chips = Signal::derive(move || {
                let (now, cursor, adjust) = (c.now.get(), c.cursor.get(), c.adjust.get());
                c.data.with(|d| {
                    d.as_ref().map_or_else(Vec::new, |d| {
                        shown
                            .get()
                            .into_iter()
                            .filter_map(|i| d.people.get(i))
                            .map(|p| AvatarChip {
                                name: p.name.clone(),
                                caption: person_state(d, p, now, &cursor, &adjust)
                                    .unwrap_or_default(),
                                initials: initials(&p.name),
                                color: p.color.clone(),
                                image: p.photo.clone(),
                            })
                            .collect()
                    })
                })
            });
            let selected = self.selected;
            let at = Signal::derive(move || {
                let selected = selected.get();
                shown.with(|s| s.iter().position(|i| *i == selected))
            });
            let c = self.clone();
            let pick = Callback::new(move |i: usize| {
                commit_typing();
                if let Some(index) = shown.with_untracked(|s| s.get(i).copied()) {
                    c.message.set(None);
                    c.selected.set(index);
                }
            });
            return Some(
                view! { <PersonChips chips=chips selected=at on_select=pick /> }.into_any(),
            );
        }
        // A memo, so the carousel is told only when an avatar really changes; otherwise it would
        // re-select the old avatar while the carousel is being turned to the next person.
        let c = self.clone();
        let items = Memo::new(move |_| c.carousel_items());
        let (hold, style) = (self.state.hold_time, self.state.nav_style);
        // The carousel swipes keep the hold only in the held style (ADR 0009, amendment).
        let swipe_hold = Signal::derive(move || {
            if style.get() == NavStyle::FloatingHeld {
                hold.get()
            } else {
                0
            }
        });
        let (join, leave) = (self.clone(), self.clone());
        Some(
            view! {
                <Carousel
                    items=items
                    selected=self.selected
                    hold_ms=swipe_hold
                    on_swipe_down=Callback::new(move |i| join.join(i))
                    on_swipe_up=Callback::new(move |i| leave.leave(i))
                />
            }
            .into_any(),
        )
    }

    /// The part of the page that depends on the selected person and their exercise.
    fn content(&self, snap: Snap) -> AnyView {
        if !snap.data.workout.is_running() {
            return view! { <Text>"This workout is finished."</Text> }.into_any();
        }
        // In the magic button styles the exercises open from the page, not from the dock.
        let exercises = (self.state.nav_style.get_untracked() != NavStyle::Bar).then(|| {
            let this = self.clone();
            view! {
                <Button
                    label="Exercises"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| this.open_sheet())
                />
            }
        });
        if !snap.active {
            let text = format!("{} is not in the workout.", snap.person.name);
            return view! { <Stack><Text>{text}</Text>{exercises}</Stack> }.into_any();
        }
        let Some(step) = snap.step.clone() else {
            let empty = snap.data.workout.steps.is_empty();
            let text = if empty {
                "What are you training first?"
            } else {
                "All exercises are done."
            };
            // The bar style has "Pick an exercise" in the dock.
            let bar = self.state.nav_style.get_untracked() == NavStyle::Bar;
            let add = (!empty || !bar).then(|| {
                let this = self.clone();
                let label = if empty {
                    "Pick an exercise"
                } else {
                    "Add exercise"
                };
                view! {
                    <Button
                        label=label
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| this.add_open.set(true))
                    />
                }
            });
            let exercises = (!empty).then_some(exercises);
            return view! { <Stack><Text>{text}</Text>{add}{exercises}</Stack> }.into_any();
        };
        let name = exercise_name(&snap.data, &step.exercise);
        let person = snap.person.meta.id.clone();
        let seen = seen_by(
            &snap.data.workout,
            &person,
            &snap.data.sets,
            &snap.data.skips,
        );
        let steps = if seen.steps.iter().any(|s| s.id == step.id) {
            &seen.steps
        } else {
            &snap.data.workout.steps
        };
        let position = format!(
            "Exercise {} of {}",
            steps
                .iter()
                .position(|s| s.id == step.id)
                .map_or(1, |i| i + 1),
            steps.len()
        );
        let letters: String = name.chars().take(2).collect();
        let tint = name.bytes().map(usize::from).sum::<usize>();
        let instead = step.replaces.as_ref().map(|original| {
            let text = format!("Instead of {}", exercise_name(&snap.data, original));
            view! { <Text variant=TextVariant::Caption>{text}</Text> }
        });
        let suggestion = self.suggestion_row(&snap);
        let rows = self.set_list(&snap, &step);
        let more = {
            let this = self.clone();
            let offered = Memo::new(move |_| {
                let main = this.main_now(true);
                matches!(main, Main::Next(_) | Main::SwitchTo(..) | Main::Finish)
            });
            let this = self.clone();
            let has_sets = !logged_on(
                &snap.data.sets,
                &snap.data.workout.meta.id,
                &person,
                &step.id,
            )
            .is_empty();
            move || {
                let this = this.clone();
                (has_sets && offered.get()).then(|| {
                    view! {
                        <Button
                            label="One more set"
                            variant=ButtonVariant::Tonal
                            on_press=Callback::new(move |()| this.press(Ctx::one_more))
                        />
                    }
                })
            }
        };
        let options = {
            let this = self.clone();
            let open = self.machine_open;
            view! {
                <Disclosure label="Machine and options" open=open>
                    {
                        let this = this.clone();
                        move || untrack(|| this.machine_options())
                    }
                </Disclosure>
            }
        };
        view! {
            <Stack>
                <Row>
                    <Badge text=letters tint=tint />
                    <Stack gap=Gap::Zero>
                        <Heading level=1>{name}</Heading>
                        <Text variant=TextVariant::Caption>{position}</Text>
                    </Stack>
                </Row>
                {instead}
                {suggestion}
                {rows}
                {more}
                {options}
                {exercises}
            </Stack>
        }
        .into_any()
    }

    /// The suggestion for the first set as one line; a tap shows why and the way back.
    fn suggestion_row(&self, snap: &Snap) -> Option<AnyView> {
        let suggestion = self.suggestion(snap)?;
        let step = snap.step.as_ref()?;
        let person = snap.person.meta.id.clone();
        let last = last_time(
            &person,
            &step.exercise,
            &snap.data.workout.meta.id,
            &snap.data.earlier_sets,
        );
        let last_load = last.first().and_then(|set| {
            set.weight
                .map(progression::Load::Weight)
                .or(set.level.map(progression::Load::Level))
        });
        let line = suggestion_line(
            suggestion.load,
            last_load,
            suggestion.reps,
            matches!(suggestion.reason, SuggestReason::AllHit { .. }),
        );
        let reason = reason_text_for_load(&suggestion.reason);
        let title = format!(
            "Suggested: {}",
            suggestion_text(suggestion.load, suggestion.reps)
        );
        let (this, step_id) = (self.clone(), step.id.clone());
        let back = Callback::new(move |()| {
            this.declined
                .update(|list| list.push((person.clone(), step_id.clone())));
            this.refresh_prefill();
            // The row goes away with the suggestion.
            this.data.update(|_| {});
        });
        let open = RwSignal::new(false);
        let (title, reason) = (Signal::stored(title), Signal::stored(reason));
        let (this, gone) = (self.clone(), step.id.clone());
        let id = snap.person.meta.id.clone();
        Some(
            view! {
                <Show when=move || {
                    !this.declined.with(|l| l.iter().any(|(p, s)| p == &id && s == &gone))
                }>
                    <Disclosure label=line.clone() open=open>
                        <Stack>
                            <Text>{move || title.get()}</Text>
                            <Text>{move || reason.get()}</Text>
                            <Button label="Use last time's" variant=ButtonVariant::Plain on_press=back />
                        </Stack>
                    </Disclosure>
                </Show>
            }
            .into_any(),
        )
    }

    /// The set rows: what is done today, what comes now and what is left.
    fn set_list(&self, snap: &Snap, step: &Step) -> AnyView {
        let this = self.clone();
        let (person, step) = (snap.person.meta.id.clone(), step.clone());
        let measure = snap
            .exercise
            .as_ref()
            .map_or(Measure::Weight, |e| e.measure);
        // The clock is read only while a set runs, so the rows are not rebuilt under a finger.
        let running = snap.running.is_some();
        let rows = Signal::derive(move || {
            let now = if running {
                this.now.get()
            } else {
                Timestamp(0)
            };
            this.data.with(|d| {
                let Some(d) = d else {
                    return Vec::new();
                };
                let wid = &d.workout.meta.id;
                let mut done = logged_on(&d.sets, wid, &person, &step.id);
                done.sort_by_key(|s| s.stopped_at);
                let running = running_set(&d.sets, wid, &person).filter(|s| s.step == step.id);
                let last = last_time(&person, &step.exercise, wid, &d.earlier_sets);
                let target = d
                    .workout
                    .steps
                    .iter()
                    .find(|s| s.id == step.id)
                    .map_or(0, |s| s.target_sets);
                let full = running.is_none() && !done.is_empty() && done.len() >= target as usize;
                set_rows(target, running, &done, &last)
                    .into_iter()
                    // Beyond the planned sets there is "One more set", not a row to do.
                    .filter(|row| !full || matches!(row.today, RowToday::Done(_)))
                    .map(|row| {
                        let detail = row
                            .last
                            .map(|s| format!("last {}", set_text(s, measure)))
                            .unwrap_or_default();
                        let (mark, text, on_press) = match row.today {
                            RowToday::Done(set) => {
                                let (this, id) = (this.clone(), set.meta.id.clone());
                                let number = row.number as usize;
                                (
                                    SetMark::Done,
                                    set_text(set, measure),
                                    Some(Callback::new(move |()| this.open_fix(&id, number))),
                                )
                            }
                            RowToday::Running(set) => (
                                SetMark::Current,
                                format!("Running {}", clock_text(elapsed_ms(set, now))),
                                None,
                            ),
                            RowToday::Next => (SetMark::Current, "Now".to_string(), None),
                            RowToday::Later => (SetMark::Open, "Later".to_string(), None),
                        };
                        ListRow {
                            mark,
                            text,
                            detail,
                            on_press,
                        }
                    })
                    .collect()
            })
        });
        view! { <SetList rows=rows /> }.into_any()
    }

    /// The question before the workout ends.
    fn finish_dialog(&self) -> AnyView {
        let (finish, keep) = (self.clone(), self.clone());
        let logged = self.data.with_untracked(|d| {
            d.as_ref().is_some_and(|d| {
                d.sets.iter().any(|s| {
                    !s.meta.is_deleted()
                        && s.workout == d.workout.meta.id
                        && (!s.is_running()
                            || running_fate(s, measure_of(&d.exercises, &s.exercise)))
                })
            })
        });
        let keep = DialogAction::new(
            "Keep going",
            ButtonVariant::Plain,
            Callback::new(move |()| keep.confirm_end.set(false)),
        );
        if !logged {
            let discard = DialogAction::new(
                "Discard workout",
                ButtonVariant::Danger,
                Callback::new(move |()| finish.discard()),
            );
            return view! {
                <Dialog title="Finish the workout?" actions=vec![discard, keep]>
                    <Text>"Nothing logged yet."</Text>
                </Dialog>
            }
            .into_any();
        }
        let finish = DialogAction::new(
            "Finish workout",
            ButtonVariant::Primary,
            Callback::new(move |()| finish.finish()),
        );
        let open = self
            .data
            .with_untracked(|d| d.as_ref().map_or(0, open_sets));
        let lines = self
            .finish_lines()
            .into_iter()
            .chain([open_text(open)])
            .map(|line| view! { <Text>{line}</Text> })
            .collect_view();
        view! {
            <Dialog title="Finish the workout?" actions=vec![finish, keep]>
                <Stack gap=Gap::Small>{lines}</Stack>
            </Dialog>
        }
        .into_any()
    }
}
