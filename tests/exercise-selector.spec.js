const { test, expect } = require("@playwright/test");

const STORAGE_KEY = "lift-log-v1";
const AUTH_TOKEN_KEY = "lift-log-auth-token";
const AUTH_UID_KEY = "lift-log-auth-uid";
const THEME_KEY = "lift-log-theme-v2";

const exerciseCatalog = [
  { canonical_name: "Bench Press", aliases: ["Bench press"], sort_order: 1 },
  {
    canonical_name: "Barbell Squats",
    aliases: ["Squats", "Barbell squats"],
    sort_order: 2,
  },
  {
    canonical_name: "Dumbbell Overhead Press",
    aliases: ["Seated dumbbell overhead press"],
    sort_order: 3,
  },
];

function jsonResponse(payload, status = 200) {
  return {
    status,
    contentType: "application/json",
    body: JSON.stringify(payload),
  };
}

async function mockSupabase(page, options = {}) {
  const catalogRequests = [];
  const workoutRequests = [];
  const deleteRequests = [];
  const themeRequests = [];
  let workouts = [...(options.workouts ?? [])];

  await page.route("**/auth/v1/**", async (route) => {
    const url = new URL(route.request().url());
    if (
      route.request().method() === "POST" &&
      url.pathname.endsWith("/token") &&
      url.searchParams.get("grant_type") === "refresh_token"
    ) {
      await route.fulfill(
        jsonResponse(
          options.refreshAuth ?? {
            access_token: "refreshed-test-token",
            refresh_token: "refreshed-test-refresh",
            user: { id: "00000000-0000-0000-0000-000000000001" },
          },
        ),
      );
      return;
    }
    await route.fulfill(
      jsonResponse(
        {
          error: `Unhandled auth route: ${route.request().method()} ${url.pathname}`,
        },
        500,
      ),
    );
  });

  await page.route("**/rest/v1/**", async (route) => {
    const url = new URL(route.request().url());
    const { pathname } = url;
    const method = route.request().method();

    if (pathname.endsWith("/exercise_catalog")) {
      if (method === "GET") {
        await route.fulfill(jsonResponse(options.catalog ?? exerciseCatalog));
        return;
      }
      if (method === "POST") {
        catalogRequests.push(JSON.parse(route.request().postData() || "{}"));
        await route.fulfill(jsonResponse([], 201));
        return;
      }
    }

    if (pathname.endsWith("/user_settings")) {
      if (method === "GET") {
        await route.fulfill(
          jsonResponse(options.userSettings ?? [{ theme: "dark" }]),
        );
        return;
      }
      if (method === "POST") {
        themeRequests.push(JSON.parse(route.request().postData() || "{}"));
        await route.fulfill(jsonResponse([], 201));
        return;
      }
    }

    if (pathname.endsWith("/workouts")) {
      if (method === "GET") {
        await route.fulfill(jsonResponse(workouts));
        return;
      }
      if (method === "POST") {
        const workout = JSON.parse(route.request().postData() || "{}");
        workoutRequests.push(workout);
        const index = workouts.findIndex(
          (existing) => existing.id === workout.id,
        );
        if (index >= 0) workouts[index] = workout;
        else workouts.push(workout);
        await route.fulfill(jsonResponse([], 201));
        return;
      }
      if (method === "DELETE") {
        deleteRequests.push({ pathname, search: url.searchParams.toString() });
        const id = url.searchParams.get("id")?.replace(/^eq\./, "");
        workouts = workouts.filter((workout) => workout.id !== id);
        await route.fulfill(jsonResponse([], 200));
        return;
      }
    }

    await route.fulfill(
      jsonResponse({ error: `Unhandled route: ${method} ${pathname}` }, 500),
    );
  });

  await page.context().addInitScript(
    ({
      storageKey,
      tokenKey,
      uidKey,
      refreshKey,
      themeKey,
      tokenValue,
      uidValue,
      refreshValue,
      themeValue,
    }) => {
      if (tokenValue !== null && localStorage.getItem(tokenKey) === null) {
        localStorage.setItem(tokenKey, JSON.stringify(tokenValue));
      }
      if (uidValue !== null && localStorage.getItem(uidKey) === null) {
        localStorage.setItem(uidKey, JSON.stringify(uidValue));
      }
      if (refreshValue !== null && localStorage.getItem(refreshKey) === null) {
        localStorage.setItem(refreshKey, JSON.stringify(refreshValue));
      }
      if (themeValue === null) {
        localStorage.removeItem(themeKey);
      } else if (localStorage.getItem(themeKey) === null) {
        localStorage.setItem(themeKey, JSON.stringify(themeValue));
      }
    },
    {
      storageKey: STORAGE_KEY,
      tokenKey: AUTH_TOKEN_KEY,
      uidKey: AUTH_UID_KEY,
      refreshKey: "lift-log-auth-refresh",
      themeKey: THEME_KEY,
      tokenValue: options.token ?? "test-token",
      uidValue: options.uid ?? "00000000-0000-0000-0000-000000000001",
      refreshValue: options.refreshToken ?? null,
      themeValue: Object.prototype.hasOwnProperty.call(options, "initialTheme")
        ? options.initialTheme
        : null,
    },
  );

  return {
    catalogRequests,
    workoutRequests,
    deleteRequests,
    themeRequests,
  };
}

