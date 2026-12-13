# 窗口缩放与游戏图标

## 窗口与输入

在 app.rs 中创建可调整大小的窗口。window_fit.rs 以物理像素计算目标客户区，从显示器工作区中扣除边框和标题栏，以 1920×1080 为上限等比适配。F6 退出全屏或最大化并重新计算居中位置。F11 切换全屏时保存并恢复窗口尺寸和位置。

缩放只改变最终画面的显示区域。输入处理器按画面与窗口的宽高比计算内容边界，将鼠标坐标扣除留白后映射回游戏坐标。窗口尺寸改变后重新采样指针，避免鼠标未移动时沿用旧坐标。验证时可使用 1024×768 窗口检查上下各 96 像素，使用 1280×540 检查左右各 160 像素，在黑边点击或滚动不应操作游戏。

## Windows 图标

Start-FVP.ps1 根据 HCB 文件名定位原版 EXE，通过 FAVORITE_HD_ICON 传给播放器。game_icon.rs 在窗口显示前用 ExtractIconExW 读取第一组大小图标，分别通过 WM_SETICON 设置。窗口持有图标句柄直至销毁。

任务栏会按应用身份分组。播放器通过 SHGetPropertyStoreForWindow 写入启动器路径、游戏名称和原版 EXE 的图标索引 0，最后设置每部作品独立的 AppUserModelID。这样 Explorer 可以直接从原游戏读取图标。无需启动原版 EXE，也不在发行包中分发游戏图标。原版程序缺失时仍可使用播放器默认图标。

《星辰恋曲》的脚本与 EXE 名称不同。启动器将 WhiteEternity 映射到 WhiteEternity_FHD.exe，将 AstralAirFinale 映射到 AstralAir_FHD_Finale.exe。

检查时应同时查看标题栏和实际任务栏按钮。单独读取 WM_GETICON 只能证明窗口持有正确的图标。
