<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>話した言葉が、もう文章に。</strong></p>
  <p>Rust で書かれた、Windows 向けの音声入力アプリです。キーを押して話すだけで、カーソルのある場所に文章が入ります。処理はすべてお使いのコンピューター上で行われます。</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="最新リリース"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 と 11（64 ビット）">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">ウェブサイト</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">ダウンロード</a> ·
    <a href="#機能">機能</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · 日本語 · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype：話した言葉が、もう文章に" width="100%">
</p>

## Talktype を選ぶ理由

音声入力は、キーボードで打つより速くなければ役に立ちません。その差を決めるのは、話し終えてからの待ち時間です。そこで Talktype は、話している間に文字起こしを進め、テキストの出力を最優先にします。サーバーの応答を待つ必要はなく、音声と履歴は貼り付けの後に保存されます。

| | 音声の送り先 | インターネットなし | 料金 |
| :-- | :-- | :-- | :-- |
| Windows の音声入力（`Win + H`） | Microsoft のオンライン音声認識 | 使えない | Windows に付属 |
| Wispr Flow | 同社のサーバー | 使えない | 週ごとの語数制限つきで無料、超えるとサブスクリプション |
| Windows 11 の音声アクセス | お使いのコンピューター | 設定すれば使える | Windows に付属 |
| **Talktype** | **お使いのコンピューター** | **モデルをダウンロードすれば使える** | **無料、オープンソース** |

`Win + H` はダウンロード不要で、音声アクセスなら PC 全体の操作もできます。それが必要な方は、そちらをお使いください。

