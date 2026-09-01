# BMM Logo 图标生成指南

## 已创建文件

- ✅ `logo.svg` - 矢量源文件 (512x512)

## 生成 Tauri 应用图标

### 方法 1: 使用在线工具（推荐，快速）

1. 打开 SVG 转 PNG 工具：
   - https://svgtopng.com/ 
   - 或 https://cloudconvert.com/svg-to-png

2. 上传 `assets/logo.svg`

3. 设置尺寸为 **1024x1024** (高分辨率)

4. 下载 PNG，保存为 `assets/icon.png`

5. 运行 Tauri 图标生成命令：
   ```bash
   cargo tauri icon assets/icon.png
   ```

### 方法 2: 使用 Homebrew 工具（Mac）

```bash
# 安装 librsvg（包含 rsvg-convert）
brew install librsvg

# 转换 SVG 为 PNG
rsvg-convert -w 1024 -h 1024 assets/logo.svg -o assets/icon.png

# 生成所有 Tauri 图标
cargo tauri icon assets/icon.png
```

### 方法 3: 使用 ImageMagick

```bash
# 安装 ImageMagick
brew install imagemagick

# 转换
magick convert -density 300 -background none assets/logo.svg -resize 1024x1024 assets/icon.png

# 生成图标
cargo tauri icon assets/icon.png
```

## 生成结果

运行 `cargo tauri icon` 后会在 `src-tauri/icons/` 目录生成：

- `32x32.png` - Windows 任务栏
- `128x128.png` - macOS Dock
- `128x128@2x.png` - Retina 显示
- `icon.icns` - macOS 应用图标
- `icon.ico` - Windows 应用图标
- `Square*` - Windows 商店图标（如需发布）

## 验证图标

生成后检查：

```bash
ls -lh src-tauri/icons/
```

应该看到约 10-15 个图标文件。

## 自定义调整

如需修改 logo 设计，编辑 `assets/logo.svg`：

- **颜色**: 修改 `<linearGradient>` 中的 `stop-color`
- **形状**: 调整 `<rect>` 和 `<polygon>` 的坐标
- **动画**: 修改 `<animate>` 参数（脉动速度）

## 应用到 Tauri

图标自动应用，无需修改配置。重新构建应用即可看到新图标：

```bash
cargo tauri dev
# 或
cargo tauri build
```

## 品牌资源导出

需要其他用途的图标（网站、文档等）？

```bash
# 导出透明背景 PNG (多尺寸)
rsvg-convert -w 64 -h 64 assets/logo.svg -o assets/logo-64.png
rsvg-convert -w 128 -h 128 assets/logo.svg -o assets/logo-128.png
rsvg-convert -w 256 -h 256 assets/logo.svg -o assets/logo-256.png
rsvg-convert -w 512 -h 512 assets/logo.svg -o assets/logo-512.png
```

---

**当前 Logo 设计**:
- 风格: 抽象书签图标
- 主题: 新拟物化 (Neo-skeuomorphic)
- 颜色: 深蓝灰 (#2D3E50) → 珊瑚红 (#E94560)
- 特点: 三个叠加书签 + 字母 "B" + 脉动活跃指示点
