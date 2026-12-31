<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>You speak and it’s already written.</strong></p>
  <p>Voice dictation for Windows, written in Rust. Press a key, speak, and the text lands wherever your cursor is. It all happens on your computer.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="Latest release"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 and 11, 64-bit">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">Website</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">Download</a> ·
    <a href="#features">Features</a>
  </p>

  <p><sub>English · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype: you speak and it is already written" width="100%">
</p>

## Why Talktype

Dictation is only useful when it is faster than typing. The wait after you stop speaking is what decides that, so Talktype transcribes while you speak and puts the text first: there is no server to wait for, and the audio and history are saved after pasting.

| | Where your voice goes | Without internet | Price |
| :-- | :-- | :-- | :-- |
| Windows voice typing (`Win + H`) | Microsoft’s online recognition | No | Included in Windows |
| Wispr Flow | Its servers | No | Free with a weekly word limit, then a subscription |
| Voice access in Windows 11 | Your computer | Yes, after setting it up | Included in Windows |
| **Talktype** | **Your computer** | **Yes, after downloading a model** | **Free, open source** |

`Win + H` needs no download and voice access can also control the whole PC: if that is what you need, use them.

<sub>Checked on 30 December 2026: [Microsoft on speech and privacy](https://support.microsoft.com/en-us/help/4468250/), [voice access](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access) and Wispr Flow’s [privacy page](https://wisprflow.ai/privacy) and [plans](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included).</sub>

## Table of contents

- [Features](#features)
- [Speed](#speed)
- [Models](#models)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Brand](#brand)
- [Technology](#technology)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Star History](#star-history)

## Features

Talktype turns your voice into text in any Windows program. It transcribes **while you speak** and pastes the result when you let go of the key. There is no server, account or analytics: the speech model lives on your disk.

- **Dictate**: `Ctrl + Space`. Hold it while you speak, or tap once to start and again to stop. `Esc` cancels.
- **On screen** the border reacts to your voice. In **Advanced → Overlay → Live**, provisional words appear in red and change color when confirmed. A check marks a successful paste.
- **Nemotron Streaming 3.5** shows words while you speak. Live view prepares the model on launch unless you unload it immediately. To measure latency on a mono 16 kHz 16-bit WAV, run `talktype.exe --transcribe-file voice.wav --live --json`. The time to first text includes leading silence and excludes model loading.
- **Parakeet Ultra** offers periodic previews in Live view with long-form chunking enabled. It uses up to four recent seconds and adapts the update rate to the processing time. The final text uses the entire recording.
- **History**: keeps text and audio so you can copy, play or transcribe again. It can be limited or cleared automatically.
- **Files**: drop an audio file on the window to transcribe it.
- **Your words**: add names and terms so they are spelled correctly. It can also remove filler words.
- **Translate to English**, with the models that support it.
- **AI clean-up** (off by default): sends the text to the provider you set up to correct it. It is the only feature that takes your text off the computer.
- **29 languages** in the app and the installer, right to left in Arabic and Hebrew, in light and dark.

## Speed

| Moment | Measured time |
| --- | --- |
| Opening the microphone when you press the key | 76–86 ms |
| Loading the model the first time | 0.6–0.7 s |
| From letting go of the key to the text, with about 11 s of speech | 165, 304 and 320 ms |
| The same for the first sentence after loading the model (7.9 s of speech, 1.4.0) | 215, 217 and 220 ms |

Measured on 17 December 2026, and the last row on 30 December with a synthetic voice and `--live --json`, on a laptop with an Intel Core i5-1035G1, 32 GB of memory and no dedicated graphics card, running the Nemotron Streaming model on the processor. These are a few takes on one computer: yours may differ. Models that don’t transcribe live start when you let go of the key and take longer.

## Models

The catalogue has 78 speech models. Talktype recommends by your languages and computer, and shows the size and speed of each one before you download it. With 16 Spanish test sentences on the computer above:

| Model | Wait after letting go | Errors |
| --- | --- | --- |
| Nemotron Streaming 3.5 (live) | 268 ms | 2.4% |
| Canary | 584 ms | 2.9% |
| Cohere Transcribe | 1149 ms | 1.7% |

Each model has its own licence, shown on its card. They are downloaded once from Hugging Face; after that you don’t need the internet.

## Demo

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22 seconds. It starts muted: turn the sound on. With subtitles in nine languages, on [the website](https://eyver.top/talktype/).</sub>

## Screenshots

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="The models page: size, speed and languages of each one before downloading it" width="100%"><br><sub>The models page: size, speed and languages of each one before downloading it</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="The history, with the text and audio of each dictation" width="100%"><br><sub>The history, with the text and audio of each dictation</sub></td>
  </tr>
</table>

## Installation

<details open>
<summary><b>Windows 10 and 11, 64-bit</b></summary>

1. Download [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) and open it. If Windows warns you, choose “More info”, then “Run anyway”.
2. Choose your languages and a model. The recommended one is already selected.
3. Put the cursor where you want to write and press `Ctrl + Space`.

It installs to `%LOCALAPPDATA%\Programs\Talktype`. To remove it, use Windows **Settings → Apps**: you can also delete your settings and recordings. Models stay in the Hugging Face folder, which other apps share.

</details>

## Usage

| To… | Do this |
| :-- | :-- |
| Dictate | Hold `Ctrl + Space` while you speak, and let go |
| Dictate without holding | Tap `Ctrl + Space` to start and again to finish |
| Cancel | `Esc` |
| See the words as you speak | **Advanced → Overlay → Live** |
| Transcribe a recording | Drop the audio file on the window |
| Get a name spelled right | Add it to your words |

### Command line

```
talktype.exe --toggle-transcription       start or stop a dictation
talktype.exe --transcribe-file voice.wav  transcribe a WAV (16 kHz, mono) and exit
talktype.exe --list-models --json         available models
talktype.exe --help                       everything else
```

## Brand

**Talktype**: you talk and it types. The symbol is a pair of quotation marks made of two wings: voice turning into text.

- **Files**: [logo and symbol](./marca/logo), [tokens](./marca/tokens) (CSS, SCSS, DTCG, Tailwind) and [brand guidelines in PDF](./marca/manual/talktype-guidelines.pdf).
- **Colour**: red `#BF2508` for the symbol and main button, wine `#4A0F2A` for the small wing, ink `#251815`, paper `#F5F2F2`. In dark mode, background `#170C0A` and red `#F9674D`.
- **Type**: Gabarito for titles and Hanken Grotesk for everything else.
- **Motion**: the wings beat their way in and settle without bouncing. Everything follows the Windows reduced-motion setting.

## Technology

| Layer | Choice |
| --- | --- |
| App | Rust. Interface in egui, with no embedded browser |
| Dictation card | its own Windows window, drawn with Direct2D and DirectWrite |
| Tray, shortcuts and start with Windows | Tauri, used only as a host |
| Transcription | ggml on the processor or, through Vulkan, on the graphics card |
| Installer | Rust and egui, per user and without administrator rights; it also updates and uninstalls |
| Tests | `cargo pruebas` |

| Folder | Contents |
| --- | --- |
| `app/` | the application; `src/ui/` is the window and `src/overlay.rs` the card |
| `instalador/` | the installer, updater and uninstaller |
| `i18n/` | the texts in 29 languages |
| `herramientas/` | packaging and licence notices |
| `marca/` | logo, tokens, guidelines and the video source |
| `docs/` | the [website](https://eyver.top/talktype/) and images |

The speech engine is the one part that is not Rust: ggml, in C++ and Vulkan. Rewriting it would throw away years of tuning for each processor, and speed is the point.

## Building from source

You need Rust, the Visual Studio 2022 Build Tools, CMake and the [Vulkan SDK](https://vulkan.lunarg.com/), with `VULKAN_SDK` in the environment and its `Lib` folder in `LIB`. To bundle the Visual C++ libraries in the installer, point `TALKTYPE_VC_REDIST_DIRS` at their folders.

Keep the same Cargo target directory on an SSD for repeat builds. All three commands share the incremental `rapido` profile. The first build still compiles C++ and Vulkan. For LTO, run `cargo empaquetar release`.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # writes dist/talktype-setup.exe
```

## Notes

- 64-bit Windows 10 and 11 only.
- The installer has no paid signature, so Windows may warn you when you open it.

## Contributing

Found a bug or have an idea? Read the [contributing guide](CONTRIBUTING.md). To report a vulnerability, follow the [security policy](SECURITY.md).

## License

Made by **eyverode** ([@eyverode](https://github.com/eyverode)). Code under the [MIT licence](LICENSE). It includes open-source components under their own licences, collected in [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt). Gabarito and Hanken Grotesk are open fonts (SIL OFL).

## Star History

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Star History" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
