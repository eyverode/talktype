<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>Hablas y ya está escrito.</strong></p>
  <p>Dictado por voz para Windows, escrito en Rust. Pulsas una tecla, hablas y el texto aparece donde tengas el cursor. Todo ocurre en tu equipo.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="Última versión"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 y 11 de 64 bits">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">Web</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">Descargar</a> ·
    <a href="#funciones">Funciones</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · Español · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype: hablas y ya está escrito" width="100%">
</p>

## Por qué Talktype

Dictar solo sirve si es más rápido que teclear. Lo decide la espera al terminar de hablar: por eso Talktype transcribe mientras hablas y pone el texto primero: no hay servidor al que esperar, y el audio y el historial se guardan después de pegar.

| | Adónde va tu voz | Sin internet | Precio |
| :-- | :-- | :-- | :-- |
| Dictado de Windows (`Win + H`) | Al reconocimiento en línea de Microsoft | No | Incluido en Windows |
| Wispr Flow | A sus servidores | No | Gratis con un límite semanal de palabras; después, suscripción |
| Acceso por voz de Windows 11 | A tu equipo | Sí, tras configurarlo | Incluido en Windows |
| **Talktype** | **A tu equipo** | **Sí, tras bajar un modelo** | **Gratis y de código abierto** |

`Win + H` no necesita descargas y el acceso por voz también maneja todo el PC: si es lo que buscas, úsalos.

