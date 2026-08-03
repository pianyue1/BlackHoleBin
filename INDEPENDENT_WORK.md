# Independent Work

本项目基于 [rrrjqy66/BlackHoleTrash](https://github.com/rrrjqy66/BlackHoleTrash)（MIT）开发。

## 独立实现模块

| 模块 | 文件 | 说明 |
|------|------|------|
| 拖放回收站 | `src/platform/windows/ole_drop_target.rs`、`drop_window.rs`、`recycle_bin.rs` | OLE `IDropTarget` + `IFileOperation`，路径安全校验，不会永久删除 |
| 8 种外观预设 | `src/main.rs` PRESETS 数组 | Inferno、Gargantua、Quasar、M87*、Blazar、Face-on ember、Pure lens、Zen，托盘实时切换，平滑过渡 |
| 鼠标引力与吸收 | `src/platform/windows/cursor_gravity.rs`、`ctrl_double_tap.rs` | 渐进阻力、螺旋吸收、方向残影、吸收喷流与冲击光波 |
| 着色器视觉改造 | `src/black_hole_bin.wgsl` blackbody() 函数 | 吸积盘配色从橙红暖色改为冰蓝冷色调，星空和背景颜色重新设计 |
| 项目品牌化 | 全项目 ~60 处 | 项目名/窗口标题/配置文件/互斥体/托盘文字/版权声明统一改为 BlackHoleBin |

## 着色器来源说明

`src/black_hole_bin.wgsl` 基于 [s0xDk/ghostty-blackhole](https://github.com/s0xDk/ghostty-blackhole)（MIT）的 WGSL 移植：
- 测地线积分、阴影判定、透镜投影、吸积盘物理等底层算法来自上游
- `blackbody()` 函数颜色映射、星空色调、背景渐变为独立修改
