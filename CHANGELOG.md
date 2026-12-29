# 更新日志

## 1.14.3 更新 · 2026-12-29

- 修复音乐鉴赏开启随机播放后，点击「下一首」可能导致游戏卡死的问题。

## 1.14.2 更新 · 2026-12-26

### 界面设置

- 点击「恢复默认」时，确认框会淡入并展开。确认或取消时，弹窗会收起。动画期间的点击不会误触下方选项。
- 从「界面设置」退出游戏时，画面会像从「常规设置」退出一样渐暗，随后在黑屏左下角显示原作的告别文字。
- 退出时按住 Ctrl 可快进渐黑和告别画面。快进时机由各作脚本控制，五彩三部曲建议按住至窗口关闭。

以上修复适用于《星空的记忆》本篇、Eternal Heart 和五彩三部曲的常规版中文模式，以及 Steam 星忆本篇官中。Steam EH 和自带设置界面的第三方移植包不受影响。

### 下载与升级

| 使用场景 | 下载文件 |
| --- | --- |
| 七作常规版，含非 Steam 的星忆两作 | `Favorite-HD-RFVP-1.14.2-Windows-x64.zip` |
| Steam 星忆本篇和 Eternal Heart 合包 | `Favorite-HD-Memoria-Steam-1.14.2-Windows-x64.zip` |
| 七作常规版可选全解锁 | `Favorite-HD-Unlock-7-1.14.2.zip` |
| Steam 本篇可选独立工具 | `Favorite-HD-Memoria-Extra-Tools-1.14.2.zip` |

两个主包请分开解压。升级前退出游戏，完整更新对应包的启动器、命令文件与 `Favorite-HD` 文件夹，**保留 `Favorite-HD-Data`**。Steam 本篇双击 `Steam-Setup.cmd`，EH 双击 `Steam-EH.cmd` 查看启动选项。发行包不含游戏资源或第三方汉化脚本。

## 1.14.1 更新 · 2026-12-26

### 界面设置

- 在「界面设置」中按 Alt + F4 或点击窗口关闭按钮，游戏会立即处理退出请求。启用退出确认时，选择「否」会留在当前页，选择「是」会继续执行原游戏的退出流程。
- 本页的「恢复默认」会先弹出确认框。选择「是」只恢复本页六项设置。选择「否」、按 Esc 或单击右键均可取消，原有设置保持不变。
- 切换到「界面设置」、修改选项、确认和返回时，播放游戏自带的系统音效，音量跟随「系统音效」设置。

以上改动适用于《星空的记忆》本篇、Eternal Heart 和五彩三部曲的常规版中文模式，以及 Steam 星忆本篇官中。Steam EH 与自带设置界面的移植包沿用原有界面。

### 星空的记忆 HD

修复本篇夜景主菜单中五个英文按钮背后的浅色方框，覆盖普通和鼠标悬停状态。保留文字描边、发光效果和原点击范围。

### 下载与升级

| 使用场景 | 下载文件 |
| --- | --- |
| 七作常规版，含非 Steam 的星忆两作 | `Favorite-HD-RFVP-1.14.1-Windows-x64.zip` |
| Steam 星忆本篇和 Eternal Heart 合包 | `Favorite-HD-Memoria-Steam-1.14.1-Windows-x64.zip` |
| 七作常规版可选全解锁 | `Favorite-HD-Unlock-7-1.14.1.zip` |
| Steam 本篇可选独立工具 | `Favorite-HD-Memoria-Extra-Tools-1.14.1.zip` |

两个主包请分开解压。升级前退出游戏，完整更新对应包的启动器、命令文件与 `Favorite-HD` 文件夹，**保留 `Favorite-HD-Data`**。Steam 本篇双击 `Steam-Setup.cmd`，EH 双击 `Steam-EH.cmd` 查看启动选项。发行包不含游戏资源或第三方汉化脚本。

## 1.14 更新 · 2026-12-21

### 中文界面可以跟随游戏字体了

五彩三部曲和《星空的记忆》本篇、Eternal Heart 的常规版中文模式，以及 Steam《星空的记忆》本篇官中，新增 **OPTION → 界面设置**。入口紧挨「角色语音设置」。Steam EH 和自带界面的移植包沿用各自的界面。

- 默认跟随正文字体，界面字号独立保持 100%。也可选择跟随正文字号，或以 5% 为步长在 70% 至 150% 之间调整。
- 可以切换按钮文字自动缩小、中文缺字回退，以及标题菜单是否保留英文艺术字。右侧提供实时预览。按 Esc 或右键返回。
- 设置自动保存在 `Favorite-HD-Data/interface.txt`。在「界面设置」页点「恢复默认」只重置本页六项，原版设置与存档保持不变。

