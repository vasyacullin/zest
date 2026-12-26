# Demonstrações do Zest e atalhos de teclado

[Zest](README.md) · [Documentação](index.md) · [English](../demos.md) · [Русский](../ru/demos.md) · [简体中文](../zh-CN/demos.md) · [Español](../es/demos.md) · [日本語](../ja/demos.md) · **Português (Brasil)**

**Nesta página** · [Configurações do macOS](#configurações-do-macos) · [Studio](#studio) · [Acoplar abas entre duas janelas](#acoplar-abas-entre-duas-janelas) · [Galeria de componentes](#galeria-de-componentes) · [Misturador de camadas](#misturador-de-camadas) · [Material Lab](#material-lab) · [Diário de campo adaptável](#diário-de-campo-adaptável)

## Configurações do macOS

```sh
cargo run -p zest-gallery --example settings --locked
```

<p align="center">
  <a href="../settings-light.png"><img src="../settings-light.png" width="49%" alt="Configurações claras do Zest com barra lateral, prévias de aparência e interruptores"></a>
  <a href="../settings-dark.png"><img src="../settings-dark.png" width="49%" alt="Os mesmos controles de configuração do Zest no tema escuro"></a>
</p>

O [exemplo de configurações](../../demos/gallery/examples/settings.rs) abre uma janela de preferências em russo. Pressione **⌘F**, digite `шрифт` e pressione Enter para abrir as opções de texto. Use as setas para cima e para baixo na barra lateral ou **⌘1** a **⌘5** para mudar de seção. No Windows e no Linux, use Ctrl. **Предпросмотр** abre uma prévia. As alterações só valem nessa janela até fechá-la.

No macOS, **Авто** acompanha a aparência do sistema. Em outros desktops, o exemplo inicia com o [tema portátil do macOS](themes.md#controles-do-macos). Use `-- --dark` ou `-- --light` para escolher o modo inicial. Use `-- --page 3 --preview` para abrir as opções de texto com a prévia. Para uma captura Retina, acrescente `-- --scale 2 --capture settings.png`.

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="../studio-source.png"><img src="../studio-source.png" width="49%" alt="Código Rust, propriedades editáveis e prévia de um painel de vidro no Studio"></a>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="Editor de temas com prévia dos controles em tempo real"></a>
</p>

O [Studio](../../demos/gallery/examples/studio.rs) acompanha a aparência do sistema. No macOS, mantém a barra de título e os botões do sistema. O modo clássico usa uma barra própria em todos os desktops. Acrescente `-- --classic` para o tema padrão do Zest, `-- --source` para o editor de código ou `-- --theme` para o editor de temas. Em **Editions**, edite uma tiragem para atualizar o gráfico de barras. Mova colunas com a seta ao lado de cada filtro. Em **Source**, digite `Col` e escolha uma sugestão. A cor e a opacidade ajustam o gradiente atrás do painel de vidro girado.

**Show tray icon** instala um menu nativo até ocultar o ícone ou fechar o aplicativo. `--tray` ativa o menu ao iniciar. **Notify** pede ao sistema que envie uma notificação. **F12** abre o [inspetor](devtools.md) nas demonstrações com o hospedeiro padrão. Use `--inspect` para incluir a hierarquia na captura fora da tela.

Para gerar executáveis gráficos independentes no Windows, compile os dois exemplos com o comando abaixo.

```sh
cargo build -p zest-gallery --release --locked --features studio,windows-gui --example studio --example dock_windows
```

Com as configurações padrão do Cargo, os executáveis ficam em `target/release/examples`. Omita `windows-gui` para manter a saída no console.

Para o navegador, veja a [demonstração de WebGPU](webgpu.md).

## Acoplar abas entre duas janelas

```sh
cargo run -p zest-gallery --example dock_windows --locked
```

Coloque as janelas lado a lado, escolha **Save layout** e arraste **Copy** para a segunda janela. Edite o texto e escolha **Restore layout**. As duas janelas voltam ao layout salvo e o documento mantém as edições. O [exemplo](../../demos/gallery/examples/dock_windows.rs) guarda dois instantâneos JSON na memória durante a sessão. As duas janelas precisam estar abertas para restaurar o layout. Mover a última aba para fora fecha a janela.

## Galeria de componentes

[Menus aninhados](#menus-aninhados) · [Editor de gradientes](#editor-de-gradientes)

Use Rust 1.95 ou posterior. Abra a galeria interativa na raiz do repositório.

```sh
cargo run -p zest-gallery --locked
```

Arraste o marcador da onda, edite uma nota multilíngue, percorra 100 mil linhas com chaves, ajuste uma curva de Bézier, obtenha uma amostra de textura ou abra um diálogo. Em **Canvas**, reproduza a curva de tempo editada nos dois sentidos ou escolha uma mola. Em **Dialogs**, abra **Actions** ou clique com o botão direito no nome do workspace.

**Source** mostra o arquivo Rust do exemplo ativo. **Inspect** mostra controles, limites, foco e trabalho do quadro anterior. Experimente os temas claro, escuro e de alto contraste na barra lateral. Ctrl+K pesquisa comandos, Ctrl+1 a Ctrl+9 e Ctrl+0 abrem as dez primeiras páginas, Ctrl+M abre **Menus** e Ctrl+Shift+I inspeciona a página. No macOS, use Command.

Selecione **Edit** em Appearance ou pressione Ctrl+Shift+T para visualizar o tema. Copie o JSON para guardar a predefinição ou arraste um arquivo JSON para a galeria para acompanhar as alterações ao vivo. Veja os [arquivos de tema](themes.md).

```sh
cargo run -p zest-gallery --locked -- --page text --theme dark
cargo run -p zest-gallery --locked -- --page canvas --width 420 --height 780
cargo run -p zest-gallery --locked -- --page map
cargo run -p zest-gallery --locked -- --page colors
cargo run -p zest-gallery --locked -- --commands
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
cargo run -p zest-gallery --locked -- --capture target/gallery.png --scale 1.5
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-gallery --locked -- --window-smoke
```

`--capture` e `--smoke` usam a GPU sem abrir janela. `--window-smoke` abre duas janelas nativas e verifica o fechamento independente, a reativação por uma thread de trabalho e o redesenho programado. Use `--help` para ver os backends disponíveis.

Ative `windows-gui` para iniciar as três demonstrações pelo Explorador do Windows sem console. Use a compilação padrão para ver a saída no terminal.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

O [exemplo do mapa](../../demos/gallery/src/map.rs) usa um único `CanvasView` para consultar os blocos visíveis em uma grade de 1.024 × 1.024. Selecione uma estação no mapa ou nos botões abaixo. Arraste para mover e use Ctrl+roda do mouse ou o gesto de pinça para ampliar. Veja [coordenadas do documento e rótulos do canvas](widgets.md#navegação-em-um-documento).

Em **Colors**, escolha uma das cinco amostras. Arraste o marcador ou digite um valor hexadecimal para recolorir a paisagem. **Copy CSS** exporta a paleta inteira. Veja o [guia do seletor de cor](widgets.md#cores-e-controles-deslizantes-personalizados) e o [exemplo de paleta](../../demos/gallery/src/colors.rs).

![Seletor de cor e paleta interativa do pôr do sol](../colors.png)

### Menus aninhados

```sh
cargo run -p zest-gallery --locked -- --page menus
cargo run -p zest-gallery --locked -- --page menus --open-menu Design/Petals/Count --width 1500 --samples 4 --capture target/menus.png
```

![Barra de menus horizontal e ferramentas verticais com um submenu](../menus.png)

Em **Menus** (Ctrl+M), escolha **Design → Petals → Count → 8 petals**. Depois use **Palette → Cool → Tide** nas ferramentas verticais ou clique com o botão direito na roseta e escolha **Details → Grid lines**. Os três menus alteram o mesmo desenho. **File → Copy recipe** copia a paleta, o número de pétalas e a forma das pontas.

Compare o [menu vertical escuro](../menus-vertical.png) com o [layout estreito](../menus-touch.png). Quando as colunas não couberem, toque na seta ao lado do nome do menu pai para voltar um nível. Em prévias fora da tela, `--open-menu` aceita o caminho de itens habilitados separados por barras. Veja a [API de widgets](widgets.md#menus-aninhados) e o [código do exemplo](../../demos/gallery/src/menus.rs).

### Editor de gradientes

```sh
cargo run -p zest-gallery --locked -- --page gradients
```

![Sete paradas editáveis, gradiente cônico e seletor de cor ativo](../gradients.png)

Abra **Gradients** com Ctrl+9. Arraste uma parada ou selecione-a e toque na nova posição. Shift+clique insere a cor amostrada. **Add** divide o maior intervalo. Alterne entre **Linear**, **Radial** e **Conic** para comparar as mesmas cores. Desative **Layers** para ver só o fundo.

**Copy Rust** copia o preenchimento com a transparência e o ângulo ou raio atuais. Complete o valor hexadecimal antes de copiar. Cole o código em um escopo com `use zest::prelude::*;`. Veja os [controles do teclado](widgets.md#edição-de-gradientes) e o [código do exemplo](../../demos/gallery/src/gradients.rs).

## Misturador de camadas

```sh
cargo run -p zest-gallery --locked -- --page layers --samples 4
```

![Pôr do sol nas montanhas, dois veleiros e quatro controles para os picos](../layers.png)

Pressione **Ctrl+0** para abrir **Layers**. Selecione **Boats** e reduza **Opacity**. Velas, mastros e cascos perdem opacidade juntos. Zere **Saturation** para deixar os barcos cinza sem mudar as cores do lago. **Scene** ajusta toda a composição, incluindo as mudanças nos outros três grupos.

Clique na trilha, arraste o controle ou use as setas. **Original** ignora os ajustes sem perdê-los e **Reset** restaura a mistura inicial. **Copy Rust** copia as configurações da camada para usar com [`ui.layer_panel`](widgets.md#efeitos-de-camada) ou [`painter.with_layer`](paths.md#camadas-isoladas). O [exemplo](../../demos/gallery/src/layers.rs) desenha todas as formas com o Zest.

## Material Lab

Em Macs Intel com macOS 15, leia as [notas sobre o Metal](quickstart.md#metal-em-macs-com-intel) antes de iniciar a prévia 3D.

```sh
cargo run -p zest-workbench --locked
```

![Material Lab com prévia de WESL em tempo real, tabela de materiais e inspetor](../workbench.png)

Filtre 100 mil materiais com Ctrl+F, ordene colunas, arraste a prévia para girar a câmera e edite o acabamento no inspetor. Ctrl+Z desfaz todo o arraste de um controle deslizante. Arraste abas entre painéis ou até uma borda para dividi-los. F6 restaura o layout e Ctrl+K lista os comandos. Clique com o botão direito na área de visualização ou dê foco a ela e pressione Shift+F10 para redefinir a câmera, alternar a fixação, localizar o material ou copiar suas constantes.

A prévia desenha um [material WESL](../../demos/workbench/src/shaders) em uma textura no dispositivo `wgpu` da janela e a amostra diretamente na interface. O [código do Workbench](../../demos/workbench/src) mostra como atualizar essa textura só quando as entradas mudam.

A opção `--window-smoke` do Workbench também testa a recuperação. O programa destrói o próprio dispositivo wgpu após apresentar o quadro e verifica se o novo renderizador desenha a mesma área, recria o atlas de texto e rejeita IDs de imagem obsoletos.

```sh
cargo run -p zest-workbench --locked -- --capture target/workbench.png
cargo run -p zest-workbench --locked -- --menu --capture target/menu.png
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-workbench --locked -- --window-smoke
```

## Diário de campo adaptável

```sh
cargo run -p zest-adaptive --locked
cargo run -p zest-adaptive --locked -- --width 390 --height 844 --detail
cargo run -p zest-adaptive --locked -- --width 360 --height 720 --edit
```

![Diário de campo com lista rolável de registros e nota ilustrada](../adaptive.png)

Este exemplo em russo mostra dois painéis a partir de 780 pixels lógicos de largura. Em telas menores, toque em uma entrada para ler e use **Назад** (Voltar) ou Esc para retornar. A posição de rolagem e as edições pendentes sobrevivem ao redimensionamento. Ctrl+F foca a busca, Ctrl+N inicia um rascunho e Ctrl+S o salva durante a sessão. **Копировать** copia a nota para a área de transferência. Os dados ficam na memória. As [paisagens](../../demos/adaptive/src/art.rs) usam caminhos, gradientes e MSAA 4×. Os [testes](../../demos/adaptive/src/tests.rs) verificam toque e navegação pelo teclado sem janela.

A [demonstração Android](android.md) usa a mesma tela Rust e uma superfície Vulkan nativa. O hospedeiro cuida das margens do sistema, teclado virtual, área de transferência e recriação da superfície ao retomar. Para empacotar ARM64 e x86_64, instale Android SDK, NDK e `cargo-apk` e execute `cargo apk build -p zest-android --lib`.

O [hospedeiro experimental do iOS](ios.md) usa UIKit, Metal e o mesmo ponto de entrada `zest-adaptive`. No macOS, instale o destino do simulador e execute `bash demos/adaptive/ios/build-simulator.sh`. O código iOS passou pela compilação cruzada. Ainda é necessário verificar a execução em hardware Apple.
