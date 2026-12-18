# Favorite HD · 官方立绘鉴赏（gallery-zoom）

只在官方立绘鉴赏内缩放、拖动和旋转。保留原有背景、菜单及剧情镜头。

[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest) · [主线与实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch) · [全部分支](docs/branches.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

这是可独立构建的功能参考分支。玩家请下载主线整合包。专题构建仅供验证，测试前请使用独立游戏副本。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 实现与移植

主要入口为 rendering/portrait_view.rs、rendering/gpu_prim.rs、subsystem/resources/vfs.rs 和 scripts/adapters 的鉴赏适配器。

逐作确认入口标记和指令签名。只给身体及配套表情应用同一变换。退出时清理视图，Finale 另查本篇资源。

不在剧情或 CG 鉴赏里启用立绘操作。缺少普通距离素材时沿用游戏自带近景。

## 验证方法

滚轮缩放，中键拖动，Q / E 旋转，Home 复位。右键退出再进入，确认视角复位。切换 CG 差分时检查过渡。

共用启动器支持汉化脚本单独启动。日文模式仍需原版 HCB。用 `Start.cmd --check` 检查安装，反馈前请遮盖日志中的个人路径。

## 开发文档

[官方立绘鉴赏](docs/technical/gallery-zoom.md) · [启动检查与错误码](docs/troubleshooting/startup.md)

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

基于 [RFVP](https://github.com/xmoezzz/rfvp)，本项目由 AI 编写。
