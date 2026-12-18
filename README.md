# contrib-widget

Widget de bureau Windows qui affiche le calendrier de contributions GitHub du compte associé au jeton. Écrit en Rust avec egui.

![Le widget en style classique (à gauche) et en verre liquide (à droite)](docs/styles.png)

*Classique à gauche, verre liquide à droite. Données de démonstration.*

- Panneau posé sous les fenêtres, sans bordure ni entrée dans la barre des tâches
- Deux styles : **Classique** (panneau translucide) ou **Verre liquide** (le fond d'écran derrière le widget, flouté et déformé sur les bords, même s'il est animé)
- Six couleurs : violet, bleu nuit, vert, rose, ambre, graphite
- La hauteur règle la taille des cases, la largeur le nombre de semaines (1 à 53)
- Rafraîchissement toutes les 30 min ; en cas d'échec, nouvel essai après 1, 2, 4… min (plafond 30 min)
- Menu (clic droit sur le widget ou sur l'icône de notification) : afficher/masquer, rafraîchir, style, couleur, verrouiller la position, démarrer avec Windows

**Disposition magnétique** (activée par défaut, réglable depuis le hub) : quand on déplace le widget, il se colle aux bords de l'écran et aux autres widgets, avec un écart de 12 px, et s'aligne sur leurs bords. Il suffit de continuer à tirer pour le décoller. Quand un widget change de taille, ses voisins collés à droite ou en dessous se décalent avec lui au lieu d'être recouverts, et reviennent quand il rapetisse.

![Les six couleurs : violet, bleu nuit, vert, rose, ambre, graphite](docs/themes.png)

### Verre liquide

Windows n'applique aucun flou à une fenêtre de bureau inactive : le widget fait donc l'effet lui-même. Un petit processus auxiliaire capture la zone derrière le widget environ 10 fois par seconde, et le widget la floute. Coût mesuré : environ 0,2 % du processeur quand le widget est visible, 0 % quand il est masqué ou entièrement recouvert par une fenêtre.

En verre liquide, le widget est exclu des captures d'écran (sinon il se capturerait lui-même) : passer en **Classique** pour le photographier.

## Installer

Télécharge **`Contributions-Setup-<version>.exe`** depuis la page [Releases](https://github.com/ANome1/Github_widget/releases/latest), puis double-clique dessus : assistant classique, sans droits administrateur, avec une case « Démarrer avec Windows ». L'appli s'installe dans `%LOCALAPPDATA%\Programs\Contributions` et apparaît dans le menu Démarrer.

Pour désinstaller : **Paramètres → Applications → Contributions → Désinstaller**, ou le raccourci « Désinstaller Contributions » du menu Démarrer. Le désinstalleur ferme le widget, retire le démarrage automatique et propose de supprimer aussi les réglages et le jeton.

### Fabriquer l'installeur

Prérequis : Rust, Build Tools Visual Studio (outils C++), [Inno Setup 6](https://jrsoftware.org/isinfo.php).

Double-clique sur `installer\build-setup.cmd` : il compile en release et produit `dist\Contributions-Setup-<version>.exe`. La version vient uniquement de `Cargo.toml`.

## Jeton

Au premier lancement, le widget demande un *fine-grained personal access token* (accès en lecture aux dépôts publics, aucune autre permission). Il est stocké dans le Gestionnaire d'identifiants Windows, jamais sur disque. Un jeton refusé ou expiré est supprimé et redemandé.

## Fichiers

| Emplacement | Contenu |
|---|---|
| `%APPDATA%\contrib-widget\config.json` | position, taille, verrou |
| `%LOCALAPPDATA%\contrib-widget\widget.log` | erreurs (réseau, coffre, config), sans le jeton |

## Développer

```powershell
cargo run                          # avec ton jeton
$env:CONTRIB_DEMO=1; cargo run     # données factices, sans réseau
cargo test
cargo run --release --example screenshots   # régénère docs/styles.png et docs/themes.png (marche aussi sous Linux)
```

La capture du README ne vient pas d'une vraie capture d'écran : `examples/screenshots.rs` fait tourner le vrai code de dessin (`src/render.rs`) hors écran, sur le calendrier de démonstration, sur un fond uni.

L'icône (`assets/icon.ico`) est générée par `python assets/gen_icon.py assets/icon.ico`.
