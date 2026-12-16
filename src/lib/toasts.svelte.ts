// Les petits messages temporaires en bas de l'écran (« Fiche enregistrée »…).
//
// Le fichier se termine par .svelte.ts : Svelte y autorise `$state`, ce qui
// permet de partager cette liste entre tous les écrans. Quand on y ajoute un
// message, le composant Toasts.svelte se redessine tout seul.

/** Un bouton dans le message (« Ouvrir le dossier », « Voir »…). */
export type ToastAction = { label: string; run: () => void };

export type Toast = { id: number; text: string; kind: "info" | "error"; action?: ToastAction };

export const toasts = $state<Toast[]>([]);

/**
 * Le compte à rebours d'un message. Il s'arrête tant que quelque chose
 * « retient » le message : la souris posée dessus, ou un de ses boutons
 * choisi au clavier (les deux peuvent arriver en même temps).
 */
type Countdown = {
  timer: ReturnType<typeof setTimeout> | null; // null = en pause
  remaining: number; // millisecondes restantes
  startedAt: number;
  holds: number; // combien de choses retiennent le message
};

const countdowns = new Map<number, Countdown>();

let nextId = 1;

export function showToast(text: string, kind: Toast["kind"] = "info", action?: ToastAction) {
  const id = nextId++;
  toasts.push({ id, text, kind, action });
  countdowns.set(id, {
    timer: null,
    remaining: displayTime(text, kind, action),
    startedAt: 0,
    holds: 0,
  });
  start(id);
}

/**
 * Combien de temps le message reste affiché. Les erreurs, et les messages
 * avec un bouton, restent plus longtemps : le temps de les lire, ou de
 * cliquer. Un long message reste aussi plus longtemps (60 ms par lettre,
 * de quoi lire sans se presser).
 */
function displayTime(text: string, kind: Toast["kind"], action?: ToastAction): number {
  const minimum = kind === "error" ? 7000 : action ? 6000 : 3500;
  const reading = text.length * 60 + (action ? 2000 : 0);
  return Math.max(minimum, reading);
}

/** La souris arrive sur le message, ou un de ses boutons est choisi au clavier. */
export function pauseToast(id: number) {
  const countdown = countdowns.get(id);
  if (!countdown) return;
  countdown.holds += 1;
  if (countdown.timer === null) return; // déjà en pause
  clearTimeout(countdown.timer);
  countdown.timer = null;
  countdown.remaining -= Date.now() - countdown.startedAt;
}

/** La souris s'en va, ou le clavier passe ailleurs. */
export function resumeToast(id: number) {
  const countdown = countdowns.get(id);
  if (!countdown) return;
  countdown.holds = Math.max(0, countdown.holds - 1);
  if (countdown.holds === 0) start(id);
}

/** Lance (ou relance) le compte à rebours là où il s'était arrêté, avec au
 *  moins 2 secondes pour réagir. */
function start(id: number) {
  const countdown = countdowns.get(id);
  if (!countdown || countdown.timer !== null) return;
  countdown.startedAt = Date.now();
  countdown.timer = setTimeout(() => dismissToast(id), Math.max(countdown.remaining, 2000));
}

export function dismissToast(id: number) {
  const countdown = countdowns.get(id);
  if (countdown?.timer) clearTimeout(countdown.timer);
  countdowns.delete(id);
  const index = toasts.findIndex((toast) => toast.id === id);
  if (index !== -1) toasts.splice(index, 1);
}
