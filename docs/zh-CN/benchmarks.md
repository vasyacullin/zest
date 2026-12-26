# Zest、GPUI、gpui-fast 和 dear-imgui-rs 的 CPU 帧耗时对比

[Zest](README.md) · [文档](index.md) · [English](../../benchmarks/README.md) · [Русский](../ru/benchmarks.md) · **简体中文** · [Español](../es/benchmarks.md) · [日本語](../ja/benchmarks.md) · [Português (Brasil)](../pt-BR/benchmarks.md)

**本页内容** · [复现已发布的表格](#复现已发布的表格) · [运行测试](#运行测试) · [各场景的工作内容](#各场景的工作内容) · [计时与结果解读](#计时与结果解读)

四个发布版程序使用同一个[场景生成器](../../benchmarks/src/lib.rs)。对比测试有[独立的 Cargo 工作区](../../benchmarks/Cargo.toml)和锁文件，因此安装 Zest 不会引入基准测试依赖。GPUI 和 gpui-fast 使用不同的 crate 编译[同一个适配器](../../benchmarks/src/gpui.rs)。

## 复现已发布的表格

[Windows 结果](README.md#cpu-帧耗时基准测试)使用仓库中的[原始样本](../../benchmarks/windows-x64.csv)计算。只需 Python 即可重新生成表格或与 README 核对。

```sh
python benchmarks/run.py --report benchmarks/windows-x64.csv
python -B benchmarks/test_report.py
```

## 运行测试

在仓库根目录使用较新的稳定版 Rust、Python 3.11 以上版本和 C++ 编译器。Dear ImGui 绑定会从源码构建原生库。Windows 上使用 MSVC 工具链。测试依赖可能比 Zest 本身要求更高的 Rust 版本。

```sh
cargo build --manifest-path benchmarks/Cargo.toml --workspace --release --locked
cargo test --manifest-path benchmarks/Cargo.toml -p frame-bench --locked
python benchmarks/run.py --smoke
python -m pip install psutil
python benchmarks/run.py --cpu 10 --above-normal --output local.csv
python benchmarks/run.py --report local.csv
```

若自定义了 Cargo 构建目录，请为冒烟测试和测量命令传入 `--bin-dir <target>/release`。

记录的 Windows 测试使用上述参数。`--cpu 10` 将运行器和四个程序绑定到 10 核 20 线程 i7-6950X 的逻辑处理器 10（从零计数）。`--above-normal` 仅把测试程序设为 Windows 的 Above Normal 优先级。整个测试期间还有其他编译任务。绑定可减少跨核迁移，但仍会争用同一个物理核心、缓存和内存。细微差异可能随轮次变化。

选择本机可用的处理器，或省略 `--cpu` 让系统正常调度。其他操作系统上省略 `--above-normal`。要排除并行编译，运行 `python benchmarks/run.py --quiet --output idle.csv`。此模式每 100 毫秒检查编译、构建和链接进程并丢弃有重叠的测试。短进程可能漏检。用 `--timeout` 按秒调整默认一小时的超时。只有 `--cpu` 和 `--quiet` 需要 psutil。所有选项都不会修改其他进程。

## 各场景的工作内容

每个场景占 800 × 600 逻辑像素，缩放为 1。所有单元格完全不透明。指针静止。场景不含标签、图标、过渡和阴影。

| 用例 | 每帧工作 |
| --- | --- |
| `canvas-1200` | 绘制 40 × 30 个大小为 20 × 20 像素的方块，更新所有颜色。 |
| `canvas-4800` | 绘制 80 × 60 个大小为 10 × 10 像素的方块，更新所有颜色。 |
| `buttons-240` | 排列 12 行，每行 20 个 40 × 50 像素的可点击色块。更换所有颜色，保留原键。 |
| `reflow-240` | 保留原键，交换 32 与 48 像素的列宽并更换所有颜色。 |
| `scroll-240` | 将 12 行的窗口前移一行。保留 220 个单元格的键和颜色，移除 20 个并新增 20 个。生成器只提供可见范围。 |

两个绘图用例使用单个画布或绘制列表。对于可点击单元格，[Zest](../../benchmarks/src/zest.rs) 使用具有按钮语义的带键区域，GPUI 使用带键和点击处理器的 div 组成弹性行，[dear-imgui-rs](../../benchmarks/src/imgui.rs) 使用原生光标布局、数字 ID 和带填充矩形的隐形按钮。测试测量空闲时注册输入的开销，不计点击、滚轮处理或列表虚拟化。

测试工具在两个预热帧和测量后的一个独立帧中，对照生成器验证矩形数量、几何和颜色。它检查 Zest 的绘制列表、GPUI 实际绘制的四边形以及 Dear ImGui 的顶点和索引数量。`--smoke` 验证每一帧，不写入计时数据。

## 计时与结果解读

计时器记录 CPU 适配器完整调用的实际经过时间，包括应用代码、布局、绘制和调用内的帧末清理。启动、窗口创建、验证和打印均在计时之外。

- Zest 调用 `Context::frame` 并释放返回的快照。
- 两个 GPUI 构建都使用 `test-support`、测试窗口、`Window::refresh`、`Window::draw` 并执行必要的内存区清理。验证在计时外读取 `painted_quads()`。
- Dear ImGui 预先初始化字体图集，再调用 `Context::frame` 和 `render_legacy`。输出已包含顶点和索引。

这些接口的内部开销各不相同。Zest 生成持有自身数据的绘制列表，并维护语义树。GPUI 保留场景。Dear ImGui 构建三角形数据。测试窗口使用占位字体系统，所以所有后端都省略文本。对比不含 GPU 工作、画面呈现、输入延迟和空闲重绘策略。文本和滚动负载见 [Zest 帧基准测试](performance.md)。

每个程序依次运行五个用例。每个用例预热 80 帧并测量 500 帧。共八轮，每个程序在每个位置出现两次，每种有序相邻组合出现的次数相同。CSV 按顺序保存每帧的纳秒耗时及每次测试按最近秩法计算的 p50、p95 和 p99。报告先验证秩、顺序和样本数量，再以微秒输出八个 p50 和八个 p95 各自的中位数。数值越低，该机器执行所测工作所需的 CPU 时间越短。
