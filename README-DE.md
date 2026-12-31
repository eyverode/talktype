<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>Du sprichst, und schon steht es da.</strong></p>
  <p>Diktieren per Stimme für Windows, geschrieben in Rust. Du drückst eine Taste, sprichst, und der Text landet dort, wo dein Cursor steht. Alles passiert auf deinem Computer.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="Neueste Version"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 und 11, 64 Bit">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">Website</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">Download</a> ·
    <a href="#funktionen">Funktionen</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · Deutsch · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype: Du sprichst, und es steht schon da" width="100%">
</p>

## Warum Talktype

Diktieren bringt nur etwas, wenn es schneller ist als Tippen. Darüber entscheidet die Wartezeit, nachdem du aufgehört hast zu sprechen. Deshalb transkribiert Talktype schon während du sprichst und stellt den Text an die erste Stelle: Es gibt keinen Server, auf den man warten muss, und Audio und Verlauf werden erst nach dem Einfügen gespeichert.

| | Wohin deine Stimme geht | Ohne Internet | Preis |
| :-- | :-- | :-- | :-- |
| Windows-Spracheingabe (`Win + H`) | An die Online-Spracherkennung von Microsoft | Nein | In Windows enthalten |
| Wispr Flow | An die Server des Anbieters | Nein | Kostenlos mit wöchentlichem Wortlimit, danach Abo |
| Sprachzugriff in Windows 11 | An deinen Computer | Ja, nach der Einrichtung | In Windows enthalten |
| **Talktype** | **An deinen Computer** | **Ja, nach dem Download eines Modells** | **Kostenlos, Open Source** |

`Win + H` braucht keinen Download, und mit dem Sprachzugriff lässt sich außerdem der ganze PC steuern: Wenn du genau das brauchst, nimm diese Funktionen.