async function openWorkoutTab(page) {
  await page.getByRole("button", { name: "Workout", exact: true }).click();
  await expect(page.getByTestId("exercise-select")).toBeVisible();
}

async function openHistoryTab(page) {
  await page.getByRole("button", { name: "History" }).click();
  await expect(page.getByText("Workout history")).toBeVisible();
}

async function selectExistingExercise(page, name) {
  await page.getByTestId("exercise-select").click();
  await page
    .getByRole("dialog", { name: "Exercises" })
    .getByRole("button", { name, exact: true })
    .click();
}

async function addExercise(page, { name, weight, clicks = 0 }) {
  const weightInput = page.getByTestId("weight-input");
  await selectExistingExercise(page, name);
  if (weight !== undefined) {
    await weightInput.fill(String(weight));
  }
  const decrease = page.getByTestId("set-rep-decrease-1");
  for (let i = 0; i < clicks; i += 1) {
    await decrease.click();
  }
  await page.getByTestId("add-exercise-button").click();
}

test("loads the exercise catalog and defaults to a real exercise", async ({
  page,
}) => {
  await mockSupabase(page);

  await page.goto("/");
  const select = page.getByTestId("exercise-select");
  await expect(select).toBeVisible();
  await expect(select).toHaveText("Barbell Squats");
  await expect(page.getByRole("switch", { name: "Dark mode" })).toBeChecked();

  await select.click();
  const options = await page
    .getByRole("dialog")
    .getByRole("button")
    .allTextContents();
  expect(options).toEqual([
    "Barbell Squats",
    "Bench Press",
    "Dumbbell Overhead Press",
    "Create new exercise",
  ]);
  expect(options).not.toContain("Choose an exercise");
  await expect(page.getByRole("button", { name: "History" })).toBeVisible();
  await expect(page.getByText("Workout history")).not.toBeVisible();
});

test("restores a saved session and server theme on refresh", async ({
  page,
}) => {
  const { workoutRequests } = await mockSupabase(page, {
    refreshToken: "refresh-token-1",
    userSettings: [{ theme: "pink" }],
  });

  await page.goto("/");
  await expect(
    page.getByRole("switch", { name: "Dark mode" }),
  ).not.toBeChecked();

  await openWorkoutTab(page);
  await page.getByLabel("Date").fill("2026-08-09");
  await selectExistingExercise(page, "Bench Press");
  await page.getByTestId("weight-input").fill("185");
  await page.getByTestId("set-rep-decrease-1").click();
  await page.getByTestId("set-rep-decrease-1").click();
  await page.getByTestId("add-exercise-button").click();
  await page.getByRole("button", { name: "Log Workout" }).click();

  await expect(page.getByText("Workout saved to Supabase.")).toBeVisible();
  expect(workoutRequests).toContainEqual(
    expect.objectContaining({
      workout_date: "2026-08-09",
    }),
  );

  await page.reload();

  await expect(
    page.getByRole("switch", { name: "Dark mode" }),
  ).not.toBeChecked();
  await openHistoryTab(page);
  await expect(page.locator(".workout-list .history-exercise")).toContainText(
    "Bench Press",
  );
});

