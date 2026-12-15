# Images des vêtements d'exemple

Ces 13 images servent aux vêtements d'exemple de l'écran Garde-robe
(voir `src/samples.rs`). Elles sont copiées **dans l'exécutable** au moment
de la compilation, puis écrites dans `data/photos/` quand on charge les exemples.

- `*.png` : les images utilisées par l'application (fond transparent,
  640 pixels au plus). Depuis l'étape 5, elles sont recadrées au plus près du
  vêtement, avec une marge de 3 % : exactement comme une photo numérisée, pour
  que la « mise à plat » de la galerie les place à la bonne taille.
- `sources/*.svg` : les dessins d'origine, faits à la main pour ce projet
  (aucune image téléchargée, aucune marque). Ils ont été convertis en PNG,
  puis compressés avec pngquant pour alléger l'application (2,7 Mo → 0,35 Mo).
- Le manteau et le pantalon en velours ont été ajoutés à l'étape 4, pour que
  « Surprends-moi » ait du choix en hiver.
