//! Navigation and history. Owned by task #37.
//!
//! The shell keeps the list of screens the user has opened and mirrors it in the browser
//! history: every `navigate` adds an entry, so the system back goes back one pumpen screen
//! and lands where the magic button's left move would (ADR 0009). Each entry carries its
//! index in `history.state`; a `popstate` looks the screen up by that index.
//!
//! The workout registers what the magic button's directions do with `use_moves`; the shell owns
//! the single `MagicButton` and maps Left to back unless the screen registers its own Left.
//! Every other screen sets the tap bar with `use_bar` or `use_next` (ADR 0012).

use std::rc::Rc;

use leptos::prelude::*;
use pumpen_core::record::RecordId;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::gesture::Direction;
use pumpen_ui::magic_button::MoveSpec;
use pumpen_ui::motion::{Change, Slide};
use wasm_bindgen::JsValue;

/// Why the identify screen is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentifyIntent {
    /// Open the machine that was identified (from Home or a workout).
    Open,
    /// Pick a machine and return it to the caller (from the plan wizard).
    Pick,
    /// Like `Pick`, but opens directly on the list of registered machines.
    PickRegistered,
    /// Like `Pick`, but opens with the camera already running.
    PickScan,
    /// Like `Pick`, but opens on the form for a new machine, with no code to link.
    PickNew,
}

impl IdentifyIntent {
    /// Whether the machine is handed back to the caller instead of being opened.
    pub fn picks(self) -> bool {
        self != IdentifyIntent::Open
    }
}

/// The sub-pages of a machine, each with one job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachinePart {
    /// Name, maker and model.
    Details,
    /// The linked exercises and how each is measured.
    Exercises,
    /// The weight list.
    Weights,
    /// The setting fields and the per-exercise flag.
    Fields,
    /// The QR texts and machine numbers.
    Codes,
}

/// The sub-pages of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPart {
    /// Appearance, size and motion.
    Display,
    /// How Back, Next and the workout moves work.
    Navigation,
    /// Always the same gym, or choose each time.
    Gym,
    /// The own workout types: add and remove.
    WorkoutTypes,
    /// The own muscle groups: add and remove.
    MuscleGroups,
}

/// A screen of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Home,
    FirstStart,
    Identify(IdentifyIntent),
    /// Every machine that was scanned or created: open, rename, remove, scan another. With a gym,
    /// only the machines of that gym.
    Machines(Option<RecordId>),
    /// The gyms: open one or add one.
    Gyms,
    /// The hub of one gym.
    Gym(RecordId),
    /// The submenu before a scan: the name for a new machine.
    ScanSetup,
    /// The hub of one machine: a row per sub-page.
    Machine(RecordId),
    /// One sub-page of a machine.
    MachinePart(RecordId, MachinePart),
    StartWorkout,
    Workout(RecordId),
    /// What each person did in a finished workout. Opens in place of the workout.
    Summary(RecordId),
    /// The finished workouts by month, newest first, optionally of one person.
    History,
    /// One person's weeks and months: calendar, totals and bars.
    Trends,
    /// One finished workout: its summary, with sets that can be fixed and a way to remove it.
    WorkoutDetail(RecordId),
    /// The saved plans: open one or start a new one.
    Plans,
    /// The page of one plan: what it holds, Start and Edit.
    Plan(RecordId),
    PlanWizard,
    /// The exercise library, grouped by what each trains.
    Exercises,
    /// The form for a new exercise.
    ExerciseNew,
    /// The hub of one exercise.
    Exercise(RecordId),
    /// The week plan templates: pick one to preview.
    WeekTemplates,
    /// One week plan template, by key: its days and Create plans.
    WeekTemplate(&'static str),
    Backup,
    Settings,
    /// The people of this phone: open one or add one.
    People,
    /// The form for a new person.
    PersonNew,
    /// The page of one person.
    Person(RecordId),
    /// One sub-page of the settings.
    SettingsPart(SettingsPart),
    Privacy,
    Imprint,
    /// The fourth tab: the way to what is not used every day.
    More,
}

/// The root screens, in the order of the tab bar: Today, Plans, Progress, More.
pub const TABS: [Screen; 4] = [Screen::Home, Screen::Plans, Screen::History, Screen::More];

impl Screen {
    /// The place of a root screen on the tab bar; `None` for every other screen.
    pub fn tab(&self) -> Option<usize> {
        TABS.iter().position(|t| t == self)
    }
}

