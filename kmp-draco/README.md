# `:kmp-draco`（KMP 原语模块）

跨端 Draco **bitstream** 解码（KMP 公共 API）。  
路人说明见根 [README.md](../README.md)；接入见 [docs/guide.md](../docs/guide.md)；构建发版见 [开发者文档](../CONTRIBUTING.md)。

## 设计要点

- **输入**：压缩几何比特流（mesh / point cloud `.drc` 或 `KHR_draco` bufferView）
- **输出**：分属性缓冲（mesh 含 indices；点云无 indices）；默认 float，可选 skip 反量化
- **失败**：`DracoDecodeException`；种类喂反 fail-loud
- **调度**：同步；线程由调用方负责
- **链接**：Kotlin 脸不替你链 native；App 按端带产物（ABI 2）

## 公开面

| 类型 | 职责 |
|---|---|
| `object Draco` | `decode` / `decodePointCloud`（+ `DecodeOptions`） |
| `DecodedMesh` / `DecodedPointCloud` / `DecodedAttribute` | 分属性结果与查询 |
| `DecodeOptions` / `AttributeTransform` / metadata | 可选 skip 与 KV |
| `DracoDecodeException` | 显式失败 |

## 源码集

| Source set | 桥 |
|---|---|
| `androidMain` | JNI + jniLibs |
| `iosMain` + `nativeMain` | cinterop C ABI |
| `ohosArm64Main`（`build.ohos.gradle.kts`） | 同上 |
| `jsMain` | `window.__kmpDraco` |

Native 产物与改 Rust 后的脚本 → [`../kmp-draco-native`](../kmp-draco-native/)。API 全表与避坑 → [docs/guide.md](../docs/guide.md)。  
渠道状态（Central / Pod / ohpm / npm）→ 根 [CHANGELOG.md](../CHANGELOG.md)。
