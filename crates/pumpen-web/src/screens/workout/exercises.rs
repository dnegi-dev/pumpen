//! The exercises sheet and the dialogs that add or remove an exercise.

use super::*;

impl Ctx {
    /// The rows that add an exercise: scan, number, the registered machines, a new machine and
    /// an exercise without a machine. Choosing one closes the "Go to exercise" dialog.
    pub(super) fn add_group(&self, chevron: bool) -> AnyView {
        let row = |title: &'static str, run: fn(&Ctx)| {
            let this = self.clone();
            view! {
                <MenuRow
                    title=title
                    chevron=chevron
                    on_press=Callback::new(move |()| {
                        this.message.set(None);
                        this.add_open.set(false);
                        run(&this);
                    })
                />
            }
        };
        let scan = row("Scan QR code", |c| c.add_by(IdentifyIntent::PickScan));
        let number = row("Machine number", |c| c.add_by(IdentifyIntent::Pick));
        let mine = row("My machines", |c| c.add_by(IdentifyIntent::PickRegistered));
        let new = row("New machine", |c| c.add_by(IdentifyIntent::PickNew));
        let free = row("Exercise without a machine", |c| c.free_open.set(true));
        view! {
            <MenuGroup header="Add">{scan}{number}{mine}{new}{free}</MenuGroup>
        }
        .into_any()
    }

    /// The dialog that lists the exercises that need no machine.
    pub(super) fn free_dialog(&self) -> Option<AnyView> {
        let data = self.data.get_untracked()?;
        let mut free = free_exercises(&data.exercises);
        free.sort_by_key(|e| e.name.to_lowercase());
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.free_open.set(false)),
            )
        };
        let body = if free.is_empty() {
            view! { <Text>"No exercise without a machine yet. Add one under Exercises."</Text> }
                .into_any()
        } else {
            let rows = free
                .into_iter()
                .map(|e| {
                    let (this, id) = (self.clone(), e.meta.id.clone());
                    view! {
                        <MenuRow
                            title=e.name.clone()
                            chevron=false
                            on_press=Callback::new(move |()| {
                                this.free_open.set(false);
                                this.add_step(None, id.clone());
                            })
                        />
                    }
                })
                .collect_view();
            view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
        };
        Some(
            view! {
                <Dialog title="Exercise without a machine" actions=vec![cancel]>
                    {body}
                </Dialog>
            }
            .into_any(),
        )
    }

    /// Asks before a step that a swipe picked is removed from the workout. Keeping it goes back
    /// to the list. Removing it also moves the people who stood on it to their next step.
    pub(super) fn remove_dialog(&self, step_id: RecordId) -> Option<AnyView> {
        let data = self.data.get()?;
        let step = data.workout.steps.iter().find(|s| s.id == step_id)?;
        let name = exercise_name(&data, &step.exercise);
        let keep = {
            let this = self.clone();
            DialogAction::new(
                "Keep",
                ButtonVariant::Plain,
                Callback::new(move |()| this.remove_ask.set(None)),
            )
        };
        let remove = {
            let this = self.clone();
            DialogAction::new(
                "Remove",
                ButtonVariant::Danger,
                Callback::new(move |()| {
                    this.remove_ask.set(None);
                    this.remove_step(&step_id);
                }),
            )
        };
        let title = format!("Remove {name} from this workout?");
        Some(
            view! {
                <Dialog title=title actions=vec![keep, remove]>
                    <Text>"Its planned sets and reps are dropped. Nothing is logged for it."</Text>
                </Dialog>
            }
            .into_any(),
        )
    }

    /// Removes a step without sets. The people whose current step it was move on to the
    /// first open step.
    pub(super) fn remove_step(&self, id: &RecordId) {
        self.message.set(None);
        let Some(data) = self.data.get_untracked() else {
            return;
        };
        let mut workout = data.workout;
        if let Err(e) = workout.remove_step(id, &data.sets, &self.state.clock) {
            self.say(e.to_string());
            return;
        }
        let (this, id) = (self.clone(), id.clone());
        wasm_bindgen_futures::spawn_local(async move {
            if this.put_workout(workout).await {
                this.cursor.update(|c| c.retain(|_, step| step != &id));
            }
        });
    }

    pub(super) fn exercise_dialog(&self, choice: ExerciseChoice) -> AnyView {
        let this = self.clone();
        let cancel = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.choose_exercise.set(None)),
            )
        };
        let rows = choice
            .options
            .into_iter()
            .map(|(id, name)| {
                let (this, machine) = (this.clone(), choice.machine.clone());
                view! {
                    <ListItem
                        title=name
                        on_press=Callback::new(move |()| {
                            this.choose_exercise.set(None);
                            this.add_step(Some(machine.clone()), id.clone());
                        })
                    />
                }
            })
            .collect_view();
        view! {
            <Dialog title="Which exercise?" actions=vec![cancel]>
                <List>{rows}</List>
            </Dialog>
        }
        .into_any()
    }
}