/// What it takes to show a tab. The tabs replace each other in the history, so that the system
/// back leads from a tab to Today and from Today out of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TabMove {
    Stay,
    Push,
    Replace,
    /// Go back this many entries first, then put the tab over the first one.
    Rewind(usize),
}

/// The screens opened so far and the one shown. Plain data, so it is tested natively.
#[derive(Debug, Clone, PartialEq, Eq)]
struct History {
    entries: Vec<Screen>,
    index: usize,
}

impl History {
    fn new(first: Screen) -> Self {
        Self {
            entries: vec![first],
            index: 0,
        }
    }

    fn current(&self) -> &Screen {
        &self.entries[self.index]
    }

    /// Opens `screen` after the current one and drops any screens that were ahead.
    fn push(&mut self, screen: Screen) {
        self.entries.truncate(self.index + 1);
        self.entries.push(screen);
        self.index += 1;
    }

    /// Swaps the current screen without adding an entry.
    fn replace(&mut self, screen: Screen) {
        self.entries[self.index] = screen;
    }

    /// How to get to the tab `target` from here.
    fn tab_move(&self, target: &Screen) -> TabMove {
        let home = self.entries.first() == Some(&Screen::Home);
        match self.index {
            _ if self.current() == target => TabMove::Stay,
            0 if *self.current() == Screen::Home => TabMove::Push,
            0 => TabMove::Replace,
            1 if home && *target != Screen::Home => TabMove::Replace,
            n => TabMove::Rewind(n),
        }
    }

    /// After a rewind: Today becomes the first entry, with `target` over it unless it is Today.
    /// Returns whether an entry was added.
    fn settle_tab(&mut self, target: Screen) -> bool {
        self.entries.truncate(self.index + 1);
        self.entries[self.index] = Screen::Home;
        let pushed = target != Screen::Home;
        if pushed {
            self.push(target);
        }
        pushed
    }

    /// Moves to `index`. An index this session never saw (an entry from before a reload)
    /// starts over at Home; the `bool` says whether the index was known.
    fn go_to(&mut self, index: usize) -> bool {
        if index < self.entries.len() {
            self.index = index;
            true
        } else {
            *self = History::new(Screen::Home);
            false
        }
    }
}

type Handler = Rc<dyn Fn(Direction)>;
/// Says whether the screen keeps the user when they go back; see [`use_leave_guard`].
type Guard = Rc<dyn Fn() -> bool>;

/// Navigation state, provided through context by the shell.
#[derive(Clone, Copy)]
pub struct Nav {
    screen: RwSignal<Screen>,
    index: RwSignal<usize>,
    change: RwSignal<Change>,
    history: StoredValue<History, LocalStorage>,
    moves: RwSignal<Vec<MoveSpec>>,
    handler: StoredValue<Option<Handler>, LocalStorage>,
    token: StoredValue<u32>,
    bar: RwSignal<Option<Bar>>,
    bar_token: StoredValue<u32>,
    toast: RwSignal<Option<String>>,
    /// The tab to show once the browser has gone back to the first entry.
    pending_tab: StoredValue<Option<Screen>, LocalStorage>,
    guard: StoredValue<Option<(u32, Guard)>, LocalStorage>,
}

/// What a screen put on the tap bar.
#[derive(Clone, Copy)]
struct Bar {
    back: Signal<Option<BarAction>>,
    middle: Signal<Option<BarAction>>,
    next: Signal<Option<BarAction>>,
}

thread_local! {
    static NAV: std::cell::Cell<Option<Nav>> = const { std::cell::Cell::new(None) };
}

fn browser_history() -> Option<web_sys::History> {
    web_sys::window().and_then(|w| w.history().ok())
}

fn push_entry(index: usize) {
    if let Some(h) = browser_history() {
        let _ = h.push_state_with_url(&JsValue::from_f64(index as f64), "", None);
    }
}

fn replace_entry(index: usize) {
    if let Some(h) = browser_history() {
        let _ = h.replace_state_with_url(&JsValue::from_f64(index as f64), "", None);
    }
}

fn entry_index() -> usize {
    browser_history()
        .and_then(|h| h.state().ok())
        .and_then(|s| s.as_f64())
        .map_or(0, |n| n.max(0.0) as usize)
}

