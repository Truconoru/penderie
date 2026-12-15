# Images des vêtements d'exemple

Ces 13 images servent aux vêtements d'exemple de l'écran Garde-robe
(voir `src/samples.rs`). Elles sont copiées **dans l'exécutable** au moment
de la compilation, puis écrites dans `data/photos/` quand on charge les exemples.

- `*.png` : les images utilisées par l'application (640 × 640 pixels, fond
  transparent, comme une photo détourée).
- `sources/*.svg` : les dessins d'origine, faits à la main pour ce projet
  (aucune image téléchargée, aucune marque). Ils ont été convertis en PNG,
  puis compressés avec pngquant pour alléger l'application (2,7 Mo → 0,36 Mo).
- Le manteau et le pantalon en velours ont été ajoutés à l'étape 4, pour que
  « Surprends-moi » ait du choix en hiver.