impl Ctx {
    pub(super) fn open_sheet(&self) {
        commit_typing();
        self.message.set(None);
        self.sheet_open.set(true);
    }

    /// Every exercise with its sets, "Add exercise", who trains, and "Finish workout" below
    /// the list.
    pub(super) fn sheet(&self) -> AnyView {
        let this = self.clone();
        let close = Callback::new(move |()| {
            this.message.set(None);
            this.sheet_open.set(false);
        });
        let this = self.clone();
        let footer = ViewFn::from(move || {
            let this = this.clone();
            view! {
                <Button
                    label="Finish workout"
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| {
                        this.sheet_open.set(false);
                        this.ask_finish();
                    })
                />
            }
        });
        let this = self.clone();
        let steps = move || this.step_rows();
        let this = self.clone();
        let add = Callback::new(move |()| {
            this.sheet_open.set(false);
            this.add_open.set(true);
        });
        let this = self.clone();
        let people = move || this.people_rows();
        let message = self.message;
        view! {
            <Sheet title="Exercises" on_close=close footer=footer>
                <Stack>
                    {move || message.get().map(|m| view! { <Banner message=m /> })}
                    {steps}
                    <Button label="Add exercise" variant=ButtonVariant::Tonal on_press=add />
                    {people}
                </Stack>
            </Sheet>
        }
        .into_any()
    }

    /// A row per exercise: a tap goes there, a swipe removes one without sets (0287).
    fn step_rows(&self) -> Option<AnyView> {
        let snap = self.snap(true)?;
        let data = &snap.data;
        if data.workout.steps.is_empty() {
            return None;
        }
        let person = snap.person.meta.id.clone();
        let wid = data.workout.meta.id.clone();
        let current = snap.step.as_ref().map(|s| s.id.clone());
        let rows: Vec<AnyView> = data
            .workout
            .steps
            .iter()
            .map(|s| {
                let (this, person_id, id) = (self.clone(), person.clone(), s.id.clone());
                let title = exercise_name(data, &s.exercise);
                let count = logged_on(&data.sets, &wid, &person, &s.id).len();
                let now = if current.as_ref() == Some(&s.id) {
                    " \u{b7} now"
                } else {
                    ""
                };
                let word = if s.target_sets == 1 {
                    "set"
                } else {
                    "sets"
                };
                let value = format!("{count} of {} {word}{now}", s.target_sets);
                let has_sets = step_has_sets(&data.sets, &wid, &s.id);
                let (swipe, blocked, remove_id) = (self.clone(), self.clone(), s.id.clone());
                let (assist, blocked_name) = (format!("Remove {title}"), title.clone());
                let running = snap.running.is_some();
                let go = Callback::new(move |()| {
                    if running {
                        this.say("Stop the set first.");
                        return;
                    }
                    this.message.set(None);
                    this.sheet_open.set(false);
                    this.cursor.update(|c| {
                        c.insert(person_id.clone(), id.clone());
                    });
                });
                view! {
                    <SwipeRow
                        label="Remove"
                        assist_label=assist
                        enabled=Signal::stored(!has_sets)
                        on_swipe=Callback::new(move |()| {
                            swipe.message.set(None);
                            swipe.remove_ask.set(Some(remove_id.clone()));
                        })
                        on_blocked=Callback::new(move |()| {
                            blocked.say(format!("{blocked_name} has sets. Delete them first."));
                        })
                    >
                        <MenuRow title=title value=Signal::stored(value) chevron=false on_press=go />
                    </SwipeRow>
                }
                .into_any()
            })
            .collect();
        Some(view! { <MenuGroup>{rows}</MenuGroup> }.into_any())
    }

    /// The people of the phone; a tap adds or removes one.
    fn people_rows(&self) -> Option<AnyView> {
        let data = self.data.get()?;
        if data.people.len() < 2 {
            return None;
        }
        let active = data.workout.active_participants();
        let rows = data
            .people
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let inside = active.contains(&&p.meta.id);
                let this = self.clone();
                let value = if inside { "\u{2713} trains" } else { "+ add" };
                view! {
                    <MenuRow
                        title=p.name.clone()
                        value=Signal::stored(value.to_string())
                        chevron=false
                        on_press=Callback::new(move |()| {
                            this.message.set(None);
                            if inside {
                                this.leave(i);
                            } else {
                                this.join(i);
                            }
                        })
                    />
                }
            })
            .collect_view();
        Some(view! { <MenuGroup header="Who trains">{rows}</MenuGroup> }.into_any())
    }

    /// "Add exercise": the ways to choose one.
    pub(super) fn add_dialog(&self) -> AnyView {
        let this = self.clone();
        let cancel = DialogAction::new(
            "Cancel",
            ButtonVariant::Plain,
            Callback::new(move |()| this.add_open.set(false)),
        );
        let add = self.add_group(false);
        view! { <Dialog title="Add exercise" actions=vec![cancel]>{add}</Dialog> }.into_any()
    }
}
