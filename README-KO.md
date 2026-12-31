<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>말하는 순간, 이미 글이 됩니다.</strong></p>
  <p>Rust로 만든 Windows용 음성 받아쓰기 앱입니다. 키를 누르고 말하면 커서가 있는 곳에 글이 입력됩니다. 모든 처리는 사용자의 컴퓨터에서 이루어집니다.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="최신 릴리스"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 및 11, 64비트">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">웹사이트</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">다운로드</a> ·
    <a href="#기능">기능</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · 한국어 · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype: 말하는 순간, 이미 글이 됩니다" width="100%">
</p>

## Talktype를 선택하는 이유

받아쓰기는 타자보다 빨라야 쓸모가 있습니다. 이를 좌우하는 것은 말을 마친 뒤의 대기 시간입니다. 그래서 Talktype는 말하는 동안 받아쓰고, 글을 입력하는 일을 가장 먼저 처리합니다. 서버를 기다릴 필요가 없으며, 오디오와 기록은 붙여넣은 뒤에 저장됩니다.

| | 음성이 전달되는 곳 | 인터넷 없이 사용 | 가격 |
| :-- | :-- | :-- | :-- |
| Windows 음성 입력(`Win + H`) | Microsoft의 온라인 음성 인식 | 불가 | Windows에 포함 |
| Wispr Flow | 해당 업체의 서버 | 불가 | 주간 단어 수 제한이 있는 무료, 이후 구독 |
| Windows 11 음성 액세스 | 사용자의 컴퓨터 | 설정 후 가능 | Windows에 포함 |
| **Talktype** | **사용자의 컴퓨터** | **모델 다운로드 후 가능** | **무료, 오픈 소스** |

`Win + H`는 따로 다운로드할 필요가 없고, 음성 액세스로는 PC 전체를 조작할 수도 있습니다. 그런 기능이 필요하다면 해당 도구를 사용하세요.

