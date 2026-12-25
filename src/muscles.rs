use std::collections::BTreeMap;

use yew::prelude::*;

use crate::{
    display_date,
    models::{Exercise, Workout},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Muscle {
    Chest,
    Shoulders,
    Biceps,
    Triceps,
    Abs,
    Quads,
    Calves,
    UpperBack,
    Lats,
    Glutes,
    Hamstrings,
    LowerBack,
    Hips,
}

impl Muscle {
    fn label(self) -> &'static str {
        match self {
            Self::Chest => "Chest",
            Self::Shoulders => "Shoulders",
            Self::Biceps => "Biceps",
            Self::Triceps => "Triceps",
            Self::Abs => "Abs",
            Self::Quads => "Quads",
            Self::Calves => "Calves",
            Self::UpperBack => "Upper back",
            Self::Lats => "Lats",
            Self::Glutes => "Glutes",
            Self::Hamstrings => "Hamstrings",
            Self::LowerBack => "Lower back",
            Self::Hips => "Outer hips",
        }
    }
}

fn targets(name: &str) -> (&'static [Muscle], &'static [Muscle]) {
    use Muscle::*;
    let name = name.to_ascii_lowercase().replace('-', " ");
    let has = |parts: &[&str]| parts.iter().any(|part| name.contains(part));
    if has(&["abductor", "hip abduction"]) {
        (&[Hips], &[])
    } else if has(&[
        "stiff leg",
        "romanian deadlift",
        "rdl",
        "leg curl",
        "hamstring curl",
    ]) {
        (&[Hamstrings], &[Glutes, LowerBack])
    } else if has(&["deadlift"]) {
        (&[Glutes, Hamstrings], &[LowerBack, UpperBack])
    } else if has(&["squat", "leg press", "lunge", "step up"]) {
        (&[Quads, Glutes], &[Hamstrings])
    } else if has(&["leg extension"]) {
        (&[Quads], &[])
    } else if has(&["calf raise"]) {
        (&[Calves], &[])
    } else if has(&["hip thrust", "glute bridge"]) {
        (&[Glutes], &[Hamstrings])
    } else if has(&["bench press", "chest press", "push up"]) {
        (&[Chest], &[Shoulders, Triceps])
    } else if has(&["reverse fly", "reverse flies", "rear delt"]) {
        (&[Shoulders], &[UpperBack])
    } else if has(&[
        "chest fly",
        "chest flies",
        "chest flie",
        "seated fly",
        "seated flie",
        "pec deck",
    ]) {
        (&[Chest], &[])
    } else if has(&["overhead press", "shoulder press"]) {
        (&[Shoulders], &[Triceps])
    } else if has(&["lateral raise", "lat raise"]) {
        (&[Shoulders], &[])
    } else if has(&["pull up", "chin up", "lat pulldown", "lat pull down"]) {
        (&[Lats], &[Biceps, UpperBack])
    } else if has(&[" row"]) {
        (&[UpperBack], &[Lats, Biceps])
    } else if has(&["tricep", "pushdown"]) {
        (&[Triceps], &[])
    } else if has(&["bicep", "hammer curl", "preacher curl"]) {
        (&[Biceps], &[])
    } else if has(&["leg raise", "crunch", "plank", "sit up"]) {
        (&[Abs], &[])
    } else if has(&["back extension"]) {
        (&[LowerBack], &[Glutes])
    } else {
        (&[], &[])
    }
}

struct Contribution<'a> {
    exercise: &'a str,
    sets: usize,
    direct: bool,
}

type Breakdown<'a> = BTreeMap<Muscle, Vec<Contribution<'a>>>;

fn summarize(exercises: &[Exercise]) -> (Breakdown<'_>, Vec<&str>) {
    let mut muscles = BTreeMap::<_, Vec<_>>::new();
    let mut unknown = Vec::new();
    for exercise in exercises {
        let sets = exercise
            .reps
            .split(',')
            .filter(|rep| rep.trim().parse::<u32>().is_ok_and(|rep| rep > 0))
            .count();
        if sets == 0 {
            continue;
        }
        let (direct, secondary) = targets(&exercise.name);
        if direct.is_empty() && !unknown.contains(&exercise.name.as_str()) {
            unknown.push(exercise.name.as_str());
        }
        for (&muscle, direct) in direct
            .iter()
            .map(|m| (m, true))
            .chain(secondary.iter().map(|m| (m, false)))
        {
            muscles.entry(muscle).or_default().push(Contribution {
                exercise: &exercise.name,
                sets,
                direct,
            });
        }
    }
    (muscles, unknown)
}

