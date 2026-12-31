<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>话音刚落，文字已成。</strong></p>
  <p>用 Rust 编写的 Windows 语音听写工具。按下按键，开口说话，文字就出现在光标处。一切都在你的电脑上完成。</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="最新版本"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="64 位 Windows 10 和 11">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">网站</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">下载</a> ·
    <a href="#功能">功能</a>
  </p>

  <p><sub><a href="README.md">English</a> · 简体中文 · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype：话音刚落，文字已成" width="100%">
</p>

## 为什么选择 Talktype

听写只有比打字快才有用，而关键在于说完之后的等待。所以 Talktype 边听边转写，并让文字优先：无需等待服务器，音频和历史记录在粘贴之后才保存。

| | 声音去向 | 断网可用 | 价格 |
| :-- | :-- | :-- | :-- |
| Windows 语音输入（`Win + H`） | 微软在线识别 | 否 | Windows 自带 |
| Wispr Flow | 它的服务器 | 否 | 免费版每周限字数，之后需订阅 |
| Windows 11 语音访问 | 你的电脑 | 完成设置后可以 | Windows 自带 |
| **Talktype** | **你的电脑** | **下载模型后可以** | **免费开源** |

`Win + H` 无需下载，语音访问还能操控整台电脑：如果这正是你需要的，就用它们。

