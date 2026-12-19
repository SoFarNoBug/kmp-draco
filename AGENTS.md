# kmp-draco · AI 协作路由

## 项目概况

- 产品：**kmp-draco**（Draco **bitstream** 编解码；Kotlin + Rust `draco-core`）
- 身份：**ADR 0001**（独立仓）· **0002**（四端 bridge）· **0003**（decoder 半边 · 入口形态已被 0004 取代）· **0004**（公开 encode + 命名空间 API · **0.4 / ABI 3**）
- Maven：`io.github.sofarnobug:kmp-draco`（**0.2.0 / 0.3.0** Central 已发；**0.4.0** 坐标已抬，渠道见 CHANGELOG）；包 `com.jlj.kmp.draco`
- Native：CocoaPods `KmpDracoNative`（Trunk 只读 → git tag）· ohpm `@jlj/kmp-draco-native` · npm `@sofarnobug/kmp-draco-native`
- 桥：Android JNI · iOS/Ohos C ABI · H5 wasm-bindgen（ABI **3**）
- 渠道 SoT：[CHANGELOG.md](CHANGELOG.md)；发版：[CONTRIBUTING.md](CONTRIBUTING.md)
- 消费方：Holm ADR 0017（`holm-gltf` 硬依赖；0.4 入口/异常改名由 Holm **另单**跟，不绑本仓发版）

## 接手阅读顺序

1. 本文件
2. [CONTEXT.md](CONTEXT.md)
3. [ADR 0004](docs/adr/0004-draco-core-encode-align-api-namespaces.md)（当前公开面）· [0003](docs/adr/0003-decoder-parity-point-cloud-options.md) · [0001](docs/adr/0001-independent-rust-bitstream-android.md) · [0002](docs/adr/0002-ios-ohos-wasm-decode.md)
4. [README.md](README.md) · [docs/guide.md](docs/guide.md)
5. [CONTRIBUTING.md](CONTRIBUTING.md)

## 硬规则（摘录）

1. 只做 bitstream ↔ 分属性数组；禁止做成 glTF 加载器。
2. 公开 API **包含** encode（mesh / 点云 / 动画）；入口走 `Draco.mesh` / `pointCloud` / `animation`（ADR 0004）。
3. 失败必须抛 `DracoException`；禁止静默空几何。
4. GPU/Present 走 `kmp-wgpu`，勿扩进本仓。
5. 改身份 / 内核先改 CONTEXT + ADR。
6. Encode 当前仅 float `values`；勿假装 `rawValues` 可无损 encode。
7. 文档勿写「Holm 同波已改」除非 Holm 仓 diff 已合入。

## 仓库地图

| 路径 | 用途 |
|---|---|
| `kmp-draco/` | Kotlin + jniLibs + cinterop |
| `kmp-draco-native/` | Rust + build-*.sh + dist/ + ohpm/ + npm/ |
| `KmpDracoNative.podspec` | CocoaPods（Trunk 只读后仅文档/git 用） |
| `ohosInclude/` | Ohos composite（`-p ohosInclude`） |
| `docs/` | guide + adr |