impl Nav {
    /// Creates the navigation at `first`, provides it through context and listens to `popstate`.
    pub fn install(first: Screen) -> Nav {
        let nav = Nav {
            screen: RwSignal::new(first.clone()),
            index: RwSignal::new(0),
            change: RwSignal::new(Change::INITIAL),
            history: StoredValue::new_local(History::new(first.clone())),
            moves: RwSignal::new(Vec::new()),
            handler: StoredValue::new_local(None),
            token: StoredValue::new(0),
            bar: RwSignal::new(None),
            bar_token: StoredValue::new(0),
            toast: RwSignal::new(None),
            pending_tab: StoredValue::new_local(None),
            guard: StoredValue::new_local(None),
        };
        replace_entry(0);
        // An app that opens on the running workout has Home below it, so back leads there.
        if matches!(first, Screen::Workout(_)) {
            nav.history.update_value(|h| {
                *h = History::new(Screen::Home);
                h.push(first);
            });
            push_entry(1);
            nav.index.set(1);
        }
        NAV.with(|n| n.set(Some(nav)));
        provide_context(nav);
        let handle = window_event_listener(leptos::ev::popstate, move |_| nav.on_popstate());
        // The listener lives as long as the page.
        std::mem::forget(handle);
        nav
    }

    /// The screen to show.
    pub fn screen(&self) -> ReadSignal<Screen> {
        self.screen.read_only()
    }

    /// The latest screen change, for the `Transition` that wraps the screens.
    pub fn change(&self) -> Signal<Change> {
        self.change.read_only().into()
    }

    /// The latest toast message, for the `Toast` the shell shows above the bar.
    pub fn toast_message(&self) -> Signal<Option<String>> {
        self.toast.read_only().into()
    }

    /// True when the system back or the back move has a pumpen screen to go to.
    pub fn can_back(&self) -> bool {
        self.index.get() > 0
    }

    fn show(&self, slide: Slide) {
        let (screen, index) = self.history.with_value(|h| (h.current().clone(), h.index));
        self.index.set(index);
        self.change.update(|c| *c = c.next(slide));
        self.screen.set(screen);
    }

    fn on_popstate(&self) {
        let before = self.index.get_untracked();
        // A screen with unsaved changes stays: its entry is put back and it asks.
        if entry_index() < before
            && let Some((_, guard)) = self.guard.get_value()
            && guard()
        {
            push_entry(before);
            return;
        }
        let known = self
            .history
            .try_update_value(|h| h.go_to(entry_index()))
            .unwrap_or(true);
        if !known {
            replace_entry(0);
        }
        if let Some(target) = self.pending_tab.try_update_value(Option::take).flatten() {
            let pushed = self
                .history
                .try_update_value(|h| h.settle_tab(target))
                .unwrap_or(false);
            let index = self.history.with_value(|h| h.index);
            if pushed {
                replace_entry(index - 1);
                push_entry(index);
            } else {
                replace_entry(index);
            }
            self.show(Slide::None);
            return;
        }
        // Back from the workout leads to Home, whatever was opened before it (ADR 0013).
        let now = self.history.with_value(|h| h.index);
        if known
            && now > 0
            && now < before
            && matches!(self.screen.get_untracked(), Screen::Workout(_))
            && let Some(h) = browser_history()
        {
            let _ = h.go_with_delta(-(now as i32));
            return;
        }
        let slide = match self.history.with_value(|h| h.index) {
            _ if !known => Slide::None,
            now if now < before => Slide::Back,
            now if now > before => Slide::Forward,
            _ => Slide::None,
        };
        self.show(slide);
    }

    fn navigate(&self, screen: Screen) {
        if self.screen.get_untracked() == screen {
            return;
        }
        self.history.update_value(|h| h.push(screen));
        push_entry(self.history.with_value(|h| h.index));
        self.show(Slide::Forward);
    }

    fn open_tab(&self, target: Screen) {
        match self.history.with_value(|h| h.tab_move(&target)) {
            TabMove::Stay => {}
            TabMove::Push => self.navigate(target),
            TabMove::Replace => {
                self.history.update_value(|h| h.replace(target));
                self.show(Slide::None);
            }
            TabMove::Rewind(steps) => {
                if let Some(h) = browser_history() {
                    self.pending_tab.set_value(Some(target));
                    let _ = h.go_with_delta(-(steps as i32));
                }
            }
        }
    }

