// Point de départ de l'interface : c'est le premier fichier TypeScript exécuté.
import { mount } from "svelte";

// Styles communs à toute l'application (polices et couleurs).
import "./styles/fonts.css";
import "./styles/theme.css";

// Le composant principal (l'écran affiché).
import App from "./App.svelte";

// On « monte » le composant App dans la balise <div id="app"> de index.html.
const app = mount(App, { target: document.getElementById("app")! });

export default app;
