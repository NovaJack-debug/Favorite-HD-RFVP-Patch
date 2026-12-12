# 高清文字与系统字体

RFVP 使用两倍逻辑分辨率建立渲染目标并栅格化文字，窗口尺寸仍由游戏配置决定。字体修复工具遍历 Unicode cmap，清除可见字母和汉字映射中轮廓为空的项目，使字形查找继续走逐字回退。空格和控制字符保留原有行为。

启动器从系统字体目录、用户字体目录和字体注册表项收集字体。SystemFonts.cs 读取字体名称及 TTC 字体集合，Sync-Fonts.ps1 按字体家族选择字重，并生成字体路径清单，普通字体按原路径读取，TTC 的附加字族单独缓存。Adapt-HD.ps1 在检查脚本指令后调整字体菜单的字号和额外字距。

核心入口在 engine/crates/rfvp/src/app.rs 的 desired_render_target_backing_size 和每帧的 text_render_scale。fix-fonts.py 仅在构建时运行。

