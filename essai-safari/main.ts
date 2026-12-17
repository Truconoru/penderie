// TEMPORAIRE (branche essai-safari).
import { mount } from "svelte";
import "../src/styles/fonts.css";
import "../src/styles/theme.css";
import Harness from "./Harness.svelte";

mount(Harness, { target: document.getElementById("app")! });

/** Largeur et hauteur arrondies d'un élément. */
function size(element: Element | null) {
  if (!element) return null;
  const box = element.getBoundingClientRect();
  return `${Math.round(box.width)} x ${Math.round(box.height)}`;
}

/** Attend les polices et les images (3 secondes au plus), puis mesure. */
async function measure() {
  await document.fonts.ready;
  const images = [...document.images].filter((image) => !image.complete);
  await Promise.race([
    Promise.all(images.map((image) => new Promise((done) => image.addEventListener("load", done, { once: true })))),
    new Promise((done) => setTimeout(done, 3000)),
  ]);
  const button = document.createElement("button");
  document.body.append(button);
  const style = getComputedStyle(button);
  const results = {
    navigateur: navigator.userAgent,
    bouton_par_defaut: { display: style.display, alignItems: style.alignItems, appearance: style.appearance },
    essais_simples: Object.fromEntries(
      [...document.querySelectorAll("#raw > *")].map((card) => [card.id, size(card.querySelector(".x-photo"))]),
    ),
    garde_robe: [...document.querySelectorAll('[data-zone="garde-robe"] .photo')].map(size),
    galerie: [...document.querySelectorAll('[data-zone="galerie"] .flatlay')].map(size),
    moodboard: [...document.querySelectorAll('[data-zone="moodboards"] .cover')].map(size),
    choix: [...document.querySelectorAll("dialog .photo")].map(size),
    images_chargees: [...document.images].filter((image) => image.complete && image.naturalWidth > 0).length,
    images: document.images.length,
  };
  button.remove();
  (window as unknown as { __results: unknown }).__results = results;
  const output = document.createElement("pre");
  output.id = "resultats";
  output.textContent = JSON.stringify(results, null, 2);
  document.body.append(output);
}

void measure();
