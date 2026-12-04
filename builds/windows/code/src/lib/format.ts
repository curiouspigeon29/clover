export function formatLastLaunched(iso: string | null): string {
  if (!iso) {
    return "Never launched";
  }

  const then = Date.parse(iso);
  if (Number.isNaN(then)) {
    return "Never launched";
  }

  const delta = Date.now() - then;
  const minute = 60_000;
  const hour = 60 * minute;
  const day = 24 * hour;

  if (delta < minute) {
    return "Just now";
  }
  if (delta < hour) {
    const mins = Math.floor(delta / minute);
    return `${mins}m ago`;
  }
  if (delta < day) {
    const hours = Math.floor(delta / hour);
    return `${hours}h ago`;
  }
  if (delta < 7 * day) {
    const days = Math.floor(delta / day);
    return days === 1 ? "Yesterday" : `${days}d ago`;
  }

  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
  }).format(new Date(then));
}
