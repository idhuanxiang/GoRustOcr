# GoRustOcr

**独立、轻量、可本地部署的 Rust OCR 推理库。** 从 [eFootball Bot V2](https://github.com/idhuanxiang/efootball-bot) 的 GoRustOcr 模块提取，基于 PP-OCRv6 与 ONNX Runtime，不需要游戏客户端、截图采集、YOLO、Python 推理服务或网络服务。

> **署名与引用要求：** 使用、引用、转载、二次开发或重新分发本项目时，请保留项目名称 **GoRustOcr**，标明 OCR 项目维护者 **Henry（[@idhuanxiang](https://github.com/idhuanxiang)）**，同时保留来源项目原始作者 **Dabao#1392（[原项目](https://github.com/abababaaaa/efootball-bot)）** 的署名及来源链接。不得移除署名或违反原项目条款进行商业化分发。详见 [UPSTREAM-TERMS.txt](UPSTREAM-TERMS.txt)。

## 特性

- **Tiny / Small** 两档 PP-OCRv6：整图检测识别、指定区域单行识别，动态输入尺寸。
- **低开销 CPU 推理**：复用张量与缓冲区、尺寸分桶批处理、有界并行识字会话。
- **可选增量识别**：对重复或变化较少的界面，按像素验证复用检测与文字结果；普通整图识别默认重新推理。
- **局部复核**：复用引擎的数字识别、Small 单行复查及局部读取模式。
- **分阶段计时**：记录预处理、检测、后处理、识字、复读及缓存行数，便于在同机比较性能。
- **可选 GPU 后端**：DirectML（GPU 检测 + CPU 识字）与 CUDA；默认 CPU，显式请求的后端初始化失败时返回错误。

上述实现源自 [eFootball Bot 的 OCR 核心（d481e5c）](https://github.com/idhuanxiang/efootball-bot/tree/d481e5c76cde0a3db6fe1ea6e1030b4d4be82195/v2/crates/v2-vision/src/rust_ocr)。独立库只包含 OCR 核心及适配入口，不同步游戏状态机、自动选卡、截图、控制器或自动更新。

## 快速开始

需要 Rust 工具链、与平台匹配的 ONNX Runtime 1.31 和本地 PP-OCRv6 模型/字典。模型、字典、运行库和训练截图不随仓库分发，请依据各自上游许可自行准备。模型目录结构：

```text
models/
├── v6_tiny/
│   ├── PP-OCRv6_det_tiny.onnx
│   ├── PP-OCRv6_rec_tiny.onnx
│   └── ppocrv6_tiny_dict.txt
└── v6/
    ├── PP-OCRv6_det_small.onnx
    ├── PP-OCRv6_rec_small.onnx
    └── ppocrv6_small_dict.txt
```

```sh
cargo test --locked
cargo run --release --locked --example ocr_bgra -- /path/to/libonnxruntime.so /path/to/models tiny frame.bgra 1280 720
```

Windows 下传入 `onnxruntime.dll` 的路径。样例读取紧密排列的 BGRA 图像，库接口支持真实行跨度。整图输出使用 0–1 归一化坐标；单行输入边界以像素为单位。

```rust
use gorustocr::{Bgra, GoRustOcr, ReadMode, Tier};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut ocr = GoRustOcr::open(
    Path::new("onnxruntime.dll"),
    Path::new("models"),
    Tier::Tiny,
    4,
)?;
let data = std::fs::read("frame.bgra")?;
let frame = Bgra { data: &data, w: 1280, h: 720, stride: 1280 * 4 };
let words = ocr.recognize(&frame)?;
let _menu_words = ocr.recognize_with_mode(&frame, ReadMode::Menu)?;
println!("{:?}", ocr.last_timings());
Ok(())
}
```

需要显卡推理时，构建启用 `directml` 或 `cuda` feature，并使用对应的 ONNX Runtime 运行库；通过 `GoRustOcr::open_with_backend` 显式选择后端。不包含宿主的自动测速选卡或回退策略。使用前请在实际机器验证，不能根据公开跑分推断本机速度。

## 验证与性能

本次同步的 CPU 默认构建与全部可选 feature 构建均通过 18 项测试（包括两个保留的示例测试）。Linux 上使用本地 ONNX Runtime 1.31 和 Tiny / Small 模型，均成功读取合成测试图片中的两行文字。尚未验证 Windows DirectML / CUDA 的实际推理速度；不宣称性能提升幅度。[性能分析方法](docs/performance-methods.md)

## 许可与贡献

- OCR 项目维护：**Henry**（[@idhuanxiang](https://github.com/idhuanxiang)）
- 提取来源：[eFootball Bot V2](https://github.com/idhuanxiang/efootball-bot)
- 来源项目原作者：**Dabao#1392**（[abababaaaa/efootball-bot](https://github.com/abababaaaa/efootball-bot)）
- 上游依赖：[ONNX Runtime](https://github.com/microsoft/onnxruntime)、[ort](https://github.com/pykeio/ort)、[PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR)、[Rayon](https://github.com/rayon-rs/rayon)

公开源码不等于授予新的开源许可或商业授权。保留 [原项目条款与署名](UPSTREAM-TERMS.txt)；第三方模型、字典与运行库遵循各自许可。欢迎通过 GitHub Issues 反馈 OCR 库问题，请勿上传包含私人信息的训练数据或截图。
