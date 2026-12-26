# Testes de desempenho do Zest para quadros na CPU, texto e renderização na GPU

[Zest](README.md) · [Documentação](index.md) · [English](../performance.md) · [Русский](../ru/performance.md) · [简体中文](../zh-CN/performance.md) · [Español](../es/performance.md) · [日本語](../ja/performance.md) · **Português (Brasil)**

**Nesta página** · [Comparação de quatro bibliotecas de interface](#comparação-de-quatro-bibliotecas-de-interface) · [Quadros com widgets](#quadros-com-widgets) · [Verificações na GPU](#verificações-na-gpu)

## Comparação de quatro bibliotecas de interface

O [workspace de comparação](benchmarks.md) mede o tempo de CPU das mesmas cenas no Zest, GPUI, gpui-fast e dear-imgui-rs. Lá estão os [resultados](README.md#testes-de-tempo-de-cpu-por-quadro) e uma tabela que você pode reproduzir. Os quatro adaptadores usam escala 1 e omitem o texto. O teste exclusivo do Zest abaixo usa escala de DPI de 125%, composição de glifos e entrada real. Os tempos correspondem a cargas de trabalho diferentes.

## Quadros com widgets

[Como repetir a comparação sem compilações em segundo plano](#como-repetir-a-comparação-sem-compilações-em-segundo-plano) · [Exemplo de resultados](#exemplo-de-resultados) · [Scroll sem compilações em segundo plano](#scroll-sem-compilações-em-segundo-plano)

Execute o [benchmark de CPU](../../crates/zest-widgets/benches/frames.rs) na raiz do workspace. Os dois comandos usam o mesmo executável otimizado.

```sh
cargo bench -p zest-widgets --bench frames --locked
cargo bench -p zest-widgets --bench frames --locked -- --no-glyph-cache
```

Cada caso constrói uma janela completa de 800 × 700 pixels lógicos com escala de DPI de 125%. A contagem começa antes de processar a entrada e termina quando `Context::frame` gera o layout, a lista de desenho e os pixels do texto visível. A medição inclui a execução da closure do aplicativo, atualização da cena, cálculo do layout, composição de glifos, rasterização e desenho. Ficam de fora a preparação inicial, as asserções, a destruição do snapshot, o trabalho da GPU, a apresentação e a espera por eventos.

- **Redraw** força o redesenho do mesmo formulário. O formulário não solicita um temporizador.
- **Animate** simula o movimento de uma mola em uma barra de progresso com passos de 16 ms.
- **Edit** insere e remove uma letra cirílica em um campo com vários alfabetos.
- **Scroll** avança uma linha de 30 pixels em uma lista de 100.000 linhas.
- **Jump** avança 709 linhas e volta ao início ao passar do fim da lista. A área visível de 420 pixels mostra 14 linhas e há mais duas preparadas em cada extremidade.

Cada execução aquece por 24 quadros e mede os próximos 200. Para CI, `--smoke` usa 2 quadros de aquecimento e 14 de medição. O teste verifica o comportamento do cache, o foco, a entrada de texto, os deslocamentos de rolagem, o tamanho da cena e o reaproveitamento do layout. Não há limite de tempo para aprovação.

### Como repetir a comparação sem compilações em segundo plano

No Windows, compile primeiro o benchmark e copie o caminho de `frames-*.exe` exibido na saída. Quando a compilação terminar, execute o [script de medição](../../crates/zest-widgets/benches/quiet.ps1) com esse arquivo.

```powershell
cargo bench --locked -p zest-widgets --bench frames --no-run
.\crates\zest-widgets\benches\quiet.ps1 -Executable "<path to frames.exe>" -MaxWaitSeconds 1200
```

O script aguarda o encerramento dos processos do Cargo, do compilador e do vinculador. Após um intervalo sem atividade, faz nova verificação. Durante cada execução, monitora a atividade a cada 100 ms e descarta a execução se detectar uma compilação simultânea. A sequência do cache é desligado, ligado, ligado, desligado, desligado e ligado. Para cada percentil, o script informa a mediana de três valores em milissegundos. Se o tempo limite expirar, a série incompleta perde a validade. O script não pausa nem interrompe outros processos.

### Exemplo de resultados

No Windows x86-64 com Intel Core i7-6950X, plano de energia Alto desempenho e Rust 1.100.1, foram feitas três execuções por configuração. A tabela mostra os percentis em milissegundos pelo método do posto mais próximo. Cada célula é a mediana dos três percentis correspondentes. A sequência do cache foi desligado, ligado, ligado, desligado, desligado e ligado.

| Carga | Cache | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| Redraw | Desativado | 0.054 | 0.078 | 0.328 |
| Redraw | Ativado | 0.052 | 0.063 | 0.151 |
| Animate | Desativado | 0.056 | 0.084 | 0.277 |
| Animate | Ativado | 0.058 | 0.067 | 0.258 |
| Edit | Desativado | 0.334 | 0.458 | 0.933 |
| Edit | Ativado | 0.184 | 0.345 | 0.642 |
| Scroll | Desativado | 0.599 | 0.733 | 1.244 |
| Scroll | Ativado | 0.522 | 1.169 | 2.676 |
| Jump | Desativado | 2.639 | 3.197 | 3.821 |
| Jump | Ativado | 1.286 | 2.035 | 3.988 |

Também havia compilações em segundo plano. O cache reduziu o tempo típico de edição e de salto na lista. Nesta amostra, p95 e p99 de Scroll aumentaram. Veja a [nova medição](#scroll-sem-compilações-em-segundo-plano) abaixo.

Os contadores de trabalho foram idênticos em todas as execuções de cada configuração. Redraw e Animate reutilizaram o layout e todos os pixels de texto. Edit e Scroll compuseram e rasterizaram um rótulo por quadro. Jump compôs 18 e rasterizou 14. Das 30.800 solicitações de glifos em Jump, 30.792 foram atendidas pelo cache de máscaras. As máscaras ocuparam 12 KiB com arredondamento para cima e o pico de pixels de texto em um quadro foi de 215 KiB. Esses rótulos curtos compartilham muitos glifos. Fontes grandes e sistemas de escrita variados podem mudar a taxa de acertos. Veja [gerenciamento de memória](widgets.md#pressão-de-memória).

### Scroll sem compilações em segundo plano

Em 13 de dezembro de 2026, foram feitas duas séries no mesmo computador com Windows e i7-6950X, Rust 1.100.1 e plano Alto desempenho. Ambas usaram o mesmo executável `frames` otimizado. O [script](../../crates/zest-widgets/benches/quiet.ps1) descartou uma execução na primeira série quando outra compilação começou. Não houve atividade de compilação detectada nas 12 execuções aceitas. Cada linha resume três execuções de 200 quadros medidos após 24 de aquecimento. Os tempos estão em milissegundos. As três últimas colunas trazem as medianas dos percentis de cada execução.

| Série | Cache | Valores individuais de p95 | p50 | p95 | p99 |
| --- | --- | --- | ---: | ---: | ---: |
| 1 | Desativado | 0.417, 0.396, 0.395 | 0.379 | 0.396 | 0.424 |
| 1 | Ativado | 0.347, 0.333, 0.329 | 0.311 | 0.333 | 0.350 |
| 2 | Desativado | 0.397, 0.402, 0.395 | 0.379 | 0.397 | 0.421 |
| 2 | Ativado | 0.330, 0.334, 0.342 | 0.311 | 0.334 | 0.360 |

O cache reduziu o p95 de rolagem em cerca de 16% nas duas séries. Cada quadro ainda exigia compor e rasterizar um novo rótulo. Com o cache ativado, 2.192 de 2.200 solicitações de glifos por execução foram atendidas pelo cache de máscaras. Como a lentidão anterior não se repetiu, o código de rolagem foi mantido. Os resultados valem para essa lista e configuração de fonte. Não identificam a causa do pico anterior.

## Verificações na GPU

Execute explicitamente os testes de hardware. Eles cobrem recortes aninhados sob rotação, controles deslocados, desfoque, prévias do atlas, gradientes com várias paradas, camadas isoladas, imagens WESL personalizadas e leitura de marcas de tempo. Veja em [análise de desempenho](devtools.md#interpretar-os-gráficos) o significado de cada tempo e os limites do percentual da GPU.

```sh
cargo test --locked -p zest-gpu --all-features --test effects --test gradients --test layers --test material --test profile -- --ignored --nocapture
```

Execute os exemplos interativos no modo de teste rápido.

```sh
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-adaptive --locked -- --smoke
cargo run -p zest-quad --locked -- --smoke
```

No Windows, passe `--backend dx12` ou `--backend vulkan` depois de `--`. O [teste do atlas](../../demos/gallery/src/gpu_checks.rs) da galeria renderiza 20 rótulos com recorte a 125% de escala de DPI, com e sem empacotamento. Os mesmos pixels exigem uma chamada de desenho da interface com empacotamento e 20 sem ele. O teste também verifica a remoção de entradas, a liberação de memória e a reprodução de um pacote de renderização antigo. O editor de materiais mede o reaproveitamento da área de visualização. A demo de quadriláteros de baixo nível verifica bordas de formas, gradientes, recortes arredondados aninhados, sombras, reutilização do buffer circular de envio e redimensionamento da superfície.

O diário compara snapshots antes e depois do redimensionamento e da liberação de memória. Em uma RTX 5060 com DX12, repetir a mesma passagem com MSAA 4× podia alterar algumas cores nas bordas em um nível da escala de 8 bits. Para DX12 com quatro amostras, o teste permite essa diferença em até 0,01% dos pixels. O alfa precisa coincidir. As demais configurações e as comparações do atlas da galeria exigem pixels idênticos. As verificações de leitura sincronizam a GPU de propósito. Para quadros normais, use `render` ou `bundle` e meça a apresentação separadamente.