    /// Goes back `steps` screens at once; one browser move, so no screen in between flashes.
    fn back_by(&self, steps: usize) {
        if steps > 0
            && self.index.get_untracked() >= steps
            && let Some(h) = browser_history()
        {
            let _ = h.go_with_delta(-(steps as i32));
            return;
        }
        self.back();
    }

    fn replace(&self, screen: Screen) {
        // Today is the root: nothing is left behind it for the system back.
        if screen == Screen::Home && self.index.get_untracked() > 0 {
            self.open_tab(screen);
            return;
        }
        self.history.update_value(|h| h.replace(screen));
        self.show(Slide::None);
    }

    fn back(&self) {
        if self.index.get_untracked() > 0
            && let Some(h) = browser_history()
        {
            let _ = h.back();
            return;
        }
        // Nothing before this screen (the app opened here): go home instead of leaving.
        if self.screen.get_untracked() != Screen::Home {
            self.replace(Screen::Home);
        }
    }

    /// The moves the magic button offers: the screen's own, plus Back on Left when the screen
    /// did not register a Left of its own and there is a screen to go back to.
    pub fn moves(&self) -> Signal<Vec<MoveSpec>> {
        let nav = *self;
        Signal::derive(move || {
            if !matches!(nav.screen.get(), Screen::Workout(_)) {
                return nav.bar_moves();
            }
            let mut moves = nav.moves.get();
            if !moves.iter().any(|m| m.direction == Direction::Left) && nav.can_back() {
                moves.insert(
                    0,
                    MoveSpec {
                        direction: Direction::Left,
                        label: "Back".to_string(),
                    },
                );
            }
            moves
        })
    }

    /// The moves of the floating button outside the workout: the same registration as the bar,
    /// Back on Left and Next on Right (ADR 0012, amendment).
    fn bar_moves(&self) -> Vec<MoveSpec> {
        let mut moves = Vec::new();
        if let Some(back) = self.bar_back().get() {
            moves.push(MoveSpec {
                direction: Direction::Left,
                label: back.label,
            });
        }
        if let Some(next) = self.bar_next().get() {
            moves.push(MoveSpec {
                direction: Direction::Right,
                label: next.label,
            });
        }
        moves
    }

    /// The Back side of the tap bar: the screen's own, else Back in history (not on Home).
    pub fn bar_back(&self) -> Signal<Option<BarAction>> {
        let nav = *self;
        Signal::derive(move || match nav.bar.get() {
            Some(bar) => bar.back.get(),
            None => default_back(nav.screen.get()),
        })
    }

    /// The Next side of the tap bar: the screen's own, else hidden.
    pub fn bar_next(&self) -> Signal<Option<BarAction>> {
        let nav = *self;
        Signal::derive(move || nav.bar.get().and_then(|bar| bar.next.get()))
    }

    /// The middle button of the tap bar: only a screen that sets one (the workout) has it.
    pub fn bar_middle(&self) -> Signal<Option<BarAction>> {
        let nav = *self;
        Signal::derive(move || nav.bar.get().and_then(|bar| bar.middle.get()))
    }

    /// Runs a confirmed move of the magic button.
    pub fn on_move(&self, direction: Direction) {
        if !matches!(self.screen.get_untracked(), Screen::Workout(_)) {
            let action = match direction {
                Direction::Left => self.bar_back().get_untracked(),
                Direction::Right => self.bar_next().get_untracked(),
                _ => None,
            };
            if let Some(action) = action
                && action.enabled.get_untracked()
            {
                action.on_press.run(());
            }
            return;
        }
        let registered = self
            .moves
            .with_untracked(|m| m.iter().any(|m| m.direction == direction));
        if registered && let Some(handler) = self.handler.get_value() {
            handler(direction);
        } else if direction == Direction::Left {
            self.back();
        }
    }
}

fn nav() -> Nav {
    NAV.with(|n| n.get())
        .expect("Nav::install runs before any screen")
}

/// Opens `screen` and adds a history entry, so the system back returns here.
pub fn navigate(screen: Screen) {
    nav().navigate(screen);
}

/// Shows the tab `screen`, see [`TABS`].
pub fn open_tab(screen: Screen) {
    nav().open_tab(screen);
}

/// Opens `screen` in place of the current one, without a history entry. For a screen the user
/// must not return to, such as the first-start screen once a person exists.
pub fn replace(screen: Screen) {
    nav().replace(screen);
}

/// Shows `text` in the toast above the bar. It outlives a screen change, so a page can say
/// "Saved" and go back at once.
pub fn show_toast(text: impl Into<String>) {
    nav().toast.set(Some(text.into()));
}

