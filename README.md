# contrib-widget

Widget de bureau Windows qui affiche le calendrier de contributions GitHub du compte associé au jeton. Écrit en Rust avec egui.

![Le widget posé sur le bureau](docs/widget.png)

- Panneau translucide posé sous les fenêtres, sans bordure ni entrée dans la barre des tâches
- La hauteur règle la taille des cases, la largeur le nombre de semaines (1 à 53)
- Rafraîchissement toutes les 30 min ; en cas d'échec, nouvel essai après 1, 2, 4… min (plafond 30 min)
- Icône dans la zone de notification : afficher/masquer, rafraîchir, verrouiller la position, démarrer avec Windows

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
```

L'icône (`assets/icon.ico`) est générée par `python assets/gen_icon.py assets/icon.ico`.
