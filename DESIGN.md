# Lift Log design

## Direction

Lift Log is a compact workout log. Use the hierarchy seen in [Yasir’s dashboard redesign](https://x.com/yasirahmadnoori/status/2136318444178198718): give the current task the clearest visual emphasis and use color where it carries meaning. The [Linear](https://getdesign.md/linear.app/design-md) and [Cal.com](https://getdesign.md/cal/design-md) references from [Awesome DESIGN.md](https://github.com/VoltAgent/awesome-design-md) inform the compact controls, surface hierarchy, and quiet calendar treatment.

The complete upstream collection is pinned at `vendor/awesome-design-md`. Run `git submodule update --init` after cloning. Use [Linear’s local reference](vendor/awesome-design-md/design-md/linear.app/DESIGN.md) for navigation and surface hierarchy and [Cal.com’s local reference](vendor/awesome-design-md/design-md/cal/DESIGN.md) for date and field controls. This file governs Lift Log where the references differ. The app implements those rules in `styles.css` and the Rust views.

## Visual rules

- Use DM Sans, a modest heading scale, and tabular figures for weights and reps.
- Keep page, panel, and control surfaces distinct with thin borders. Use lilac for focus, navigation selection, and chart data. Reserve red for destructive actions.
- Use pills for primary actions and navigation. Use smaller radii for cards and fields. Keep exercise icons as quick identifiers.
- Keep supporting copy short. Give icon-only actions accessible names.

## Workout layout

- Put one session-wide date control above the editor and review. Use a calendar icon and a readable date. Show “Today” only for the current local date.
- Keep the exercise picker, weight, and reps together. Keep each draft exercise on one row with its load, reps, and actions.
- Use two panels on wide screens and stack them on phones. Keep mobile navigation at the bottom.
- History leads with the session date. Charts use a straight line, sparse month labels, and exact values on demand.

## Review checklist

- Delete duplicated headings, badges, and helper text. Keep controls together with the data they change.
- Remove decorative borders and gradients. Keep selection states compact and stable.
- Check keyboard navigation and narrow layouts. Give actions clear names and reserve red for removal.

References: [Gökhan’s UI critique](https://x.com/gkurttech/status/2136014514784989589) and [Grant Evans’s UI checklist](https://x.com/gwevans6/status/2135441238375489556).