/// Goes back one screen, like the system back.
pub fn back() {
    nav().back();
}

/// Goes to Home, the first screen of the history.
pub fn back_home() {
    let nav = nav();
    match nav.index.get_untracked() {
        0 => nav.replace(Screen::Home),
        steps => nav.back_by(steps),
    }
}

/// Goes back `steps` screens at once, like pressing the system back `steps` times.
pub fn back_by(steps: usize) {
    nav().back_by(steps);
}

/// Registers what the magic button's directions do on the calling screen, and clears them when
/// the screen goes away. A Left move that is not registered goes back; register Left to
/// override its label and action.
pub fn use_moves(moves: Vec<MoveSpec>, on_move: impl Fn(Direction) + 'static) {
    let nav = nav();
    let token = nav.token.try_update_value(|t| {
        *t = t.wrapping_add(1);
        *t
    });
    let token = token.unwrap_or_default();
    nav.moves.set(moves);
    nav.handler.set_value(Some(Rc::new(on_move)));
    on_cleanup(move || {
        // A newer screen may already have registered its moves.
        if nav.token.try_get_value() == Some(token) {
            nav.moves.set(Vec::new());
            nav.handler.set_value(None);
        }
    });
}

/// While the calling screen is shown, a step back first asks `blocks`. When it returns true the
/// screen stays, and it is up to `blocks` to say so, for example with a dialog.
pub fn use_leave_guard(blocks: impl Fn() -> bool + 'static) {
    let nav = nav();
    let token = nav.token.try_update_value(|t| {
        *t = t.wrapping_add(1);
        *t
    });
    let token = token.unwrap_or_default();
    nav.guard.set_value(Some((token, Rc::new(blocks))));
    on_cleanup(move || {
        if nav
            .guard
            .try_with_value(|g| g.as_ref().is_some_and(|(t, _)| *t == token))
            == Some(true)
        {
            nav.guard.set_value(None);
        }
    });
}

/// Back in history, hidden on Home. What a screen gets when it sets no bar of its own.
fn default_back(screen: Screen) -> Option<BarAction> {
    (screen != Screen::Home).then(|| BarAction::new("Back", Callback::new(|()| back())))
}

/// The usual Back of the tap bar: goes back in history.
pub fn history_back() -> BarAction {
    BarAction::new("Back", Callback::new(|()| back()))
}

/// Sets both sides of the tap bar for the calling screen and clears them when the screen goes
/// away. `None` hides a side. The signals may change while the screen is shown.
pub fn use_bar(back: Signal<Option<BarAction>>, next: Signal<Option<BarAction>>) {
    use_bar_with_middle(back, Signal::stored(None), next);
}

/// Like `use_bar`, with a middle button between Back and Next (the workout's Start/Stop set).
pub fn use_bar_with_middle(
    back: Signal<Option<BarAction>>,
    middle: Signal<Option<BarAction>>,
    next: Signal<Option<BarAction>>,
) {
    let nav = nav();
    let token = nav
        .bar_token
        .try_update_value(|t| {
            *t = t.wrapping_add(1);
            *t
        })
        .unwrap_or_default();
    nav.bar.set(Some(Bar { back, middle, next }));
    on_cleanup(move || {
        // A newer screen may already have set its bar.
        if nav.bar_token.try_get_value() == Some(token) {
            nav.bar.set(None);
        }
    });
}

