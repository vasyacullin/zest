# 在 Android 上运行 Zest

[Zest](README.md) · [文档](index.md) · [English](../android.md) · [Русский](../ru/android.md) · **简体中文** · [Español](../es/android.md) · [日本語](../ja/android.md) · [Português (Brasil)](../pt-BR/android.md)

**本页内容** · [构建示例](#构建示例) · [复用宿主](#复用宿主) · [复现模拟器检查](#复现模拟器检查)

[Android 入口](../../demos/android/src/lib.rs)运行与桌面示例相同的[日志应用](../../demos/adaptive/src/app.rs)。笔记保存在内存中，无需网络和存储权限。

<img src="../android.png" width="300" alt="在 Android 15 上运行的插图日志，含搜索、筛选、笔记和新建按钮">

## 构建示例

准备 Rust 1.95 或更高版本、JDK、Android SDK Platform 35、Build Tools 35、platform-tools 和 Android NDK。将 `ANDROID_HOME` 指向 SDK 文件夹，`ANDROID_NDK_ROOT` 指向选定的 NDK 目录，将 `adb` 加入 `PATH`。在工作区根目录可构建带原生文本和无障碍桥接的版本，也可构建标准 NativeActivity 版本。

### 原生编辑器与 TalkBack

在 Windows 上将 `JAVA_HOME` 设为 JDK 目录。[调试打包脚本](../../demos/android/build-native.ps1)使用 `cargo-ndk`、SDK Build Tools 35.0.0 和本地调试签名密钥。在 `adb devices` 中找到模拟器，将示例序列号替换成实际值。

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

在手机上选择 `-Abi arm64-v8a` 并用输出的 APK 路径。两种打包方式使用不同的调试密钥，但应用 ID 相同。请使用干净的测试设备，或用同一密钥为两个构建签名。

自定义构建时，将 [ZestActivity.java](../../crates/zest-platform/android/org/zestui/ZestActivity.java) 加入 Android 应用，并按[清单](../../demos/android/AndroidManifest.xml)注册 `org.zestui.ZestActivity`。使用代码压缩器时保留类名及其 `zestPublish`、`zestPoll`、`zestSystemBars` 方法。原生库名称须与 `cdylib` 目标一致。在 `android:configChanges` 中保留 `uiMode` 和 `fontScale`，让当前 Activity 收到外观变更。原生主题从 Android 资源读取这两个值，无需重新创建编辑器。

聚焦的文本框使用真正的 `EditText`。输入法管理组合文本、选择手柄、放大镜和系统编辑菜单。更新 Zest 缓冲区前会检查原生 UTF-16 偏移量并转换为 UTF-8 字节偏移。适配器把可见语义节点映射为 TalkBack 可用的 Android 视图。为自定义控件提供名称和语义值，便于描述。打开模态窗口会限制暴露的树。操作携带目标身份，因此延迟操作无法编辑同键替换后的控件。

手动检查时，聚焦搜索框，用软键盘输入一个词，长按选中，剪切后粘贴。确认列表随之更新。启用 `-NativeTheme` 后，在搜索框输入文字，增大系统字号，切换深色模式，并在键盘显示时旋转模拟器。继续输入，然后恢复原先设置。输入框应保留焦点和内容，详情面板在两个方向上都应跟随系统外观。

启用 TalkBack 后浏览筛选按钮，激活其中一个，再次检查列表。用 `adb shell uiautomator dump` 可独立于语音输出检查原生节点。

运行[插桩测试](../../demos/android/tests/TestJournal.java)前先安装原生调试 APK。以下命令在一次性模拟器中启动新的日志进程。测试检查滚动操作、激活筛选器、原生编辑和跨越表情符号的 UTF-16 选区。TalkBack 运行时也可测试。

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

成功时会输出 `PASS` 和 `INSTRUMENTATION_CODE: -1`。

### 标准 NativeActivity

若要使用更小的纯 Rust 宿主，可用 [cargo-apk](https://github.com/rust-mobile/cargo-apk)。此版本提供基本按键和剪贴板支持，不含 Java 桥接。

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

使用 Cargo 默认目录时，调试 APK 相对于工作区根目录的路径为 `target/debug/apk/zest-journal.apk`。它包含 `arm64-v8a` 和 `x86_64` 库，`assets` 文件夹中有[字体声明](../../assets/fonts/licenses)。若只构建模拟器库，追加 `--target x86_64-linux-android`。[清单配置](../../demos/android/Cargo.toml)将最低 API 级别设为 26，目标 API 设为 35。设备还需要兼容的 Vulkan 驱动。

用 `adb devices` 选择模拟器序列号。以下命令以 `emulator-5554` 为例。

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

[构建脚本](../../demos/android/build.rs)为示例的共享库设置 16 KiB ELF 对齐，包括使用 NDK r27 的构建。打包其他应用时，请按 [Android 页面大小指南](https://developer.android.com/guide/practices/page-sizes)检查 ELF 和 APK 对齐。分发时使用独立的应用标识和自己的签名配置。

## 复用宿主

在 Android `cdylib` 中依赖 `zest` 并启用 `android` 特性。以示例的 `android_main` 为入口，它接收 [winit 的 AndroidApp](https://docs.rs/winit/0.30.13/winit/platform/android/)，为 Java 服务保留 Activity 全局引用。不安全的指针借用只出现在应用入口，库本身使用安全 Rust。请避免同时引入第二个版本的 [android-activity](https://docs.rs/android-activity/0.6.1/android_activity/)。

向 `zest::android::run` 传入应用、Activity、`WindowOptions`、`Context` 和视图闭包，将模型保存在闭包中。暂停时宿主释放表面和 GPU 资源，恢复时重建。暂停也会[释放缓存的文本像素](widgets.md#内存压力)。收到 winit 内存警告时也会执行相同清理。自 [Android API 34](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29) 起，NativeActivity 不再收到 `onLowMemory`。宿主清理后台表面和缓存并不依赖此回调。进程重启会丢失内存中的模型。请按需在应用中持久化数据。

- [窗口边衬](https://developer.android.com/develop/ui/views/layout/edge-to-edge)为系统栏、屏幕缺口和软键盘预留空间。用 `ui.viewport()` 选择布局，用 `ui.content_rect()` 在窗口坐标中定位。宿主会检查返回键是否隐藏了键盘，边衬不变时无需重绘。
- 字段获得焦点时会请求系统键盘。[原生编辑器](#原生编辑器与-talkback)在通用触摸和剪贴板功能之外，还支持系统选择、输入法和 TalkBack。
- 系统键盘收起后，返回键映射到 `ui.escape_pressed()`。示例会关闭弹窗、询问未保存的更改、返回列表，或在根页面调用 `ui.minimize()`。

## 复现模拟器检查

用 `cargo-ndk` 直接在 Android shell 中运行桌面示例的 GPU 测试。该程序没有 Activity，也不安装 APK。它通过 Vulkan 在 150% DPI 缩放下检查触摸导航、帧回放和像素回读。以下命令针对 API 26 或更新版本的专用 x86_64 模拟器。请换用实际测试设备的序列号。

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

仅做 Rust 交叉编译检查时运行 `cargo check -p zest-android --target aarch64-linux-android --locked`。在 Windows 上测试渲染界面时，使用已解锁的专用 Android 15 x86_64 模拟器，启用手势导航和默认浅色键盘。[PowerShell 测试](../../demos/android/emulator-smoke.ps1)重启标准 NativeActivity 示例，在草稿中输入文字，将 Activity 切到后台再恢复编辑。它检查保存状态、取消提示、旋转、返回操作，并确认恢复后进程未变。发送输入前会核对序列号和 AVD 名称。以下为临时 AVD `zest_test` 的配置示例。显示和键盘设置会在该 AVD 上保留。

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

脚本在内存中读取截图的纯色区域。它不在手机上运行。[无窗口测试](../../demos/adaptive/src/tests.rs)在其他尺寸下验证同一模型，不依赖具体设备主题。
