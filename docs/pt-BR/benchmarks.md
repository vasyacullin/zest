# Comparação do tempo de CPU por quadro em Zest, GPUI, gpui-fast e dear-imgui-rs

[Zest](README.md) · [Documentação](index.md) · [English](../../benchmarks/README.md) · [Русский](../ru/benchmarks.md) · [简体中文](../zh-CN/benchmarks.md) · [Español](../es/benchmarks.md) · [日本語](../ja/benchmarks.md) · **Português (Brasil)**

**Nesta página** · [Reproduzir a tabela publicada](#reproduzir-a-tabela-publicada) · [Executar os testes](#executar-os-testes) · [O que cada teste faz](#o-que-cada-teste-faz) · [Medição e interpretação](#medição-e-interpretação)

Os quatro binários de produção usam o mesmo [gerador de cenas](../../benchmarks/src/lib.rs). A comparação tem [um workspace Cargo próprio](../../benchmarks/Cargo.toml) e arquivo de bloqueio, assim a instalação do Zest dispensa as dependências dos testes. GPUI e gpui-fast compilam o [mesmo adaptador](../../benchmarks/src/gpui.rs) com crates diferentes.

## Reproduzir a tabela publicada

Os [resultados do Windows](README.md#testes-de-tempo-de-cpu-por-quadro) usam as [amostras brutas](../../benchmarks/windows-x64.csv) do repositório. Basta ter Python para recalcular a tabela ou compará-la com o README.

```sh
python benchmarks/run.py --report benchmarks/windows-x64.csv
python -B benchmarks/test_report.py
```

## Executar os testes

Na raiz do repositório, use uma versão estável recente do Rust, Python 3.11 ou superior e um compilador C++. A integração do Dear ImGui compila a biblioteca nativa a partir do código-fonte. No Windows, use MSVC. As dependências dos testes podem exigir um Rust mais novo que o próprio Zest.

```sh
cargo build --manifest-path benchmarks/Cargo.toml --workspace --release --locked
cargo test --manifest-path benchmarks/Cargo.toml -p frame-bench --locked
python benchmarks/run.py --smoke
python -m pip install psutil
python benchmarks/run.py --cpu 10 --above-normal --output local.csv
python benchmarks/run.py --report local.csv
```

Se usar outro diretório de destino do Cargo, passe `--bin-dir <target>/release` aos comandos de teste rápido e medição.

A medição no Windows usou as opções acima. `--cpu 10` fixa o executor e os quatro programas no processador lógico 10, contando do zero, em um i7-6950X de 10 núcleos e 20 threads. `--above-normal` inicia apenas os binários do teste com prioridade Above Normal no Windows. Outras compilações rodaram durante todo o teste. A afinidade reduz migrações entre núcleos, mas ainda há disputa pelo núcleo físico, cache e memória. Pequenas diferenças podem variar entre execuções.

Escolha um processador disponível ou omita `--cpu` para o agendamento normal. Omita `--above-normal` nos outros sistemas. Para medir sem compilações simultâneas, use `python benchmarks/run.py --quiet --output idle.csv`. Esse modo procura processos de compilação, build e vinculação a cada 100 ms e descarta medições sobrepostas. Processos curtos podem passar despercebidos. Use `--timeout` para alterar em segundos o limite de uma hora. Apenas `--cpu` e `--quiet` exigem psutil. Nenhuma opção altera outros processos.

## O que cada teste faz

Cada cena ocupa 800 × 600 pixels lógicos em escala 1. Todas as células são opacas. O ponteiro fica parado. Não há rótulos, ícones, transições ou sombras.

| Caso | Trabalho por quadro |
| --- | --- |
| `canvas-1200` | Desenhar 40 × 30 quadrados de 20 × 20 pixels. Mudar todas as cores. |
| `canvas-4800` | Desenhar 80 × 60 quadrados de 10 × 10 pixels. Mudar todas as cores. |
| `buttons-240` | Dispor 12 linhas de 20 amostras clicáveis de 40 × 50 pixels. Mudar todas as cores e manter as chaves. |
| `reflow-240` | Manter as chaves. Trocar entre si as larguras de 32 e 48 pixels e mudar todas as cores. |
| `scroll-240` | Avançar uma linha em uma janela de 12 linhas. Preservar chaves e cores de 220 células, remover 20 e adicionar 20. O gerador fornece só a faixa visível. |

Os dois casos de desenho usam um único canvas ou lista de desenho. Para células clicáveis, o [Zest](../../benchmarks/src/zest.rs) usa regiões com chave e semântica de botão, o GPUI usa linhas flex de divs com chaves e tratadores de clique e o [dear-imgui-rs](../../benchmarks/src/imgui.rs) usa layout nativo por cursor, IDs numéricos e botões invisíveis com retângulos preenchidos. Mede-se o registro de entrada em repouso. Cliques, roda do mouse e virtualização de listas ficam de fora.

O teste compara quantidade, geometria e cor dos retângulos com o gerador em dois quadros de aquecimento e outro após a medição. Examina a lista do Zest, os quadriláteros desenhados pelo GPUI e os vértices e a contagem de índices do Dear ImGui. `--smoke` valida todos os quadros sem registrar tempos.

## Medição e interpretação

O cronômetro mede o tempo decorrido na chamada inteira ao adaptador de CPU, incluindo código do aplicativo, layout, desenho e limpeza no fim do quadro dentro dessa chamada. Inicialização, criação de janela, validação e impressão ficam fora da medição.

- O Zest chama `Context::frame` e descarta o instantâneo retornado.
- As duas compilações do GPUI usam `test-support`, uma janela de teste, `Window::refresh`, `Window::draw` e a limpeza necessária da arena. A validação lê `painted_quads()` fora da medição.
- O Dear ImGui chama `Context::frame` e `render_legacy` com o atlas de fontes já inicializado. A saída já contém vértices e índices.

Os custos internos diferem. O Zest produz uma lista de desenho com dados próprios e mantém uma árvore semântica. O GPUI retém uma cena. O Dear ImGui gera dados de triângulos. As janelas de teste usam um sistema simulado de fontes, por isso todos os backends omitem texto. Trabalho de GPU, apresentação, latência de entrada e políticas de redesenho em repouso ficam fora da comparação. Para texto e rolagem, veja o [teste de quadros do Zest](performance.md).

Cada binário executa os cinco casos em ordem. Cada caso tem 80 quadros de aquecimento e 500 medidos. Em oito rodadas, cada binário ocupa cada posição duas vezes e cada par ordenado de vizinhos ocorre com a mesma frequência. O CSV guarda os tempos na ordem original em nanossegundos e os valores p50, p95 e p99 de cada ensaio pelo método do posto mais próximo. O relatório verifica postos, ordem e contagens antes de exibir em microssegundos a mediana dos oito p50 e a dos oito p95. Tempos menores indicam menos tempo de CPU para o trabalho medido nessa máquina.