/// Sets the Next side of the tap bar and keeps the usual Back (history).
pub fn use_next(next: Signal<Option<BarAction>>) {
    use_bar(Signal::derive(|| Some(history_back())), next);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workout(id: &str) -> Screen {
        Screen::Workout(RecordId::new(id))
    }

    #[test]
    fn push_adds_entries_and_back_returns() {
        let mut h = History::new(Screen::Home);
        h.push(Screen::Backup);
        h.push(workout("w"));
        assert_eq!(h.index, 2);
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Backup);
        assert!(h.go_to(0));
        assert_eq!(h.current(), &Screen::Home);
    }

    #[test]
    fn push_after_back_drops_the_screens_ahead() {
        let mut h = History::new(Screen::Home);
        h.push(Screen::Backup);
        h.push(Screen::PlanWizard);
        h.go_to(1);
        h.push(Screen::StartWorkout);
        assert_eq!(
            h.entries,
            vec![Screen::Home, Screen::Backup, Screen::StartWorkout]
        );
    }

    #[test]
    fn system_back_from_a_machine_part_returns_to_the_hub() {
        let id = RecordId::new("m");
        let mut h = History::new(Screen::Home);
        h.push(Screen::Machines(None));
        h.push(Screen::Machine(id.clone()));
        h.push(Screen::MachinePart(id.clone(), MachinePart::Weights));
        assert!(h.go_to(2));
        assert_eq!(h.current(), &Screen::Machine(id));
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Machines(None));
    }

    #[test]
    fn system_back_from_a_gym_machine_list_returns_to_the_gym_hub() {
        let id = RecordId::new("g");
        let mut h = History::new(Screen::Home);
        h.push(Screen::Gyms);
        h.push(Screen::Gym(id.clone()));
        h.push(Screen::Machines(Some(id.clone())));
        assert!(h.go_to(2));
        assert_eq!(h.current(), &Screen::Gym(id));
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Gyms);
    }

    #[test]
    fn system_back_from_a_settings_part_and_from_backup_returns_to_settings() {
        let mut h = History::new(Screen::Home);
        h.push(Screen::Settings);
        h.push(Screen::SettingsPart(SettingsPart::Display));
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Settings);
        h.push(Screen::Backup);
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Settings);
    }

    #[test]
    fn system_back_from_a_person_returns_to_the_list_and_the_list_to_its_origin() {
        let id = RecordId::new("p");
        let mut h = History::new(Screen::Home);
        h.push(Screen::StartWorkout);
        h.push(Screen::People);
        h.push(Screen::Person(id));
        assert!(h.go_to(2));
        assert_eq!(h.current(), &Screen::People);
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::StartWorkout);
    }

    #[test]
    fn system_back_from_the_wizard_returns_to_the_plans_list() {
        let mut h = History::new(Screen::Home);
        h.push(Screen::Plans);
        h.push(Screen::PlanWizard);
        assert!(h.go_to(1));
        assert_eq!(h.current(), &Screen::Plans);
    }

    #[test]
    fn the_tabs_replace_each_other_over_today() {
        let mut h = History::new(Screen::Home);
        assert_eq!(h.tab_move(&Screen::Home), TabMove::Stay);
        assert_eq!(h.tab_move(&Screen::Plans), TabMove::Push);
        h.push(Screen::Plans);
        assert_eq!(h.tab_move(&Screen::More), TabMove::Replace);
        h.replace(Screen::More);
        assert_eq!(h.tab_move(&Screen::Home), TabMove::Rewind(1));
        assert!(h.go_to(0));
        assert!(!h.settle_tab(Screen::Home));
        assert_eq!((h.index, h.current()), (0, &Screen::Home));
    }

    #[test]
    fn a_tab_from_deeper_down_goes_back_to_today_first() {
        let mut h = History::new(Screen::Home);
        h.push(Screen::StartWorkout);
        h.push(workout("w"));
        assert_eq!(h.tab_move(&Screen::Home), TabMove::Rewind(2));
        assert!(h.go_to(0));
        assert!(h.settle_tab(Screen::History));
        assert_eq!((h.index, h.current()), (1, &Screen::History));
        assert!(h.go_to(0));
        assert_eq!(h.current(), &Screen::Home);
    }

    #[test]
    fn an_app_opened_in_a_workout_still_gets_today_as_the_first_entry() {
        let mut h = History::new(workout("w"));
        assert_eq!(h.tab_move(&Screen::Home), TabMove::Replace);
        h.replace(Screen::Home);
        assert_eq!(h.tab_move(&Screen::Plans), TabMove::Push);
    }

    #[test]
    fn only_the_four_root_screens_are_tabs() {
        assert_eq!(Screen::Home.tab(), Some(0));
        assert_eq!(Screen::More.tab(), Some(3));
        assert_eq!(Screen::Settings.tab(), None);
    }

    #[test]
    fn replace_keeps_the_depth() {
        let mut h = History::new(Screen::FirstStart);
        h.replace(Screen::Home);
        assert_eq!(h.index, 0);
        assert_eq!(h.current(), &Screen::Home);
    }

    #[test]
    fn unknown_index_starts_over_at_home() {
        let mut h = History::new(workout("w"));
        assert!(!h.go_to(5));
        assert_eq!(h.current(), &Screen::Home);
        assert_eq!(h.index, 0);
    }
}
