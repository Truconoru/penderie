// Petites fonctions de mise en forme des textes affichés (dates, saisons…).

import type { Season } from "./api";

const LONG_DATE = new Intl.DateTimeFormat("fr-FR", {
  day: "numeric",
  month: "long",
  year: "numeric",
});

/** Transforme "2026-12-14" en date locale (sans décalage de fuseau horaire). */
function parseDay(day: string): Date {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date);
}

/** Nombre de jours entre la date donnée et aujourd'hui. */
export function daysAgo(day: string, today: Date = new Date()): number {
  const midnight = new Date(today.getFullYear(), today.getMonth(), today.getDate());
  return Math.round((midnight.getTime() - parseDay(day).getTime()) / 86_400_000);
}

/** « 14 décembre 2026 » */
export function longDate(day: string): string {
  return LONG_DATE.format(parseDay(day));
}

/** « Aujourd'hui », « Hier », « Il y a 3 jours », « Il y a 2 mois »… */
export function relativeDay(day: string, today: Date = new Date()): string {
  const days = daysAgo(day, today);
  if (days <= 0) return "Aujourd'hui";
  if (days === 1) return "Hier";
  if (days < 7) return `Il y a ${days} jours`;
  if (days < 30) {
    const weeks = Math.round(days / 7);
    return weeks === 1 ? "Il y a 1 semaine" : `Il y a ${weeks} semaines`;
  }
  if (days < 365) return `Il y a ${Math.round(days / 30)} mois`;
  const years = Math.round(days / 365);
  return years === 1 ? "Il y a 1 an" : `Il y a ${years} ans`;
}

/** « 1 fois », « 14 fois », « Jamais porté ». */
export function wearCountLabel(count: number): string {
  if (count === 0) return "Jamais porté";
  return `${count} fois`;
}

/** « Toutes saisons », « Automne · Hiver », ou « Saison non précisée ». */
export function seasonsLabel(codes: string[], seasons: Season[], separator = " · "): string {
  if (codes.length === 0) return "Saison non précisée";
  if (seasons.length > 0 && codes.length === seasons.length) return "Toutes saisons";
  return seasons
    .filter((season) => codes.includes(season.code))
    .map((season) => season.label)
    .join(separator);
}

/** « 1 vêtement », « 11 vêtements ». */
export function plural(count: number, singular: string, pluralForm = `${singular}s`): string {
  return `${count} ${count > 1 ? pluralForm : singular}`;
}
