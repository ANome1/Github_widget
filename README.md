# contrib-widget

Widget de bureau Windows qui affiche le calendrier de contributions GitHub du compte associé au jeton. Écrit en Rust avec egui.

- Panneau translucide posé sous les fenêtres, sans bordure ni entrée dans la barre des tâches
- La hauteur règle la taille des cases, la largeur le nombre de semaines (1 à 53)
- Rafraîchissement toutes les 30 min ; en cas d'échec, nouvel essai après 1, 2, 4… min (plafond 30 min)
- Icône dans la zone de notification : afficher/masquer, rafraîchir, verrouiller la position, démarrer avec Windows

## Installer

Prérequis : Rust (`rustup`) et les Build Tools Visual Studio (outils C++).

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Autostart
```

Copie l'exe dans `%LOCALAPPDATA%\Programs\contrib-widget`, ajoute un raccourci « Contributions » au menu Démarrer et lance le widget. `-Autostart` l'ajoute au démarrage de Windows.

Désinstaller : `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`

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
```

L'icône (`assets/icon.ico`) est générée par `python assets/gen_icon.py assets/icon.ico`.
