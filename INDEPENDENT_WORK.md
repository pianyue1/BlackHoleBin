# Independent Work

本项目为 [rrrjqy66/BlackHoleTrash](https://github.com/rrrjqy66/BlackHoleTrash)（MIT）的衍生作品。

## 上游功能（保留自原项目）

- 实时引力透镜渲染（Schwarzschild/Kerr 测地线、事件视界、光子环、吸积盘）
- Windows OLE 拖放回收站 + IFileOperation 文件删除
- 8 种外观预设 + 平滑过渡
- 鼠标引力与吸收残影
- 六档吞噬成长、屏幕保护、多显示器、系统托盘

## 独立工作

| 工作 | 文件 | 说明 |
|------|------|------|
| 着色器着色方案重设计 | `src/black_hole_bin.wgsl` | `blackbody()` 颜色映射从橙红暖色改为冰蓝冷色调；星空色从暖白改为冷蓝；背景渐变重新设计 |
| 项目品牌化 | 12 个文件，~60 处修改 | `BlackHoleTrash` → `BlackHoleBin`，包括二进制名、窗口标题、配置文件路径、系统互斥体、托盘文字、版权声明 |
| Uniforms 结构扩展 | `src/main.rs: Uniforms` | `_pad` → `has_custom_tex`，为后续自定义图像纹理功能预留 GPU uniform 通道 |
| 文档重写 | `README.md` | 完全重写为中英双语风格，精简为当前功能说明 |
| CI 构建流程 | `.github/workflows/ci.yml` | GitHub Actions 自动构建（Windows, MSVC），含 cargo build + test + artifact 上传 |
| 构建环境配置 | `.cargo/config.toml` | `rust-lld` 链接器替代 MSVC `link.exe`，解决系统链接器冲突 |
| 项目清理 | 删除 30+ 个文件 | 移除原项目设计稿（docs/superpowers）、版本发布说明（docs/releases）、Installer 脚本、社区资源 |

## 着色器说明

`src/black_hole_bin.wgsl` 基于 [s0xDk/ghostty-blackhole](https://github.com/s0xDk/ghostty-blackhole)（MIT）WGSL 移植：
- 底层物理算法（测地线积分、阴影判定、吸积盘黑体辐射）来自上游
- 着色方案（`blackbody()` 颜色映射、星空色调、背景色）为独立修改
