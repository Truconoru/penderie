// Les petits messages temporaires en bas de l'écran (« Fiche enregistrée »…).
//
// Le fichier se termine par .svelte.ts : Svelte y autorise `$state`, ce qui
// permet de partager cette liste entre tous les écrans. Quand on y ajoute un
// message, le composant Toasts.svelte se redessine tout seul.

export type Toast = { id: number; text: string; kind: "info" | "error" };

export const toasts = $state<Toast[]>([]);

let nextId = 1;

export function showToast(text: string, kind: Toast["kind"] = "info") {
  const id = nextId++;
  toasts.push({ id, text, kind });
  // Les erreurs restent un peu plus longtemps, pour avoir le temps de les lire.
  setTimeout(() => dismissToast(id), kind === "error" ? 7000 : 3500);
}

export function dismissToast(id: number) {
  const index = toasts.findIndex((toast) => toast.id === id);
  if (index !== -1) toasts.splice(index, 1);
}