<sub>2026年12月30日に確認：[音声認識とプライバシー（Microsoft）](https://support.microsoft.com/en-us/help/4468250/)、[音声アクセス](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access)、Wispr Flow の[プライバシーページ](https://wisprflow.ai/privacy)と[料金プラン](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included)。</sub>

## 目次

- [機能](#機能)
- [速度](#速度)
- [モデル](#モデル)
- [デモ](#デモ)
- [スクリーンショット](#スクリーンショット)
- [インストール](#インストール)
- [使い方](#使い方)
- [ブランド](#ブランド)
- [技術構成](#技術構成)
- [ソースからのビルド](#ソースからのビルド)
- [注意事項](#注意事項)
- [コントリビューション](#コントリビューション)
- [ライセンス](#ライセンス)
- [Star の推移](#star-の推移)

## 機能

Talktype は、どの Windows プログラムでも、声をテキストに変えます。**話している間に**文字起こしを進め、キーを離すと結果を貼り付けます。サーバーもアカウントも利用状況の解析もありません。音声認識モデルはお使いのディスクにあります。

- **音声入力**：`Ctrl + Space`。押したまま話すか、一度タップして開始し、もう一度タップして終了します。`Esc` でキャンセルします。
- **画面表示**は、声に合わせて縁が反応します。**詳細設定 → オーバーレイ → ライブ**では、仮の単語が赤で表示され、確定すると色が変わります。貼り付けに成功するとチェックマークが表示されます。
- **Nemotron Streaming 3.5** は、話している間に単語を表示します。モデルをすぐにアンロードする設定でなければ、ライブ表示では起動時にモデルが準備されます。モノラル 16 kHz・16 ビットの WAV で遅延を測るには、`talktype.exe --transcribe-file voice.wav --live --json` を実行します。最初のテキストまでの時間には冒頭の無音が含まれ、モデルの読み込み時間は含まれません。
- **Parakeet Ultra** は、長い音声の分割を有効にすると、ライブ表示で定期的なプレビューを表示します。直近最大4秒分を使い、処理時間に応じて更新間隔を調整します。最終的なテキストには録音全体が使われます。
- **履歴**：テキストと音声を保存し、コピー、再生、再文字起こしができます。件数の制限や自動削除も設定できます。
- **ファイル**：音声ファイルをウィンドウにドロップすると文字起こしします。
- **カスタム単語**：名前や用語を追加すると、正しい表記で書き出されます。フィラー語の削除もできます。
- **英語に翻訳**：対応するモデルで利用できます。
- **AI による校正**（初期設定ではオフ）：設定したプロバイダーにテキストを送って修正します。テキストがコンピューターの外に出るのは、この機能だけです。
- アプリとインストーラーは **29 言語**に対応し、アラビア語とヘブライ語は右から左に表示されます。ライトとダークの両テーマがあります。

## 速度

| 場面 | 実測時間 |
| --- | --- |
| キーを押してからマイクが開くまで | 76～86 ms |
| モデルの初回読み込み | 0.6～0.7 s |
| キーを離してからテキストが出るまで（約11秒の発話） | 165、304、320 ms |
| モデル読み込み後の最初の一文の場合（7.9秒の発話、1.4.0） | 215、217、220 ms |

2026年12月17日に、最後の行のみ12月30日に合成音声と `--live --json` を使って測定しました。環境は Intel Core i5-1035G1、メモリ 32 GB、専用グラフィックスカードなしのノートパソコンで、Nemotron Streaming モデルをプロセッサー上で実行しています。1台のコンピューターでの数回の測定結果であり、お使いの環境では異なる場合があります。ライブ文字起こしに対応しないモデルは、キーを離してから処理を始めるため、より時間がかかります。

## モデル

カタログには 78 種類の音声認識モデルがあります。Talktype は使用言語とコンピューターに合わせておすすめを提示し、ダウンロード前に各モデルのサイズと速度を表示します。上記のコンピューターで、スペイン語のテスト文 16 文を使った結果は次のとおりです。

| モデル | キーを離してからの待ち時間 | 誤り |
| --- | --- | --- |
| Nemotron Streaming 3.5（ライブ） | 268 ms | 2.4% |
| Canary | 584 ms | 2.9% |
| Cohere Transcribe | 1149 ms | 1.7% |

ライセンスはモデルごとに異なり、各モデルのカードに表示されます。モデルは Hugging Face から一度ダウンロードすれば、その後はインターネット接続が不要です。

## デモ

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22秒、英語音声。最初は消音なので、音を出してご覧ください。9言語の字幕付きは[ウェブサイト](https://eyver.top/talktype/)で見られます。</sub>

## スクリーンショット

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="モデル画面：ダウンロード前に各モデルのサイズ、速度、対応言語を確認できます" width="100%"><br><sub>モデル画面：ダウンロード前に各モデルのサイズ、速度、対応言語を確認できます</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="履歴画面：音声入力ごとのテキストと音声" width="100%"><br><sub>履歴画面：音声入力ごとのテキストと音声</sub></td>
  </tr>
</table>

## インストール

<details open>
<summary><b>Windows 10 と 11（64 ビット）</b></summary>

1. [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) をダウンロードして開きます。Windows の警告が表示された場合は、「詳細情報」を選び、「実行」を選びます。
2. 使用する言語とモデルを選びます。おすすめのモデルはあらかじめ選択されています。
3. 入力したい場所にカーソルを置き、`Ctrl + Space` を押します。

インストール先は `%LOCALAPPDATA%\Programs\Talktype` です。削除するには、Windows の**設定 → アプリ**を使います。その際、設定と録音も削除できます。モデルは、ほかのアプリと共有する Hugging Face のフォルダーに残ります。

</details>

## 使い方

| やりたいこと | 操作 |
| :-- | :-- |
| 音声入力する | `Ctrl + Space` を押したまま話し、離す |
| キーを押し続けずに音声入力する | `Ctrl + Space` をタップして開始し、もう一度タップして終了 |
| キャンセルする | `Esc` |
| 話しながら単語を確認する | **詳細設定 → オーバーレイ → ライブ** |
| 録音を文字起こしする | 音声ファイルをウィンドウにドロップ |
| 名前を正しく表記させる | カスタム単語に追加 |

### コマンドライン

```
talktype.exe --toggle-transcription       音声入力を開始または停止
talktype.exe --transcribe-file voice.wav  WAV（16 kHz、モノラル）を文字起こしして終了
talktype.exe --list-models --json         利用できるモデル
talktype.exe --help                       その他すべて
```

## ブランド

**Talktype**：talk（話す）と type（打つ）。あなたが話せば、文字が打たれます。シンボルは2枚の翼でできた引用符で、声がテキストに変わる様子を表しています。

- **ファイル**：[ロゴとシンボル](./marca/logo)、[デザイントークン](./marca/tokens)（CSS、SCSS、DTCG、Tailwind）、[ブランドガイドライン（PDF）](./marca/manual/talktype-guidelines.pdf)。
- **色**：シンボルとメインボタンは赤 `#BF2508`、小さい翼はワイン色 `#4A0F2A`、インクは `#251815`、紙は `#F5F2F2`。ダークモードでは、背景が `#170C0A`、赤が `#F9674D` です。
- **書体**：見出しは Gabarito、それ以外は Hanken Grotesk です。
- **モーション**：翼が羽ばたきながら現れ、弾まずに静止します。すべての動きは Windows の視覚効果を減らす設定に従います。

## 技術構成

| 層 | 採用技術 |
| --- | --- |
| アプリ | Rust。画面は egui で、組み込みブラウザーは使いません |
| 音声入力カード | 専用の Windows ウィンドウを Direct2D と DirectWrite で描画 |
| トレイ、ショートカット、Windows 起動時の実行 | Tauri（ホストとしてのみ使用） |
| 文字起こし | ggml をプロセッサー上、または Vulkan 経由でグラフィックスカード上で実行 |
| インストーラー | Rust と egui。ユーザー単位で、管理者権限は不要。更新とアンインストールにも対応 |
| テスト | `cargo pruebas` |

| フォルダー | 内容 |
| --- | --- |
| `app/` | アプリ本体。`src/ui/` はウィンドウ、`src/overlay.rs` はカード |
| `instalador/` | インストーラー、アップデーター、アンインストーラー |
| `i18n/` | 29 言語のテキスト |
| `herramientas/` | パッケージ作成とライセンス表記 |
| `marca/` | ロゴ、トークン、ガイドライン、動画のソース |
| `docs/` | [ウェブサイト](https://eyver.top/talktype/)と画像 |

Rust でないのは音声認識エンジンだけで、C++ と Vulkan で書かれた ggml を使っています。これを書き直せば、各プロセッサー向けに何年も重ねてきた最適化が失われます。大切なのは速度です。

## ソースからのビルド

Rust、Visual Studio 2022 Build Tools、CMake、[Vulkan SDK](https://vulkan.lunarg.com/) が必要です。環境変数 `VULKAN_SDK` を設定し、SDK の `Lib` フォルダーを `LIB` に追加してください。Visual C++ ライブラリをインストーラーに同梱するには、`TALKTYPE_VC_REDIST_DIRS` にそれらのフォルダーを指定します。

繰り返しビルドする場合は、Cargo のターゲットディレクトリを SSD 上の同じ場所にしてください。3つのコマンドはいずれも、インクリメンタルな `rapido` プロファイルを共有します。初回ビルドでは C++ と Vulkan もコンパイルされます。LTO を使う場合は `cargo empaquetar release` を実行します。

```
cargo rapido
cargo pruebas
cargo empaquetar                    # dist/talktype-setup.exe を出力
```

## 注意事項

- 64 ビット版の Windows 10 と 11 のみに対応しています。
- インストーラーには有料の署名がないため、開くときに Windows の警告が表示されることがあります。

## コントリビューション

不具合を見つけた方、アイデアがある方は、[コントリビューションガイド](CONTRIBUTING.md)をご覧ください。脆弱性の報告は、[セキュリティポリシー](SECURITY.md)に従ってください。

## ライセンス

**eyverode**（[@eyverode](https://github.com/eyverode)）が制作しました。コードは [MIT ライセンス](LICENSE)です。それぞれのライセンスに基づくオープンソースコンポーネントを含み、[`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt) にまとめています。Gabarito と Hanken Grotesk はオープンフォント（SIL OFL）です。

## Star の推移

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Star の推移" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