<sub>Geprüft am 30. Dezember 2026: [Microsoft zu Sprache und Datenschutz](https://support.microsoft.com/en-us/help/4468250/), [Sprachzugriff](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access) sowie von Wispr Flow die [Datenschutzseite](https://wisprflow.ai/privacy) und die [Tarife](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included).</sub>

## Inhaltsverzeichnis

- [Funktionen](#funktionen)
- [Geschwindigkeit](#geschwindigkeit)
- [Modelle](#modelle)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Verwendung](#verwendung)
- [Marke](#marke)
- [Technik](#technik)
- [Aus dem Quellcode bauen](#aus-dem-quellcode-bauen)
- [Hinweise](#hinweise)
- [Mitwirken](#mitwirken)
- [Lizenz](#lizenz)
- [Sterne-Verlauf](#sterne-verlauf)

## Funktionen

Talktype macht in jedem Windows-Programm aus deiner Stimme Text. Es transkribiert, **während du sprichst**, und fügt das Ergebnis ein, sobald du die Taste loslässt. Es gibt weder Server noch Konto noch Analytics: Das Sprachmodell liegt auf deiner Festplatte.

- **Diktieren**: `Ctrl + Space`. Halte die Tasten gedrückt, während du sprichst, oder tippe einmal zum Starten und noch einmal zum Beenden. `Esc` bricht ab.
- **Auf dem Bildschirm** reagiert der Rand auf deine Stimme. Unter **Erweitert → Overlay → Live** erscheinen vorläufige Wörter in Rot und wechseln die Farbe, sobald sie bestätigt sind. Ein Häkchen zeigt, dass das Einfügen geklappt hat.
- **Nemotron Streaming 3.5** zeigt die Wörter schon beim Sprechen an. Die Live-Ansicht bereitet das Modell beim Start vor, es sei denn, du lässt es sofort wieder entladen. Um die Latenz mit einer WAV-Datei (Mono, 16 kHz, 16 Bit) zu messen, führe `talktype.exe --transcribe-file voice.wav --live --json` aus. Die Zeit bis zum ersten Text schließt die Stille am Anfang ein, nicht aber das Laden des Modells.
- **Parakeet Ultra** bietet in der Live-Ansicht regelmäßige Vorschauen, wenn **Lange Aufnahmen aufteilen** aktiviert ist. Es nutzt bis zu vier Sekunden des zuletzt Gesprochenen und passt die Aktualisierungsrate an die Verarbeitungszeit an. Der endgültige Text nutzt die gesamte Aufnahme.
- **Verlauf**: bewahrt Text und Audio auf, damit du sie kopieren, anhören oder erneut transkribieren kannst. Er lässt sich begrenzen oder automatisch leeren.
- **Dateien**: Zieh eine Audiodatei auf das Fenster, um sie zu transkribieren.
- **Deine Wörter**: Füge Namen und Fachbegriffe hinzu, damit sie richtig geschrieben werden. Füllwörter kann Talktype ebenfalls entfernen.
- **Ins Englische übersetzen**, mit den Modellen, die das unterstützen.
- **KI-Überarbeitung** (standardmäßig aus): schickt den Text zur Korrektur an den Anbieter, den du eingerichtet hast. Das ist die einzige Funktion, bei der dein Text den Computer verlässt.
- **29 Sprachen** in der App und im Installationsprogramm, bei Arabisch und Hebräisch von rechts nach links, in Hell und Dunkel.

## Geschwindigkeit

| Moment | Gemessene Zeit |
| --- | --- |
| Öffnen des Mikrofons beim Drücken der Taste | 76–86 ms |
| Erstes Laden des Modells | 0,6–0,7 s |
| Vom Loslassen der Taste bis zum Text, bei etwa 11 s Sprache | 165, 304 und 320 ms |
| Dasselbe beim ersten Satz nach dem Laden des Modells (7,9 s Sprache, 1.4.0) | 215, 217 und 220 ms |

Gemessen am 17. Dezember 2026, die letzte Zeile am 30. Dezember mit einer synthetischen Stimme und `--live --json`, auf einem Laptop mit Intel Core i5-1035G1, 32 GB Arbeitsspeicher und ohne dedizierte Grafikkarte, mit dem Modell Nemotron Streaming auf dem Prozessor. Das sind wenige Durchläufe auf einem einzigen Computer: Bei dir können die Werte anders ausfallen. Modelle, die nicht live transkribieren, beginnen erst beim Loslassen der Taste und brauchen länger.

## Modelle

Der Katalog umfasst 78 Sprachmodelle. Talktype empfiehlt dir welche passend zu deinen Sprachen und deinem Computer und zeigt bei jedem Größe und Geschwindigkeit, bevor du es herunterlädst. Mit 16 spanischen Testsätzen auf dem oben genannten Computer:

| Modell | Wartezeit nach dem Loslassen | Fehler |
| --- | --- | --- |
| Nemotron Streaming 3.5 (live) | 268 ms | 2,4 % |
| Canary | 584 ms | 2,9 % |
| Cohere Transcribe | 1149 ms | 1,7 % |

Jedes Modell hat seine eigene Lizenz, die auf seiner Karte steht. Die Modelle werden einmal von Hugging Face heruntergeladen; danach brauchst du kein Internet mehr.

## Demo

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22 Sekunden, auf Englisch. Startet stumm: Ton einschalten. Mit Untertiteln in neun Sprachen auf [der Website](https://eyver.top/talktype/).</sub>

## Screenshots

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="Die Modellseite: Größe, Geschwindigkeit und Sprachen jedes Modells, bevor du es herunterlädst" width="100%"><br><sub>Die Modellseite: Größe, Geschwindigkeit und Sprachen jedes Modells, bevor du es herunterlädst</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="Der Verlauf mit Text und Audio jedes Diktats" width="100%"><br><sub>Der Verlauf mit Text und Audio jedes Diktats</sub></td>
  </tr>
</table>

## Installation

<details open>
<summary><b>Windows 10 und 11, 64 Bit</b></summary>

1. Lade [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) herunter und öffne die Datei. Falls Windows warnt, wähle „Weitere Informationen“ und dann „Trotzdem ausführen“.
2. Wähle deine Sprachen und ein Modell. Das empfohlene ist bereits ausgewählt.
3. Setze den Cursor dorthin, wo du schreiben möchtest, und drücke `Ctrl + Space`.

Talktype wird unter `%LOCALAPPDATA%\Programs\Talktype` installiert. Zum Entfernen gehst du in Windows zu **Einstellungen → Apps**: Dabei kannst du auch deine Einstellungen und Aufnahmen löschen. Die Modelle bleiben im Hugging-Face-Ordner, den auch andere Apps nutzen.

</details>

## Verwendung

| Aufgabe | So geht’s |
| :-- | :-- |
| Diktieren | Halte `Ctrl + Space`, während du sprichst, und lass dann los |
| Diktieren, ohne die Taste zu halten | Tippe `Ctrl + Space` zum Starten und noch einmal zum Beenden |
| Abbrechen | `Esc` |
| Die Wörter beim Sprechen sehen | **Erweitert → Overlay → Live** |
| Eine Aufnahme transkribieren | Zieh die Audiodatei auf das Fenster |
| Einen Namen richtig schreiben lassen | Füge ihn zu deinen Wörtern hinzu |

### Befehlszeile

```
talktype.exe --toggle-transcription       ein Diktat starten oder beenden
talktype.exe --transcribe-file voice.wav  eine WAV (16 kHz, Mono) transkribieren und beenden
talktype.exe --list-models --json         verfügbare Modelle
talktype.exe --help                       alles Weitere
```

## Marke

**Talktype**: Du redest, und es tippt. Das Symbol ist ein Paar Anführungszeichen aus zwei Flügeln: Stimme, die zu Text wird.

- **Dateien**: [Logo und Symbol](./marca/logo), [Tokens](./marca/tokens) (CSS, SCSS, DTCG, Tailwind) und [Markenrichtlinien als PDF](./marca/manual/talktype-guidelines.pdf).
- **Farbe**: Rot `#BF2508` für das Symbol und die Hauptschaltfläche, Weinrot `#4A0F2A` für den kleinen Flügel, Tinte `#251815`, Papier `#F5F2F2`. Im dunklen Modus Hintergrund `#170C0A` und Rot `#F9674D`.
- **Schrift**: Gabarito für Überschriften und Hanken Grotesk für alles andere.
- **Bewegung**: Die Flügel flattern ins Bild und kommen ohne Nachfedern zur Ruhe. Alles richtet sich nach der Windows-Einstellung für reduzierte Bewegung.

## Technik

| Ebene | Wahl |
| --- | --- |
| App | Rust. Oberfläche mit egui, ohne eingebetteten Browser |
| Diktatkarte | ein eigenes Windows-Fenster, gezeichnet mit Direct2D und DirectWrite |
| Infobereich, Tastenkürzel und Autostart mit Windows | Tauri, nur als Host verwendet |
| Transkription | ggml auf dem Prozessor oder über Vulkan auf der Grafikkarte |
| Installationsprogramm | Rust und egui, pro Benutzer und ohne Administratorrechte; es aktualisiert und deinstalliert auch |
| Tests | `cargo pruebas` |

| Ordner | Inhalt |
| --- | --- |
| `app/` | die Anwendung; `src/ui/` ist das Fenster und `src/overlay.rs` die Karte |
| `instalador/` | das Programm zum Installieren, Aktualisieren und Deinstallieren |
| `i18n/` | die Texte in 29 Sprachen |
| `herramientas/` | Paketierung und Lizenzhinweise |
| `marca/` | Logo, Tokens, Richtlinien und die Quelle des Videos |
| `docs/` | die [Website](https://eyver.top/talktype/) und Bilder |

Die Spracherkennungs-Engine ist der einzige Teil, der nicht in Rust geschrieben ist: ggml, in C++ und Vulkan. Sie neu zu schreiben, würde jahrelange Feinabstimmung für jeden Prozessor zunichtemachen, und Geschwindigkeit ist der Sinn der Sache.

## Aus dem Quellcode bauen

Du brauchst Rust, die Build Tools für Visual Studio 2022, CMake und das [Vulkan SDK](https://vulkan.lunarg.com/), mit `VULKAN_SDK` in der Umgebung und dessen Ordner `Lib` in `LIB`. Um die Visual-C++-Bibliotheken in das Installationsprogramm zu packen, lass `TALKTYPE_VC_REDIST_DIRS` auf deren Ordner zeigen.

Behalte für wiederholte Builds dasselbe Cargo-Zielverzeichnis auf einer SSD. Alle drei Befehle teilen sich das inkrementelle Profil `rapido`. Der erste Build kompiliert trotzdem noch C++ und Vulkan. Für LTO führe `cargo empaquetar release` aus.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # schreibt dist/talktype-setup.exe
```

## Hinweise

- Nur Windows 10 und 11 mit 64 Bit.
- Das Installationsprogramm hat keine kostenpflichtige Signatur, deshalb warnt Windows beim Öffnen möglicherweise.

## Mitwirken

Einen Fehler gefunden oder eine Idee? Lies den [Leitfaden zum Mitwirken](CONTRIBUTING.md). Um eine Sicherheitslücke zu melden, folge der [Sicherheitsrichtlinie](SECURITY.md).

## Lizenz

Von **eyverode** ([@eyverode](https://github.com/eyverode)). Der Code steht unter der [MIT-Lizenz](LICENSE). Er enthält Open-Source-Komponenten unter deren eigenen Lizenzen, gesammelt in [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt). Gabarito und Hanken Grotesk sind freie Schriften (SIL OFL).

## Sterne-Verlauf

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Sterne-Verlauf" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
