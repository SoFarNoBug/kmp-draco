# 开发者文档 · kmp-draco

给**维护 / 共建本仓**的开发者。  
路人看根 [README.md](README.md)；接入工程看 [docs/guide.md](docs/guide.md)。

## 仓库布局

| 路径 | 职责 |
|---|---|
| `kmp-draco/` | KMP 脸：Android / iOS / js actual + cinterop；Ohos 见 `build.ohos.gradle.kts` |
| `kmp-draco-native/` | Rust + `include/` + `build-*.sh` + `dist/` + testdata |
| `kmp-draco-native/ohpm/` | 鸿蒙 ohpm 包 `@jlj/kmp-draco-native` |
| `kmp-draco-native/npm/` | H5 npm 包 `@sofarnobug/kmp-draco-native` |
| `KmpDracoNative.podspec` | CocoaPods（仓根；Trunk 只读 → 文档/git tag） |
| `ohosInclude/` | Ohos KBA `includeBuild` 入口 |
| `docs/` | guide + adr |

本仓只做 Draco **bitstream ↔ 分属性数组**（含 encode）。不要把 glTF 解析、GPU Present / Session 塞回本仓。

## 本地构建 Native

改 Rust 后 **必须**重跑对应脚本（Gradle / Xcode **不会**自动编 Rust）：

```bash
cd kmp-draco-native
./build-android.sh   # → kmp-draco/.../jniLibs/arm64-v8a/
./build-ios.sh       # → dist/ios/KmpDracoNative.xcframework
./build-ohos.sh      # → dist/ohos/ + ohpm/src/main/  （需 OpenHarmony native SDK）
./build-wasm.sh      # → dist/wasm/ + npm/  （需 wasm-bindgen-cli 与 Cargo.lock 同版）
```

工具链：

| 端 | 要求 |
|---|---|
| Android | NDK、`cargo-ndk`、`aarch64-linux-android` |
| iOS | Xcode、`aarch64-apple-ios` + `ios-sim` |
| Ohos | OpenHarmony native SDK、`aarch64-unknown-linux-ohos`（脚本可解析 `~/Library/OpenHarmony/Sdk/*/native`） |
| Wasm | `wasm32-unknown-unknown`、`wasm-bindgen` **0.2.130**（对齐 lock） |

### Cargo 镜像（本机可选）

若默认 crates 源（含部分高校镜像）403/超时，可在本机建 **未跟踪** 的 `kmp-draco-native/.cargo/config.toml`（已在根 `.gitignore`），例如指向 rsproxy / 官方源。该文件是**本机构建绕过**，勿当产品依赖提交。

## 本地编译 Kotlin（按端）

```bash
# Android
./gradlew :kmp-draco:compileDebugKotlinAndroid :kmp-draco:assembleDebug

# iOS
./gradlew :kmp-draco:compileKotlinIosArm64 :kmp-draco:compileKotlinIosSimulatorArm64

# H5
./gradlew :kmp-draco:compileKotlinJs

# Ohos（KBA · ohosInclude composite）
./gradlew -p ohosInclude :kmp-draco:compileKotlinOhosArm64
```

## 测试

```bash
cd kmp-draco-native && cargo test          # decode + encode roundtrip + C ABI
./gradlew :kmp-draco:testDebugUnitTest    # commonTest
./gradlew :kmp-draco:connectedDebugAndroidTest   # 需 arm64 设备（含 encode↔decode）
./gradlew :kmp-draco:compileKotlinIosArm64 :kmp-draco:compileKotlinJs
./gradlew -p ohosInclude :kmp-draco:compileKotlinOhosArm64
```

## 发布

**渠道状态**见根 [CHANGELOG.md](CHANGELOG.md)。发版前：

1. 四端 native（ABI 3）已重编并**入库**（jniLibs / xcframework / ohpm `src/main` / npm）
2. 坐标已抬至目标版（`gradle.properties` `MAVEN_VERSION`、podspec、ohpm、npm）
3. 合 `main` + 打 **同版本 git tag**（CocoaPods `s.source` 按 tag 拉仓）
4. 再推 Central / ohpm / npm；CocoaPods Trunk **只读** → 仅 git tag

**0.4.0**：tag / Central / npm / GitHub Release 已发；ohpm 审核中；CocoaPods Trunk 只读 → git tag。

### Maven Central

```bash
./publish-maven.sh          # Central（需 CENTRAL_USERNAME / CENTRAL_PASSWORD / GPG_KEY_PASSWORD）
./publish-maven.sh local    # mavenLocal 狗粮
```

坐标：`io.github.sofarnobug:kmp-draco`。  
**0.2.0 / 0.3.0 / 0.4.0 已发 Central**。

### 鸿蒙 ohpm

```bash
cd kmp-draco-native/ohpm
./publish-ohos.sh
```

口令经 hideable 读取时，**整段 `send "pass\r"` 会因控制字符 `\p{Cc}` 被拒**；脚本用 `_publish.expect` **逐字符**喂入口令。  
**0.2.0 已发**；**0.3.0 / 0.4.0** 已提交审核。

### iOS CocoaPods

- podspec：**仓根** `KmpDracoNative.podspec`
- xcframework：`build-ios.sh` → 入库 `kmp-draco-native/dist/ios/`
- iOS 部署下限 **15.0**；模拟器仅 arm64（排除 `x86_64`）
- **CocoaPods Trunk 自 2026-12-02 起只读**，不再接受新 Podspec；**0.4.0 用 git tag + 仓内 xcframework**（或后续 SPM）

### H5 npm

```bash
cd kmp-draco-native/npm
npm login
npm publish --access public
```

包名 `@sofarnobug/kmp-draco-native`（npm org=`sofarnobug`；ohpm 仍为 `@jlj/...`）。  
**0.2.0 / 0.3.0 / 0.4.0 已发**。

### GitHub Release（可选）

tag 推送后可 `gh release create <ver>`；与 Maven / Pod 无硬依赖。  
**[0.2.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.2.0)** · **[0.3.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.3.0)** · **[0.4.0](https://github.com/SoFarNoBug/kmp-draco/releases/tag/0.4.0)** 已建。

## 边界

| 可以 | 不可以 |
|---|---|
| 扩平台 actual / 多 ABI；公开 encode（ADR 0004） | 解析 glTF / 做成加载器 |
| 改进错误 / 体积；文档标明 encode float-only | 静默空网格 |
| 上架三渠（新 changelog） | 无 ADR 换 C++ 内核 |
| | 在 CHANGELOG 写「消费方同波已改」除非该仓已合入 |

## 下游旁路

- 任意工程：`includeBuild` 本仓根（或已 `publishToMavenLocal`）；宿主须已迁 0.4 API
- Ohos：`includeBuild(…/ohosInclude)`（KBA 工具链）
