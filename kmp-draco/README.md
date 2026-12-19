# `:kmp-draco`（KMP 原语模块）

跨端 Draco **bitstream** 编解码（KMP 公共 API · **0.4 / ABI 3**）。  
路人说明见根 [README.md](../README.md)；接入见 [docs/guide.md](../docs/guide.md)；构建发版见 [开发者文档](../CONTRIBUTING.md)。

## 设计要点

- **输入 / 输出**：分属性缓冲（mesh 含 indices；点云无 indices；动画含 timestamps + tracks）↔ `.drc` 字节
- **入口**：`Draco.mesh` / `Draco.pointCloud` / `Draco.animation`（各 `decode` / `encode`）
- **失败**：`DracoException`；种类喂反 fail-loud
- **Encode**：当前仅 float `values`（见 guide）
- **调度**：同步；线程由调用方负责
- **链接**：Kotlin 脸不替你链 native；App 按端带产物（ABI **3**）

## 公开面

| 类型 | 职责 |
|---|---|
| `object Draco` | `mesh` / `pointCloud` / `animation` 命名空间 |
| `DecodedMesh` / `DecodedPointCloud` / `DecodedAnimation` / `DecodedAttribute` | 分属性结果 |
| `DecodeOptions` / `EncodeOptions` / metadata | 编解码选项 |
| `DracoException` | 显式失败 |

0.4 **已删除**：顶层 `Draco.decode` / `decodePointCloud`、`DracoDecodeException`。

## 源码集

| Source set | 桥 |
|---|---|
| `commonMain` | `Draco` / 结果类型 / Options；`DracoPlatform` expect |
| `androidMain` | JNI + jniLibs（`DecodedAttribute.fromNative` 须 `@JvmStatic`） |
| `iosMain` + `nativeMain` | cinterop C ABI → `NativeDracoDecode` / `NativeDracoEncode` |
| `ohosArm64Main`（`build.ohos.gradle.kts` / `ohosInclude`） | 同上 |
| `jsMain` | `window.__kmpDraco`（wasm glue） |

总览图 → 根 [README · 代码架构](../README.md#代码架构)。  
Native 产物与改 Rust 后的脚本 → [`../kmp-draco-native`](../kmp-draco-native/)。API 全表与避坑 → [docs/guide.md](../docs/guide.md)。  
渠道状态（Central / Pod / ohpm / npm）→ 根 [CHANGELOG.md](../CHANGELOG.md)。
