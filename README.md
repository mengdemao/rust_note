# RustNote README\.md

\# RustNote 🦀

Rust 语言学习笔记与代码示例仓库，按知识点模块化组织，覆盖从入门到进阶的核心内容，适合零基础自学、语法速查及实战练习。

仓库地址：[https://github\.com/mengdemao/RustNote\.git](https://github.com/mengdemao/RustNote.git)

## 📚 仓库定位

本仓库是 Rust 语言的系统化学习笔记，每个目录对应一个核心知识点，包含可运行的 Demo 代码、简洁注释，旨在帮助开发者快速掌握 Rust 语法、核心特性及工程化实践，可作为：

- Rust 零基础入门的实战手册

- 日常开发中的语法速查工具

- 教学或复习时的轻量化示例库

## 📂 目录结构（按学习顺序）

按「基础→核心→进阶→工程化」排序，建议按此顺序学习：

|目录|核心内容|备注|
|---|---|---|
|hello\_world|Rust 入门示例，构建脚本|零基础入门首选|
|variables\_mutability|变量、可变性、常量|基础语法核心|
|data\_types|Rust 基础数据类型（bool、数值、字符串等）|掌握数据存储方式|
|constants|常量定义与使用规范|与变量的区别|
|control\_flow|控制流（if、loop、for 循环）|程序执行逻辑控制|
|function|函数定义、参数、返回值|代码复用基础|
|ownship|Rust 核心特性——所有权|理解内存安全的关键|
|reference\_borrowing|引用与借用（不可变/可变）|避免所有权转移的核心方式|
|lifetime|生命周期注解与使用|解决引用生命周期问题|
|slice|切片（字符串切片、数组切片）|安全访问集合子集|
|struct\_study|结构体定义、实例、方法|自定义复合数据类型|
|enum\_study|枚举定义与模式匹配|处理多类型场景|
|option|Option 类型，处理空值|Rust 无 null 的替代方案|
|vector|动态数组 Vec 的使用|可变长度集合|
|string|String 类型与字符串操作|区分 \&amp;str 与 String|
|hashmap|哈希映射 HashMap 的使用|键值对存储|
|generic\_types|泛型类型与泛型函数|代码复用与类型安全|
|trait\_study|Trait 定义与实现（类似接口）|实现多态特性|
|error\_handle|错误处理（Result、match 匹配错误）|生产级代码必备|
|raii|资源获取即初始化（RAII）|Rust 内存安全的核心机制|
|auto\_test|自动化测试示例|工程化实践基础|

## 🔧 工程化工具

- `build\.sh`：项目构建脚本，快速编译运行所有 Demo

- `mkdocs\.yml`：文档站点配置，可生成在线学习文档

- `\.github/workflows`：CI/CD 工作流，自动执行夜间构建

- `\.gitignore`：忽略 Rust 编译产物及临时文件

## 🚀 使用方法

1. 克隆仓库到本地
        `git clone https://github\.com/mengdemao/RustNote\.git
cd RustNote`

2. 运行单个 Demo（以 hello\_world 为例）
        `cd hello\_world
rustc main\.rs \&amp;\&amp; \./main`

3. 使用构建脚本批量编译
        `chmod \+x build\.sh
\./build\.sh`

4. 生成在线文档（需安装 mkdocs）
        `mkdocs serve`

## 📖 补充学习资源

结合以下资源，学习效率更高：
- 官方文档：[《Rust 程序设计语言》（中文）](https://kaisery.github.io/trpl-zh-cn/)
- 交互式练习：[Rustlings](https://github.com/rust-lang/rustlings)
- 示例学习：[Rust By Example](https://rustwiki.org/zh-CN/rust-by-example/)
- 在线运行：[Rust Playground](https://play.rust-lang.org/)

## 💡 学习建议
1. 按目录顺序从基础到进阶学习，不要跳过「所有权」「引用」等核心模块
2. 每个目录的 Demo 代码务必亲手敲一遍，运行验证，理解报错原因
3. 结合 Rustlings 练习，巩固语法细节，解决常见坑点
4. 进阶阶段可基于本仓库代码，尝试编写小型实战项目（如命令行工具）

## 📅 维护记录
- 2023\-08\-01：初始化项目，完成基础模块搭建
- 2025\-03\-27：更新多个模块 Demo，完善注释
- 2026\-04\-14：添加 mkdocs 文档配置，支持在线文档生成
