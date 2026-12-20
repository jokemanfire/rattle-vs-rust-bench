# rattle vs rust：同样三个 kernel，速度差在哪

用 [Rattle](https://github.com/anthropics/rattle)（Anthropic 的依赖类型、可验证的类 Rust 语言，研究预览）和 Rust 写**完全相同的三个计算 kernel**，在同一台机器上测速、比校验和，并分析速度差异的来源。

> ⚠️ 本仓库里 **Rust 的数字是实测的；Rattle 的数字还没跑出来** —— 原因见「为什么 Rattle 还没跑」：Rattle 编译器要从 AnTT 自举，官方要求 32 GiB 内存 + 4–6 小时，而当前机器只有 15 GiB / 4 核 / 无 bazel。`rattle/` 代码、构建文件和脚本都已备好，在有工具链的机器上一条命令即可补上。

## 三个 kernel（两边逐行对应）

| kernel | 做什么 | 规模 | 测什么 |
| --- | --- | --- | --- |
| `sieve` | 埃拉托斯特尼筛，数 `≤ N` 的素数 | N = 50,000,000 | 内存带宽 + 分支/字节数组循环 |
| `matmul` | `C = A·B`，`i-k-j` 顺序，`f64` | 384×384 | 浮点乘加；**最容易看出后端差异**（FMA/向量化/循环优化） |
| `mandelbrot` | 1024×1024，最多 200 次迭代，数落在集合内的点 | 1024² | 浮点分支、标量循环 |

三个 kernel 的**计算结果必须一致**（同时验证「功能相同」）：

```
sieve_primes      3001134        # π(50M)
matmul_sum        339750829.000
mandelbrot_inside 208533
```

## 实测结果（Rust）

**机器**：Intel N100（4 核），15 GiB 内存，Linux x64；`rustc 1.80.0`；单线程；3 次取最快。

| kernel | Rust `--release` (LTO) | Rust `-C target-cpu=native` | 说明 |
| --- | --- | --- | --- |
| sieve | **490.0 ms** | 516.1 ms | 内存带宽受限，native 没收益（噪声内） |
| matmul | **26.7 ms** | **17.5 ms** | `native` 快 34%：FMA/AVX2 向量化生效 |
| mandelbrot | **175.1 ms** | 160.8 ms | 标量浮点，native 略快 |

原始输出在 [`results/rust.txt`](results/rust.txt)。复现：`scripts/compare.sh`（或 `cd rust && cargo build --release && ./target/release/bench`）。

这组数字本身就给对照一个很好的标尺：matmul 从 26.7 → 17.5 ms 说明 **“是否用上 FMA/向量化”就是 1.5× 的差别**；Rattle 的 O3 后端到底有没有生成 VEX/FMA，是它和 LLVM 差距的关键观察点。

## 为什么 Rattle 还没跑

Rattle 是自举的：编译器本身用 Rattle 写，首次要从 **AnTT**（它的依赖类型证明助手，Rust 实现）开始：

```sh
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

官方 `rattle/README.md` 写明：

- x86-64 Linux（AVX2）、**32 GiB 内存**、约 **10 GB 磁盘**，还要 bazel；
- 自举 **4–6 小时**（12 核）；之后增量重建约 45 分钟；
- 就算绕过证明用 `rattle build --unproved`，也**仍然需要先有自举好的 `build/rattle`**。

当前机器是 N100 / 15 GiB / 4 核，没有 bazel —— 直接起不来，所以没有编造数字。

## 在有工具链的机器上补齐 Rattle 结果

1. 按 [Rattle README](https://github.com/anthropics/rattle#building-from-source) 自举，得到 `rattle/build/rattle`；并在 `rattle/` 仓库里构建一遍 std 的 `.rti`：

   ```sh
   cd rattle && bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
   echo $PWD   # 记下 bazel-bin 的路径；本仓库 rattle/MODULE.bazel 的 local_path_override 也要指到 rattle/rattle
   ```

2. 用同样的 `rattle build --unproved` 命令编译本仓库的 `rattle/src/main.rt`（见 `scripts/compare.sh` 里的 `RATTLE*` 变量），或者直接改 `rattle/MODULE.bazel` 的路径后 `bazel build :bench`。

3. 跑：

   ```sh
   RATTLE=… RATTLE_LIBS="…--library-crates…" RATTLE_RTI_DIR=… scripts/compare.sh
   ```

   `scripts/compare.sh` 会先跑 Rust，再编 Rattle、分别写 `results/rust.txt` 和 `results/rattle.txt`。

## 我们预计差异会出现在哪（待 Rattle 数据验证的假设）

Rattle 官方宣称 O3 后端“与 LLVM O3 有竞争力”，并给了自己的初步数字（zlib 解压约 1.5× libdeflate、ray tracer 与业界相当）。对这三个 kernel，关键看三点：

1. **向量化与 FMA**：`matmul` 的内层 `c[i][j] += aik * b[k][j]` 是教科书式的可向量化循环。LLVM 在 `-C target-cpu=native` 下用了 AVX2/FMA（26.7 → 17.5 ms）；Rattle 后端若只生成标量指令，这一项会显著慢（可能 2–4×）。它的 `zlib` 例子用了手写 AVX-512 才拿到极限性能，说明自动向量化未必是强项。
2. **边界检查**：Rattle 默认内存安全、带边界检查；Rust 的 `vec[i]` 同样有边界检查，所以这里应是「同一水平」——除非 Rattle 的证明能消除检查而 Rust 不能（在 `--unproved` 下两边都没证明，所以更接近直接比后端）。
3. **分支与循环形状**：`mandelbrot` 的 `while iter < max_iter` 带早退分支，`sieve` 是纯内存访问。这类负载对后端差异不敏感，预计两边接近（±20% 以内）。

如果实测和上面假设不符，差异本身就指出了是哪一类优化（向量化 / 内联 / 代码布局）没做到位——这正是这组 benchmark 想看的东西。

## 目录

```
rust/       Cargo 工程（release: opt-level=3, lto, codegen-units=1）
rattle/     Bazel 模块 + src/main.rt（同三个 kernel，Rust dialect，无证明）
scripts/    compare.sh
results/    rust.txt（实测）；rattle.txt 待生成
```

## 许可

本仓库代码 MIT；Rattle 本身 Apache-2.0，见其仓库。
