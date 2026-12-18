# Favorite HD · 窗口适配与原版图标（window-icons）

支持调整窗口尺寸、等比显示、黑边输入过滤和读取原版游戏图标。

[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest) · [主线与实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch) · [全部分支](docs/branches.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

这是可独立构建的功能参考分支。玩家请下载主线整合包。专题构建仅供验证，测试前请使用独立游戏副本。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 实现与移植

主要入口为 window_fit.rs、game_icon.rs、app.rs、subsystem/event_handler.rs 和 subsystem/resources/input_manager.rs。

按物理像素计算内容区，并对输入应用逆变换。读取配置中的原版 EXE，在窗口创建阶段设置大小图标。

找不到原版 EXE 时无法提取图标。显示尺寸与画布精度分别由窗口和渲染模块控制。

## 验证方法

F6 恢复窗口，F11 往返全屏。在 1024×768 下检查上下各 96 像素黑边，确认滚轮与点击无效。

共用启动器支持汉化脚本单独启动。日文模式仍需原版 HCB。用 `Start.cmd --check` 检查安装，反馈前请遮盖日志中的个人路径。

## 开发文档

[窗口适配与原版图标](docs/technical/window-icons.md) · [启动检查与错误码](docs/troubleshooting/startup.md)

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

基于 [RFVP](https://github.com/xmoezzz/rfvp)，本项目由 AI 编写。
