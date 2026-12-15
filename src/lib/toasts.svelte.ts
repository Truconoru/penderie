// Les petits messages temporaires en bas de l'écran (« Fiche enregistrée »…).
//
// Le fichier se termine par .svelte.ts : Svelte y autorise `$state`, ce qui
// permet de partager cette liste entre tous les écrans. Quand on y ajoute un
// message, le composant Toasts.svelte se redessine tout seul.

/** Un bouton dans le message (« Ouvrir le dossier », « Voir »…). */
export type ToastAction = { label: string; run: () => void };

export type Toast = { id: number; text: string; kind: "info" | "error"; action?: ToastAction };

export const toasts = $state<Toast[]>([]);

let nextId = 1;

export function showToast(text: string, kind: Toast["kind"] = "info", action?: ToastAction) {
  const id = nextId++;
  toasts.push({ id, text, kind, action });
  // Les erreurs, et les messages avec un bouton, restent un peu plus longtemps :
  // le temps de les lire, ou de cliquer.
  const delay = kind === "error" ? 7000 : action ? 6000 : 3500;
  setTimeout(() => dismissToast(id), delay);
}

export function dismissToast(id: number) {
  const index = toasts.findIndex((toast) => toast.id === id);
  if (index !== -1) toasts.splice(index, 1);
}