<sub>核对于 2026 年 12 月 30 日：[微软：语音与隐私](https://support.microsoft.com/en-us/help/4468250/)、[语音访问](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access)、Wispr Flow 的[隐私说明](https://wisprflow.ai/privacy)与[套餐](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included)。</sub>

## 目录

- [功能](#功能)
- [速度](#速度)
- [模型](#模型)
- [演示](#演示)
- [截图](#截图)
- [安装](#安装)
- [使用](#使用)
- [品牌](#品牌)
- [技术](#技术)
- [从源码构建](#从源码构建)
- [说明](#说明)
- [参与贡献](#参与贡献)
- [许可证](#许可证)
- [Star 历史](#star-历史)

## 功能

Talktype 可在任何 Windows 程序里把你的声音变成文字。它**边听边转写**，松开按键就粘贴结果。没有服务器，不需要账号，也没有统计分析：语音模型就在你的硬盘上。

- **听写**：`Ctrl + 空格`。按住说话，或轻按一次开始、再按一次结束。`Esc` 取消。
- **屏幕提示**随音量变化。实时模式下，临时文字以红色显示，确认后恢复正常颜色。粘贴成功时会显示对勾。
- **Nemotron Streaming 3.5** 可在说话时显示文字。如果未选择立即卸载模型，实时视图将在启动时预加载模型。可用 `talktype.exe --transcribe-file voice.wav --live --json` 测量 16 kHz、16 位单声道 WAV 的延迟。首段文字的时间包含开头的静音，不包含模型加载时间。
- **Parakeet Ultra** 在实时视图和长音频分段均开启时提供定期预览，显示最近最多 4 秒的内容，并根据处理时间调整更新频率。最终结果使用完整录音。
- **历史记录**：保存文字和音频，可复制、播放或重新转写，也可限制数量或自动清除。
- **文件**：把音频文件拖到窗口里即可转写。
- **自定义词语**：添加人名和术语，让它写对。还可以去掉口头语。
- **翻译成英文**：适用于支持此功能的模型。
- **AI 润色**（默认关闭）：把文字发送给你设置的服务商进行修改。这是唯一会让文字离开电脑的功能。
- 应用和安装程序支持 **29 种语言**，阿拉伯语和希伯来语从右到左排版，有浅色和深色。

## 速度

| 环节 | 实测时间 |
| --- | --- |
| 按下按键到麦克风打开 | 76–86 毫秒 |
| 首次加载模型 | 0.6–0.7 秒 |
| 松开按键到出现文字（约 11 秒语音） | 165、304、320 毫秒 |
| 加载模型后的第一句（7.9 秒语音，1.4.0） | 215、217、220 毫秒 |

2026 年 12 月 17 日（最后一行为 12 月 30 日，使用合成语音和 `--live --json`）在一台 Intel Core i5-1035G1、32 GB 内存、无独立显卡的笔记本上测得，使用处理器运行 Nemotron Streaming 模型。这只是一台电脑上的少量测试，你的结果可能不同。不支持实时转写的模型要等松开按键后才开始，因此更慢。

## 模型

目录里有 78 个语音模型。Talktype 会根据你的语言和电脑给出推荐，并在下载前显示大小和速度。在上述电脑上用 16 句西班牙语测试：

| 模型 | 松开后的等待 | 错误率 |
| --- | --- | --- |
| Nemotron Streaming 3.5（实时） | 268 毫秒 | 2.4% |
| Canary | 584 毫秒 | 2.9% |
| Cohere Transcribe | 1149 毫秒 | 1.7% |

每个模型都有自己的许可证，显示在模型卡片上。模型只需从 Hugging Face 下载一次，之后无需联网。

## 演示

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>时长 22 秒，英语配音。默认静音播放，请打开声音。[网站上](https://eyver.top/talktype/)有九种语言的字幕。</sub>

## 截图

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="模型页面：下载前即可看到大小、速度和支持的语言" width="100%"><br><sub>模型页面：下载前即可看到大小、速度和支持的语言</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="历史记录，包含每次听写的文字和音频" width="100%"><br><sub>历史记录，包含每次听写的文字和音频</sub></td>
  </tr>
</table>

## 安装

<details open>
<summary><b>64 位 Windows 10 和 11</b></summary>

1. 下载并打开 [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe)。如果 Windows 提示，请选择“更多信息”，再选“仍要运行”。
2. 选择你的语言和一个模型，推荐的模型已经选好。
3. 把光标放在要输入的地方，按 `Ctrl + 空格`。

程序安装在 `%LOCALAPPDATA%\Programs\Talktype`。要卸载，请打开 Windows 的**设置 → 应用**，可以选择同时删除设置和录音。模型会留在与其他应用共用的 Hugging Face 文件夹里。

</details>

## 使用

| 想要… | 这样做 |
| :-- | :-- |
| 听写 | 按住 `Ctrl + 空格` 说话，然后松开 |
| 不按住听写 | 轻按 `Ctrl + 空格` 开始，再按一次结束 |
| 取消 | `Esc` |
| 边说边看文字 | 将悬浮窗设为实时模式 |
| 转写录音 | 把音频文件拖到窗口里 |
| 写对人名 | 加入自定义词语 |

### 命令行

```
talktype.exe --toggle-transcription       开始或结束听写
talktype.exe --transcribe-file voice.wav  转写 WAV（16 kHz 单声道）后退出
talktype.exe --list-models --json         列出可用模型
talktype.exe --help                       其他选项
```

## 品牌

**Talktype**：你说，它写。标志是由两只翅膀组成的引号，象征声音变成文字。

- **文件**：[标志与符号](./marca/logo)、[设计变量](./marca/tokens)（CSS、SCSS、DTCG、Tailwind）和[品牌手册 PDF](./marca/manual/talktype-guidelines.pdf)。
- **颜色**：红色 `#BF2508` 用于符号和主按钮，酒红 `#4A0F2A` 用于小翅膀，墨色 `#251815`，纸色 `#F5F2F2`。深色模式背景 `#170C0A`，红色 `#F9674D`。
- **字体**：标题用 Gabarito，其余用 Hanken Grotesk。
- **动效**：翅膀扇动入场，平稳落定，不回弹。全部遵循 Windows 的减少动画设置。

## 技术

| 层 | 选择 |
| --- | --- |
| 应用 | Rust，界面用 egui，不内嵌浏览器 |
| 听写卡片 | 独立的 Windows 窗口，用 Direct2D 和 DirectWrite 绘制 |
| 托盘、快捷键、开机启动 | Tauri，仅作宿主 |
| 转写 | ggml，使用处理器，或通过 Vulkan 使用显卡 |
| 安装程序 | Rust 和 egui，按用户安装，无需管理员权限；也负责更新和卸载 |
| 测试 | `cargo pruebas` |

| 文件夹 | 内容 |
| --- | --- |
| `app/` | 应用本体；`src/ui/` 是窗口，`src/overlay.rs` 是听写卡片 |
| `instalador/` | 安装、更新和卸载程序 |
| `i18n/` | 29 种语言的界面文字 |
| `herramientas/` | 打包与许可证声明 |
| `marca/` | 标志、设计变量、品牌手册和视频源文件 |
| `docs/` | [网站](https://eyver.top/talktype/)和图片 |

语音引擎是唯一不用 Rust 的部分：ggml，用 C++ 和 Vulkan 编写。重写会丢掉它多年来针对各种处理器的优化，而这里最重要的就是速度。

## 从源码构建

需要 Rust、Visual Studio 2022 Build Tools、CMake 和 [Vulkan SDK](https://vulkan.lunarg.com/)，环境变量 `VULKAN_SDK` 要设置好，并把它的 `Lib` 文件夹加入 `LIB`。若要在安装程序中附带 Visual C++ 库，请让 `TALKTYPE_VC_REDIST_DIRS` 指向相应文件夹。

在 SSD 上保留同一 Cargo 目标目录。以下三个命令共用增量编译配置 `rapido`。首次仍需编译 C++ 和 Vulkan。如需 LTO，请运行 `cargo empaquetar release`。

```
cargo rapido
cargo pruebas
cargo empaquetar                    # 生成 dist/talktype-setup.exe
```

## 说明

- 仅支持 64 位 Windows 10 和 11。
- 安装程序没有付费签名，打开时 Windows 可能会提示。

## 参与贡献

发现错误或有想法？请阅读[贡献指南](CONTRIBUTING.md)。报告漏洞请遵循[安全政策](SECURITY.md)。

## 许可证

作者 **eyverode**（[@eyverode](https://github.com/eyverode)）。代码采用 [MIT 许可证](LICENSE)。内含的开源组件各有许可证，汇总在 [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt)。Gabarito 和 Hanken Grotesk 是开放字体（SIL OFL）。

## Star 历史

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Star 历史" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
