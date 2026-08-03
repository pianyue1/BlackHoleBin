# BlackHoleBin

[![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97%2B-orange)](https://rustup.rs)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-0078d4)](#系统要求)

**BlackHoleBin** 是一个 Windows 桌面黑洞可视化工具，也是一个真正的回收站入口。它用实时引力透镜扭曲桌面，把文件、文件夹或多个项目安全送入 Windows 回收站。

## 功能

- **真实回收站拖放**：通过 Windows OLE `IDropTarget` 接收文件拖放，使用 `IFileOperation + FOFX_RECYCLEONDELETE` 送入回收站，不会永久删除。
- **实时引力透镜**：Schwarzschild / Kerr 测地线、事件视界、光子环、相对论吸积盘和黑体辐射实时渲染。
- **8 种外观预设**：Inferno、Gargantua、Quasar、M87*、Blazar、Face-on ember、Pure lens、Zen，可从托盘实时切换。
- **鼠标引力与吸收**：光标进入引力场后受到渐进阻力，靠近事件视界时绕转并吸收。
- **六档吞噬成长**：吞噬数量达到 `0 / 1 / 3 / 5 / 10 / 20` 个时切换尺寸，最大为初始的 4 倍。
- **桌面驻留**：默认只在黑洞没有被普通窗口覆盖时显示；可开启始终置顶。只保留托盘图标，不显示任务栏按钮。
- **屏幕保护模式**：键盘鼠标空闲指定分钟后出现，首次输入时消失。
- **多显示器漫游**：黑洞可跨屏移动。

## 使用方法

1. 双击 `BlackHoleBin.exe` 启动。
2. 按住黑洞拖动到需要的位置；也可以双击 `Ctrl` 将黑洞固定到鼠标位置。
3. 从 Windows 文件资源管理器拖入文件、文件夹或多个项目到黑洞中心。
4. 松开鼠标，项目进入 Windows 回收站。
5. 右键系统托盘图标切换外观、大小、速度、帧率、位置等设置。

**请勿以管理员身份运行**：Windows UIPI 会阻止普通权限的文件资源管理器向管理员权限程序拖放文件。

## 从源码构建

需要安装 [Rust](https://rustup.rs) 的 MSVC 工具链：

```powershell
cargo build --release --bin BlackHoleBin
```

输出文件为 `target\release\BlackHoleBin.exe`。

## 系统要求

- Windows 10 版本 2004+ 或 Windows 11
- x64 桌面环境
- 支持 DirectX 12 的显卡

## 配置

配置文件 `black-hole-bin.toml` 与可执行文件同目录，支持热重载：

```toml
fps = 30
always_on_top = 0
size = 0.011
preset = gargantua
```

## 独立工作

详见 [INDEPENDENT_WORK.md](INDEPENDENT_WORK.md) —— 着色器视觉重设计、项目品牌化、CI 构建流程、文档重写等独立工作。

## 许可证

MIT，详见 [LICENSE](LICENSE)。
