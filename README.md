# pumpen

Personal gym tracking app

The app has two screens for the legal texts: the **Privacy notice** and the **Imprint**. Open them
in the app under Settings, About. The privacy notice is also linked from the first start. The
texts are placeholders that the owner replaces in `crates/pumpen-web/src/screens/legal.rs`.

## A workout that adapts to the gym you are in

Status: **planned**. The design is in [docs/tasks/0170-exercise-gym-mapping-design.md](docs/tasks/0170-exercise-gym-mapping-design.md).

Where other apps ask you to fill in an equipment checklist per gym, pumpen already knows which machines stand in which gym, because you scan them there, and which exercises each machine is for. The plan is to use that: a plan lists exercises, not machines, and when you start a workout in a gym, each step gets the machine of that gym.

When an exercise is not possible in that gym, the workout says so and proposes a replacement that trains the same muscles, ranked by muscle group first and workout type (Push, Pull, Legs, …) second. Nothing changes until you tap, and your plan stays as it is.

Example:

| Step | What happens |
| --- | --- |
| Plan step | Bench press, 3 × 10 (trains Chest) |
| Gym | Gym B, which has no bench, but a chest press machine was scanned there |
| Workout shows | "Bench press is not at Gym B. Proposal: Chest press – also trains Chest." |
| One tap | This workout uses Chest press, marked "Instead of Bench press". The plan still says Bench press. |

What it takes from you: nothing up front. Gyms fill with machines as you scan them, exercises link to machines as you use them, and saying what an exercise trains is optional (common exercises come pre-filled). A gym pumpen knows nothing about yet behaves like today, without warnings.

What exists today: machines per gym, exercises linked to machines, plans with workout types. Planned: the exercise library, the gym screen, muscle groups and the adaptation itself.

## Weeks, months and the end of a workout

Status: **planned**. The design is in [docs/tasks/0229-tables-and-charts-design.md](docs/tasks/0229-tables-and-charts-design.md).

At the end of a workout you see which muscle groups you trained, your cardio time, where the workout sits in your week, and set by set how today compares with last time. From History, a Trends page shows one week or month at a time: the days you trained, how many workouts and how much time that was, the last 12 weeks or months as bars, sets per muscle group, cardio time and the bests you set. Home stays as it is; there are no streaks and no scores.
