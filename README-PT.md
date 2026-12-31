<div align="center">
  <img src="docs/assets/icono.svg" alt="Talktype" width="96">
  <h1>Talktype</h1>
  <p><strong>Você fala e já está escrito.</strong></p>
  <p>Ditado por voz para Windows, escrito em Rust. Pressione uma tecla, fale, e o texto aparece onde estiver o cursor. Tudo acontece no seu computador.</p>

  <p>
    <a href="https://github.com/eyverode/talktype/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/talktype?style=flat-square&color=BF2508" alt="Versão mais recente"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-333?style=flat-square" alt="Windows 10 e 11 de 64 bits">
    <img src="https://img.shields.io/badge/Rust-333?style=flat-square&logo=rust" alt="Rust">
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-333?style=flat-square" alt="MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/talktype/">Site</a> ·
    <a href="https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe">Baixar</a> ·
    <a href="#recursos">Recursos</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · Português · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.png" alt="Talktype: você fala e já está escrito" width="100%">
</p>

## Por que o Talktype

Ditar só vale a pena quando é mais rápido do que digitar. O que decide isso é a espera depois que você para de falar. Por isso o Talktype transcreve enquanto você fala e entrega o texto em primeiro lugar: não há servidor para esperar, e o áudio e o histórico são salvos depois de colar.

| | Para onde vai a sua voz | Sem internet | Preço |
| :-- | :-- | :-- | :-- |
| Digitação por voz do Windows (`Win + H`) | Reconhecimento on-line da Microsoft | Não | Incluída no Windows |
| Wispr Flow | Servidores próprios | Não | Grátis com um limite semanal de palavras; depois, assinatura |
| Acesso por voz no Windows 11 | Seu computador | Sim, depois de configurar | Incluído no Windows |
| **Talktype** | **Seu computador** | **Sim, depois de baixar um modelo** | **Grátis, de código aberto** |

`Win + H` não exige nenhum download, e o acesso por voz também controla o PC inteiro: se é disso que você precisa, use-os.

