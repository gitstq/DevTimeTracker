<div align="center">

# ⏱️ DevTimeTracker

**AI驱动的智能开发时间追踪与分析工具**

[![版本](https://img.shields.io/badge/version-1.0.0-blue.svg)](https://github.com/gitstq/DevTimeTracker/releases)
[![许可证](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![平台](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)]()
[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-1.5-purple.svg)](https://tauri.app/)

**简体中文** | [繁體中文](README.zh-TW.md) | [English](README.md)

</div>

---

## 🎉 项目介绍

**DevTimeTracker** 是一款AI驱动的智能开发时间追踪与分析工具，专为开发者设计。它能够自动检测您的编程活动，无需手动计时，通过AI分析您的编码模式与效率瓶颈，生成个性化的生产力报告。

### 💡 灵感来源

作为开发者，我们常常面临这些困扰：
- 📊 不知道时间都去哪了
- ⏰ 难以保持长时间的专注编码
- 📈 无法客观评估自己的工作效率
- 🎯 难以找到最高效的工作时段

DevTimeTracker 正是为了解决这些问题而生。它通过智能追踪您的开发活动，帮助您了解自己的工作模式，持续提升效率。

### ✨ 自研差异化亮点

- 🤖 **自动检测** - 无需手动操作，智能识别编程活动
- 🧠 **AI分析** - 深度分析编码模式与效率瓶颈
- 📊 **可视化报告** - 24小时活动分布、项目时间占比
- 💡 **智能洞察** - 个性化生产力建议与改进方案
- 🔒 **隐私优先** - 所有数据本地存储，不上传云端

---

## ✨ 核心特性

### 🎯 自动活动追踪
- **智能识别** - 自动检测IDE和编辑器中的编程活动
- **多应用支持** - 支持 VS Code、IntelliJ IDEA、PyCharm、Vim、终端等
- **项目关联** - 自动将活动与项目关联
- **空闲检测** - 自动检测离开电脑状态，暂停追踪

### 📊 数据可视化
- **24小时分布** - 直观查看全天活动分布
- **项目细分** - 各项目耗时详细统计
- **周趋势** - 近7天工作时间趋势分析
- **分类统计** - 编码、会议、浏览等分类统计

### 🧠 AI生产力洞察
- **专注度分析** - 评估编码专注度与时间分配
- **高效时段识别** - 发现您最高效的工作时段
- **多任务评估** - 分析频繁切换项目的影响
- **改进建议** - 提供个性化的生产力提升方案

### 🔧 灵活配置
- **工作时间** - 设置每日工作时间段
- **空闲阈值** - 自定义空闲时间判断标准
- **应用白名单** - 自定义需要追踪的应用列表
- **数据导出** - 支持数据导出用于进一步分析

---

## 🚀 快速开始

### 环境要求

| 平台 | 最低版本 | 架构 |
|------|---------|------|
| Windows | Windows 10 | x64 |
| macOS | macOS 10.15 | Intel/Apple Silicon |
| Linux | Ubuntu 20.04+ | x64 |

### 安装步骤

#### 📦 下载预编译版本（推荐）

1. 访问 [Releases](https://github.com/gitstq/DevTimeTracker/releases) 页面
2. 下载适合您平台的安装包：
   - **Windows**: `DevTimeTracker_1.0.0_x64-setup.exe`
   - **macOS**: `DevTimeTracker_1.0.0_x64.dmg`
   - **Linux**: `devtimetracker_1.0.0_amd64.deb`
3. 运行安装程序，完成安装

#### 🔨 从源码构建

**前置要求：**
- [Rust](https://rustup.rs/) 1.70 或更高版本
- [Node.js](https://nodejs.org/) 18 或更高版本

**构建步骤：**

```bash
# 克隆仓库
git clone https://github.com/gitstq/DevTimeTracker.git
cd DevTimeTracker

# 安装依赖
npm install

# 安装 Tauri CLI
cargo install tauri-cli

# 开发模式运行
cargo tauri dev

# 构建 release 版本
cargo tauri build
```

### 首次使用

1. **启动应用** - 安装完成后，在开始菜单或应用程序文件夹中找到 DevTimeTracker 启动
2. **开启追踪** - 点击右上角"追踪中"按钮，开始记录您的开发活动
3. **开始工作** - 应用将自动在后台记录您的编程活动
4. **查看报告** - 切换到仪表板查看实时统计和洞察分析

---

## 📖 详细使用指南

### 仪表板概览

主界面包含以下区域：

- **📊 统计卡片** - 显示编码时间、会议时间、浏览时间、总时间
- **📈 24小时分布** - 可视化展示全天各时段活动强度
- **🎯 分类统计** - 不同类型活动的占比情况
- **📉 周趋势** - 近7天工作时间变化趋势
- **💡 AI洞察** - 智能分析与改进建议

### 设置指南

点击设置图标进入设置页面：

| 设置项 | 说明 | 默认值 |
|--------|------|--------|
| 追踪开关 | 开启/关闭活动追踪 | 开启 |
| 空闲阈值 | 判断为空闲的时间（分钟） | 5分钟 |
| 工作开始时间 | 每日工作开始时间 | 09:00 |
| 工作结束时间 | 每日工作结束时间 | 18:00 |
| 追踪应用 | 需要追踪的应用列表 | 主流IDE和编辑器 |

### 数据存储位置

所有数据均存储在本地，位置如下：

- **Windows**: `%APPDATA%\DevTimeTracker\`
- **macOS**: `~/Library/Application Support/DevTimeTracker/`
- **Linux**: `~/.local/share/DevTimeTracker/`

---

## 💡 设计思路与迭代规划

### 设计理念

DevTimeTracker 的设计遵循以下原则：

1. **无侵入性** - 自动追踪，不影响开发工作流
2. **隐私优先** - 所有数据本地存储，用户完全掌控
3. **智能分析** - 利用数据分析帮助用户发现提升空间
4. **简洁美观** - 界面设计简洁，专注于数据呈现

### 技术选型

| 技术 | 用途 | 选型理由 |
|------|------|----------|
| **Tauri** | 桌面端框架 | 轻量、安全、跨平台支持优秀 |
| **Rust** | 后端逻辑 | 高性能、内存安全、类型系统强大 |
| **SQLite** | 数据存储 | 轻量、嵌入式、无需额外依赖 |
| **HTML/CSS/JS** | 前端界面 | 现代Web技术，UI表现力丰富 |

### 迭代计划

#### v1.1.0（计划中）
- [ ] Git 集成，自动关联提交与项目
- [ ] 目标设定与提醒功能
- [ ] 数据导出（CSV、JSON格式）

#### v1.2.0（计划中）
- [ ] 团队协作功能
- [ ] 更多可视化图表
- [ ] 自定义报告模板

#### v2.0.0（愿景）
- [ ] 云同步选项（可选）
- [ ] 插件系统
- [ ] API 接口

---

## 📦 打包与部署指南

### 使用构建脚本

我们提供了便捷的 Python 构建脚本：

```bash
# 完整构建流程
python scripts/build.py all

# 或分步执行
python scripts/build.py check      # 检查依赖
python scripts/build.py install    # 安装依赖
python scripts/build.py build      # 构建应用
python scripts/build.py package    # 打包产物
```

### 手动构建

```bash
# 安装 Tauri CLI
cargo install tauri-cli

# 构建 release 版本
cargo tauri build

# 构建产物位于：
# src-tauri/target/release/bundle/
```

### 跨平台构建

使用 GitHub Actions 进行自动化跨平台构建：

```yaml
# .github/workflows/release.yml
name: Release
on:
  push:
    tags:
      - 'v*'
```

详细配置请查看 `.github/workflows/` 目录。

---

## 🤝 贡献指南

我们欢迎社区贡献！请遵循以下步骤：

### 提交 Issue

如果您发现了 bug 或有功能建议：

1. 访问 [Issues](https://github.com/gitstq/DevTimeTracker/issues) 页面
2. 搜索是否已有类似 issue
3. 创建新的 issue，详细描述问题或建议

### 提交 Pull Request

1. **Fork** 本仓库
2. 创建 **Feature 分支** (`git checkout -b feature/AmazingFeature`)
3. **提交** 您的更改 (`git commit -m 'feat: 添加某个 AmazingFeature'`)
4. **推送** 到分支 (`git push origin feature/AmazingFeature`)
5. 创建 **Pull Request**

### 代码规范

- 遵循 **Rust** 官方编码规范
- 遵循 **Conventional Commits** 提交信息规范
- 添加必要的注释和文档
- 确保代码通过 `cargo clippy` 检查

---

## 📄 开源协议

本项目采用 **MIT License** 开源协议 - 详见 [LICENSE](LICENSE) 文件。

```
MIT License

Copyright (c) 2025 DevTimeTracker

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so...
```

---

## 🙏 致谢

- [Tauri](https://tauri.app/) - 优秀的 Rust 桌面应用框架
- [Rust](https://www.rust-lang.org/) - 安全高效的编程语言
- 所有支持本项目的贡献者和用户

---

<div align="center">

**⭐ Star 本仓库支持我们的开发工作！**

[报告问题](https://github.com/gitstq/DevTimeTracker/issues) • [查看文档](https://github.com/gitstq/DevTimeTracker/wiki) • [最新版本](https://github.com/gitstq/DevTimeTracker/releases/latest)

</div>
