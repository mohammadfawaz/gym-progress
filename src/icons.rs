use yew::prelude::*;

#[derive(Clone, Copy)]
pub enum Icon {
    Barbell,
    Dumbbell,
    Cable,
    Machine,
    Bodyweight,
    History,
    Calendar,
    Clipboard,
    Add,
    Check,
    Edit,
    Trash,
    Copy,
    Sun,
    Moon,
}

impl Icon {
    pub fn render(self) -> Html {
        let shapes = match self {
            Self::Sun => html! {
                <><circle cx="12" cy="12" r="4" class="icon-fill"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19m0-14-1.5 1.5m-11 11L5 19"/></>
            },
            Self::Moon => {
                html! { <path class="icon-fill" d="M20.8 15A9 9 0 0 1 9 3.2 9 9 0 1 0 20.8 15Z"/> }
            }
            Self::Barbell => html! {
                <><path d="M2 12h20"/><rect x="4" y="7" width="3" height="10" rx="1" class="icon-fill"/><rect x="17" y="7" width="3" height="10" rx="1" class="icon-fill"/><path d="M9 9v6m6-6v6"/></>
            },
            Self::Dumbbell => html! {
                <><path d="m8 16 8-8M3 21l2-2M19 5l2-2"/><path class="icon-fill" d="m3 15 4-4 6 6-4 4zm8-8 4-4 6 6-4 4z"/></>
            },
            Self::Cable => html! {
                <><circle cx="12" cy="5" r="3" class="icon-fill"/><path d="M12 8v5m0 0-5 4m5-4 5 4"/><path class="icon-fill" d="m7 17-3 3m13-3 3 3"/><path d="M9 22h6"/></>
            },
            Self::Machine => html! {
                <><path d="M3 21h18M6 21V4h12v17M9 8h6"/><rect x="9" y="12" width="6" height="6" rx="1.3" class="icon-fill"/><path d="M12 8v4m-3 3h6"/></>
            },
            Self::Bodyweight => html! {
                <><circle cx="12" cy="5" r="2.3" class="icon-fill"/><path d="m4 8 8 2 8-2m-8 2v5m0 0-4 6m4-6 4 6"/></>
            },
            Self::History => html! {
                <><path d="M5 20V13m7 7V9m7 11V4" stroke-width="3.4"/><path d="M3 23h18" opacity=".45"/></>
            },
            Self::Calendar => html! {
                <><rect x="3" y="5" width="18" height="16" rx="3" class="icon-fill"/><path d="M7 3v4m10-4v4M3 10h18m-13 5h2m4 0h2"/></>
            },
            Self::Clipboard => html! {
                <><path class="icon-fill" d="M8 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"/><rect x="8" y="3" width="8" height="4" rx="1.5"/><path d="M8 12h8m-8 4h5"/></>
            },
            Self::Add => html! { <path d="M12 5v14M5 12h14"/> },
            Self::Check => html! { <path d="m5 12 4 4L19 6"/> },
            Self::Edit => html! { <path d="m4 16-1 5 5-1L20 8l-4-4L4 16zm10-10 4 4"/> },
            Self::Trash => html! { <path d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7"/> },
            Self::Copy => html! {
                <><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 4H6a2 2 0 0 0-2 2v10"/></>
            },
        };
        html! {
            <svg class="ui-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"
                aria-hidden="true" focusable="false">
                {shapes}
            </svg>
        }
    }
}

pub fn exercise_icon(name: &str) -> Html {
    let name = name.to_ascii_lowercase();
    let (icon, tone) =
        if name.contains("dumbbell") || name.contains("dumbell") || name.contains("kettlebell") {
            (Icon::Dumbbell, "tile-peach")
        } else if name.contains("cable") || name.contains("pulldown") || name.contains("cable pull")
        {
            (Icon::Cable, "tile-mint")
        } else if [
            "machine",
            "leg press",
            "seated row",
            "seated fl",
            "abductor",
            "assisted",
        ]
        .iter()
        .any(|term| name.contains(term))
        {
            (Icon::Machine, "tile-blue")
        } else if [
            "push-up",
            "pull-up",
            "chin-up",
            "leg raise",
            "sit up",
            "plank",
            "bodyweight",
        ]
        .iter()
        .any(|term| name.contains(term))
        {
            (Icon::Bodyweight, "tile-mint")
        } else {
            (Icon::Barbell, "tile-lilac")
        };
    tile(icon, tone)
}

pub fn tile(icon: Icon, tone: &'static str) -> Html {
    html! { <span class={classes!("icon-tile", tone)} aria-hidden="true">{icon.render()}</span> }
}
