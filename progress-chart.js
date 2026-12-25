window.liftLogDrawProgress = (canvas, points, unit) => {
  const Chart = window.Chart;
  if (!Chart) return false;
  Chart.getChart(canvas)?.destroy();
  const style = getComputedStyle(canvas);
  const color = (name) => style.getPropertyValue(name).trim();
  const monthLabel = new Intl.DateTimeFormat(undefined, {
    month: "short",
    year: "2-digit",
    timeZone: "UTC",
  });
  const exactDate = new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeZone: "UTC",
  });
  const firstPoint = points[0].x;
  const lastPoint = points.at(-1).x;
  const padding = firstPoint === lastPoint ? 86400000 : 0;
  new Chart(canvas, {
    type: "line",
    data: {
      datasets: [
        {
          data: points,
          borderColor: color("--accent"),
          backgroundColor: color("--accent"),
          pointRadius: 3,
          pointStyle: "rect",
          pointHitRadius: 12,
          tension: 0,
        },
      ],
    },
    options: {
      responsive: true,
      maintainAspectRatio: false,
      animation: false,
      parsing: false,
      interaction: { intersect: false, mode: "nearest", axis: "x" },
      plugins: {
        legend: { display: false },
        tooltip: {
          callbacks: {
            title: ([point]) => exactDate.format(point.parsed.x),
            label: (point) => `${point.parsed.y} ${unit}`,
          },
        },
      },
      scales: {
        x: {
          type: "linear",
          min: firstPoint - padding,
          max: lastPoint + padding,
          grid: { display: false },
          afterBuildTicks(scale) {
            const first = new Date(firstPoint);
            const last = new Date(lastPoint);
            const count =
              (last.getUTCFullYear() - first.getUTCFullYear()) * 12 +
              last.getUTCMonth() -
              first.getUTCMonth() +
              1;
            const step = Math.max(
              1,
              Math.ceil(count / (scale.chart.width < 480 ? 3 : 5)),
            );
            const ticks = [];
            for (let offset = 0; offset < count; offset += step) {
              const start = Date.UTC(
                first.getUTCFullYear(),
                first.getUTCMonth() + offset,
              );
              ticks.push({ value: Math.max(start, firstPoint) });
            }
            scale.ticks = ticks;
          },
          ticks: {
            color: color("--muted"),
            callback: (value) => monthLabel.format(value),
          },
        },
        y: {
          beginAtZero: false,
          grid: { color: color("--line") },
          ticks: {
            color: color("--muted"),
            maxTicksLimit: 5,
            precision: unit === "reps" ? 0 : undefined,
          },
          title: { display: true, text: unit, color: color("--muted") },
        },
      },
    },
  });
  return true;
};

window.liftLogDestroyProgress = (canvas) =>
  window.Chart?.getChart(canvas)?.destroy();
