# 简文本｜Windows TXT 批量处理工具

简文本是面向 Windows 10/11 的本地 TXT 批量处理桌面软件，采用 Tauri 2 + Rust + 原生 JavaScript。文件通过系统原生对话框导入和保存，文本读写由本机 Rust 接口执行，不上传云端。

## 功能

- 多选导入 TXT/TEXT/LOG/CSV，支持文件夹批量载入。
- 查找替换：普通文本、正则表达式、大小写、全词匹配；支持批量应用。
- 文本清理：去除行首尾空格、删除空白行、合并连续空格、统一 Windows 换行符。
- 行处理：重复行去重、中文自然排序、倒序、添加行号、删除行首编号。
- 筛选提取：保留或排除关键词行、正则筛选。
- 文件合并：按文件列表顺序合并勾选文件，自定义分隔符。
- 文件拆分：按指定行数拆分并分别保存。
- 原文/结果并排预览、结果编辑、撤销、恢复原文、批量另存为。
- 快捷键：Ctrl+O 添加文件、Ctrl+S 保存、Ctrl+Z 撤销。

## Windows 构建

需要 Windows 10/11、Node.js LTS、Rust stable、Microsoft C++ Build Tools 和 WebView2 Runtime。安装依赖后运行 npm install，再运行 npm run tauri:dev；生成 NSIS 安装包运行 npm run tauri:build。安装包输出在 src-tauri/target/release/bundle/nsis/。

## 编码和限制

当前读取支持 UTF-8、UTF-8 BOM、UTF-16 LE/BE；无法识别的文件按 UTF-8 容错读取。当前保存统一为 UTF-8。GB18030/ANSI 可靠识别与编码写出尚未实现。超大文件仍受前端内存占用影响。

## 状态

仓库包含 Windows 桌面工程源码与构建配置。尚未在真实 Windows 环境完成依赖安装、编译、安装包生成及文件读写验收，因此不宣称安装包已经构建成功。

## 许可证

MIT