### 界面和操作修正

- 补齐设置页的中文文字预览和存读档页标题旁的中文说明。星忆两作放大退出、返回标题等确认框的提示文字，星忆本篇去除夜景主菜单按钮的浅色方框。
- 新标签沿用原生字体、边框和选中效果，保留背景的透明度。修复贴图上传后标签点不开的问题。弹出确认框时保留标签，关闭弹窗后恢复操作。
- 五彩三部曲的顶部按钮依次为「常规设置」「角色语音设置」「界面设置」「恢复默认」。点击位置与显示位置同步。

### 下载与升级

| 使用场景 | 下载文件 |
| --- | --- |
| 七作常规版，含非 Steam 的星忆两作 | `Favorite-HD-RFVP-1.14-Windows-x64.zip` |
| Steam 星忆本篇和 Eternal Heart 合包 | `Favorite-HD-Memoria-Steam-1.14-Windows-x64.zip` |
| 七作常规版可选全解锁 | `Favorite-HD-Unlock-7-1.14.zip` |
| Steam 本篇可选独立工具 | `Favorite-HD-Memoria-Extra-Tools-1.14.zip` |

两个主包请分开解压。升级前退出游戏，完整更新对应包的启动器、命令文件与 `Favorite-HD` 文件夹，**保留 `Favorite-HD-Data`**。Steam 本篇双击 `Steam-Setup.cmd`，EH 双击 `Steam-EH.cmd` 查看启动选项。发行包不含游戏资源或第三方汉化脚本。

## 1.13 更新 · 2026-12-21

### 先选对安装包

| 要玩的版本 | 下载文件 |
| --- | --- |
| 七作常规版（含非 Steam 的星忆两作） | `Favorite-HD-RFVP-1.13-Windows-x64.zip` |
| Steam《星空的记忆》本篇和 Eternal Heart | `Favorite-HD-Memoria-Steam-1.13-Windows-x64.zip`，本篇双击 `Steam-Setup.cmd`，EH 双击 `Steam-EH.cmd` |
| 七作常规版可选全解锁 | `Favorite-HD-Unlock-7-1.13.zip` |
| Steam 本篇独立工具 | `Favorite-HD-Memoria-Extra-Tools-1.13.zip`，按包内说明使用 |

两个主包请分开解压。升级时先退出游戏，完整替换对应包的启动器、命令文件和 Favorite-HD 文件夹，保留 Favorite-HD-Data 中的存档、设置、缓存和回跳历史。发行包不含游戏资源和第三方汉化脚本。

### 五彩斑斓三部曲与星空的记忆两作新增简体中文界面

《五彩斑斓的世界 HD》《五彩斑斓的曙光 HD》《你朱眸里的五彩世界 HD》《星空的记忆 HD》《星空的记忆 Eternal Heart HD》常规版使用配套中文脚本启动时自动启用。可搭配《星空のメモリアHD & いろとりどりのセカイHD 中文化補丁 2.2》。界面用语参考《星辰恋曲的白色永恒》和 Steam 星忆本篇官中。剧情文本沿用玩家安装的汉化。

- 标题菜单保留英文主标题，悬停时下方显示「继续游戏」等简体中文说明。Esc 菜单及快捷栏的存读档、隐藏对话框、语音重播、历史、自动播放与快进等提示同步汉化。
- 设置首页包括系统、声音、文字、演出四栏，另有角色语音页、字体选择和帮助说明。退出游戏、返回标题、覆盖或删除存档、快速读档、恢复默认设置和返回上一个选项等确认窗口也已汉化。
- ALBUM 内的 CG、场景回忆、影片、音乐、立绘鉴赏及 BACK「返回标题」使用简体中文。补齐立绘分类、服装和音乐版本按钮。各作沿用原有入口，EH 不新增立绘鉴赏按钮，未解锁项保留问号。

### Steam 星空的记忆 Eternal Heart

支持 App 2138000 英文原版、官方补丁英文版、官方补丁加 `HoshiMemo_EH_Translation_Patch 0.1.1` 和 B 站版汉化。两作只需解压一份 Memoria-Steam 合包。双击 `Steam-EH.cmd` 可取得带实际路径的命令。在 EH 的「属性 → 通用 → 启动选项」粘贴下面一整行，替换引号内的路径，保留 `%command%`。

    "D:\Patches\Favorite-HD.exe" --steam-eh %command%

