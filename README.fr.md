[English](README.md) | **Français**

# TotemCounter pour Horizon

Un port de [TotemCounter d'uku](https://github.com/uku3lig/totemcounter) vers **Horizon**, sous
forme de mod WebAssembly côté client. Il affiche le nombre de totems que chaque joueur a pop,
ajouté à son nametag, et le nombre de totems que vous portez sous le réticule.

Le comptage se fait côté client, comme dans l'original : le mod écoute le son de totem de chaque
joueur qui pop, donc il fonctionne sur n'importe quel serveur, moddé ou non, sans rien installer
côté serveur. Les compteurs sont conservés par monde et remis à zéro à la mort d'un joueur ou à
l'apparition d'une ligne de fin de manche dans le chat.

Ceci est un port indépendant, pas le mod original. L'original est un mod Fabric pour Minecraft
Java ; ce paquet est un `.hmod` pour le chargeur de mods d'Horizon.

## Crédits

- Mod original : **TotemCounter** par **uku** ([uku3lig](https://github.com/uku3lig)) —
  <https://github.com/uku3lig/totemcounter>, sous licence MIT.
- Bibliothèque : **ukulib** par **uku** ([uku3lig](https://github.com/uku3lig)) —
  <https://github.com/uku3lig/ukulib>, version `2.1.0+26.2` (commit `ee09832`), sous licence
  MPL-2.0. Le port adapte `Ukutils.getTextCoords` dans `src/logic.rs` et embarque le fichier
  source amont dans `assets/ukulib/source/`.
- Port Horizon : **Xileon-exe**. Le port et TotemCounter restent sous licence MIT ; l'adaptation
  de ukulib et la source ukulib embarquée sont sous licence MPL-2.0.

Les licences MIT et MPL-2.0 et l'avis de l'original sont conservés dans [`LICENSE`](LICENSE) et
[`NOTICE.md`](NOTICE.md), et sont embarqués dans le `.hmod`. Merci à uku pour le mod et pour le
source sur lequel ce port est construit.

## Installation

Version publiée : **1.1.3** (la 1.1.4 ajoute les langues et n'est pas encore publiée). Installez-la depuis la page **Mods** du lanceur, ou à la main :

1. Téléchargez [`totem_counter.hmod`](https://github.com/Xileon-exe/TotemCounter_horizon/releases/download/v1.1.3/totem_counter.hmod)
   depuis la [release v1.1.3](https://github.com/Xileon-exe/TotemCounter_horizon/releases/tag/v1.1.3).
2. Placez-le dans le dossier de mods d'Horizon. Sous Windows, c'est `%APPDATA%\horizon\horizon-mods\`.
3. Lancez Horizon et activez **TotemCounter** dans **Options → Mods**.
4. Rejoignez un monde ou un serveur. Rien n'est à installer côté serveur.

Le mod est uniquement côté client (`side = "client"`). Ses réglages apparaissent sur sa page dans
**Options → Mods**.

### Build de test : libellés expliqués

`dist/TotemCounter-1.1.3-labels.hmod` est un paquet de test local, pas une release. C'est le même
mod (même identifiant, même version, même wasm) avec l'explication courte écrite dans le libellé
de chaque réglage, pour les écrans qui ne dessinent d'infobulle que pour les curseurs. Le paquet
normal est `dist/TotemCounter-1.1.3.hmod`.

Les deux partagent l'identifiant `totemcounter` : n'en installez qu'un.

1. Quittez Horizon.
2. Dans `%APPDATA%\horizon\horizon-mods\`, retirez le `.hmod` TotemCounter présent.
3. Mettez l'autre à sa place : `...-labels.hmod` pour tester les libellés longs,
   `...-1.1.3.hmod` pour revenir au normal.
4. Lancez le jeu. Les réglages gardent leurs valeurs : même identifiant et mêmes clés.

La variante se construit avec `python3 tools/build_labels_variant.py` (profil `labels`). Le script
pose `variants/labels/lang/` et le marqueur de manifeste `label_profile = "explained"`, construit,
puis restaure les fichiers normaux octet pour octet ; le paquet normal n'est jamais reconstruit.
Les infobulles restent enregistrées dans les deux paquets.

## Réglages

| Réglage | Défaut | Effet |
| --- | --- | --- |
| `display_enabled` | activé | Dessine l'icône de totem et le compte sous le réticule. |
| `x`, `y` | `-1`, `-1` | Position du compteur ; `-1` sur un axe signifie automatique (centré au-dessus de la barre rapide). |
| `use_default_totem` | désactivé | Conservé tel quel. Les deux valeurs dessinent l'icône d'objet `minecraft:totem_of_undying` du jeu : le paquet ne contient plus d'image de totem depuis 1.1.3. |
| `display_colors` | activé | Colore le compte avec les échelles de couleurs des totems et des pops. |
| `outline_thickness` | `1` | Largeur en pixels GUI du contour noir autour des chiffres, `0`–`3`. Spécifique au port : il remplace l'ombre que le moteur de texte donnait à l'original. |
| `colored_xp_bar` | désactivé | Dessine la barre d'expérience comme une barre plate teintée de la couleur du compte. |
| `always_show_bar` | désactivé | Garde la barre colorée visible au-delà de dix totems. |
| `show_pop_counter` | désactivé | Affiche votre propre nombre de pops sous le réticule au lieu des totems que vous portez. |
| `counter_enabled` | activé | Ajoute le nombre de pops au nametag de chaque joueur. |
| `separator` | activé | Place un `\| ` gris entre le nom et le compte. |
| `counter_colors` | activé | Colore le compte ajouté. |

Survolez un réglage dans **Options → Mods** pour une courte explication de ce qu'il change et où
le voir en jeu.

Commandes : `/resetcounter` efface tous les comptes, `/resetcounter <joueur>` en efface un,
`/showpops` liste les comptes et `/showpops <joueur>` affiche celui d'un joueur. L'argument joueur
est un nom de profil, pas un sélecteur. **F10** réinitialise le compteur, comme dans l'original.

## Ce qu'Horizon ne permet pas

Voici les points où le port diffère de l'original parce que la plateforme n'a pas d'équivalent. Le
registre complet, comportement par comportement, est dans [`PARITY.md`](PARITY.md).

| Fonction de l'original | État ici | Raison |
| --- | --- | --- |
| Compteur dans la liste des joueurs (`showInTab`) | **Indisponible** ; le réglage a été retiré en 1.1.0 | Aucune API ne modifie le nom dessiné par la liste des joueurs : la liste du client est en lecture seule, le hook de formatage de nom est côté serveur (et ne verrait pas les compteurs de ce client), et la couche HUD `tab_list` n'expose aucune géométrie de ligne pour dessiner par-dessus. |
| Compteur sur les nametags dessinés en text displays | **Bloqué** | Le client ne peut ni lire ni modifier l'état de rendu ou le texte d'un text display ; un serveur qui dessine les nametags en text displays n'affiche donc aucun compteur. |
| Toast de réinitialisation | **Approximé** | Aucune API ne crée de toast, donc la confirmation est une ligne de chat. |
| `/resetcounter <joueur>` et `/showpops <joueur>` | **Approximé** | Les commandes client ne résolvent pas les sélecteurs : l'argument est un nom de profil, sans complétion. |
| Compteurs effacés à la mort | **Approximé** | Un client ne reçoit pas la santé des autres joueurs ; le port utilise la santé du joueur local et les lignes de chat `death.*`. |
| Attribution des pops | **Approximé** | Horizon n'a pas de hook d'événement d'entité côté client, donc un pop est attribué par le son de totem au joueur le plus proche dans un rayon de trois blocs. Deux joueurs qui pop au même endroit dans le même tick peuvent être inversés. |
| Barre d'expérience colorée | **Approximé** | La teinte couvre la barre vanilla au lieu de remplacer son blit de fond, et le niveau est redessiné par-dessus. |
| Écran de configuration à deux onglets d'ukulib et sélecteur de position | **Hors périmètre** | API d'écran propres à Java ; Horizon dessine les réglages sur la page du mod et `x`/`y` sont des réglages numériques. |

## Développement

La CI exécute le contrôle de parité des locales et `rustfmt --check` à chaque push et pull
request. Le SDK Horizon n'est pas installé sur le runner, donc `cargo horizon-mod check` et les
tests unitaires ne font pas partie de la CI ; à lancer localement avant une release :

```sh
cargo test --lib
cargo horizon-mod check
```

Les tests ont besoin des crates d'API que le SDK installe dans `.horizon/` (ignoré par Git),
d'où l'impossibilité de les lancer sur un runner GitHub nu. `cargo test --lib` couvre les règles
sans hôte de `src/logic.rs` : comptage, affichage et réinitialisation.

## Journal des versions

### 1.1.7

- Mise en conformité de licence pour le code ukulib réutilisé de `Ukutils.getTextCoords` : le texte
  MPL-2.0 est ajouté dans `LICENSE` après le texte MIT, `NOTICE.md` crédite ukulib `2.1.0+26.2`
  (commit `ee09832be3e666c708ba263c1e8053488e3d0f1f`) et nomme la source embarquée, et
  `src/logic.rs` identifie son adaptation Rust.
- Le paquet embarque la source amont ukulib dans
  `assets/ukulib/source/common/src/main/java/net/uku3lig/ukulib/utils/ukutils.java` (nom de fichier
  en minuscules, imposé par les chemins de contenu d'Horizon) et la licence ukulib dans
  `assets/ukulib/source/license.txt`. `horizon-mod.toml` déclare le namespace `ukulib` et la
  licence `MIT AND MPL-2.0`.
- Reconstruit pour Horizon Nightly 2026-12-20 (`c666da0`). Aucun changement de comportement, de
  réglage ni de texte.

### 1.1.4

- Le mod parle maintenant les 17 langues fournies par Horizon : `en_us`, `en_gb`, `en_ud`, `de_de`,
  `es_es`, `es_mx`, `es_ar`, `fr_fr`, `it_it`, `ja_jp`, `ko_kr`, `pt_br`, `ru_ru`, `tr_tr`, `uk_ua`,
  `zh_cn` et `zh_tw`. Chaque fichier porte les mêmes 38 clés, infobulles comprises ; `en_ud` est
  l'anglais à l'envers utilisé par le jeu. Rien d'autre ne change.
- Pas encore publiée : ce build est d'abord vérifié en jeu.

### 1.1.3

- Reconstruit pour Horizon Nightly 2026-12-06, SDK `11cd443`.
- Les deux images copiées de Minecraft quittent le paquet. Le totem est l'icône d'objet
  `minecraft:totem_of_undying` du jeu et la barre colorée est le sprite
  `hud/experience_bar_progress` du jeu, tous deux dessinés depuis votre copie du jeu. Les
  réglages et le comportement sont identiques pour le reste.

Les versions précédentes sont sur la [page des releases](https://github.com/Xileon-exe/TotemCounter_horizon/releases).

## Licence

**MIT** pour le port et TotemCounter ; **MPL-2.0** pour l'adaptation de `Ukutils.getTextCoords`
de ukulib dans `src/logic.rs` et pour la source ukulib embarquée sous `assets/ukulib/source/`. Les
deux textes de licence sont dans [`LICENSE`](LICENSE) ; voir [`NOTICE.md`](NOTICE.md) pour
l'attribution.
