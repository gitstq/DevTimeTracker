<div align="center">

# ⏱️ DevTimeTracker

**AI驅動的智能開發時間追蹤與分析工具**

[![版本](https://img.shields.io/badge/version-1.0.0-blue.svg)](https://github.com/gitstq/DevTimeTracker/releases)
[![授權](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![平台](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)]()
[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-1.5-purple.svg)](https://tauri.app/)

[简体中文](README.zh-CN.md) | **繁體中文** | [English](README.md)

</div>

---

## 🎉 專案介紹

**DevTimeTracker** 是一款AI驅動的智能開發時間追蹤與分析工具，專為開發者設計。它能夠自動檢測您的編程活動，無需手動計時，透過AI分析您的編碼模式與效率瓶頸，生成個性化的生產力報告。

### 💡 靈感來源

作為開發者，我們常常面臨這些困擾：
- 📊 不知道時間都去哪了
- ⏰ 難以保持長時間的專注編碼
- 📈 無法客觀評估自己的工作效率
- 🎯 難以找到最高效的工作時段

DevTimeTracker 正是為了解決這些問題而生。它透過智能追蹤您的開發活動，幫助您了解自己的工作模式，持續提升效率。

### ✨ 自研差異化亮點

- 🤖 **自動檢測** - 無需手動操作，智能識別編程活動
- 🧠 **AI分析** - 深度分析編碼模式與效率瓶頸
- 📊 **可視化報告** - 24小時活動分佈、專案時間佔比
- 💡 **智能洞察** - 個性化生產力建議與改進方案
- 🔒 **隱私優先** - 所有數據本地存儲，不上傳雲端

---

## ✨ 核心特性

### 🎯 自動活動追蹤
- **智能識別** - 自動檢測IDE和編輯器中的編程活動
- **多應用支援** - 支援 VS Code、IntelliJ IDEA、PyCharm、Vim、終端等
- **專案關聯** - 自動將活動與專案關聯
- **空閒檢測** - 自動檢測離開電腦狀態，暫停追蹤

### 📊 數據可視化
- **24小時分佈** - 直觀查看全天活動分佈
- **專案細分** - 各專案耗時詳細統計
- **週趨勢** - 近7天工作時間趨勢分析
- **分類統計** - 編碼、會議、瀏覽等分類統計

### 🧠 AI生產力洞察
- **專注度分析** - 評估編碼專注度與時間分配
- **高效時段識別** - 發現您最高效的工作時段
- **多任務評估** - 分析頻繁切換專案的影響
- **改進建議** - 提供個性化的生產力提升方案

### 🔧 靈活配置
- **工作時間** - 設置每日工作時間段
- **空閒閾值** - 自定義空閒時間判斷標準
- **應用白名單** - 自定義需要追蹤的應用列表
- **數據導出** - 支援數據導出用於進一步分析

---

## 🚀 快速開始

### 系統要求

| 平台 | 最低版本 | 架構 |
|------|---------|------|
| Windows | Windows 10 | x64 |
| macOS | macOS 10.15 | Intel/Apple Silicon |
| Linux | Ubuntu 20.04+ | x64 |

### 安裝步驟

#### 📦 下載預編譯版本（推薦）

1. 訪問 [Releases](https://github.com/gitstq/DevTimeTracker/releases) 頁面
2. 下載適合您平台的安裝包：
   - **Windows**: `DevTimeTracker_1.0.0_x64-setup.exe`
   - **macOS**: `DevTimeTracker_1.0.0_x64.dmg`
   - **Linux**: `devtimetracker_1.0.0_amd64.deb`
3. 運行安裝程序，完成安裝

#### 🔨 從源碼構建

**前置要求：**
- [Rust](https://rustup.rs/) 1.70 或更高版本
- [Node.js](https://nodejs.org/) 18 或更高版本

**構建步驟：**

```bash
# 克隆倉庫
git clone https://github.com/gitstq/DevTimeTracker.git
cd DevTimeTracker

# 安裝依賴
npm install

# 安裝 Tauri CLI
cargo install tauri-cli

# 開發模式運行
cargo tauri dev

# 構建 release 版本
cargo tauri build
```

### 首次使用

1. **啟動應用** - 安裝完成後，在開始菜單或應用程序文件夾中找到 DevTimeTracker 啟動
2. **開啟追蹤** - 點擊右上角"追蹤中"按鈕，開始記錄您的開發活動
3. **開始工作** - 應用將自動在後台記錄您的編程活動
4. **查看報告** - 切換到儀表板查看實時統計和洞察分析

---

## 📖 詳細使用指南

### 儀表板概覽

主界面包含以下區域：

- **📊 統計卡片** - 顯示編碼時間、會議時間、瀏覽時間、總時間
- **📈 24小時分佈** - 可視化展示全天各時段活動強度
- **🎯 分類統計** - 不同類型活動的佔比情況
- **📉 週趨勢** - 近7天工作時間變化趨勢
- **💡 AI洞察** - 智能分析與改進建議

### 設置指南

點擊設置圖標進入設置頁面：

| 設置項 | 說明 | 預設值 |
|--------|------|--------|
| 追蹤開關 | 開啟/關閉活動追蹤 | 開啟 |
| 空閒閾值 | 判斷為空閒的時間（分鐘） | 5分鐘 |
| 工作開始時間 | 每日工作開始時間 | 09:00 |
| 工作結束時間 | 每日工作結束時間 | 18:00 |
| 追蹤應用 | 需要追蹤的應用列表 | 主流IDE和編輯器 |

### 數據存儲位置

所有數據均存儲在本地，位置如下：

- **Windows**: `%APPDATA%\DevTimeTracker\`
- **macOS**: `~/Library/Application Support/DevTimeTracker/`
- **Linux**: `~/.local/share/DevTimeTracker/`

---

## 💡 設計思路與迭代規劃

### 設計理念

DevTimeTracker 的設計遵循以下原則：

1. **無侵入性** - 自動追蹤，不影響開發工作流
2. **隱私優先** - 所有數據本地存儲，用戶完全掌控
3. **智能分析** - 利用數據分析幫助用戶發現提升空間
4. **簡潔美觀** - 界面設計簡潔，專注於數據呈現

### 技術選型

| 技術 | 用途 | 選型理由 |
|------|------|----------|
| **Tauri** | 桌面端框架 | 輕量、安全、跨平台支援優秀 |
| **Rust** | 後端邏輯 | 高性能、內存安全、類型系統強大 |
| **SQLite** | 數據存儲 | 輕量、嵌入式、無需額外依賴 |
| **HTML/CSS/JS** | 前端界面 | 現代Web技術，UI表現力豐富 |

### 迭代計劃

#### v1.1.0（計劃中）
- [ ] Git 集成，自動關聯提交與專案
- [ ] 目標設定與提醒功能
- [ ] 數據導出（CSV、JSON格式）

#### v1.2.0（計劃中）
- [ ] 團隊協作功能
- [ ] 更多可視化圖表
- [ ] 自定義報告模板

#### v2.0.0（願景）
- [ ] 雲同步選項（可選）
- [ ] 插件系統
- [ ] API 接口

---

## 📦 打包與部署指南

### 使用構建腳本

我們提供了便捷的 Python 構建腳本：

```bash
# 完整構建流程
python scripts/build.py all

# 或分步執行
python scripts/build.py check      # 檢查依賴
python scripts/build.py install    # 安裝依賴
python scripts/build.py build      # 構建應用
python scripts/build.py package    # 打包產物
```

### 手動構建

```bash
# 安裝 Tauri CLI
cargo install tauri-cli

# 構建 release 版本
cargo tauri build

# 構建產物位於：
# src-tauri/target/release/bundle/
```

### 跨平台構建

使用 GitHub Actions 進行自動化跨平台構建：

```yaml
# .github/workflows/release.yml
name: Release
on:
  push:
    tags:
      - 'v*'
```

詳細配置請查看 `.github/workflows/` 目錄。

---

## 🤝 貢獻指南

我們歡迎社區貢獻！請遵循以下步驟：

### 提交 Issue

如果您發現了 bug 或有功能建議：

1. 訪問 [Issues](https://github.com/gitstq/DevTimeTracker/issues) 頁面
2. 搜索是否已有類似 issue
3. 創建新的 issue，詳細描述問題或建議

### 提交 Pull Request

1. **Fork** 本倉庫
2. 創建 **Feature 分支** (`git checkout -b feature/AmazingFeature`)
3. **提交** 您的更改 (`git commit -m 'feat: 添加某個 AmazingFeature'`)
4. **推送** 到分支 (`git push origin feature/AmazingFeature`)
5. 創建 **Pull Request**

### 代碼規範

- 遵循 **Rust** 官方編碼規範
- 遵循 **Conventional Commits** 提交信息規範
- 添加必要的註釋和文檔
- 確保代碼通過 `cargo clippy` 檢查

---

## 📄 開源協議

本專案採用 **MIT License** 開源協議 - 詳見 [LICENSE](LICENSE) 文件。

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

## 🙏 致謝

- [Tauri](https://tauri.app/) - 優秀的 Rust 桌面應用框架
- [Rust](https://www.rust-lang.org/) - 安全高效的編程語言
- 所有支持本專案的貢獻者和用戶

---

<div align="center">

**⭐ Star 本倉庫支持我們的開發工作！**

[報告問題](https://github.com/gitstq/DevTimeTracker/issues) • [查看文檔](https://github.com/gitstq/DevTimeTracker/wiki) • [最新版本](https://github.com/gitstq/DevTimeTracker/releases/latest)

</div>