已覆盖安装的版本自动识别。想保留英文原版时，可把 B 站汉化文件放在启动器旁的 `EH-Bili`，将参数改为 `--steam-eh-bili`。四个版本分别保存进度。0.1.1 普通脚本与其可选回跳脚本共用中文存档，均由 RFVP 处理回跳。

### RFVP 回跳动态定位

- 引擎按 HCB 指令关系定位对白、等待、历史写入、快进、LOG 点击和语音处理。动态定位失败时再校验 11 套已知布局。若只能确认快照位置，仍可按 F7 回跳。无法确认快照位置时关闭回跳。
- 遇到内置第三方回跳的脚本，依次验证兼容说明、动态分析结果和已知版本。新增 `rfvp-rewind/3`，兼容前两版及无说明文件的脚本。通过验证后由虚拟机跳过重复逻辑，原 HCB 保持不变。可疑改动无法验证时提示 E207。

[安装与存档说明](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.13/使用说明.md) · [汉化范围](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.13/docs/technical/chinese-ui.md) · [Steam 本篇](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.13/docs/steam.md) · [回跳原理与诊断](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.13/docs/technical/text-rewind.md)

## 1.12 更新

### Steam《星空的记忆》本篇

本次重点改进 Steam 本篇的安装和第三方补丁兼容性，适用于 Windows x64、App 715580、Build 18442840。七作常规版用户可以继续使用原存档和回跳历史。

1. 玩官中只需下载 `Favorite-HD-Memoria-Steam-1.12-Windows-x64.zip`。备份 Steam 简中版 `Memoria.hcb`，切换到英语并等高清资源下载完成。
2. 解压后双击 **Steam-Setup.cmd**。补丁装在独立目录时，按提示选择游戏程序。需要命令行时，打开含 `Favorite-HD.exe` 的文件夹，在地址栏输入 `cmd` 并回车，再在命令提示符中运行 `Favorite-HD.exe --steam-setup`。
3. 将设置窗口生成的整行命令粘贴到 Steam 启动选项，保留 `%command%`。详见[安装、共存与原件恢复说明](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.12/docs/steam.md)。

### 第三方补丁兼容

- **准备后装第三方补丁**　先在英文原版上完成一次设置。看到「英文原件缓存完整」后再安装。缓存含英文脚本、269 项界面及 1 项 CG 资源，约 55 MiB。
- **已装 B 站方案一**　普通包需要英文原版 `Hoshimemo_HD.hcb`。如遇 E217，可在设置时选择备份，或备份第三方改动后用 Steam 验证英文文件并重新设置。只恢复脚本仍可能缺少界面和一项 CG 资源。
- **已装 EN.HoshiMemo_CN_HD_Port 0.1.2**　可以保留标准版或可选回跳版 `scn.hcb`，RFVP 使用自己的脚本适配和回跳功能。缺少原版界面缓存时，部分布局和语言切换可能不完整。
- 独立补全工具能识别已安装的方案一脚本。缺少英文原件时可先使用中文，恢复原件后支持 Alt+L。仍需自备简中脚本和对应资源。

### 其他下载与升级

- 七作常规版使用 `Favorite-HD-RFVP-1.12-Windows-x64.zip`，可选通关包为 `Favorite-HD-Unlock-7-1.12.zip`。
- 可选的 `Favorite-HD-Memoria-Extra-Tools-1.12.zip` 请单独解压，双击 `Setup.cmd`，按[工具说明](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch/blob/1.12/scripts/steam/extra/使用说明.md)导入本机资源。本次发行不附游戏资源。
- 升级前退出播放器，备份并保留 `Favorite-HD-Data` 或独立工具的 `Data`。普通官中和独立工具使用不同的存档目录。下载校验见 `SHA256-1.12.txt`。

## 1.11 更新

### 下载选择

- 七作常规版使用 `Favorite-HD-RFVP-1.11-Windows-x64.zip`。可选的通关档单独放在 `Favorite-HD-Unlock-7-1.11.zip`。
- Steam《星空的记忆》本篇只需 `Favorite-HD-Memoria-Steam-1.11-Windows-x64.zip`。无需安装七作主包或第三方补丁。请先备份简中 Memoria.hcb，再切换 Steam 到英文 HD。详见 [Steam 安装说明](docs/steam.md)。
- 可选的独立补全工具为 `Favorite-HD-Memoria-Extra-Tools-1.11.zip`。请另建目录，按包内说明导入自备脚本和资源。工具与 Steam 官中包独立使用，存档分开，不要相互覆盖。
- 升级时退出播放器，保留 Favorite-HD-Data 或独立补全目录中的 Data。原有存档、配置和回跳历史请先备份。

