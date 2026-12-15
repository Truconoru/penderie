// Les jours du planning : petits calculs sur les dates.
//
// Un jour s'écrit "AAAA-MM-JJ" (ex. "2026-12-14"), comme côté Rust
// (src-tauri/src/dates.rs). Toutes les dates sont « locales » : celles du
// fuseau horaire de l'ordinateur.

/** "2026-12-14" -> la date locale correspondante, à minuit. */
export function parseDay(day: string): Date {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date);
}

/** Une date -> "2026-12-14". */
export function toDay(date: Date): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** Aujourd'hui, selon l'horloge de l'ordinateur. */
export function todayDay(): string {
  return toDay(new Date());
}

/** Le jour décalé de `count` jours (nombre négatif : vers le passé). */
export function addDays(day: string, count: number): string {
  const date = parseDay(day);
  // `setDate` gère les fins de mois : le 31 décembre + 1 jour = le 1er janvier.
  date.setDate(date.getDate() + count);
  return toDay(date);
}

/** Le lundi de la semaine du jour donné. */
export function mondayOf(day: string): string {
  // getDay() : dimanche = 0, lundi = 1… On compte plutôt à partir du lundi.
  const daysSinceMonday = (parseDay(day).getDay() + 6) % 7;
  return addDays(day, -daysSinceMonday);
}

/** Le premier jour du mois, décalé de `count` mois. */
export function addMonths(day: string, count: number): string {
  const date = parseDay(day);
  return toDay(new Date(date.getFullYear(), date.getMonth() + count, 1));
}

/** Vrai pour le samedi et le dimanche. */
export function isWeekend(day: string): boolean {
  const weekday = parseDay(day).getDay();
  return weekday === 0 || weekday === 6;
}