test("restores an in-progress workout after refresh", async ({ page }) => {
  await mockSupabase(page);

  await page.goto("/");
  await openWorkoutTab(page);
  await page.getByLabel("Date").fill("2026-09-17");
  await addExercise(page, {
    name: "Bench Press",
    weight: 185,
    clicks: 2,
  });

  await selectExistingExercise(page, "Barbell Squats");
  await page.getByTestId("weight-input").fill("225");
  await page.getByTestId("set-rep-decrease-1").click();

  await page.reload();

  await expect(page.getByLabel("Date")).toHaveValue("2026-09-17");
  await expect(page.locator(".exercise-entry")).toContainText("Bench Press");
  await expect(page.locator(".exercise-entry")).toContainText("185 lb");
  await expect(page.getByTestId("exercise-select")).toHaveText(
    "Barbell Squats",
  );
  await expect(page.getByTestId("weight-input")).toHaveValue("225");
  await expect(page.getByTestId("set-rep-1")).toContainText("9");
  await page.getByTestId("set-rep-increase-1").click();
  await expect(page.getByTestId("set-rep-1")).toHaveText("10");
});

test("switches workout history into its own tab", async ({ page }) => {
  await mockSupabase(page, {
    workouts: [
      {
        id: "seed-1",
        workout_date: "2026-07-30",
        note: "",
        exercises: [
          {
            name: "Cable Chest Press",
            weight: 160,
            unit: "lb",
            reps: "10, 10, 10",
            details: "",
          },
        ],
      },
    ],
  });

  await page.goto("/");

  await expect(page.getByText("Workout history")).not.toBeVisible();
  await page.getByRole("button", { name: "History" }).click();
  await expect(page.getByText("Workout history")).toBeVisible();
  await expect(page.locator(".workout-list .history-exercise")).toContainText(
    "Cable Chest Press",
  );
  await page.getByRole("button", { name: "Workout" }).click();
  await expect(page.getByTestId("exercise-select")).toBeVisible();
});

test("can add an existing exercise and then create a new one", async ({
  page,
}) => {
  const { catalogRequests } = await mockSupabase(page, {
    workouts: [],
  });

  await page.goto("/");

  const select = page.getByTestId("exercise-select");
  const weight = page.getByTestId("weight-input");
  const newExerciseName = page.getByTestId("new-exercise-name");
  const set1 = page.getByTestId("set-rep-decrease-1");
  const set2 = page.getByTestId("set-rep-decrease-2");

  await selectExistingExercise(page, "Bench Press");
  await weight.fill("185");
  await set1.click();
  await set1.click();
  await page.getByTestId("add-exercise-button").click();

  await expect(page.locator(".workout-form .exercise-entry")).toContainText(
    "Bench Press",
  );
  await expect(select).toHaveText("Bench Press");
  await selectExistingExercise(page, "Create new exercise");
  await expect(newExerciseName).toBeVisible();

  await newExerciseName.fill("Front Squat");
  await weight.fill("155");
  await set2.click();
  await set2.click();
  await page.getByTestId("add-exercise-button").click();

  await expect(
    page.locator(".workout-form .exercise-entry").last(),
  ).toContainText("Front Squat");
  await select.click();
  await expect(
    page.getByRole("dialog").getByRole("button", { name: "Front Squat" }),
  ).toBeVisible();
  await expect(catalogRequests).toContainEqual(
    expect.objectContaining({
      canonical_name: "Front Squat",
    }),
  );
});

test("keeps history sorted by date and edits replace the existing workout", async ({
  page,
}) => {
  await mockSupabase(page, {
    workouts: [
      {
        id: "seed-older",
        workout_date: "2026-07-10",
        note: "",
        exercises: [
          {
            name: "Bench Press",
            weight: 165,
            unit: "lb",
            reps: "8, 8, 8",
            details: "",
          },
        ],
      },
      {
        id: "seed-newer",
        workout_date: "2026-07-28",
        note: "",
        exercises: [
          {
            name: "Barbell Squats",
            weight: 155,
            unit: "lb",
            reps: "8, 8, 8",
            details: "",
          },
        ],
      },
    ],
  });

  await page.goto("/");
  await openHistoryTab(page);

  const cards = page.locator(".workout-list .workout-card");
  await expect(cards).toHaveCount(2);
  await expect(cards.nth(0).locator("time")).toHaveAttribute(
    "datetime",
    "2026-07-28",
  );
  await expect(cards.nth(1).locator("time")).toHaveAttribute(
    "datetime",
    "2026-07-10",
  );

  await cards.nth(1).getByRole("button", { name: "Edit" }).click();
  await page
    .locator(".exercise-entry")
    .getByRole("button", { name: "Edit" })
    .click();
  await expect(page.locator(".workout-form .exercise-entry")).toHaveCount(1);
  await expect(page.getByTestId("add-exercise-button")).toHaveAccessibleName(
    "Update Exercise",
  );
  await page.getByTestId("weight-input").fill("170");
  await page.getByTestId("add-exercise-button").click();
  await expect(page.locator(".workout-form .exercise-entry")).toHaveCount(1);
  await page.getByRole("button", { name: "Save Changes" }).click();

  await openHistoryTab(page);
  await expect(page.locator(".workout-list .workout-card")).toHaveCount(2);
  await expect(
    page.locator(".workout-list .workout-card").nth(0).locator("time"),
  ).toHaveAttribute("datetime", "2026-07-28");
  await expect(
    page.locator(".workout-list .workout-card").nth(1).locator("time"),
  ).toHaveAttribute("datetime", "2026-07-10");
  await expect(
    page.locator(".workout-list .workout-card").nth(1),
  ).toContainText("170 lb");
});