### 七作主包

- 仅有兼容的汉化 HCB 时也能启动中文模式。日文模式仍需原版 HCB。全解锁工具和 Finale 立绘查找同步支持。
- 启动器区分脚本缺失、版本不符、资源损坏、组件混装和目录权限问题。提供中文错误编号、处理建议、启动和退出记录。用 `Start.cmd --check` 可单独检查。
- 继续支持文字、立绘和 CG 高清显示、立绘鉴赏和文本回跳。统一七作配置、启动检查及离线组件校验，保留原有存档格式和历史目录。

### Steam 本篇独立包

- 适用 App 715580、Build 18442840。使用英文 HD 演出和资源，导入简中脚本后按 Alt+L 切换后续文本。保留官方程序和原始资源。
- 修正开场误播片尾字幕、存档预览乱码、字体列表、透明度滑条和控件底色问题。在内存中修复 BG019_000b 与 BG020_010b。
- 标题、菜单及设置页支持中文，部分内页仍为英文。提供 Steam 启动选项，云存档同步、时长和卡牌掉落未做账号实测。

### 独立补全工具

- 支持本机 HD 差量导入或 Steam 简中 SD 导入，提供独立鉴赏存档入口。补全版按 Alt+L 切换已适配文本，缺少对应文本时回退到可用语言。尚未逐路线校对，SD 导入仅做模拟验证。

## 1.10 更新

本版沿用文字、立绘与 CG 高清显示。新增[高清显示实测说明](docs/technical/hd-display.md)，列出 4K 合成画面与全屏输出的区别。

- 《星空的记忆 Eternal Heart HD》全解锁模板将窗口显示效果恢复为「通常」，让 Esc 菜单和退出确认框正常播放动画。已解锁的玩家只需在 OPTION 右上角将「ウィンドウの表示エフェクト」改为「通常」，无需重新解锁。
- 修复《星空的记忆 HD》在 CG 列表右键返回时背景短暂变黑，以及右键切换 CG 差分时画面瞬间放大的问题。播放器现在会在同一帧完成辅助线程清理、图层调整和过渡准备。

## 1.09 更新

- 修复《星空的记忆 HD》大窗口播放 OP 时右侧和底部被裁切、小窗口画面未铺满的问题。七作统一使用脚本画布尺寸绘制影片，最后随窗口缩放。
- 使用原版存档的玩家可通过 [FVP 存档转换器 1.00](https://github.com/NovaJack-debug/FVP-Save-Bridge/releases/tag/1.00) 单独导出进度和剧情槽位。已经在用 RFVP 存档的玩家无需重新转换。

## 1.08 更新

- 在游戏内按 **Alt + ↑ / ↓** 调整字号，范围 60%～150%，每次 5%。按 **Alt + 主键盘 0** 恢复 100%。姓名、正文和 LOG 跟随设置，长姓名和长段落会按可用空间临时缩小。
- 默认开启自适应阴影。每个普通字按文本框与背景合成后的亮度调整阴影，边缘采用平滑滤波。按 **Alt + S** 切换原始样式、固定增强和自适应阴影。
- 各作独立保存阅读设置。升级保留 Favorite-HD-Data，已有 RFVP 存档和回跳记录可继续使用。七作全解锁包与 1.07 相同，已解锁无需重装。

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
- 解锁包替换 RFVP 全局进度，包括已读记录和部分设置。手动档、回跳历史和原版存档保留。部分作品的 OP 条目可能仍需在补丁内播放一次。[使用说明](使用说明.md#可选的七作全解锁包)

## 1.02 更新

- 拖动边框自由缩放，F6 恢复 1920×1080 客户区并居中。桌面空间不足时自动等比缩小，无需设置高 DPI 替代。F11 切换全屏并保留自定义窗口大小。
- 缩放保持游戏内部渲染分辨率。非 16∶9 窗口的黑边不响应点击和滚轮。
- 标题栏和任务栏使用对应游戏的图标，请保留原版 EXE 和文件名。
- 修复 Windows PowerShell 5.1 下部分已安装旧版回跳补丁的 EH 脚本无法启用 LOG 回跳和 F7 的问题。

## 1.01 更新

- 支持在游戏目录直接启动，在内存中处理脚本。RFVP 使用独立存档目录。

## 1.00 更新

- 首次发布五作三合一补丁，提供官方立绘鉴赏拖动与缩放、高清文字、LOG 和 F7 文本回跳。
