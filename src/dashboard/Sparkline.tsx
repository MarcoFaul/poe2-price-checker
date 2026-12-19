interface Props {
  data: (number | null)[];
  trend: "up" | "down" | "flat";
}

const WIDTH = 84;
const HEIGHT = 24;

/** Tiny line chart of the 7-day price history; gaps in the data are skipped. */
export function Sparkline({ data, trend }: Props) {
  const points = data
    .map((value, index) => ({ value, index }))
    .filter((p): p is { value: number; index: number } => p.value != null);
  if (points.length < 2) return <svg className="sparkline" width={WIDTH} height={HEIGHT} />;

  const values = points.map((p) => p.value);
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const lastIndex = data.length - 1 || 1;
  const path = points
    .map((p, i) => {
      const x = (p.index / lastIndex) * (WIDTH - 2) + 1;
      const y = HEIGHT - 2 - ((p.value - min) / span) * (HEIGHT - 4);
      return `${i === 0 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(" ");

  return (
    <svg className={`sparkline ${trend}`} width={WIDTH} height={HEIGHT} aria-hidden="true">
      <path d={path} fill="none" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}