<sub>2026년 12월 30일 확인: [음성 인식과 개인정보 보호(Microsoft)](https://support.microsoft.com/en-us/help/4468250/), [음성 액세스](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access), Wispr Flow의 [개인정보 보호 페이지](https://wisprflow.ai/privacy) 및 [요금제](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included).</sub>

## 목차

- [기능](#기능)
- [속도](#속도)
- [모델](#모델)
- [데모](#데모)
- [스크린샷](#스크린샷)
- [설치](#설치)
- [사용법](#사용법)
- [브랜드](#브랜드)
- [기술 구성](#기술-구성)
- [소스에서 빌드하기](#소스에서-빌드하기)
- [참고 사항](#참고-사항)
- [기여하기](#기여하기)
- [라이선스](#라이선스)
- [스타 기록](#스타-기록)

## 기능

Talktype는 어떤 Windows 프로그램에서든 음성을 글로 바꿔 줍니다. **말하는 동안** 받아쓰고, 키에서 손을 떼면 결과를 붙여넣습니다. 서버도, 계정도, 사용 분석도 없습니다. 음성 인식 모델은 사용자의 디스크에 있습니다.

- **받아쓰기**: `Ctrl + Space`. 누른 채로 말하거나, 한 번 눌러 시작하고 다시 눌러 끝냅니다. `Esc`로 취소합니다.
- **화면에서는** 테두리가 음성에 반응합니다. **고급 → 오버레이 → 실시간**에서는 임시 단어가 빨간색으로 표시되고, 확정되면 색이 바뀝니다. 붙여넣기에 성공하면 체크 표시가 나타납니다.
- **Nemotron Streaming 3.5**는 말하는 동안 단어를 보여 줍니다. 모델을 즉시 언로드하도록 설정하지 않았다면, 실시간 보기는 앱을 시작할 때 모델을 준비합니다. 모노 16 kHz 16비트 WAV로 지연 시간을 측정하려면 `talktype.exe --transcribe-file voice.wav --live --json`을 실행하세요. 첫 텍스트가 나오기까지의 시간에는 앞부분의 무음이 포함되고, 모델 로딩 시간은 제외됩니다.
- **Parakeet Ultra**는 긴 오디오 분할을 켜면 실시간 보기에서 주기적으로 미리보기를 제공합니다. 최근 최대 4초 분량을 사용하며, 처리 시간에 맞춰 갱신 주기를 조절합니다. 최종 텍스트에는 녹음 전체를 사용합니다.
- **히스토리**: 텍스트와 오디오를 보관하므로 복사하거나 재생하거나 다시 받아쓸 수 있습니다. 보관 개수를 제한하거나 자동으로 지울 수도 있습니다.
- **파일**: 오디오 파일을 창에 끌어다 놓으면 받아씁니다.
- **사용자 정의 단어**: 이름과 용어를 추가하면 정확하게 표기됩니다. 군더더기 표현도 제거할 수 있습니다.
- **영어로 번역**: 이를 지원하는 모델에서 사용할 수 있습니다.
- **AI 교정**(기본값은 꺼짐): 설정한 제공업체로 텍스트를 보내 교정합니다. 텍스트가 컴퓨터 밖으로 나가는 기능은 이것뿐입니다.
- 앱과 설치 프로그램은 **29개 언어**를 지원하며, 아랍어와 히브리어는 오른쪽에서 왼쪽으로 표시됩니다. 밝은 테마와 어두운 테마를 모두 제공합니다.

## 속도

| 시점 | 측정 시간 |
| --- | --- |
| 키를 눌렀을 때 마이크가 열리기까지 | 76–86 ms |
| 모델을 처음 로딩할 때 | 0.6–0.7 s |
| 키에서 손을 떼고 글이 나오기까지(약 11초 분량의 음성) | 165, 304, 320 ms |
| 모델 로딩 후 첫 문장의 경우(7.9초 분량의 음성, 1.4.0) | 215, 217, 220 ms |

2026년 12월 17일에 측정했으며, 마지막 행은 12월 30일에 합성 음성과 `--live --json`으로 측정했습니다. 측정 환경은 Intel Core i5-1035G1, 메모리 32 GB, 외장 그래픽 카드가 없는 노트북이며, Nemotron Streaming 모델을 프로세서에서 실행했습니다. 컴퓨터 한 대에서 몇 차례 측정한 결과이므로 사용 환경에 따라 다를 수 있습니다. 실시간 받아쓰기를 지원하지 않는 모델은 키에서 손을 뗀 뒤에 처리를 시작하므로 더 오래 걸립니다.

## 모델

카탈로그에는 78개의 음성 인식 모델이 있습니다. Talktype는 사용 언어와 컴퓨터에 맞춰 모델을 추천하고, 다운로드하기 전에 각 모델의 크기와 속도를 보여 줍니다. 위 컴퓨터에서 스페인어 테스트 문장 16개로 측정한 결과는 다음과 같습니다.

| 모델 | 키에서 손을 뗀 뒤 대기 시간 | 오류 |
| --- | --- | --- |
| Nemotron Streaming 3.5(실시간) | 268 ms | 2.4% |
| Canary | 584 ms | 2.9% |
| Cohere Transcribe | 1149 ms | 1.7% |

모델마다 라이선스가 다르며, 각 모델 카드에 표시됩니다. 모델은 Hugging Face에서 한 번만 다운로드하면 되고, 그 뒤에는 인터넷이 필요 없습니다.

## 데모

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22초, 영어 음성. 처음에는 음소거 상태이니 소리를 켜세요. 9개 언어 자막은 [웹사이트](https://eyver.top/talktype/)에서 볼 수 있습니다.</sub>

## 스크린샷

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="모델 화면: 다운로드하기 전에 각 모델의 크기, 속도, 지원 언어를 확인할 수 있습니다" width="100%"><br><sub>모델 화면: 다운로드하기 전에 각 모델의 크기, 속도, 지원 언어를 확인할 수 있습니다</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="히스토리 화면: 받아쓰기마다 저장된 텍스트와 오디오" width="100%"><br><sub>히스토리 화면: 받아쓰기마다 저장된 텍스트와 오디오</sub></td>
  </tr>
</table>

## 설치

<details open>
<summary><b>Windows 10 및 11, 64비트</b></summary>

1. [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe)를 다운로드해 실행합니다. Windows 경고가 표시되면 “추가 정보”를 선택한 다음 “실행”을 선택합니다.
2. 사용할 언어와 모델을 선택합니다. 추천 모델은 미리 선택되어 있습니다.
3. 글을 쓸 곳에 커서를 놓고 `Ctrl + Space`를 누릅니다.

`%LOCALAPPDATA%\Programs\Talktype`에 설치됩니다. 제거하려면 Windows의 **설정 → 앱**을 사용하세요. 이때 설정과 녹음 파일도 함께 삭제할 수 있습니다. 모델은 다른 앱과 함께 쓰는 Hugging Face 폴더에 남습니다.

</details>

## 사용법

| 하려는 일 | 방법 |
| :-- | :-- |
| 받아쓰기 | `Ctrl + Space`를 누른 채 말한 다음 손 떼기 |
| 키를 누르고 있지 않고 받아쓰기 | `Ctrl + Space`를 눌러 시작하고 다시 눌러 끝내기 |
| 취소 | `Esc` |
| 말하면서 단어 확인하기 | **고급 → 오버레이 → 실시간** |
| 녹음 파일 받아쓰기 | 오디오 파일을 창에 끌어다 놓기 |
| 이름을 정확하게 표기하기 | 사용자 정의 단어에 추가하기 |

### 명령줄

```
talktype.exe --toggle-transcription       받아쓰기 시작 또는 중지
talktype.exe --transcribe-file voice.wav  WAV(16 kHz, 모노)를 받아쓰고 종료
talktype.exe --list-models --json         사용 가능한 모델
talktype.exe --help                       그 밖의 모든 옵션
```

## 브랜드

**Talktype**: talk(말하다)와 type(입력하다). 당신이 말하면 글이 입력됩니다. 심벌은 두 날개로 이루어진 따옴표로, 음성이 글로 바뀌는 모습을 담았습니다.

- **파일**: [로고와 심벌](./marca/logo), [디자인 토큰](./marca/tokens)(CSS, SCSS, DTCG, Tailwind), [브랜드 가이드라인 PDF](./marca/manual/talktype-guidelines.pdf).
- **색상**: 심벌과 주요 버튼에는 빨강 `#BF2508`, 작은 날개에는 와인색 `#4A0F2A`, 잉크색 `#251815`, 종이색 `#F5F2F2`를 씁니다. 다크 모드에서는 배경 `#170C0A`, 빨강 `#F9674D`를 씁니다.
- **서체**: 제목에는 Gabarito, 그 밖에는 Hanken Grotesk를 씁니다.
- **모션**: 날개가 퍼덕이며 들어와 튕김 없이 자리를 잡습니다. 모든 움직임은 Windows의 애니메이션 줄이기 설정을 따릅니다.

## 기술 구성

| 계층 | 선택한 기술 |
| --- | --- |
| 앱 | Rust. 인터페이스는 egui이며, 내장 브라우저를 쓰지 않습니다 |
| 받아쓰기 카드 | 전용 Windows 창을 Direct2D와 DirectWrite로 그림 |
| 트레이, 단축키, Windows 시작 시 실행 | Tauri(호스트 용도로만 사용) |
| 받아쓰기 | ggml을 프로세서에서 실행하거나 Vulkan을 통해 그래픽 카드에서 실행 |
| 설치 프로그램 | Rust와 egui. 사용자별 설치이며 관리자 권한이 필요 없고, 업데이트와 제거도 담당 |
| 테스트 | `cargo pruebas` |

| 폴더 | 내용 |
| --- | --- |
| `app/` | 애플리케이션. `src/ui/`는 창, `src/overlay.rs`는 카드 |
| `instalador/` | 설치, 업데이트, 제거 프로그램 |
| `i18n/` | 29개 언어의 텍스트 |
| `herramientas/` | 패키징 및 라이선스 고지 |
| `marca/` | 로고, 토큰, 가이드라인, 영상 소스 |
| `docs/` | [웹사이트](https://eyver.top/talktype/)와 이미지 |

Rust가 아닌 부분은 음성 인식 엔진 하나뿐으로, C++와 Vulkan으로 작성된 ggml입니다. 이를 다시 작성하면 프로세서마다 수년간 쌓아 온 최적화를 버리게 되며, 무엇보다 중요한 것은 속도입니다.

## 소스에서 빌드하기

Rust, Visual Studio 2022 Build Tools, CMake, [Vulkan SDK](https://vulkan.lunarg.com/)가 필요합니다. 환경 변수 `VULKAN_SDK`를 설정하고 SDK의 `Lib` 폴더를 `LIB`에 추가하세요. Visual C++ 라이브러리를 설치 프로그램에 함께 담으려면 `TALKTYPE_VC_REDIST_DIRS`에 해당 폴더를 지정하세요.

반복해서 빌드할 때는 SSD에 있는 동일한 Cargo 타깃 디렉터리를 계속 사용하세요. 세 명령 모두 증분 빌드용 `rapido` 프로필을 공유합니다. 첫 빌드에서는 C++와 Vulkan도 컴파일합니다. LTO를 적용하려면 `cargo empaquetar release`를 실행하세요.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # dist/talktype-setup.exe 생성
```

## 참고 사항

- 64비트 Windows 10 및 11만 지원합니다.
- 설치 프로그램에 유료 서명이 없으므로 실행할 때 Windows에서 경고가 표시될 수 있습니다.

## 기여하기

버그를 발견했거나 아이디어가 있다면 [기여 안내](CONTRIBUTING.md)를 읽어 주세요. 취약점은 [보안 정책](SECURITY.md)에 따라 제보해 주세요.

## 라이선스

**eyverode**([@eyverode](https://github.com/eyverode))가 만들었습니다. 코드는 [MIT 라이선스](LICENSE)를 따릅니다. 각자의 라이선스를 따르는 오픈 소스 구성 요소가 포함되어 있으며, [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt)에 정리되어 있습니다. Gabarito와 Hanken Grotesk는 오픈 글꼴(SIL OFL)입니다.

## 스타 기록

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="스타 기록" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
