# GoRustOcr

独立 Rust OCR 推理库，从 [eFootball Bot V2](https://github.com/idhuanxiang/efootball-bot/tree/555f58556e521e73a110ce1ca6a4fff31e638888/v2/crates/v2-vision/src/rust_ocr) 提取。保留 Tiny / Small、动态输入尺寸、整图检测识别及指定区域单行识别。不包含游戏操作、抓屏、YOLO 或客户端逻辑。

## 本地运行

需要 Rust 工具链、与平台匹配的 ONNX Runtime 1.31 和本地 PP-OCRv6 模型/字典。模型和运行库不随仓库分发，使用已有 V2 安装的对应资源，或从上游按其条款取得。模型目录应包含：

- `v6_tiny/PP-OCRv6_det_tiny.onnx`、`PP-OCRv6_rec_tiny.onnx`、`ppocrv6_tiny_dict.txt`
- `v6/PP-OCRv6_det_small.onnx`、`PP-OCRv6_rec_small.onnx`、`ppocrv6_small_dict.txt`

```sh
cargo test --locked
cargo run --release --locked --example ocr_bgra -- /path/to/libonnxruntime.so /path/to/models tiny frame.bgra 1280 720
```

Windows 下传入 `onnxruntime.dll` 的路径。样例读入没有行填充的原始 BGRA；库接口可传入实际行跨度。整图识别输出用 0–1 归一化坐标，单行识别输入为像素坐标。独立库入口使用 CPU，并请求关闭 ORT 遥测。现有引擎三份源码保持原样，新增的是独立入口和样例。

保留原项目条款与署名，见 [UPSTREAM-TERMS.txt](UPSTREAM-TERMS.txt)。没有为此次复制额外声明开源许可；模型、字库及运行库按上游许可使用。