fn direct_sets(rows: &[Contribution<'_>]) -> usize {
    rows.iter()
        .filter(|row| row.direct)
        .map(|row| row.sets)
        .sum()
}

fn figure(back: bool, muscles: &Breakdown<'_>) -> Html {
    use Muscle::*;
    let regions: &[(Muscle, &str)] = if back {
        &[
            (UpperBack, "M49 24 36 28 39 44 49 50Z"),
            (Shoulders, "M35 29 28 32 24 41 37 43Z"),
            (Lats, "M38 46 48 52 47 63 40 59Z"),
            (LowerBack, "M41 61 49 65 49 72 39 72Z"),
            (Triceps, "M24 44 36 46 31 63 21 62Z"),
            (Glutes, "M38 74 49 75 48 89 35 87Z"),
            (Hips, "M36 72 33 83 33 89 37 88Z"),
            (Hamstrings, "M34 90 47 92 44 113 34 113Z"),
            (Calves, "M34 117 44 117 43 133 36 137Z"),
        ]
    } else {
        &[
            (Shoulders, "M35 29 28 32 24 41 37 43Z"),
            (Chest, "M38 29 48 26 48 45 39 43Z"),
            (Biceps, "M24 44 36 46 31 63 21 62Z"),
            (Abs, "M40 47 49 48 49 74 41 66Z"),
            (Hips, "M38 70 41 73 35 88 33 84Z"),
            (Quads, "M40 75 48 80 44 113 34 113 34 91Z"),
            (Calves, "M34 117 44 117 43 133 36 137Z"),
        ]
    };
    html! {
        <figure class="muscle-figure">
            <svg viewBox="12 0 76 150" aria-hidden="true" focusable="false">
                <ellipse cx="50" cy="13" rx="9" ry="11" class="muscle-silhouette"/>
                <path class="muscle-silhouette" d="M46 22H54L57 26 71 31 76 43 80 66 87 80 83 86 76 81 70 68 65 52 62 65 67 83 67 102 64 115 66 138 70 146 57 147 54 137 53 116 50 94 47 116 46 137 43 147 30 146 34 138 36 115 33 102 33 83 38 65 35 52 30 68 24 81 17 86 13 80 20 66 24 43 29 31 43 26Z"/>
                {for regions.iter().map(|(muscle, path)| {
                    let sets = muscles.get(muscle).map(|rows| direct_sets(rows)).unwrap_or(0);
                    let opacity = if sets == 0 { 0.0 } else { 0.25 + 0.75 * sets.min(9) as f64 / 9.0 };
                    html! {
                        <g class="muscle-region" style={format!("--muscle-intensity: {opacity}")}>
                            <path d={*path}/><path d={*path} transform="translate(100 0) scale(-1 1)"/>
                        </g>
                    }
                })}
            </svg>
            <figcaption>{if back { "Back" } else { "Front" }}</figcaption>
        </figure>
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct MuscleMapProps {
    pub exercises: Vec<Exercise>,
}

#[function_component(MuscleMap)]
pub(crate) fn muscle_map(props: &MuscleMapProps) -> Html {
    let (muscles, unknown) = summarize(&props.exercises);
    let mut ordered: Vec<_> = muscles.iter().collect();
    ordered.sort_by_key(|(muscle, rows)| (std::cmp::Reverse(direct_sets(rows)), **muscle));
    html! {
        <div class="muscle-map">
            if muscles.is_empty() {
                <p class="subtle">{"No mapped sets in this workout."}</p>
            } else {
                <div class="muscle-figures" role="img" aria-label="Front and back muscle map. Stronger shading shows more direct sets.">
                    {figure(false, &muscles)}{figure(true, &muscles)}
                </div>
                <div class="muscle-breakdown">
                    {for ordered.into_iter().map(|(&muscle, rows)| {
                        let sets = direct_sets(rows);
                        html! {
                            <details key={muscle.label()}>
                                <summary><span>{muscle.label()}</span><span>{if sets > 0 { format!("{sets} direct") } else { "Secondary".into() }}</span></summary>
                                <ul>{for rows.iter().map(|row| html! {
                                    <li>{format!("{} ({}, {})", row.exercise, row.sets, if row.direct { "direct" } else { "secondary" })}</li>
                                })}</ul>
                            </details>
                        }
                    })}
                </div>
            }
            if !unknown.is_empty() {
                <p class="subtle">{format!("Unmapped: {}", unknown.join(", "))}</p>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct SavedMapProps {
    pub workouts: Vec<Workout>,
}

#[function_component(SavedMuscleMap)]
pub(crate) fn saved_muscle_map(props: &SavedMapProps) -> Html {
    let selected_id = use_state(String::new);
    let selected = props
        .workouts
        .iter()
        .find(|workout| workout.id == *selected_id)
        .or_else(|| props.workouts.first());
    let Some(selected) = selected else {
        return Html::default();
    };
    html! {
        <section class="composer-card progress-card saved-muscles">
            <h2>{"Workout muscle map"}</h2>
            <button type="button" class="picker-trigger" popovertarget="muscle-workouts" aria-haspopup="dialog" aria-label="Choose workout for muscle map">
                <span>{display_date(&selected.date, false)}</span>
                <span class="picker-chevron" aria-hidden="true"></span>
            </button>
            <div id="muscle-workouts" class="picker-popover" popover="auto" role="dialog" aria-label="Saved workouts">
                <div class="picker-list">
                    {for props.workouts.iter().map(|workout| {
                        let id = workout.id.clone();
                        let setter = selected_id.clone();
                        let label = if workout.note.trim().is_empty() {
                            let names = workout.exercises.iter().take(2).map(|exercise| exercise.name.as_str()).collect::<Vec<_>>().join(", ");
                            format!("{} {}", display_date(&workout.date, false), names)
                        } else { format!("{} {}", display_date(&workout.date, false), workout.note) };
                        html! {
                            <button key={id.clone()} type="button" class="picker-option" aria-pressed={(id == selected.id).to_string()}
                                popovertarget="muscle-workouts" popovertargetaction="hide"
                                onclick={Callback::from(move |_| setter.set(id.clone()))}>{label}</button>
                        }
                    })}
                </div>
            </div>
            <MuscleMap exercises={selected.exercises.clone()} />
        </section>
    }
}
