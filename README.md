# Favorite HD · 自适应文字（adaptive-text）

以 hd-text 的高清渲染为基础，增加游戏内字号调节、长句适配和逐字阴影。

[下载最新正式版 · Windows x64](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/latest) · [主线与实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch) · [全部分支](docs/branches.md)

[中文故障反馈](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=bug.md) · [中文改进建议](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/issues/new?template=feature.md)

这是可独立构建的功能参考分支。玩家请下载主线整合包。专题构建仅供验证，测试前请使用独立游戏副本。

支持《星空的记忆 HD》《星空的记忆 Eternal Heart HD》《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星辰恋曲的白色永恒 HD》《星辰恋曲的白色永恒 Finale HD》。

## 实现与移植

主要入口为 app.rs、subsystem/resources/text_manager.rs、rfvp_render/pipelines/sprite.rs 和 sprite.wgsl。

先移植 hd-text，再同时更新字形测量、换行、逐字裁剪和着色器参数。按作品保存阅读设置。

姓名栏和长句可临时缩小。背景取样依赖合成顺序，单独复制着色器会遗漏输入。

## 验证方法

按 Alt + ↑ / ↓ 调到 60% 和 150%，检查长姓名、正文和 LOG。Alt + 0 复位，Alt + S 切换阴影，重启核对设置。

共用启动器支持汉化脚本单独启动。日文模式仍需原版 HCB。用 `Start.cmd --check` 检查安装，反馈前请遮盖日志中的个人路径。

## 开发文档

[自适应文字](docs/technical/adaptive-text.md) · [高清渲染](docs/technical/hd-text.md) · [立绘与 CG 实测](docs/technical/hd-display.md) · [启动检查与错误码](docs/troubleshooting/startup.md)

[构建和测试](docs/build.md) · [分支维护](docs/branches.md) · [MPL-2.0](LICENSE) · [第三方许可](licenses)

基于 [RFVP](https://github.com/xmoezzz/rfvp)，本项目由 AI 编写。
