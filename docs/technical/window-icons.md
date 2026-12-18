# 窗口缩放与游戏图标

## 窗口与输入

在 app.rs 中创建可调整大小的窗口。window_fit.rs 以物理像素计算目标客户区，从显示器工作区中扣除边框和标题栏，以 1920×1080 为上限等比适配。F6 退出全屏或最大化并重新计算居中位置。F11 切换全屏时保存并恢复窗口尺寸和位置。

缩放只改变最终画面的显示区域。输入处理器按画面与窗口的宽高比计算内容边界，将鼠标坐标扣除留白后映射回游戏坐标。窗口尺寸改变后重新采样指针，避免鼠标未移动时沿用旧坐标。验证时可使用 1024×768 窗口检查上下各 96 像素，使用 1280×540 检查左右各 160 像素，在黑边点击或滚动不应操作游戏。

## Windows 图标

Start-FVP.ps1 根据作品配置定位原版 EXE，通过 FAVORITE_HD_ICON 传给播放器。game_icon.rs 在窗口显示前用 ExtractIconExW 读取第一组大小图标，分别通过 WM_SETICON 设置。窗口持有图标句柄直至销毁。

任务栏会按应用身份分组。播放器通过 SHGetPropertyStoreForWindow 写入启动器路径、游戏名称和原版 EXE 的图标索引 0，最后设置每部作品独立的 AppUserModelID。这样 Explorer 可以直接从原游戏读取图标。无需启动原版 EXE，也不在发行包中分发游戏图标。原版程序缺失时仍可使用播放器默认图标。

《星辰恋曲》的脚本与 EXE 名称不同。启动器将 WhiteEternity 映射到 WhiteEternity_FHD.exe，将 AstralAirFinale 映射到 AstralAir_FHD_Finale.exe。

检查时应同时查看标题栏和实际任务栏按钮。单独读取 WM_GETICON 只能证明窗口持有正确的图标。

## 移植与验收

核心文件位于 engine/crates/rfvp/src，主要入口为 window_fit.rs、game_icon.rs、app.rs、subsystem/event_handler.rs 和 subsystem/resources/input_manager.rs。

按物理像素计算内容区，并对输入应用逆变换。读取配置中的原版 EXE，在窗口创建阶段设置大小图标。

**验收**　F6 恢复窗口，F11 往返全屏。在 1024×768 下检查上下各 96 像素黑边，确认滚轮与点击无效。

**限制**　找不到原版 EXE 时无法提取图标。显示尺寸与画布精度分别由窗口和渲染模块控制。
