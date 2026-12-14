# Le modèle de détourage : u2netp

Ce dossier contient le « modèle d'IA » qui retire le fond des photos de vêtements.
Il est intégré à l'exécutable de Penderie au moment de la compilation
(voir `src/scan/cutout.rs`) : rien n'est téléchargé quand l'application tourne.

| | |
|---|---|
| Fichier | `u2netp.onnx` (4 574 861 octets, soit 4,6 Mo) |
| Empreinte SHA-256 | `309c8469258dda742793dce0ebea8e6dd393174f89934733ecc8b14c76f4ddd8` |
| Modèle | U²-Net, version légère « u2netp » |
| Auteurs | Xuebin Qin, Zichen Zhang, Chenyang Huang, Masood Dehghan, Osmar R. Zaiane, Martin Jagersand (université de l'Alberta), article « U²-Net: Going Deeper with Nested U-Structure for Salient Object Detection », 2020 |
| Source | <https://github.com/xuebinqin/U-2-Net> |
| Licence | **Apache 2.0** (texte complet : `LICENCE-u2netp-Apache-2.0.txt`) |
| Conversion au format ONNX | projet rembg de Daniel Gatis (licence MIT), fichier publié à l'adresse <https://github.com/danielgatis/rembg/releases/download/v0.0.0/u2netp.onnx> |
| Modifications | aucune : le fichier est utilisé tel quel |

## Ce que la licence Apache 2.0 permet

- utiliser le modèle gratuitement, y compris pour un usage commercial ;
- le copier et le redistribuer (par exemple dans le zip de Penderie) ;
- le modifier.

En échange, il faut joindre le texte de la licence (fait : `LICENCE-u2netp-Apache-2.0.txt`)
et signaler les modifications éventuelles (il n'y en a pas).

## Sur quelles photos a-t-il appris ?

Les auteurs l'ont entraîné sur **DUTS-TR**, un jeu de 10 553 photos rassemblé par des
chercheurs pour apprendre à repérer « l'objet principal » d'une image. Ces photos
ne sont pas dans le modèle : il n'en garde que ce qu'il a appris (des millions de
nombres). La licence Apache 2.0 couvre le modèle lui-même.

## Pourquoi celui-là ?

Il a été comparé à IS-Net (179 Mo) sur 36 vraies photos de vêtements : résultats très
proches, mais u2netp est 40 fois plus léger et 5 fois plus rapide. D'autres modèles connus
ont été écartés : RMBG (BRIA) est « non commercial » (usage gratuit seulement hors de
toute activité commerciale, licence payante sinon), et BiRefNet est bien plus lourd.
Le détail est expliqué dans `docs/COMPRENDRE_LE_PROJET.md`, section 5.
