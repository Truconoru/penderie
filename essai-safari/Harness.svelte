<!-- TEMPORAIRE (branche essai-safari) : les vraies cartes de Penderie, avec de fausses données. -->
<script lang="ts">
  import GarmentCard from "../src/screens/wardrobe/GarmentCard.svelte";
  import LookCard from "../src/screens/gallery/LookCard.svelte";
  import MoodboardCard from "../src/screens/gallery/MoodboardCard.svelte";
  import GarmentPicker from "../src/screens/outfits/GarmentPicker.svelte";
  import type { Garment, Look, LookPiece, Moodboard } from "../src/lib/api";
  import tshirt from "../src-tauri/samples/t-shirt-blanc.png";
  import chemise from "../src-tauri/samples/chemise-en-jean.png";
  import pull from "../src-tauri/samples/pull-col-roule.png";
  import jean from "../src-tauri/samples/jean-brut.png";
  import chino from "../src-tauri/samples/chino-kaki.png";
  import baskets from "../src-tauri/samples/baskets-blanches.png";
  import trench from "../src-tauri/samples/trench-beige.png";
  import sac from "../src-tauri/samples/sac-cuir-camel.png";

  const choice = new URLSearchParams(location.search).get("vue") === "choix";

  type Photo = { url: string; width: number; height: number };
  const photos: Record<string, Photo> = {
    tshirt: { url: tshirt, width: 506, height: 494 },
    chemise: { url: chemise, width: 510, height: 518 },
    pull: { url: pull, width: 522, height: 525 },
    jean: { url: jean, width: 306, height: 569 },
    chino: { url: chino, width: 280, height: 551 },
    baskets: { url: baskets, width: 569, height: 356 },
    trench: { url: trench, width: 504, height: 581 },
    sac: { url: sac, width: 416, height: 449 },
  };

  function garment(id: number, key: string, name: string, category: string, hex: string, seasons: string[]): Garment {
    return {
      id, name, category, brand: null, colorName: "Couleur", colorHex: hex, seasons, tags: [],
      photoPath: photos[key].url, wearCount: 3, lastWornOn: "2026-12-10", isSample: true, createdAt: "2026-12-01",
    };
  }

  const garments = [
    garment(1, "tshirt", "T-shirt blanc", "top", "#f1eee6", ["spring", "summer"]),
    garment(2, "chemise", "Chemise en jean", "top", "#4a6a8f", ["spring", "autumn", "winter"]),
    garment(3, "pull", "Pull col roulé", "top", "#2f5d4f", ["autumn", "winter"]),
    garment(4, "jean", "Jean brut", "bottom", "#1f2a44", []),
    garment(5, "chino", "Chino kaki", "bottom", "#7c7a45", ["spring", "summer"]),
    garment(6, "baskets", "Baskets blanches", "shoes", "#efefea", []),
    garment(7, "trench", "Trench beige", "outerwear", "#c9b48f", ["spring", "autumn"]),
    garment(8, "sac", "Sac en cuir camel", "accessory", "#a8743f", []),
  ];
  const keys = ["tshirt", "chemise", "pull", "jean", "chino", "baskets", "trench", "sac"];

  function piece(id: number, slot: string): LookPiece {
    const item = garments[id - 1];
    const photo = photos[keys[id - 1]];
    return {
      garmentId: id, slot, name: item.name, colorHex: item.colorHex, photoPath: photo.url,
      photoWidth: photo.width, photoHeight: photo.height,
    };
  }

  function look(id: number, name: string, pieces: LookPiece[]): Look {
    return {
      id, outfitId: id, name, isFavorite: id === 1, isSample: true, occasions: ["office"], moodboardIds: [1],
      pieces, wearCount: id, lastWornOn: "2026-12-10", nextPlannedOn: null, createdAt: "2026-12-01",
    };
  }

  const looks = [
    look(1, "Bureau chic", [piece(7, "outerwear"), piece(2, "top"), piece(5, "bottom"), piece(6, "shoes")]),
    look(2, "Week-end", [piece(1, "top"), piece(4, "bottom"), piece(6, "shoes"), piece(8, "accessory")]),
  ];
  const moodboard: Moodboard = { id: 1, name: "Envies d'hiver", lookIds: [1, 2], isSample: true, createdAt: "2026-12-01" };
  const noop = () => {};
</script>

{#if choice}
  <GarmentPicker
    title="Changer le haut"
    garments={garments.slice(0, 3)}
    season="autumn"
    seasonLabel="Automne"
    currentId={2}
    emptyText="Aucun haut."
    clearLabel="Vider l'emplacement"
    onchoose={noop}
    onclear={noop}
    onclose={noop}
  />
{:else}
  <div class="zones">
    <section data-zone="garde-robe" class="wardrobe">
      <ul class="grid">
        {#each garments.slice(0, 4) as item (item.id)}
          <li>
            <GarmentCard garment={item} categoryLabel="Haut" seasonText="Printemps · Été" selected={item.id === 1} onselect={noop} />
          </li>
        {/each}
      </ul>
    </section>
    <section data-zone="galerie" class="gallery">
      <ul class="grid">
        {#each looks as item (item.id)}
          <li>
            <LookCard look={item} occasionText="Bureau" selected={false} onselect={noop} ontogglefavorite={noop} />
          </li>
        {/each}
      </ul>
    </section>
    <section data-zone="moodboards" class="boards">
      <MoodboardCard {moodboard} {looks} onopen={noop} />
    </section>
  </div>
{/if}

<style>
  .zones {
    display: flex;
    gap: 24px;
    align-items: flex-start;
    margin: 12px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(172px, 1fr));
    gap: 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .wardrobe {
    width: 380px;
  }

  .gallery {
    width: 400px;
  }

  .boards {
    width: 220px;
  }
</style>
