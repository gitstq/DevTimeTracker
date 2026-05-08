<div align="center">

# ⏱️ DevTimeTracker

**AI-Powered Smart Development Time Tracking & Analytics Tool**

[![Version](https://img.shields.io/badge/version-1.0.0-blue.svg)](https://github.com/gitstq/DevTimeTracker/releases)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)]()
[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-1.5-purple.svg)](https://tauri.app/)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | **English**

</div>

---

## 🎉 Project Introduction

**DevTimeTracker** is an AI-powered intelligent development time tracking and analytics tool designed specifically for developers. It automatically detects your programming activities without the need for manual timers, analyzes your coding patterns and productivity bottlenecks through AI, and generates personalized productivity reports.

### 💡 Inspiration

As developers, we often face these challenges:
- 📊 Don't know where the time goes
- ⏰ Difficult to maintain focus for extended coding sessions
- 📈 Unable to objectively assess one's productivity
- 🎯 Hard to identify the most efficient working hours

DevTimeTracker was born to solve these problems. It intelligently tracks your development activities, helping you understand your work patterns and continuously improve efficiency.

### ✨ Differentiation Highlights

- 🤖 **Automatic Detection** - No manual operation needed, intelligently identifies programming activities
- 🧠 **AI Analysis** - Deep analysis of coding patterns and efficiency bottlenecks
- 📊 **Visual Reports** - 24-hour activity distribution, project time allocation
- 💡 **Smart Insights** - Personalized productivity suggestions and improvement plans
- 🔒 **Privacy First** - All data stored locally, no cloud upload required

---

## ✨ Core Features

### 🎯 Automatic Activity Tracking
- **Smart Recognition** - Automatically detects programming activities in IDEs and editors
- **Multi-Application Support** - VS Code, IntelliJ IDEA, PyCharm, Vim, Terminal, and more
- **Project Association** - Automatically associates activities with projects
- **Idle Detection** - Automatically pauses tracking when away from the computer

### 📊 Data Visualization
- **24-Hour Distribution** - Intuitively view activity distribution throughout the day
- **Project Breakdown** - Detailed statistics of time spent on each project
- **Weekly Trends** - Work time trend analysis over the past 7 days
- **Category Statistics** - Classification statistics for coding, meetings, browsing, etc.

### 🧠 AI Productivity Insights
- **Focus Analysis** - Evaluate coding focus and time allocation
- **Peak Time Identification** - Discover your most efficient working hours
- **Multitasking Assessment** - Analyze the impact of frequent project switching
- **Improvement Suggestions** - Provide personalized productivity enhancement plans

### 🔧 Flexible Configuration
- **Working Hours** - Set your daily working hours
- **Idle Threshold** - Customize idle time judgment criteria
- **Application Whitelist** - Customize the list of applications to track
- **Data Export** - Support data export for further analysis

---

## 🚀 Quick Start

### System Requirements

| Platform | Minimum Version | Architecture |
|---------|----------------|-------------|
| Windows | Windows 10 | x64 |
| macOS | macOS 10.15 | Intel/Apple Silicon |
| Linux | Ubuntu 20.04+ | x64 |

### Installation Steps

#### 📦 Download Pre-built Version (Recommended)

1. Visit the [Releases](https://github.com/gitstq/DevTimeTracker/releases) page
2. Download the installer for your platform:
   - **Windows**: `DevTimeTracker_1.0.0_x64-setup.exe`
   - **macOS**: `DevTimeTracker_1.0.0_x64.dmg`
   - **Linux**: `devtimetracker_1.0.0_amd64.deb`
3. Run the installer and complete the installation

#### 🔨 Build from Source

**Prerequisites:**
- [Rust](https://rustup.rs/) 1.70 or higher
- [Node.js](https://nodejs.org/) 18 or higher

**Build Steps:**

```bash
# Clone the repository
git clone https://github.com/gitstq/DevTimeTracker.git
cd DevTimeTracker

# Install dependencies
npm install

# Install Tauri CLI
cargo install tauri-cli

# Development mode
cargo tauri dev

# Build release version
cargo tauri build
```

### First Use

1. **Launch Application** - Find and launch DevTimeTracker after installation
2. **Enable Tracking** - Click the "Tracking" button in the top right corner to start tracking
3. **Start Working** - The application will automatically record your development activities
4. **View Reports** - Switch to the dashboard to view real-time statistics and insights

---

## 📖 Detailed Usage Guide

### Dashboard Overview

The main interface contains the following sections:

- **📊 Statistics Cards** - Display coding time, meeting time, browsing time, and total time
- **📈 24-Hour Distribution** - Visualize activity intensity throughout the day
- **🎯 Category Statistics** - Show the proportion of different activity types
- **📉 Weekly Trends** - Work time changes over the past 7 days
- **💡 AI Insights** - Intelligent analysis and improvement suggestions

### Settings Guide

Click the settings icon to enter the settings page:

| Setting Item | Description | Default Value |
|-------------|-------------|---------------|
| Tracking Switch | Enable/Disable activity tracking | Enabled |
| Idle Threshold | Time to judge as idle (minutes) | 5 minutes |
| Work Start Time | Daily work start time | 09:00 |
| Work End Time | Daily work end time | 18:00 |
| Tracked Applications | List of applications to track | Mainstream IDEs and editors |

### Data Storage Location

All data is stored locally in the following locations:

- **Windows**: `%APPDATA%\DevTimeTracker\`
- **macOS**: `~/Library/Application Support/DevTimeTracker/`
- **Linux**: `~/.local/share/DevTimeTracker/`

---

## 💡 Design Philosophy & Iteration Plan

### Design Philosophy

DevTimeTracker's design follows these principles:

1. **Non-intrusive** - Automatic tracking without affecting the development workflow
2. **Privacy First** - All data stored locally, users have full control
3. **Intelligent Analysis** - Use data analysis to help users discover improvement space
4. **Simple and Aesthetic** - Clean interface design, focused on data presentation

### Technology Selection

| Technology | Purpose | Selection Reason |
|-----------|---------|-----------------|
| **Tauri** | Desktop Framework | Lightweight, secure, excellent cross-platform support |
| **Rust** | Backend Logic | High performance, memory safety, strong type system |
| **SQLite** | Data Storage | Lightweight, embedded, no additional dependencies |
| **HTML/CSS/JS** | Frontend Interface | Modern Web technologies, rich UI expression |

### Iteration Plan

#### v1.1.0 (Planned)
- [ ] Git integration, automatic association of commits with projects
- [ ] Goal setting and reminder functions
- [ ] Data export (CSV, JSON formats)

#### v1.2.0 (Planned)
- [ ] Team collaboration features
- [ ] More visualization charts
- [ ] Custom report templates

#### v2.0.0 (Vision)
- [ ] Cloud sync options (optional)
- [ ] Plugin system
- [ ] API interface

---

## 📦 Packaging & Deployment Guide

### Use Build Script

We provide a convenient Python build script:

```bash
# Complete build process
python scripts/build.py all

# Or execute step by step
python scripts/build.py check      # Check dependencies
python scripts/build.py install    # Install dependencies
python scripts/build.py build      # Build application
python scripts/build.py package    # Package products
```

### Manual Build

```bash
# Install Tauri CLI
cargo install tauri-cli

# Build release version
cargo tauri build

# Build products are located at:
# src-tauri/target/release/bundle/
```

### Cross-platform Build

Use GitHub Actions for automated cross-platform builds:

```yaml
# .github/workflows/release.yml
name: Release
on:
  push:
    tags:
      - 'v*'
```

See the `.github/workflows/` directory for detailed configuration.

---

## 🤝 Contribution Guide

We welcome community contributions! Please follow these steps:

### Submit Issues

If you find a bug or have a feature suggestion:

1. Visit the [Issues](https://github.com/gitstq/DevTimeTracker/issues) page
2. Search for similar issues
3. Create a new issue, describing the problem or suggestion in detail

### Submit Pull Requests

1. **Fork** this repository
2. Create a **Feature Branch** (`git checkout -b feature/AmazingFeature`)
3. **Commit** your changes (`git commit -m 'feat: Add some AmazingFeature'`)
4. **Push** to the branch (`git push origin feature/AmazingFeature`)
5. Create a **Pull Request**

### Code Standards

- Follow **Rust** official coding standards
- Follow **Conventional Commits** commit message specification
- Add necessary comments and documentation
- Ensure code passes `cargo clippy` checks

---

## 📄 License

This project is licensed under the **MIT License** - see the [LICENSE](LICENSE) file for details.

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

## 🙏 Acknowledgments

- [Tauri](https://tauri.app/) - Excellent Rust desktop application framework
- [Rust](https://www.rust-lang.org/) - Safe and efficient programming language
- All contributors and users who support this project

---

<div align="center">

**⭐ Star this repository to support our development!**

[Report Issue](https://github.com/gitstq/DevTimeTracker/issues) • [View Documentation](https://github.com/gitstq/DevTimeTracker/wiki) • [Latest Release](https://github.com/gitstq/DevTimeTracker/releases/latest)

</div>
