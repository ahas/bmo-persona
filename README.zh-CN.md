[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **简体中文**

# bmo-persona

以文件形式保存聊天智能体的基础人设和设定(lore)库。基础层是智能体系统提示词中携带的人设，即所有房间通用的
BMO 性格与说话方式;设定库是作为参考资料提供给智能体的片段索引。基础层中的个人值是占位符，由部署根据自身配置
填入。本仓库不运行任何服务:检查使内容符合读取方所依赖的格式，安装程序则把内容写成供聊天智能体的大脑使用的
大脑文件。

这些内容是可选的，任何安装都不会默认包含。注册监督智能体(supervisor)之后，软件包安装用
`bmo extension add bmo-persona` 添加，源码安装用 `bmo-testbed install --add bmo-persona` 添加。

## 目录结构

| 文件夹 | 内容 |
|---|---|
| `layers/` | 基础层 |
| `lore/` | 设定索引、`chunks/` 下的片段，以及切分出这些片段的源文档 |
| `src/` | 安装程序:按 `docs/format.md` 的规定读取内容，并写成大脑文件 |
| `tests/` | 使内容符合格式的检查，以及安装程序的测试 |
| `docs/` | 关于格式、边界和个人数据的权威文档 |

根目录下有安装程序和检查所用的 Cargo 清单、附带韩文台账(ledger)的 `testbed.toml`、`install.toml`(说明在新机器上安装时需要什么,由测试台的 install 动词读取)、`rustfmt.toml`、MIT
`LICENSE` 和 `CLAUDE.md`。

## 文档

| 文档 | 内容 |
|---|---|
| `docs/format.md` | 基础层的格式、设定索引及其片段，以及占位符 |
| `docs/boundary.md` | 本仓库提供什么、安装程序写出的大脑文件、部署如何放置内容，以及哪个单元接收什么 |
| `docs/PERSONAL-DATA.md` | 绝不进入本仓库的值、允许的两个值，以及保障这一点的检查 |

## 版本

- **版本属于整个套件，** 从发布时打上的 git 标签 `v<version>` 读取；仓库中没有任何文件保存版本，包的版本只是
  一个永不变动的占位值。
- **变更如何计入下一次发布**，见 `docs/boundary.md` 的「What this repository is」。

## 命令

```sh
cargo check --all-targets
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --bin bmo-persona-install -- --out <file>
```

最后一条命令写出大脑文件(`docs/boundary.md`,「The brain file」);将其注入大脑是运维人员的步骤。
