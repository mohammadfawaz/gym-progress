use std::collections::BTreeMap;

use wasm_bindgen::JsValue;
use yew::prelude::*;

use crate::{display_date, history_view, models::Workout, today_string};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

fn month_index(date: &str) -> Option<i32> {
    let (year, rest) = date.split_once('-')?;
    let (month, _) = rest.split_once('-')?;
    let year: i32 = year.parse().ok()?;
    let month: i32 = month.parse().ok()?;
    (1..=12).contains(&month).then_some(year * 12 + month - 1)
}

fn first_of_month(index: i32) -> String {
    format!(
        "{:04}-{:02}-01",
        index.div_euclid(12),
        index.rem_euclid(12) + 1
    )
}

#[derive(Properties, PartialEq)]
pub(crate) struct HistoryProps {
    pub workouts: Vec<Workout>,
    pub on_edit: Callback<Workout>,
    pub on_delete: Callback<String>,
}

#[function_component(WorkoutHistory)]
pub(crate) fn workout_history(props: &HistoryProps) -> Html {
    let calendar = use_state(|| false);
    let month = use_state(|| None::<i32>);
    let selected = use_state(|| None::<String>);
    let today = today_string();
    let mut counts = BTreeMap::new();
    for workout in &props.workouts {
        *counts.entry(workout.date.as_str()).or_insert(0usize) += 1;
    }
    let current_month = month.unwrap_or_else(|| {
        counts
            .keys()
            .rev()
            .find_map(|date| month_index(date))
            .or_else(|| month_index(&today))
            .unwrap_or(0)
    });
    let first_day = first_of_month(current_month);
    let start = js_sys::Date::parse(&format!("{first_day}T00:00:00Z"));
    let next = js_sys::Date::parse(&format!("{}T00:00:00Z", first_of_month(current_month + 1)));
    let weekday = js_sys::Date::new(&JsValue::from_f64(start)).get_utc_day();
    let days = ((next - start) / 86_400_000.0) as u32;
    let change_month = |offset| {
        let month = month.clone();
        let selected = selected.clone();
        Callback::from(move |_| {
            month.set(Some(current_month + offset));
            selected.set(None);
        })
    };
    let set_view = |enabled| {
        let calendar = calendar.clone();
        Callback::from(move |_| calendar.set(enabled))
    };
    let day_workouts: Vec<_> = props
        .workouts
        .iter()
        .filter(|workout| selected.as_ref() == Some(&workout.date))
        .cloned()
        .collect();

    html! {
        <>
            <div class="section-heading history-heading">
                <h2>{"Workout history"}</h2>
                <div class="history-mode" role="group" aria-label="History view">
                    <button type="button" aria-pressed={(!*calendar).to_string()} onclick={set_view(false)}>{"List"}</button>
                    <button type="button" aria-pressed={calendar.to_string()} onclick={set_view(true)}>{"Calendar"}</button>
                </div>
            </div>
            if *calendar {
                <section class="history-calendar" aria-label="Workout calendar">
                    <div class="calendar-month">
                        <button type="button" aria-label="Previous month" onclick={change_month(-1)}>{"‹"}</button>
                        <h3 aria-live="polite">{format!("{} {}", MONTHS[current_month.rem_euclid(12) as usize], current_month.div_euclid(12))}</h3>
                        <button type="button" aria-label="Next month" onclick={change_month(1)}>{"›"}</button>
                    </div>
                    <div class="calendar-days">
                        {for ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].iter().map(|label| html! {
                            <span class="calendar-weekday">{label}</span>
                        })}
                        {for (0..weekday).map(|_| html! { <span aria-hidden="true"></span> })}
                        {for (1..=days).map(|day| {
                            let date = format!("{:04}-{:02}-{day:02}", current_month.div_euclid(12), current_month.rem_euclid(12) + 1);
                            let count = counts.get(date.as_str()).copied().unwrap_or(0);
                            let pressed = selected.as_ref() == Some(&date);
                            let is_today = today == date;
                            let label = format!("{}, {count} {}", display_date(&date, false), if count == 1 { "workout" } else { "workouts" });
                            let selected = selected.clone();
                            html! {
                                <button key={date.clone()} type="button" class={classes!("calendar-day", (count > 0).then_some("has-workouts"))}
                                    aria-label={label} aria-current={is_today.then_some("date")} aria-pressed={pressed.to_string()}
                                    onclick={Callback::from(move |_| selected.set(Some(date.clone())))}>
                                    {day}<span aria-hidden="true"></span>
                                </button>
                            }
                        })}
                    </div>
                </section>
                if let Some(date) = selected.as_ref() {
                    <section class="calendar-workouts" aria-label="Workouts on selected date">
                        <h3>{display_date(date, false)}</h3>
                        if day_workouts.is_empty() {
                            <p class="subtle">{"No workouts on this date."}</p>
                        } else {
                            {history_view(&day_workouts, false, props.on_edit.clone(), props.on_delete.clone())}
                        }
                    </section>
                }
            } else {
                {history_view(&props.workouts, true, props.on_edit.clone(), props.on_delete.clone())}
            }
        </>
    }
}