test("deletes a workout from the history and sends the delete request", async ({
  page,
}) => {
  const { deleteRequests } = await mockSupabase(page, {
    workouts: [
      {
        id: "seed-delete",
        workout_date: "2026-07-30",
        note: "",
        exercises: [
          {
            name: "Cable Chest Press",
            weight: 160,
            unit: "lb",
            reps: "10, 10, 10",
            details: "",
          },
        ],
      },
    ],
  });

  await page.goto("/");
  await openHistoryTab(page);
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: "Delete" }).click();

  await expect(page.getByText("Workout deleted.")).toBeVisible();
  await expect(page.getByText("No workouts yet.")).toBeVisible();
  expect(deleteRequests).toHaveLength(1);
  expect(deleteRequests[0].search).toContain("id=eq.seed-delete");
});

test("filters exercises even when workout history exists", async ({ page }) => {
  await mockSupabase(page, {
    workouts: [
      {
        id: "seed-repeat",
        workout_date: "2026-07-30",
        note: "Full body",
        exercises: [
          {
            name: "Bench Press",
            weight: 165,
            reps: "8, 8, 8",
            details: "Controlled",
          },
        ],
      },
    ],
  });

  await page.goto("/");
  await page.getByTestId("exercise-select").click();
  await page.getByTestId("exercise-search").fill("squat");
  await expect(page.getByRole("dialog").getByRole("button")).toHaveText([
    "Barbell Squats",
    "Create new exercise",
  ]);
  await page.getByTestId("exercise-search").press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();

  await expect(
    page.getByRole("button", { name: "Copy last workout" }),
  ).toHaveCount(0);
});

