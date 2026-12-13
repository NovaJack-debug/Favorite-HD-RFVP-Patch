# 更新日志

## 1.07 更新

- 七作按住 Ctrl 快进时，立即停止当前人物语音，并跳过快进期间的新语音。松开后从下一次语音请求恢复，不补播跳过的台词。
- 快进期间通过 LOG 或 F7 回跳也不会触发语音。背景音乐、环境音和操作音照常播放。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.07/Favorite-HD-Unlock-7-1.07.zip) 与 1.06 内容相同，已解锁无需重装。

## 1.06 更新

- 七作的回跳快照改为后台分块压缩。刚读过的台词尚未压完时，LOG 和 F7 可直接从内存恢复。队列达到 40 MiB 或 128 个任务时，当前快照改为同步压缩。
- CONTINUE 的 AUTO SAVE（退出自动存档）和 QUICK SAVE（快速存档）分别保留回跳历史。重新启动后读入对应存档，即可恢复保存时的 F7 列表和 LOG 回跳点。旧存档未记录的历史无法补建。
- 每部游戏的手动、自动和快速存档共享 256 MiB 历史空间及重复压缩块。会话内的压缩快照预算仍为 32 MiB。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.06/Favorite-HD-Unlock-7-1.06.zip) 内容未变，已解锁无需重复安装。

## 1.05 更新

- 修复七作 LOG 和 F7 回跳串音。回到无配音的男主台词或旁白时，不再自动重播上一句语音。已有历史无需转换，点击头像或喇叭仍可手动重听。
- 统一《星辰恋曲的白色永恒 HD》和 Finale HD 的正文与 LOG 额外字距。正文放不下时仅缩小当前页字号，下一页恢复正常。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.05/Favorite-HD-Unlock-7-1.05.zip) 为可选附件，内容与 1.04 相同。已解锁的玩家无需重复安装。

## 1.04 更新

- 新增《星辰恋曲的白色永恒 HD》和《星辰恋曲的白色永恒 Finale HD》，支持原版及对应 CHB 汉化脚本、高清文字、LOG 与 F7 回跳、窗口缩放和原版图标。
- 修复七作 OP 播放时画面正常却没有声音的问题。保留原脚本的演出时序及跳过操作。
- 白永本篇的官方鉴赏改用 117 组普通距离立绘。Finale 自带 4 组普通版，两作目录同级时可从本篇读取另外 96 组。剩余 42 组缺少对应普通版，保留近景。未找到本篇时，Finale 仍可独立运行。
- [七作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.04/Favorite-HD-Unlock-7-1.04.zip) 单独提供，正常游玩无需安装。

分开安装时可按[使用说明](使用说明.md)指定本篇目录。

## 1.03 更新

- 略微放大带描边的正文，在浅色字形周围增加细暗边与右下阴影，改善白云等明亮背景上的可读性。保留原有字距与换行规则。
- 在官方立绘鉴赏中按 Q / E 围绕鼠标旋转人物。背景和菜单保持原位。
- [五作全解锁包](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/releases/download/1.03/Favorite-HD-Unlock-5-1.03.zip) 单独下载，正常游玩无需安装。退出游戏后，将 Unlock-HD.cmd 和 Unlock-HD 文件夹解压到游戏 HCB 旁。运行 Unlock-HD.cmd，选 1 备份并安装，选 2 恢复。
- 解锁包替换 RFVP 全局进度，包括已读记录和部分设置。手动档、回跳历史和原版存档保留。部分作品的 OP 条目可能仍需在补丁内播放一次。[使用说明](unlock/说明.txt)

## 1.02 更新

- 拖动边框自由缩放，F6 恢复 1920×1080 客户区并居中。桌面空间不足时自动等比缩小，无需设置高 DPI 替代。F11 切换全屏并保留自定义窗口大小。
- 缩放保持游戏内部渲染分辨率。非 16∶9 窗口的黑边不响应点击和滚轮。
- 标题栏和任务栏使用对应游戏的图标，请保留原版 EXE 和文件名。
- 修复 Windows PowerShell 5.1 下部分已安装旧版回跳补丁的 EH 脚本无法启用 LOG 回跳和 F7 的问题。

## 1.01 更新

- 支持在游戏目录直接启动，在内存中处理脚本。RFVP 使用独立存档目录。

## 1.00 更新

- 首次发布五作三合一补丁，提供官方立绘鉴赏拖动与缩放、高清文字、LOG 和 F7 文本回跳。
