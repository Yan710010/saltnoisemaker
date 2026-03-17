# Salt Noise Maker

[English](README.md) | 中文

为hyprland事件（工作区切换、窗口切换、响铃……）添加自定义的音效

## 构建与运行
`cargo build --release`，然后运行`target/release/saltnoisemaker`  
使用`RUST_LOG=(error|warn|info|debug|trace)`环境变量控制日志输出级别

## 配置
配置文件优先级:
- `$SALTNOISEMAKER_CONFIG_PATH`所指定的文件
- `$XDG_CONFIG_HOME/saltnoisemaker.toml`
- `$HOME/.config/saltnoisemaker.toml`
> *必须存在有效的配置文件才能使程序正常运行*  
> ~这不废话吗没配置那播放什么~
``` toml
[sounds]
# sound-name = "path-to-audio-file"
break = "break.wav"
salt = "喵喵咕噜咕噜.mp3"

[rules]
# 以hyprland事件作为键名的列表
# 使用第一个可以匹配的规则
[[rules.workspacev2]]
# 音效名字
sound = "break"
# 对事件数据的正则表达式匹配
args = ["^([1-3])$", ".*"]
# 音量(0.0-1.0)
volume = 0.8

[[rules.workspacev2]]
sound = "salt"
args = [".*", "osu!"]
volume = 1.0

[[rules.workspacev2]]
sounds = "break"
args = [".*", ".*"]
volume = 0.2


[[rules.bell]]
sound = "break"
args = [".*"]
volume = 1.0
```
hyprland事件与数据详见[hyprland文档](https://wiki.hypr.land/IPC/#events-list)

[演示视频(BiliBili)](https://www.bilibili.com/video/BV1KPcyzpEua/)
