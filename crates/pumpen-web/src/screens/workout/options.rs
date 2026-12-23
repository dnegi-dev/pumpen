//! "Machine and options": the machine's settings, a replacement and the other ways out.

use super::*;

impl Ctx {
    /// Whether "Machine and options" opens by itself: a setting has no value yet, or the
    /// exercise is not at this gym and something else could be used.
    pub(super) fn needs_options(&self, snap: &Snap) -> bool {
        let Some(step) = &snap.step else {
            return false;
        };
        let unset = snap.machine.as_ref().is_some_and(|m| {
            m.setting_fields
                .iter()
                .filter(|f| !f.is_deleted())
                .any(|f| {
                    self.effective(&snap.person.meta.id, m, &step.exercise, &f.id)
                        .is_none()
                })
        });
        unset || Self::missing_proposals(snap).is_some_and(|p| !p.is_empty())
    }

    /// What "Machine and options" holds: the machine's settings, a proposal for an exercise
    /// that is not at this gym, and the other ways out.
    pub(super) fn machine_options(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let data = &snap.data;
        let name = exercise_name(data, &step.exercise);
        let planned = step
            .replaces
            .clone()
            .unwrap_or_else(|| step.exercise.clone());
        let planned_name = exercise_name(data, &planned);
        let not_here = Self::missing_proposals(&snap).is_some();
        let mut proposals = match fit_of(data, &planned, &step) {
            Fit::Missing { proposals } => proposals,
            _ => Vec::new(),
        };
        proposals.retain(|p| p.exercise != step.exercise);
        let machine_name = snap.machine.as_ref().map(|m| {
            view! { <Text variant=TextVariant::Caption>{format!("Machine: {}", m.name)}</Text> }
        });
        let fields: Vec<AnyView> = snap
            .machine
            .as_ref()
            .map(|machine| {
                machine
                    .setting_fields
                    .iter()
                    .filter(|f| !f.is_deleted())
                    .map(|f| self.setting_field(&snap.person.meta.id, machine, &step, f))
                    .collect()
            })
            .unwrap_or_default();
        // The first proposal for an exercise that is not here has its own button.
        let first = (not_here && !proposals.is_empty()).then(|| proposals.remove(0));
        let missing = first.map(|proposal| {
            let proposed = exercise_name(data, &proposal.exercise);
            let caption = format!(
                "Proposal: {proposed} \u{2013} {}",
                reason_text(&proposal.reason, &data.own_muscles, &data.own_types)
            );
            let (this, step_id) = (self.clone(), step.id.clone());
            view! {
                <Banner message=format!("{name} is not at {}.", data.gym_name) />
                <Text variant=TextVariant::Caption>{caption}</Text>
                <Button
                    label=format!("Use {proposed}")
                    variant=ButtonVariant::Tonal
                    on_press=Callback::new(move |()| {
                        this.use_replacement(
                            step_id.clone(),
                            proposal.exercise.clone(),
                            proposal.machine.clone(),
                        )
                    })
                />
            }
        });
        let original = data.exercises.iter().find(|e| e.meta.id == step.exercise);
        let hint = (not_here && trains_nothing_known(original)).then(|| {
            let id = step.exercise.clone();
            view! {
                <Button
                    label=format!("Tell pumpen what {name} trains")
                    variant=ButtonVariant::Plain
                    on_press=Callback::new(move |()| navigate(Screen::Exercise(id.clone())))
                />
            }
        });
        let has_sets = step_has_sets(&data.sets, &data.workout.meta.id, &step.id);
        let proposal_rows = proposals
            .into_iter()
            .filter(|_| !has_sets)
            .map(|p| {
                let (this, step_id) = (self.clone(), step.id.clone());
                let title = format!("Use {}", exercise_name(data, &p.exercise));
                let reason = reason_text(&p.reason, &data.own_muscles, &data.own_types);
                view! {
                    <MenuRow
                        title=title
                        chevron=false
                        value=Signal::stored(reason)
                        on_press=Callback::new(move |()| {
                            this.use_replacement(step_id.clone(), p.exercise.clone(), p.machine.clone())
                        })
                    />
                }
            })
            .collect_view();
        let pick = (!has_sets).then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="Pick another exercise"
                    chevron=false
                    on_press=Callback::new(move |()| this.pick_open.set(true))
                />
            }
        });
        let scan = not_here.then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="It is here: scan it"
                    chevron=false
                    on_press=Callback::new(move |()| this.pick_machine())
                />
            }
        });
        let skip = (!has_sets).then(|| {
            let this = self.clone();
            view! {
                <MenuRow
                    title="Skip this exercise"
                    chevron=false
                    on_press=Callback::new(move |()| this.next())
                />
            }
        });
        let undo = (step.replaces.is_some() && !has_sets).then(|| {
            let (this, step_id) = (self.clone(), step.id.clone());
            view! {
                <MenuRow
                    title=format!("Back to {planned_name}")
                    chevron=false
                    on_press=Callback::new(move |()| this.undo_replacement(step_id.clone()))
                />
            }
        });
        let in_plan = data
            .plan
            .as_ref()
            .and_then(|plan| {
                plan_with_replacement(plan, &data.workout, &step.id, self.state.clock.now())
            })
            .is_some()
            .then(|| {
                let (this, step_id) = (self.clone(), step.id.clone());
                view! {
                    <MenuRow
                        title="Replace in the plan too"
                        chevron=false
                        on_press=Callback::new(move |()| this.replace_in_plan(step_id.clone()))
                    />
                }
            });
        Some(
            view! {
                <Stack>
                    {machine_name}
                    {missing}
                    {hint}
                    {fields}
                    <MenuGroup>{proposal_rows}{pick}{scan}{skip}{undo}{in_plan}</MenuGroup>
                </Stack>
            }
            .into_any(),
        )
    }

    /// The dialog that lists the exercises that are ready here, grouped by what they train.
    pub(super) fn pick_dialog(&self) -> Option<AnyView> {
        let snap = self.snap(false)?;
        let step = snap.step.clone()?;
        let data = &snap.data;
        let ready = ready_here(data);
        let close = {
            let this = self.clone();
            DialogAction::new(
                "Cancel",
                ButtonVariant::Plain,
                Callback::new(move |()| this.pick_open.set(false)),
            )
        };
        let body = if ready.is_empty() {
            view! { <Text>"No exercise is ready here yet. Scan a machine of this gym."</Text> }
                .into_any()
        } else {
            let live: Vec<&Exercise> = data
                .exercises
                .iter()
                .filter(|e| ready.iter().any(|(id, _)| id == &e.meta.id))
                .collect();
            group_by_muscle(&live, &data.machines, &data.own_muscles)
                .into_iter()
                .map(|group| {
                    let rows = group
                        .rows
                        .into_iter()
                        .map(|row| {
                            let (this, step_id) = (self.clone(), step.id.clone());
                            let machine = ready
                                .iter()
                                .find(|(id, _)| id == &row.id)
                                .map(|(_, m)| m.clone());
                            let id = row.id;
                            view! {
                                <MenuRow
                                    title=row.name
                                    chevron=false
                                    on_press=Callback::new(move |()| {
                                        if let Some(machine) = &machine {
                                            this.use_replacement(
                                                step_id.clone(),
                                                id.clone(),
                                                machine.clone(),
                                            )
                                        }
                                    })
                                />
                            }
                        })
                        .collect_view();
                    view! { <MenuGroup header=group.title>{rows}</MenuGroup> }
                })
                .collect_view()
                .into_any()
        };
        Some(
            view! {
                <Dialog title="Pick another exercise" actions=vec![close]>
                    {body}
                </Dialog>
            }
            .into_any(),
        )
    }

    /// One setting field of the machine, with the value that applies to this person now.
    pub(super) fn setting_field(
        &self,
        person: &RecordId,
        machine: &Machine,
        step: &Step,
        field: &SettingField,
    ) -> AnyView {
        let value = {
            let (this, person, machine, exercise, id) = (
                self.clone(),
                person.clone(),
                machine.clone(),
                step.exercise.clone(),
                field.id.clone(),
            );
            Signal::derive(move || this.effective(&person, &machine, &exercise, &id))
        };
        let name = field.name.clone();
        let (change, edit) = (self.clone(), self.clone());
        let (change_field, edit_field) = (field.clone(), field.clone());
        let (labels, selected): (Vec<String>, Signal<Option<usize>>) = match &field.kind {
            SettingKind::OnOff => {
                return view! {
                    <Toggle
                        label=name
                        checked=Signal::derive(move || value.get() == Some(SettingValue::On(true)))
                        on_change=Callback::new(move |on: bool| {
                            change.set_setting(&change_field, SettingValue::On(on));
                        })
                    />
                }
                .into_any();
            }
            SettingKind::Number { min, max } => {
                let min = *min;
                (
                    number_labels(min, *max),
                    Signal::derive(move || match value.get() {
                        Some(SettingValue::Number(n)) => usize::try_from(n - min).ok(),
                        _ => None,
                    }),
                )
            }
            SettingKind::Letter { min, max } => {
                let min = *min;
                (
                    letter_labels(min, *max),
                    Signal::derive(move || match value.get() {
                        Some(SettingValue::Letter(c)) => {
                            usize::try_from(i64::from(u32::from(c)) - i64::from(u32::from(min)))
                                .ok()
                        }
                        _ => None,
                    }),
                )
            }
            SettingKind::Choice { options } => (
                options.clone(),
                Signal::derive(move || match value.get() {
                    Some(SettingValue::Choice(i)) => Some(i as usize),
                    _ => None,
                }),
            ),
        };
        let kind = field.kind.clone();
        let label_kind = field.kind.clone();
        let count = labels.len();
        view! {
            <Stack>
                <Text variant=TextVariant::Caption>{name}</Text>
                <ValueField
                    labels=Signal::derive(move || labels.clone())
                    selected=selected
                    on_change=Callback::new(move |i: usize| {
                        let i = i.min(count.saturating_sub(1));
                        let next = match &kind {
                            SettingKind::Number { min, .. } => {
                                SettingValue::Number(min + i as i32)
                            }
                            SettingKind::Letter { min, .. } => SettingValue::Letter(
                                char::from_u32(u32::from(*min) + i as u32).unwrap_or(*min),
                            ),
                            SettingKind::Choice { .. } => SettingValue::Choice(i as u32),
                            SettingKind::OnOff => return,
                        };
                        change.set_setting(&change_field, next);
                    })
                    on_edit=Callback::new(move |text: String| edit.edit_setting(&edit_field, &text))
                    custom_label=Signal::derive(move || {
                        value.get().map_or_else(|| "Not set".to_string(), |v| value_text(&label_kind, &v))
                    })
                />
            </Stack>
        }
        .into_any()
    }
}
