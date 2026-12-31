<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>Vous parlez, et c’est déjà écrit.</strong></p>
  <p>La dictée vocale pour Windows, écrite en Rust. Appuyez sur une touche, parlez, et le texte arrive là où se trouve votre curseur. Tout se passe sur votre ordinateur.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="Dernière version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 et 11, 64 bits">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">Site web</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">Télécharger</a> ·
    <a href="#fonctionnalités">Fonctionnalités</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · français · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype : vous parlez, et c’est déjà écrit" width="100%">
</p>

## Pourquoi Talktype

La dictée n’est utile que si elle va plus vite que la frappe. C’est l’attente après que vous avez fini de parler qui en décide. Talktype transcrit donc pendant que vous parlez et fait passer le texte en premier : il n’y a aucun serveur à attendre, et l’audio et l’historique sont enregistrés après le collage.

| | Où va votre voix | Sans internet | Prix |
| :-- | :-- | :-- | :-- |
| Saisie vocale Windows (`Win + H`) | Vers la reconnaissance en ligne de Microsoft | Non | Inclus dans Windows |
| Wispr Flow | Vers ses serveurs | Non | Gratuit avec une limite de mots par semaine, puis abonnement |
| Accès vocal de Windows 11 | Sur votre ordinateur | Oui, après configuration | Inclus dans Windows |
| **Talktype** | **Sur votre ordinateur** | **Oui, après le téléchargement d’un modèle** | **Gratuit et open source** |

`Win + H` ne demande aucun téléchargement, et l’accès vocal permet aussi de contrôler tout le PC : si c’est ce qu’il vous faut, utilisez-les.