test("charts logged exercises by date and shows daily bests", async ({
  page,
}) => {
  const lift = (name, weight, reps) => ({ name, weight, reps, details: "" });
  await mockSupabase(page, {
    workouts: [
      {
        id: "later",
        workout_date: "2026-07-30",
        note: "",
        exercises: [
          lift("Bench Press", 175, "8, 8, 8"),
          lift("Bench Press", 165, "10, 10, 10"),
          lift("Push-ups", null, "12, 10, 9"),
        ],
      },
      {
        id: "earlier",
        workout_date: "2026-05-01",
        note: "",
        exercises: [lift("Bench Press", 155, "8, 8, 8")],
      },
    ],
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Charts", exact: true }).click();
  const plot = page.getByRole("img", {
    name: "Heaviest weight by date for Bench Press",
  });
  await expect(plot).toBeVisible();
  const ticks = await plot.evaluate((canvas) =>
    window.Chart.getChart(canvas).scales.x.ticks.map((tick) => tick.label),
  );
  expect(ticks.length).toBeGreaterThan(0);
  expect(ticks.every((label) => /^[A-Za-z]+ \d{2}$/.test(label))).toBe(true);
  await page.getByText("View logged values").click();
  await expect(page.getByRole("row").nth(1)).toContainText("175 lb");
  await expect(page.getByRole("row").nth(2)).toContainText("2026-05-01");
  await page.getByRole("button", { name: "Choose chart exercise" }).click();
  await page.getByRole("button", { name: "Push-ups", exact: true }).click();
  await expect(page.getByText("Most reps in a set per day")).toBeVisible();
  await expect(
    page.getByRole("img", { name: "Most reps in a set by date for Push-ups" }),
  ).toBeVisible();
  await expect(page.getByRole("row").nth(1)).toContainText("12 reps");
});

test("updates the draft muscle map and switches saved workouts in Charts", async ({
  page,
}) => {
  await mockSupabase(page, {
    workouts: [
      {
        id: "muscle-a",
        workout_date: "2026-12-05",
        note: "",
        exercises: [
          { name: "Bench Press", weight: 135, reps: "8, 8, 0", details: "" },
        ],
      },
      {
        id: "muscle-b",
        workout_date: "2026-11-28",
        note: "",
        exercises: [
          { name: "Barbell Squats", weight: 185, reps: "8, 8, 8", details: "" },
        ],
      },
    ],
  });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await addExercise(page, { name: "Bench Press", weight: 135 });
  await page.getByText("Muscles trained", { exact: true }).click();
  const draftMap = page.locator(".draft-muscles");
  await expect(draftMap.getByText("Chest", { exact: true })).toBeVisible();
  await expect(draftMap.getByText("2 direct", { exact: true })).toBeVisible();
  await addExercise(page, { name: "Barbell Squats", weight: 185 });
  await expect(draftMap.getByText("Quads", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Remove Barbell Squats" }).click();
  await expect(draftMap.getByText("Quads", { exact: true })).toHaveCount(0);
  await page.getByRole("button", { name: "Charts", exact: true }).click();
  const savedMap = page.locator(".saved-muscles");
  await expect(savedMap.getByText("Chest", { exact: true })).toBeVisible();
  await savedMap
    .getByRole("button", { name: "Choose workout for muscle map" })
    .click();
  await savedMap
    .getByRole("button", { name: /Nov 28.*Barbell Squats/ })
    .click();
  await expect(savedMap.getByText("Quads", { exact: true })).toBeVisible();
  await expect(savedMap.getByText("Chest", { exact: true })).toHaveCount(0);
});

test("shows workouts for the selected History calendar day", async ({
  page,
}) => {
  await mockSupabase(page, {
    workouts: [
      {
        id: "calendar-a",
        workout_date: "2026-12-05",
        note: "Upper body",
        exercises: [],
      },
      {
        id: "calendar-b",
        workout_date: "2026-12-05",
        note: "",
        exercises: [],
      },
      {
        id: "calendar-c",
        workout_date: "2026-11-28",
        note: "Full body",
        exercises: [],
      },
    ],
  });
  await page.setViewportSize({ width: 320, height: 740 });
  await page.goto("/");
  await openHistoryTab(page);
  await expect(page.locator(".workout-card")).toHaveCount(3);
  await expect(page.locator(".workout-card time")).toHaveCount(3);
  await expect(page.getByText(/\d+ exercises/)).toHaveCount(0);
  await page.getByRole("button", { name: "Calendar", exact: true }).click();
  await expect(
    page.getByRole("heading", { name: "December 2026" }),
  ).toBeVisible();
  await page.getByRole("button", { name: /Dec 5.*2 workouts/ }).click();
  await expect(page.locator(".workout-card")).toHaveCount(2);
  await expect(page.locator(".workout-card time")).toHaveCount(0);
  await expect(page.getByText(/\d+ exercises/)).toHaveCount(0);
  await page.getByRole("button", { name: /Dec 6.*0 workouts/ }).click();
  await expect(page.getByText("No workouts on this date.")).toBeVisible();
  await page.getByRole("button", { name: "Previous month" }).click();
  await expect(
    page.getByRole("heading", { name: "November 2026" }),
  ).toBeVisible();
  await page.getByRole("button", { name: /Nov 28.*1 workout/ }).click();
  await expect(page.locator(".workout-card")).toHaveText(/Full body/);
  await page.getByRole("button", { name: "List", exact: true }).click();
  await expect(page.locator(".workout-card")).toHaveCount(3);
});

test("switches between light and dark and syncs the preference", async ({
  page,
}) => {
  const { themeRequests } = await mockSupabase(page, {
    userSettings: [{ theme: "light" }],
    initialTheme: "dark",
  });

  await page.goto("/");

  const themeSwitch = page.getByRole("switch", { name: "Dark mode" });
  await expect(themeSwitch).not.toBeChecked();
  await themeSwitch.click();
  await expect(themeSwitch).toBeChecked();
  await expect(themeSwitch).toBeEnabled();
  expect(themeRequests).toContainEqual(
    expect.objectContaining({ theme: "dark" }),
  );
  await themeSwitch.press("Space");
  await expect(themeSwitch).not.toBeChecked();
  await expect(themeSwitch).toBeEnabled();
  expect(themeRequests).toContainEqual(
    expect.objectContaining({ theme: "light" }),
  );
});