<sub>Verificado em 30 de dezembro de 2026: [Microsoft sobre fala e privacidade](https://support.microsoft.com/en-us/help/4468250/), [acesso por voz](https://support.microsoft.com/en-US/Accessibility/windows/voice-access/set-up-voice-access) e, do Wispr Flow, a [página de privacidade](https://wisprflow.ai/privacy) e os [planos](https://docs.wisprflow.ai/articles/9559327591-flow-plans-and-what-s-included).</sub>

## Sumário

- [Recursos](#recursos)
- [Velocidade](#velocidade)
- [Modelos](#modelos)
- [Demonstração](#demonstração)
- [Capturas de tela](#capturas-de-tela)
- [Instalação](#instalação)
- [Como usar](#como-usar)
- [Marca](#marca)
- [Tecnologia](#tecnologia)
- [Compilar a partir do código-fonte](#compilar-a-partir-do-código-fonte)
- [Observações](#observações)
- [Como contribuir](#como-contribuir)
- [Licença](#licença)
- [Histórico de estrelas](#histórico-de-estrelas)

## Recursos

O Talktype transforma a sua voz em texto em qualquer programa do Windows. Ele transcreve **enquanto você fala** e cola o resultado quando você solta a tecla. Não há servidor, conta nem análise de uso: o modelo de fala fica no seu disco.

- **Ditar**: `Ctrl + Space`. Segure enquanto fala, ou toque uma vez para começar e outra para parar. `Esc` cancela.
- **Na tela**, a borda reage à sua voz. Em **Avançado → Sobreposição → Ao vivo**, as palavras provisórias aparecem em vermelho e mudam de cor quando são confirmadas. Uma marca de verificação indica que o texto foi colado.
- **Nemotron Streaming 3.5** mostra as palavras enquanto você fala. A visualização Ao vivo prepara o modelo na inicialização, a menos que você o descarregue imediatamente. Para medir a latência com um WAV mono de 16 kHz e 16 bits, execute `talktype.exe --transcribe-file voice.wav --live --json`. O tempo até o primeiro texto inclui o silêncio inicial e não inclui o carregamento do modelo.
- **Parakeet Ultra** oferece prévias periódicas na visualização Ao vivo com a divisão de áudio longo ativada. Ele usa até quatro segundos recentes e ajusta a frequência de atualização ao tempo de processamento. O texto final usa a gravação inteira.
- **Histórico**: guarda o texto e o áudio para você copiar, ouvir ou transcrever de novo. Ele pode ser limitado ou apagado automaticamente.
- **Arquivos**: solte um arquivo de áudio na janela para transcrevê-lo.
- **Suas palavras**: adicione nomes e termos para que sejam escritos corretamente. Ele também pode remover palavras de preenchimento.
- **Traduzir para o inglês**, com os modelos compatíveis.
- **Revisão com IA** (desativada por padrão): envia o texto ao provedor que você configurar para corrigi-lo. É o único recurso que faz o seu texto sair do computador.
- **29 idiomas** no aplicativo e no instalador, da direita para a esquerda em árabe e hebraico, nos temas claro e escuro.

## Velocidade

| Momento | Tempo medido |
| --- | --- |
| Abrir o microfone ao pressionar a tecla | 76–86 ms |
| Carregar o modelo pela primeira vez | 0,6–0,7 s |
| De soltar a tecla até o texto, com cerca de 11 s de fala | 165, 304 e 320 ms |
| O mesmo para a primeira frase depois de carregar o modelo (7,9 s de fala, 1.4.0) | 215, 217 e 220 ms |

Medido em 17 de dezembro de 2026, e a última linha em 30 de dezembro com uma voz sintética e `--live --json`, em um notebook com Intel Core i5-1035G1, 32 GB de memória e sem placa de vídeo dedicada, executando o modelo Nemotron Streaming no processador. São poucas medições em um único computador: no seu, os números podem ser diferentes. Os modelos que não transcrevem ao vivo só começam quando você solta a tecla e demoram mais.

## Modelos

O catálogo tem 78 modelos de fala. O Talktype faz recomendações de acordo com os seus idiomas e o seu computador e mostra o tamanho e a velocidade de cada um antes do download. Com 16 frases de teste em espanhol no computador acima:

| Modelo | Espera depois de soltar | Erros |
| --- | --- | --- |
| Nemotron Streaming 3.5 (ao vivo) | 268 ms | 2,4% |
| Canary | 584 ms | 2,9% |
| Cohere Transcribe | 1149 ms | 1,7% |

Cada modelo tem a própria licença, exibida na respectiva ficha. Eles são baixados uma única vez do Hugging Face; depois disso, você não precisa de internet.

## Demonstração

https://github.com/user-attachments/assets/a0c5d16e-412a-4ff7-acc4-45e7d3c3fcab

<sub>22 segundos, em inglês. Começa sem som: ative-o. Com legendas em nove idiomas, no [site](https://eyver.top/talktype/).</sub>

## Capturas de tela

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/modelos-en.webp" alt="A página de modelos: tamanho, velocidade e idiomas de cada um antes do download" width="100%"><br><sub>A página de modelos: tamanho, velocidade e idiomas de cada um antes do download</sub></td>
    <td width="50%" valign="top"><img src="docs/assets/historial-en.webp" alt="O histórico, com o texto e o áudio de cada ditado" width="100%"><br><sub>O histórico, com o texto e o áudio de cada ditado</sub></td>
  </tr>
</table>

## Instalação

<details open>
<summary><b>Windows 10 e 11 de 64 bits</b></summary>

1. Baixe o [`talktype-setup.exe`](https://github.com/eyverode/talktype/releases/latest/download/talktype-setup.exe) e abra-o. Se o Windows exibir um aviso, escolha “Mais informações” e depois “Executar assim mesmo”.
2. Escolha os seus idiomas e um modelo. O recomendado já vem selecionado.
3. Coloque o cursor onde quer escrever e pressione `Ctrl + Space`.

A instalação é feita em `%LOCALAPPDATA%\Programs\Talktype`. Para remover o programa, use **Configurações → Aplicativos** do Windows: você também pode excluir suas configurações e gravações. Os modelos permanecem na pasta do Hugging Face, que é compartilhada com outros aplicativos.

</details>

## Como usar

| Para… | Faça isto |
| :-- | :-- |
| Ditar | Segure `Ctrl + Space` enquanto fala e depois solte |
| Ditar sem segurar | Toque em `Ctrl + Space` para começar e de novo para terminar |
| Cancelar | `Esc` |
| Ver as palavras enquanto fala | **Avançado → Sobreposição → Ao vivo** |
| Transcrever uma gravação | Solte o arquivo de áudio na janela |
| Acertar a grafia de um nome | Adicione-o às suas palavras |

### Linha de comando

```
talktype.exe --toggle-transcription       inicia ou encerra um ditado
talktype.exe --transcribe-file voice.wav  transcreve um WAV (16 kHz, mono) e sai
talktype.exe --list-models --json         modelos disponíveis
talktype.exe --help                       todo o resto
```

## Marca

**Talktype**: você fala e ele digita. O símbolo é um par de aspas formado por duas asas: a voz se transformando em texto.

- **Arquivos**: [logotipo e símbolo](./marca/logo), [tokens](./marca/tokens) (CSS, SCSS, DTCG, Tailwind) e [manual da marca em PDF](./marca/manual/talktype-guidelines.pdf).
- **Cor**: vermelho `#BF2508` para o símbolo e o botão principal, vinho `#4A0F2A` para a asa menor, tinta `#251815`, papel `#F5F2F2`. No modo escuro, fundo `#170C0A` e vermelho `#F9674D`.
- **Tipografia**: Gabarito nos títulos e Hanken Grotesk em todo o resto.
- **Movimento**: as asas entram batendo e pousam sem quicar. Tudo respeita a configuração de redução de movimento do Windows.

## Tecnologia

| Camada | Escolha |
| --- | --- |
| Aplicativo | Rust. Interface em egui, sem navegador incorporado |
| Cartão de ditado | janela própria do Windows, desenhada com Direct2D e DirectWrite |
| Bandeja, atalhos e inicialização com o Windows | Tauri, usado apenas como hospedeiro |
| Transcrição | ggml no processador ou, via Vulkan, na placa de vídeo |
| Instalador | Rust e egui, por usuário e sem direitos de administrador; também atualiza e desinstala |
| Testes | `cargo pruebas` |

| Pasta | Conteúdo |
| --- | --- |
| `app/` | o aplicativo; `src/ui/` é a janela e `src/overlay.rs`, o cartão |
| `instalador/` | o instalador, o atualizador e o desinstalador |
| `i18n/` | os textos em 29 idiomas |
| `herramientas/` | empacotamento e avisos de licença |
| `marca/` | logotipo, tokens, manual da marca e o código-fonte do vídeo |
| `docs/` | o [site](https://eyver.top/talktype/) e as imagens |

O motor de fala é a única parte que não é em Rust: ggml, em C++ e Vulkan. Reescrevê-lo jogaria fora anos de ajustes para cada processador, e o que importa aqui é a velocidade.

## Compilar a partir do código-fonte

Você precisa do Rust, das Build Tools do Visual Studio 2022, do CMake e do [Vulkan SDK](https://vulkan.lunarg.com/), com `VULKAN_SDK` no ambiente e a pasta `Lib` dele em `LIB`. Para incluir as bibliotecas do Visual C++ no instalador, aponte `TALKTYPE_VC_REDIST_DIRS` para as respectivas pastas.

Mantenha o mesmo diretório de destino do Cargo em um SSD para as compilações seguintes. Os três comandos compartilham o perfil incremental `rapido`. A primeira compilação ainda compila C++ e Vulkan. Para LTO, execute `cargo empaquetar release`.

```
cargo rapido
cargo pruebas
cargo empaquetar                    # gera dist/talktype-setup.exe
```

## Observações

- Somente Windows 10 e 11 de 64 bits.
- O instalador não tem assinatura paga, por isso o Windows pode exibir um aviso quando você o abrir.

## Como contribuir

Encontrou um bug ou tem uma ideia? Leia o [guia de contribuição](CONTRIBUTING.md). Para relatar uma vulnerabilidade, siga a [política de segurança](SECURITY.md).

## Licença

Feito por **eyverode** ([@eyverode](https://github.com/eyverode)). Código sob a [licença MIT](LICENSE). Inclui componentes de código aberto sob suas próprias licenças, reunidas em [`LICENCIAS-TERCEROS.txt`](LICENCIAS-TERCEROS.txt). Gabarito e Hanken Grotesk são fontes abertas (SIL OFL).

## Histórico de estrelas

<a href="https://www.star-history.com/?repos=eyverode%2Ftalktype&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&theme=dark&legend=bottom-right" />
   <img alt="Histórico de estrelas" src="https://api.star-history.com/chart?repos=eyverode/talktype&type=date&legend=bottom-right" />
 </picture>
</a>
