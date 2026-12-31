# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| [Latest release](https://github.com/eyverode/talktype/releases/latest) | Yes |
| Anything older | No |

## Reporting a Vulnerability

Please don't report security vulnerabilities through public GitHub issues or pull requests.

Instead, report them through GitHub's [private vulnerability reporting](https://github.com/eyverode/talktype/security/advisories/new).

Say which version you used, your Windows version, the steps to repeat it and what someone could get from it. Leave out real recordings, transcriptions and API keys.

You should get a reply within 7 days. If the vulnerability is accepted, a fix will be released and a security advisory published, crediting you unless you ask not to be. If it's declined, you'll be told why.

Please don't disclose the vulnerability publicly until a fix has been released.

## What counts

- Audio, text or keystrokes leaving the computer without the user turning on AI clean-up.
- The microphone recording when the app shows that it is not.
- An update or a model that is installed although its SHA-256 does not match.
- An audio file, a model or a settings file that runs code when it is opened.
- Text pasted into a window other than the one in front.

## What doesn't

- The Windows warning when opening the installer: it has no paid signature. Compare its SHA-256 with the one in the release.
- Programs already running as the same user, which can read the clipboard, the history and the settings folder. An API key you add for AI clean-up is stored there as plain text.
- Text sent to the AI provider you set up yourself.
- Mistakes in a transcription.