<sub>Vérifié le 30 décembre 2026 : [Microsoft sur la voix et la confidentialité](https://support.microsoft.com/en-us/help/4468250/), [l’accès vocal](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access), ainsi que la [page de confidentialité](https://wisprflow.ai/privacy) et les [offres](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included) de Wispr Flow.</sub>

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Vitesse](#vitesse)
- [Modèles](#modèles)
- [Démo](#démo)
- [Captures d’écran](#captures-décran)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Marque](#marque)
- [Technologie](#technologie)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Remarques](#remarques)
- [Contribuer](#contribuer)
- [Licence](#licence)
- [Historique des étoiles](#historique-des-étoiles)

## Fonctionnalités

Talktype transforme votre voix en texte dans n’importe quel programme Windows. Il transcrit **pendant que vous parlez** et colle le résultat quand vous relâchez la touche. Pas de serveur, pas de compte, pas de statistiques d’usage : le modèle vocal est sur votre disque.

- **Dicter** : `Ctrl + Space`. Maintenez les touches pendant que vous parlez, ou appuyez une fois pour commencer et une autre pour arrêter. `Esc` annule.
- **À l’écran**, la bordure réagit à votre voix. Dans **Avancé → Overlay → Live**, les mots provisoires apparaissent en rouge et changent de couleur une fois confirmés. Une coche signale que le collage a réussi.
- **Nemotron Streaming 3.5** affiche les mots pendant que vous parlez. La vue Live prépare le modèle au lancement, sauf si vous choisissez de le décharger immédiatement. Pour mesurer la latence sur un WAV mono 16 kHz en 16 bits, lancez `talktype.exe --transcribe-file voice.wav --live --json`. Le délai avant le premier texte inclut le silence initial et exclut le chargement du modèle.
- **Parakeet Ultra** propose des aperçus réguliers dans la vue Live lorsque le **Découpage des longs enregistrements** est activé. Il utilise jusqu’à quatre secondes récentes et adapte la fréquence de mise à jour au temps de traitement. Le texte final exploite l’enregistrement entier.
- **Historique** : il conserve le texte et l’audio pour que vous puissiez les copier, les écouter ou les retranscrire. Vous pouvez le limiter ou le faire effacer automatiquement.
- **Fichiers** : déposez un fichier audio sur la fenêtre pour le transcrire.
- **Vos mots** : ajoutez des noms et des termes pour qu’ils soient bien orthographiés. Talktype peut aussi supprimer les mots de remplissage.
- **Traduire en anglais**, avec les modèles qui le permettent.
- **Retouche par IA** (désactivée par défaut) : envoie le texte au fournisseur que vous avez configuré pour le corriger. C’est la seule fonction qui fait sortir votre texte de l’ordinateur.
- **29 langues** dans l’application et le programme d’installation, de droite à gauche en arabe et en hébreu, en clair et en sombre.

## Vitesse

| Moment | Temps mesuré |
| --- | --- |
| Ouverture du micro à l’appui sur la touche | 76–86 ms |
| Premier chargement du modèle | 0,6–0,7 s |
| Du relâchement de la touche au texte, avec environ 11 s de parole | 165, 304 et 320 ms |
| La même chose pour la première phrase après le chargement du modèle (7,9 s de parole, 1.4.0) | 215, 217 et 220 ms |

Mesures du 17 décembre 2026, et dernière ligne le 30 décembre avec une voix de synthèse et `--live --json`, sur un ordinateur portable avec un Intel Core i5-1035G1, 32 Go de mémoire et sans carte graphique dédiée, le modèle Nemotron Streaming tournant sur le processeur. Il s’agit de quelques prises sur un seul ordinateur : les vôtres peuvent différer. Les modèles qui ne transcrivent pas en direct démarrent quand vous relâchez la touche et mettent plus de temps.

## Modèles

Le catalogue compte 78 modèles vocaux. Talktype fait ses recommandations selon vos langues et votre ordinateur, et indique la taille et la vitesse de chacun avant que vous le téléchargiez. Avec 16 phrases de test en espagnol sur l’ordinateur ci-dessus :

| Modèle | Attente après le relâchement | Erreurs |
| --- | --- | --- |
| Nemotron Streaming 3.5 (en direct) | 268 ms | 2,4 % |
| Canary | 584 ms | 2,9 % |
| Cohere Transcribe | 1149 ms | 1,7 % |

Chaque modèle a sa propre licence, indiquée sur sa fiche. Ils se téléchargent une seule fois depuis Hugging Face ; ensuite, vous n’avez plus besoin d’internet.

## Démo

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22 secondes, en anglais. La vidéo démarre sans le son : activez-le. Avec des sous-titres en neuf langues sur [le site](https://eyver.top/talktype/).</sub>

## Captures d’écran

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="La page des modèles : la taille, la vitesse et les langues de chacun avant de le télécharger" width="100%"><br><sub>La page des modèles : la taille, la vitesse et les langues de chacun avant de le télécharger</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="L’historique, avec le texte et l’audio de chaque dictée" width="100%"><br><sub>L’historique, avec le texte et l’audio de chaque dictée</sub></td>
  </tr>
</table>

## Installation

<details open>
<summary><b>Windows 10 et 11, 64 bits</b></summary>

1. Téléchargez [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) et ouvrez-le. Si Windows vous avertit, choisissez « Informations complémentaires », puis « Exécuter quand même ».
2. Choisissez vos langues et un modèle. Le modèle recommandé est déjà sélectionné.
3. Placez le curseur là où vous voulez écrire et appuyez sur `Ctrl + Space`.

L’installation se fait dans `%LOCALAPPDATA%\Programs\Talktype`. Pour désinstaller, passez par **Paramètres → Applications** dans Windows : vous pouvez aussi supprimer vos réglages et vos enregistrements. Les modèles restent dans le dossier Hugging Face, que d’autres applications partagent.

</details>

## Utilisation

| Pour… | Faites ceci |
| :-- | :-- |
| Dicter | Maintenez `Ctrl + Space` pendant que vous parlez, puis relâchez |
| Dicter sans maintenir | Appuyez sur `Ctrl + Space` pour commencer, puis de nouveau pour terminer |
| Annuler | `Esc` |
| Voir les mots au fil de la parole | **Avancé → Overlay → Live** |
| Transcrire un enregistrement | Déposez le fichier audio sur la fenêtre |
| Faire bien écrire un nom | Ajoutez-le à vos mots |

### Ligne de commande

```
talktype.exe --toggle-transcription       démarrer ou arrêter une dictée
talktype.exe --transcribe-file voice.wav  transcrire un WAV (16 kHz, mono) et quitter
talktype.exe --list-models --json         modèles disponibles
talktype.exe --help                       tout le reste
```

## Marque

**Talktype** : vous parlez, il tape. Le symbole est une paire de guillemets formée de deux ailes : la voix qui devient texte.

- **Fichiers** : [logo et symbole](./marca/logo), [tokens](./marca/tokens) (CSS, SCSS, DTCG, Tailwind) et [charte graphique en PDF](./marca/manual/talktype-guidelines.pdf).
- **Couleur** : rouge `#BF2508` pour le symbole et le bouton principal, lie-de-vin `#4A0F2A` pour la petite aile, encre `#251815`, papier `#F5F2F2`. En mode sombre, fond `#170C0A` et rouge `#F9674D`.
- **Typographie** : Gabarito pour les titres et Hanken Grotesk pour tout le reste.
- **Mouvement** : les ailes arrivent en battant et se posent sans rebondir. Tout respecte le réglage Windows de réduction des animations.

## Technologie

| Couche | Choix |
| --- | --- |
| Application | Rust. Interface en egui, sans navigateur embarqué |
| Carte de dictée | sa propre fenêtre Windows, dessinée avec Direct2D et DirectWrite |
| Zone de notification, raccourcis et démarrage avec Windows | Tauri, utilisé uniquement comme hôte |
| Transcription | ggml sur le processeur ou, via Vulkan, sur la carte graphique |
| Programme d’installation | Rust et egui, par utilisateur et sans droits d’administrateur ; il met aussi à jour et désinstalle |
| Tests | `cargo pruebas` |

| Dossier | Contenu |
| --- | --- |
| `app/` | l’application ; `src/ui/` est la fenêtre et `src/overlay.rs` la carte |
| `instalador/` | le programme d’installation, de mise à jour et de désinstallation |
| `i18n/` | les textes en 29 langues |
| `herramientas/` | l’empaquetage et les mentions de licence |
| `marca/` | le logo, les tokens, la charte et la source de la vidéo |
| `docs/` | le [site web](https://eyver.top/talktype/) et les images |

Le moteur vocal est la seule partie qui n’est pas en Rust : ggml, en C++ et Vulkan. Le réécrire reviendrait à jeter des années d’optimisation pour chaque processeur, et la vitesse est tout l’intérêt.

## Compiler depuis les sources

Il vous faut Rust, les Build Tools de Visual Studio 2022, CMake et le [SDK Vulkan](https://vulkan.lunarg.com/), avec `VULKAN_SDK` dans l’environnement et son dossier `Lib` dans `LIB`. Pour intégrer les bibliothèques Visual C++ au programme d’installation, faites pointer `TALKTYPE_VC_REDIST_DIRS` vers leurs dossiers.

Gardez le même répertoire cible de Cargo sur un SSD d’une compilation à l’autre. Les trois commandes partagent le profil incrémental `rapido`. La première compilation doit tout de même compiler C++ et Vulkan. Pour le LTO, lancez `cargo empaquetar release`.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # génère dist/talktype-setup.exe
```

## Remarques

- Windows 10 et 11 en 64 bits uniquement.
- Le programme d’installation n’a pas de signature payante : Windows peut donc vous avertir à l’ouverture.

## Contribuer

Un bug ou une idée ? Lisez le [guide de contribution](CONTRIBUTING.md). Pour signaler une vulnérabilité, suivez la [politique de sécurité](SECURITY.md).

## Licence

Réalisé par **eyverode** ([@eyverode](https://github.com/eyverode)). Code sous [licence MIT](LICENSE). Il inclut des composants open source sous leurs propres licences, réunies dans [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt). Gabarito et Hanken Grotesk sont des polices libres (SIL OFL).

## Historique des étoiles

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Historique des étoiles" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
