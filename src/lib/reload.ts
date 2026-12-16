// Recharger l'interface après un import ou une restauration.
//
// Les données ont changé d'un coup : plutôt que de prévenir chaque écran,
// on recharge la page, et tout repart des nouvelles données. Le message à
// montrer ensuite (« Données importées… ») est gardé le temps du rechargement
// dans le « sessionStorage » de la fenêtre, qui s'efface quand Penderie se ferme.

const KEY = "penderie-message";

export type Notice = {
  text: string;
  kind: "info" | "error";
  /** Proposer un bouton « Voir » vers l'écran « Tes données ». */
  showData?: boolean;
};

/** Recharge l'interface, puis affichera ce message. */
export function reloadWithNotice(notice: Notice) {
  try {
    sessionStorage.setItem(KEY, JSON.stringify(notice));
  } catch {
    // Sans sessionStorage, on recharge quand même (sans message).
  }
  location.reload();
}

/** Le message laissé avant le rechargement (une seule fois). */
export function takeNotice(): Notice | null {
  try {
    const saved = sessionStorage.getItem(KEY);
    sessionStorage.removeItem(KEY);
    return saved ? (JSON.parse(saved) as Notice) : null;
  } catch {
    return null;
  }
}
