// Petites fonctions de mise en forme des textes affichés (dates, saisons…).

import type { Season } from "./api";
import { parseDay } from "./days";

const LONG_DATE = new Intl.DateTimeFormat("fr-FR", {
  day: "numeric",
  month: "long",
  year: "numeric",
});
const DAY_TITLE = new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long" });
const WEEKDAY_SHORT = new Intl.DateTimeFormat("fr-FR", { weekday: "short" });
const DAY_MONTH_SHORT = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short" });
const MONTH_YEAR = new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" });

/** Met la première lettre en majuscule (« lundi » -> « Lundi »). */
export function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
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

/** « lundi 14 décembre » */
export function dayTitle(day: string): string {
  return DAY_TITLE.format(parseDay(day));
}

/** « lun. » */
export function weekdayShort(day: string): string {
  return WEEKDAY_SHORT.format(parseDay(day));
}

/** « 14 déc. » */
export function dayMonthShort(day: string): string {
  return DAY_MONTH_SHORT.format(parseDay(day));
}

/** « Décembre 2026 » */
export function monthTitle(day: string): string {
  return capitalize(MONTH_YEAR.format(parseDay(day)));
}

/** « 14 – 18 déc. », ou « 29 déc. – 2 janv. » quand la semaine change de mois. */
export function dayRange(first: string, last: string): string {
  if (first.slice(0, 7) === last.slice(0, 7)) {
    return `${parseDay(first).getDate()} – ${dayMonthShort(last)}`;
  }
  return `${dayMonthShort(first)} – ${dayMonthShort(last)}`;
}

/** « Jamais porté », « Porté aujourd'hui », « Porté il y a 3 semaines »… */
export function lastWornLabel(lastWornOn: string | null, today?: Date): string {
  if (!lastWornOn) return "Jamais porté";
  const when = relativeDay(lastWornOn, today); // « Hier », « Il y a 3 jours »…
  return `Porté ${when.charAt(0).toLowerCase()}${when.slice(1)}`;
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

/** « Porté 1 fois », « Porté 12 fois », « Jamais porté » (un look de la galerie). */
export function lookWearLabel(count: number): string {
  return count === 0 ? "Jamais porté" : `Porté ${count} fois`;
}

const DAY_MONTH = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "long" });

/** Le nom proposé pour un nouveau look : « Look du 15 décembre », « Look du 1er mai ». */
export function defaultLookName(day: string): string {
  const date = parseDay(day);
  const text = DAY_MONTH.format(date); // « 1 mai », « 15 décembre »
  return `Look du ${date.getDate() === 1 ? text.replace(/^1(?=\s)/, "1er") : text}`;
}

const SIZE = new Intl.NumberFormat("fr-FR", { maximumFractionDigits: 1 });

/** Une taille de fichier : « 850 Ko », « 2,4 Mo », « 1,2 Go ». */
export function fileSize(bytes: number): string {
  if (bytes < 1024 * 1024) return `${SIZE.format(Math.max(1, Math.round(bytes / 1024)))} Ko`;
  if (bytes < 1024 ** 3) return `${SIZE.format(bytes / 1024 ** 2)} Mo`;
  return `${SIZE.format(bytes / 1024 ** 3)} Go`;
}

/**
 * Une date et une heure ("2026-12-15 09:30", heure de l'ordinateur), dans une phrase :
 * « aujourd'hui à 9 h 30 », « hier à 18 h 05 », « le 3 décembre 2026 à 9 h 30 ».
 */
export function dateTimePhrase(dateTime: string, today: Date = new Date()): string {
  const day = dateTime.slice(0, 10);
  const [hours, minutes] = dateTime.slice(11, 16).split(":");
  const days = daysAgo(day, today);
  const when = days === 0 ? "aujourd'hui" : days === 1 ? "hier" : `le ${longDate(day)}`;
  return `${when} à ${Number(hours)} h ${minutes}`;
}

/** La même chose, seule sur sa ligne : « Aujourd'hui à 9 h 30 », « 3 décembre 2026 à 9 h 30 ». */
export function dateTimeLabel(dateTime: string, today: Date = new Date()): string {
  return capitalize(dateTimePhrase(dateTime, today).replace(/^le /, ""));
}

/** « il y a 3 jours » (en minuscules, pour la suite d'une phrase). */
export function relativeDayLower(day: string, today?: Date): string {
  const text = relativeDay(day, today);
  return text.charAt(0).toLowerCase() + text.slice(1);
}