<sub>Comprobado el 30 de diciembre de 2026: [Microsoft sobre voz y privacidad](https://support.microsoft.com/en-us/help/4468250/), [acceso por voz](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access) y, de Wispr Flow, [privacidad](https://wisprflow.ai/privacy) y [planes](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included).</sub>

## Contenido

- [Funciones](#funciones)
- [Velocidad](#velocidad)
- [Modelos](#modelos)
- [Demo](#demo)
- [Capturas](#capturas)
- [Instalación](#instalación)
- [Uso](#uso)
- [Marca](#marca)
- [Tecnología](#tecnología)
- [Compilar desde el código](#compilar-desde-el-código)
- [Notas](#notas)
- [Contribuir](#contribuir)
- [Licencia](#licencia)
- [Historial de estrellas](#historial-de-estrellas)

## Funciones

Talktype convierte tu voz en texto en cualquier programa de Windows. Transcribe **mientras hablas** y al soltar la tecla pega el resultado. No usa servidor, cuenta ni analítica: el modelo de voz vive en tu disco.

- **Dictar**: `Ctrl + Espacio`. Mantén pulsado mientras hablas, o toca una vez para empezar y otra para terminar. `Esc` cancela.
- **En pantalla** el borde reacciona a tu voz. En **Avanzado → Superposición → En vivo**, las palabras provisionales aparecen en rojo y cambian de color al confirmarse. La marca de verificación aparece cuando termina el pegado.
- **Nemotron Streaming 3.5** muestra palabras mientras hablas. En la vista En vivo, Talktype prepara el modelo al abrirse salvo que hayas elegido liberarlo de la memoria de inmediato. Para medirlo con un WAV mono de 16 kHz y 16 bits, usa `talktype.exe --transcribe-file voz.wav --live --json`. El tiempo hasta el primer texto incluye el silencio inicial y excluye la carga del modelo.
- **Parakeet Ultra** ofrece avances periódicos en la vista En vivo con **División de audio largo** activada. Usa hasta cuatro segundos recientes y ajusta la frecuencia según la carga. El texto final usa toda la grabación.
- **Historial**: guarda texto y audio para copiar, escuchar o transcribir otra vez. Se puede limitar o borrar solo.
- **Archivos**: suelta un audio en la ventana y lo transcribe.
- **Tus palabras**: añade nombres propios y términos para que los escriba bien. También puede quitar muletillas.
- **Traducir al inglés**, con los modelos que lo permiten.
- **Repaso con IA** (apagado de serie): envía el texto al proveedor que configures para corregirlo. Es la única función que saca tu texto del equipo.
- **29 idiomas** en la app y el instalador, de derecha a izquierda en árabe y hebreo, en claro y oscuro.

## Velocidad

| Momento | Tiempo medido |
| --- | --- |
| Abrir el micrófono al pulsar la tecla | 76–86 ms |
| Cargar el modelo la primera vez | 0,6–0,7 s |
| De soltar la tecla al texto, con unos 11 s de voz | 165, 304 y 320 ms |
| Lo mismo en la primera frase tras cargar el modelo (7,9 s de voz, 1.4.0) | 215, 217 y 220 ms |

Medido el 17 de diciembre de 2026, y la última fila el 30 de diciembre con una voz sintética y `--live --json`, en un portátil con Intel Core i5-1035G1, 32 GB de memoria y sin tarjeta gráfica dedicada, con el modelo Nemotron Streaming en el procesador. Son pocas tomas en un solo equipo: el tuyo puede dar otros números. Los modelos que no transcriben en directo empiezan al soltar la tecla y tardan más.

## Modelos

El catálogo trae 78 modelos de voz. Talktype recomienda según tus idiomas y tu equipo, y dice cuánto ocupa y cómo de rápido va cada uno antes de bajarlo. Con 16 frases de prueba en español en el equipo de arriba:

| Modelo | Espera al soltar | Errores |
| --- | --- | --- |
| Nemotron Streaming 3.5 (en directo) | 268 ms | 2,4 % |
| Canary | 584 ms | 2,9 % |
| Cohere Transcribe | 1149 ms | 1,7 % |

Cada modelo tiene su propia licencia, que se ve en su ficha. Se bajan una vez de Hugging Face y después no hace falta internet.

## Demo

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22 segundos, en inglés. Empieza sin sonido: actívalo. Con subtítulos en nueve idiomas, en [la web](https://eyver.top/talktype/).</sub>

## Capturas

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="La página de modelos: cuánto ocupa, cómo de rápido va y qué idiomas tiene cada uno antes de bajarlo" width="100%"><br><sub>La página de modelos: cuánto ocupa, cómo de rápido va y qué idiomas tiene cada uno antes de bajarlo</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="El historial, con el texto y el audio de cada dictado" width="100%"><br><sub>El historial, con el texto y el audio de cada dictado</sub></td>
  </tr>
</table>

## Instalación

<details open>
<summary><b>Windows 10 y 11 de 64 bits</b></summary>

1. Descarga [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) y ábrelo. Si Windows avisa, pulsa «Más información» y «Ejecutar de todas formas».
2. Elige tus idiomas y un modelo. El recomendado ya viene marcado.
3. Pon el cursor donde quieras escribir y pulsa `Ctrl + Espacio`.

Se instala en `%LOCALAPPDATA%\Programs\Talktype`. Para quitarlo, usa **Configuración → Aplicaciones** de Windows: puedes borrar también tus ajustes y grabaciones. Los modelos se quedan en la carpeta de Hugging Face, que otras apps comparten.

</details>

## Uso

| Para… | Haz esto |
| :-- | :-- |
| Dictar | Mantén `Ctrl + Espacio` mientras hablas y suelta |
| Dictar sin mantener | Toca `Ctrl + Espacio` para empezar y otra vez para terminar |
| Cancelar | `Esc` |
| Ver las palabras mientras hablas | **Avanzado → Superposición → En vivo** |
| Transcribir una grabación | Suelta el audio en la ventana |
| Que escriba bien un nombre | Añádelo a tus palabras |

### Línea de comandos

```
talktype.exe --toggle-transcription      empieza o termina un dictado
talktype.exe --transcribe-file voz.wav   transcribe un WAV (16 kHz, mono) y sale
talktype.exe --list-models --json        modelos disponibles
talktype.exe --help                      todo lo demás
```

## Marca

**Talktype**: hablas y escribe. El símbolo son unas comillas hechas con dos alas: la voz que se convierte en texto.

- **Archivos**: [logo y símbolo](./marca/logo), [tokens](./marca/tokens) (CSS, SCSS, DTCG, Tailwind) y [manual de marca en PDF](./marca/manual/talktype-manual.pdf).
- **Color**: rojo `#BF2508` para el símbolo y el botón principal, vino `#4A0F2A` para el ala pequeña, tinta `#251815`, papel `#F5F2F2`. En oscuro, fondo `#170C0A` y rojo `#F9674D`.
- **Tipografía**: Gabarito para los títulos y Hanken Grotesk para lo demás.
- **Movimiento**: las alas llegan batiendo y se asientan sin rebote. Todo respeta «reducir movimiento» de Windows.

## Tecnología

| Capa | Elección |
| --- | --- |
| App | Rust. Interfaz con egui, sin navegador incrustado |
| Tarjeta de dictado | ventana propia de Windows dibujada con Direct2D y DirectWrite |
| Bandeja, atajos e inicio con Windows | Tauri, usado solo como anfitrión |
| Transcripción | ggml en el procesador o, con Vulkan, en la tarjeta gráfica |
| Instalador | Rust y egui, por usuario y sin permisos de administrador; también actualiza y desinstala |
| Pruebas | `cargo pruebas` |

| Carpeta | Qué hay |
| --- | --- |
| `app/` | la aplicación; `src/ui/` es la ventana y `src/overlay.rs` la tarjeta |
| `instalador/` | el instalador, el actualizador y el desinstalador |
| `i18n/` | los textos en 29 idiomas |
| `herramientas/` | empaquetar y generar los avisos de licencia |
| `marca/` | logo, tokens, manual y la fuente del vídeo |
| `docs/` | la [web](https://eyver.top/talktype/) y las imágenes |

El motor de voz es la única parte que no es Rust: ggml, en C++ y Vulkan. Reescribirlo tiraría años de ajuste para cada procesador, y aquí lo que importa es la velocidad.

## Compilar desde el código

Necesita Rust, las Build Tools de Visual Studio 2022, CMake y el [SDK de Vulkan](https://vulkan.lunarg.com/), con `VULKAN_SDK` en el entorno y su carpeta `Lib` en `LIB`. Para que el instalador lleve las bibliotecas de Visual C++, `TALKTYPE_VC_REDIST_DIRS` apunta a sus carpetas.

Para iterar, usa el mismo directorio de Cargo en un SSD y conserva la caché. Los tres comandos comparten el perfil incremental `rapido`. La primera compilación aún incluye C++ y Vulkan. Para compilar con LTO, usa `cargo empaquetar release`.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # deja dist/talktype-setup.exe
```

## Notas

- Solo Windows 10 y 11 de 64 bits.
- El instalador no lleva firma de pago, así que Windows puede avisar al abrirlo.

## Contribuir

¿Un fallo o una idea? Lee la [guía para contribuir](CONTRIBUTING.md). Para avisar de una vulnerabilidad, sigue la [política de seguridad](SECURITY.md).

## Licencia

Hecho por **eyverode** ([@eyverode](https://github.com/eyverode)). Código con [licencia MIT](LICENSE). Incluye componentes de código abierto con sus propias licencias, reunidas en [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt). Gabarito y Hanken Grotesk son fuentes abiertas (SIL OFL).

## Historial de estrellas

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Historial de estrellas" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
