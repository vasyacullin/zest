# Compilar o hospedeiro experimental do Zest para iOS

[Zest](README.md) · [Documentação](index.md) · [English](../ios.md) · [Русский](../ru/ios.md) · [简体中文](../zh-CN/ios.md) · [Español](../es/ios.md) · [日本語](../ja/ios.md) · **Português (Brasil)**

O [diário de campo](../../demos/adaptive/src/main.rs) usa a mesma tela em Rust no iOS. A biblioteca e a demonstração passaram pela verificação de compilação cruzada para iPhone de 64 bits e simulador Apple Silicon. A vinculação final com o SDK do Xcode e os testes de UIKit e Metal exigem um Mac. A execução em aparelho físico e a compilação para a App Store ainda não foram verificadas.

## Compilar para o simulador

No macOS, selecione o Xcode como diretório de desenvolvimento e instale um ambiente recente do simulador de iOS. No Apple Silicon, execute os comandos na raiz do repositório.

```sh
rustup target add aarch64-apple-ios-sim
bash demos/adaptive/ios/build-simulator.sh
```

No Mac Intel, use `x86_64-apple-ios` tanto no destino quanto no caminho do pacote. Veja o [guia de destinos iOS do Rust](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html). O [script](../../demos/adaptive/ios/build-simulator.sh) gera o binário de depuração, copia as [configurações do pacote](../../demos/adaptive/ios/Info.plist), assina o aplicativo local para o simulador com uma assinatura ad hoc e imprime o caminho. Inicie o simulador, obtenha o UDID com `xcrun simctl list devices booted` e substitua `SIMULATOR_UDID` por esse identificador.

```sh
xcrun simctl install SIMULATOR_UDID target/aarch64-apple-ios-sim/debug/ZestJournal.app
xcrun simctl launch SIMULATOR_UDID org.zestui.journal
```

Adicione o destino do Rust com `rustup target add aarch64-apple-ios` e execute `cargo check -p zest-adaptive --target aarch64-apple-ios --locked` para verificar a compilação para o aparelho. A compilação para um dispositivo real também exige provisionamento e identidade de assinatura. O exemplo requer iOS 15 ou posterior.

## O que verificar no dispositivo

Ative o recurso `ios` na fachada `zest`. Chame `zest::ios::run` na thread principal com `WindowOptions`, um `Context` e a tela. O hospedeiro usa uma janela e o ciclo de vida de aplicativos do winit.

- Confira as quatro bordas em retrato e paisagem. A superfície do Metal cobre a janela. `ui.viewport()` exclui as margens do sistema e o teclado acoplado, medido com o [guia de layout do teclado do UIKit](https://developer.apple.com/documentation/uikit/uiview/keyboardlayoutguide).
- Digite em um rascunho, gire o aparelho e volte do segundo plano. Confira o cursor, o campo visível e o botão de salvar. O editor em foco usa uma `UITextView` do UIKit sobre os limites lógicos do campo. Selecione uma palavra, mova as alças e teste o menu nativo. Inclua um caractere fora do BMP para testar a conversão entre posições UTF-16 e deslocamentos em bytes do Rust.
- Ative e desative o VoiceOver com o aplicativo aberto. O hospedeiro mapeia os nós visíveis do Zest para rótulos e controles do UIKit com nomes, valores e estados de habilitação. Deslize entre os elementos, ative uma nota, abra um modal e confira se o foco permanece nele. O próprio editor é um elemento acessível do UIKit. A seleção e o VoiceOver passaram pela compilação cruzada e ainda exigem teste físico.
- Simule um [aviso de memória](widgets.md#pressão-de-memória) durante a edição. Continue digitando e confira se o rascunho e o ponto de inserção foram preservados.
- Teste **Копировать** (Copiar) com uma nota em cirílico. A [área de transferência](https://developer.apple.com/documentation/uikit/uipasteboard/setdata%28_%3Aforpasteboardtype%3A%29) usa texto simples em UTF-8. O diário guarda as edições na memória do processo e as perde ao reiniciá-lo.
