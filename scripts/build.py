#!/usr/bin/env python3
"""
DevTimeTracker 跨平台构建脚本
支持 Windows、macOS、Linux 平台打包
"""

import os
import sys
import subprocess
import platform
import shutil
from pathlib import Path

def run_command(cmd, cwd=None):
    """运行命令并返回结果"""
    print(f"Running: {cmd}")
    result = subprocess.run(cmd, shell=True, cwd=cwd, capture_output=True, text=True)
    if result.returncode != 0:
        print(f"Error: {result.stderr}")
        return False
    print(result.stdout)
    return True

def check_dependencies():
    """检查构建依赖"""
    print("🔍 检查构建依赖...")
    
    # 检查 Rust
    if not shutil.which("rustc"):
        print("❌ Rust 未安装，请先安装 Rust")
        print("   访问: https://rustup.rs/")
        return False
    
    # 检查 Node.js
    if not shutil.which("node"):
        print("❌ Node.js 未安装，请先安装 Node.js")
        print("   访问: https://nodejs.org/")
        return False
    
    # 检查 Tauri CLI
    result = subprocess.run(["cargo", "tauri", "--version"], capture_output=True)
    if result.returncode != 0:
        print("📦 安装 Tauri CLI...")
        if not run_command("cargo install tauri-cli"):
            return False
    
    print("✅ 依赖检查通过")
    return True

def install_dependencies():
    """安装项目依赖"""
    print("📦 安装项目依赖...")
    
    project_root = Path(__file__).parent.parent
    
    # 安装 npm 依赖
    if not run_command("npm install", cwd=project_root):
        return False
    
    print("✅ 依赖安装完成")
    return True

def build_application():
    """构建应用程序"""
    print("🔨 开始构建应用程序...")
    
    project_root = Path(__file__).parent.parent
    
    # 检测当前平台
    current_platform = platform.system()
    print(f"🖥️  当前平台: {current_platform}")
    
    # 执行构建
    build_cmd = "cargo tauri build"
    
    if not run_command(build_cmd, cwd=project_root):
        print("❌ 构建失败")
        return False
    
    print("✅ 构建成功")
    return True

def package_build():
    """打包构建产物"""
    print("📦 打包构建产物...")
    
    project_root = Path(__file__).parent.parent
    src_tauri = project_root / "src-tauri"
    
    # 查找构建产物
    target_dir = src_tauri / "target" / "release" / "bundle"
    
    if not target_dir.exists():
        print("❌ 未找到构建产物目录")
        return False
    
    # 创建发布目录
    release_dir = project_root / "release"
    release_dir.mkdir(exist_ok=True)
    
    # 复制构建产物
    current_platform = platform.system()
    
    if current_platform == "Windows":
        # Windows: .msi, .exe
        for ext in ["*.msi", "*.exe"]:
            for file in target_dir.rglob(ext):
                shutil.copy2(file, release_dir)
                print(f"  📄 复制: {file.name}")
    
    elif current_platform == "Darwin":  # macOS
        # macOS: .dmg, .app
        for ext in ["*.dmg", "*.app"]:
            for file in target_dir.rglob(ext):
                if file.is_file():
                    shutil.copy2(file, release_dir)
                    print(f"  📄 复制: {file.name}")
                elif file.is_dir():
                    dest = release_dir / file.name
                    if dest.exists():
                        shutil.rmtree(dest)
                    shutil.copytree(file, dest)
                    print(f"  📁 复制: {file.name}")
    
    else:  # Linux
        # Linux: .deb, .AppImage, .rpm
        for ext in ["*.deb", "*.AppImage", "*.rpm"]:
            for file in target_dir.rglob(ext):
                shutil.copy2(file, release_dir)
                print(f"  📄 复制: {file.name}")
    
    print(f"✅ 打包完成，产物位于: {release_dir}")
    return True

def generate_checksums():
    """生成文件校验和"""
    print("🔐 生成文件校验和...")
    
    project_root = Path(__file__).parent.parent
    release_dir = project_root / "release"
    
    if not release_dir.exists():
        print("❌ 发布目录不存在")
        return False
    
    checksums = []
    
    for file in release_dir.iterdir():
        if file.is_file() and file.name != "checksums.txt":
            # 计算 SHA256
            import hashlib
            sha256_hash = hashlib.sha256()
            with open(file, "rb") as f:
                for byte_block in iter(lambda: f.read(4096), b""):
                    sha256_hash.update(byte_block)
            checksum = sha256_hash.hexdigest()
            checksums.append(f"{checksum}  {file.name}")
            print(f"  ✅ {file.name}: {checksum[:16]}...")
    
    # 写入校验和文件
    checksum_file = release_dir / "checksums.txt"
    with open(checksum_file, "w") as f:
        f.write("\n".join(checksums))
    
    print(f"✅ 校验和已保存到: {checksum_file}")
    return True

def main():
    """主函数"""
    print("=" * 60)
    print("🚀 DevTimeTracker 构建脚本")
    print("=" * 60)
    
    # 检查命令行参数
    if len(sys.argv) > 1:
        command = sys.argv[1]
        
        if command == "check":
            sys.exit(0 if check_dependencies() else 1)
        
        elif command == "install":
            sys.exit(0 if install_dependencies() else 1)
        
        elif command == "build":
            if not check_dependencies():
                sys.exit(1)
            if not install_dependencies():
                sys.exit(1)
            sys.exit(0 if build_application() else 1)
        
        elif command == "package":
            if not package_build():
                sys.exit(1)
            if not generate_checksums():
                sys.exit(1)
            sys.exit(0)
        
        elif command == "all":
            if not check_dependencies():
                sys.exit(1)
            if not install_dependencies():
                sys.exit(1)
            if not build_application():
                sys.exit(1)
            if not package_build():
                sys.exit(1)
            if not generate_checksums():
                sys.exit(1)
            print("\n" + "=" * 60)
            print("🎉 构建流程全部完成！")
            print("=" * 60)
            sys.exit(0)
        
        else:
            print(f"❌ 未知命令: {command}")
            print("可用命令: check, install, build, package, all")
            sys.exit(1)
    
    else:
        # 默认执行完整流程
        if not check_dependencies():
            sys.exit(1)
        if not install_dependencies():
            sys.exit(1)
        if not build_application():
            sys.exit(1)
        if not package_build():
            sys.exit(1)
        if not generate_checksums():
            sys.exit(1)
        
        print("\n" + "=" * 60)
        print("🎉 构建流程全部完成！")
        print("=" * 60)

if __name__ == "__main__":
    main()
