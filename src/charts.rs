use std::collections::{BTreeMap, BTreeSet};

use wasm_bindgen::prelude::*;
use yew::prelude::*;

use crate::{
    icons::{exercise_icon, Icon},
    models::Workout,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = liftLogDrawProgress, catch)]
    fn draw_progress(
        canvas: &web_sys::Element,
        points: &JsValue,
        unit: &str,
    ) -> Result<bool, JsValue>;
    #[wasm_bindgen(js_name = liftLogDestroyProgress)]
    fn destroy_progress(canvas: &web_sys::Element);
}

#[derive(Properties, PartialEq)]
pub struct ChartProps {
    pub workouts: Vec<Workout>,
    pub theme: String,
}

#[function_component(ExerciseCharts)]
pub fn exercise_charts(props: &ChartProps) -> Html {
    let selected = use_state(String::new);
    let canvas_ref = use_node_ref();
    let unavailable = use_state(|| false);
    let names: BTreeSet<_> = props
        .workouts
        .iter()
        .flat_map(|workout| {
            workout
                .exercises
                .iter()
                .map(|exercise| exercise.name.as_str())
        })
        .collect();
    let exercise = if names.contains(selected.as_str()) {
        selected.as_str()
    } else {
        names.first().copied().unwrap_or_default()
    };
    let mut weights = BTreeMap::<String, f64>::new();
    let mut reps = BTreeMap::<String, f64>::new();
    for workout in &props.workouts {
        for entry in workout
            .exercises
            .iter()
            .filter(|entry| entry.name == exercise)
        {
            if let Some(weight) = entry
                .weight
                .filter(|weight| weight.is_finite() && *weight > 0.0)
            {
                weights
                    .entry(workout.date.clone())
                    .and_modify(|best| *best = best.max(weight))
                    .or_insert(weight);
            }
            if let Some(best) = entry
                .reps
                .split(',')
                .filter_map(|value| value.trim().parse::<u32>().ok())
                .max()
            {
                let best = f64::from(best);
                reps.entry(workout.date.clone())
                    .and_modify(|value| *value = value.max(best))
                    .or_insert(best);
            }
        }
    }
    let (label, unit, data) = if weights.is_empty() {
        ("Most reps in a set", "reps", reps)
    } else {
        ("Heaviest weight", "lb", weights)
    };
    let points: Vec<_> = data
        .into_iter()
        .filter_map(|(date, value)| {
            let timestamp = js_sys::Date::parse(&format!("{date}T00:00:00Z"));
            timestamp.is_finite().then_some((date, timestamp, value))
        })
        .collect();
    {
        let unavailable = unavailable.clone();
        use_effect_with(
            (
                canvas_ref.clone(),
                points.clone(),
                unit,
                props.theme.clone(),
            ),
            move |(canvas_ref, points, unit, _)| {
                let canvas = canvas_ref.cast::<web_sys::Element>();
                if let Some(canvas) = &canvas {
                    let rows = points
                        .iter()
                        .map(|(_, x, y)| serde_json::json!({"x": x, "y": y}))
                        .collect::<Vec<_>>();
                    let drawn = js_sys::JSON::parse(&serde_json::Value::Array(rows).to_string())
                        .and_then(|data| draw_progress(canvas, &data, unit))
                        .unwrap_or(false);
                    unavailable.set(!drawn);
                }
                move || {
                    if let Some(canvas) = canvas {
                        destroy_progress(&canvas);
                    }
                }
            },
        );
    }
    html! {
        <section class="composer-card progress-card">
            <h2>{"Exercise progression"}</h2>
            if names.is_empty() {
                <p class="progress-caption">{"Log a workout to see your progress here."}</p>
            } else {
                <button type="button" class="picker-trigger" popovertarget="chart-exercises" aria-haspopup="dialog" aria-label="Choose chart exercise">
                    {exercise_icon(exercise)}<span>{exercise}</span><span class="picker-chevron" aria-hidden="true"></span>
                </button>
                <div id="chart-exercises" class="picker-popover" popover="auto" role="dialog" aria-label="Chart exercises">
                    <div class="picker-list">
                        {for names.iter().map(|&name| {
                            let name = name.to_owned();
                            let selected = selected.clone();
                            let choose = name.clone();
                            html! {
                                <button key={name.clone()} type="button" class="picker-option" aria-pressed={(name == exercise).to_string()}
                                    popovertarget="chart-exercises" popovertargetaction="hide"
                                    onclick={Callback::from(move |_| selected.set(choose.clone()))}>
                                    {exercise_icon(&name)}<span>{name}</span>
                                </button>
                            }
                        })}
                    </div>
                </div>
                if points.is_empty() {
                    <p class="progress-caption">{"No chartable sets for this exercise yet."}</p>
                } else {
                    <p class="progress-caption">{format!("{label} per day")}</p>
                    <div class="progress-plot" hidden={*unavailable}>
                        <canvas ref={canvas_ref} role="img" aria-label={format!("{label} by date for {exercise}")}></canvas>
                    </div>
                    if *unavailable {
                        <p class="progress-caption">{"The chart could not load. Values are available below."}</p>
                    }
                    <details class="progress-values" open={*unavailable}>
                        <summary>{"View logged values"}</summary>
                        <table>
                            <thead><tr><th scope="col">{"Date"}</th><th scope="col">{label}</th></tr></thead>
                            <tbody>{for points.iter().rev().map(|(date, _, value)| html! {
                                <tr key={date.clone()}><td><time datetime={date.clone()}>{date}</time></td><td>{format!("{value} {unit}")}</td></tr>
                            })}</tbody>
                        </table>
                    </details>
                }
            }
        </section>
    }
}
