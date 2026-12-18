# 分支与维护

| 分支 | 职责 |
| --- | --- |
| [main](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/main) | 整合、兼容修复、玩家文档与正式发行 |
| [hd-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/hd-text) | 高清渲染。文字、立绘与 CG 共用两倍宽高的合成画布，支持系统字体和缺字回退。 |
| [adaptive-text](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/adaptive-text) | 自适应文字。以 hd-text 的高清渲染为基础，增加游戏内字号调节、长句适配和逐字阴影。 |
| [gallery-zoom](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/gallery-zoom) | 官方立绘鉴赏。只在官方立绘鉴赏内缩放、拖动和旋转。保留原有背景、菜单及剧情镜头。 |
| [text-rewind](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/text-rewind) | 文本回跳。通过 LOG 正文和 F7 快照列表回到已读台词。保留跨启动的存档历史。 |
| [window-icons](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/tree/window-icons) | 窗口适配与原版图标。支持调整窗口尺寸、等比显示、黑边输入过滤和读取原版游戏图标。 |

## 先确定改动放在哪里

- 六个分支共用 VERSION、七作 profiles、启动器、脚本识别、错误提示、日志、权限检查和基础打包流程。新增错误码同步维护排查表。对 VM 共用修复保留同一回归测试，按各分支上下文移植。
- 显示精度变更先在 hd-text 验证，再检查 adaptive-text 和 main 的字号、阴影及合成。各分支的 app.rs 和渲染代码存在差异，逐段合并。
- 新功能按所属专题维护。整合冲突、发行截图和解锁模板由 main 管理。专题分支可单独构建供开发验证，版本号表示共用源码基线，公开下载始终指向 main 的最新正式版。
- features.json 声明本分支要打包的组件。它仅控制启动和打包，无法为编译好的播放器添加功能。勿把不同分支的播放器、脚本或存档测试目录混用。

## 同步流程

1. 在 main 验证公共改动并提交。在目标分支的干净检出目录运行下列命令，默认只列出差异。若检出中只有远端主线引用，可改用 origin/main。
2. 核对文件后加 -Apply。同步工具仅提取明确列出的共用文件，不切分支、不删除文件、不提交也不推送。遇到目标分支特有的同名改动，先检查差异。用 git diff 审核后再提交。
3. 分别运行仓库检查与构建。六个本地分支都已更新后，在主线运行跨分支检查。远端引用可加 -Prefix origin/ 。

    .\tools\Sync-Branches.ps1 -Source main
    .\tools\Sync-Branches.ps1 -Source main -Apply
    .\tests\Test-Repository.ps1
    .\tools\Check-Branches.ps1

## 目录约定

launcher 放置入口，scripts 按 adapters、fonts、saves、diagnostics 分组。profiles 每作一份 UTF-8 JSON，Menu 和 Gallery 的数值为十进制字节偏移。适配前仍核对操作码。assets 只放补丁自带的标记。engine 是相对 UPSTREAM 的覆盖文件。tools 用于构建和维护，tests 放回归脚本。缺省组件在对应专题中省略。玩家目录由打包脚本独立生成。
