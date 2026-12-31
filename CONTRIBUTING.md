# Contributing to Talktype

Thanks for helping out! Bug reports, ideas, fixes and translations are all welcome.

## Issues and questions

- **Bugs, ideas and questions:** [open an issue](https://github.com/eyverode/talktype/issues/new). For a bug, say what you did, what you expected and what happened, plus your version of Talktype and Windows, the speech model and the program you were dictating into.
- **For anything about speed**, add your processor and the result of `talktype.exe --transcribe-file voice.wav --live --json`.
- **Leave out** real recordings, transcriptions and API keys. The log can contain what you said: read it before attaching it.
- **Vulnerabilities** do not go in an issue. Report them in private, as the [security policy](SECURITY.md) explains.
- English, Spanish and Chinese are all fine.

Reports about **dedicated graphics cards, Bluetooth microphones and keyboards with a non-Latin layout** are especially useful, also when everything works.

## Before you start on code

- For anything small (a bug, a typo, a translation), go ahead and open a pull request.
- For anything large (a new screen, a new dependency, a change to how something works), open an issue first. That can save you work on something that might not fit.

## Building and checking

You need Rust, the Visual Studio 2022 Build Tools with CMake and the [Vulkan SDK](https://vulkan.lunarg.com/), with `VULKAN_SDK` in the environment and its `Lib` folder in `LIB`.

```
cargo rapido        # the app, for trying a change
cargo pruebas       # every test
cargo empaquetar    # dist/talktype-setup.exe
```

The first build compiles the speech engine in C++ and takes a while. Keep the target directory on an SSD.

## Writing the change

- **Everything stays on the computer.** The only connections are downloading models, checking for updates and the AI provider the user sets up.
- **Nothing waits between letting go of the key and the text.** No polling, no fixed pauses and no disk writes on that path. If one is unavoidable, say in a comment what it protects.
- **Rust for everything that is ours,** tools included. The speech engine is the exception.
- **Texts live in `i18n/`,** never in the code. A new one goes in every language; if you do not speak one, say so.
- **Changed a dependency?** Run `cargo licencias` and commit the result.
- **Not accepted:** analytics, accounts, an embedded browser, or code copied from another project without a licence that allows it.

## Pull requests

- **One pull request, one change.** A fix and an unrelated cleanup are two pull requests.
- **Title:** what changes for the person using it. The same goes for commit messages, in English.
- **Description:** what was wrong or missing, what changed, what you checked and what you could not check. Add "Fixes #13" when it closes an issue, and a picture before and after for anything you can see.
- If it changes what the README says, change every language. If you do not speak one of them, say so and it will be translated.

## License

By contributing, you agree that your contribution is licensed under the project's [MIT](LICENSE) license. Add only pictures, sounds and fonts you may share, with their license and author.
