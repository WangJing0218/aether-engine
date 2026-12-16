# Aether Engine（以太引擎）0.2.0-preview（pre-1.0）

> 状态说明：**初版公开提交不算 v1.0**；当前为 pre-1.0 预览版，功能全面后再发布 v1.0（门槛见 `docs/COMPARISON.md` §9）。
> 英文版：[README.en.md](README.en.md) · 对比主流引擎：[docs/COMPARISON.md](docs/COMPARISON.md) · AI 全流程适配评测：[docs/AI_PIPELINE_EVAL.md](docs/AI_PIPELINE_EVAL.md) · **高质量资产与防反编译导出**：[docs/ASSETS_AND_PROTECTION.md](docs/ASSETS_AND_PROTECTION.md) · 优化路线：[docs/OPTIMIZATION.md](docs/OPTIMIZATION.md)
>
> 一个用 **Rust** 写的、小而美的 **AI 原生游戏引擎** —— 对标 Talos Engine 的定位：
> 让 AI 助手（Claude Code / Codex / Cursor / 任何支持 MCP 的 Agent）**建场景、写脚本、导入 AI 建模、试玩、截帧验证、修复**，形成完整闭环。
>
> 单文件 **6.60 MB**（release，含 LTO + strip + 内嵌示例模型），零外部资源依赖，冷启动到 1080p 成图 **~0.8 秒**，确定性模拟可复算。
> 已用 **9 个不同题材的项目**（平台、跑酷、地牢、模型展示、塔防、打砖块、横版飞行、物理沙盒、二次元舞蹈）验证通用性，全部校验通过。

## 0.2.0-preview 新增（相对初版）

- **物理引擎**：球/盒/AABB 碰撞、恢复系数、库仑摩擦、线性阻尼、动量交换、静态球体碰撞体、接触事件（`hit_speed`/`hit_normal`/`hit_other`）、射线检测（`raycast`）、半径查询（`in_radius`）、冲量（`apply_impulse`）、爆炸（`explode`）。
- **特效系统**：GPU 粒子升级（发光点 / 扩张冲击波环 `ring` / 拖尾 `trail`）、屏幕闪光 `flash`、后处理色散、天空抖动去色带。
- **程序化材质细节**：噪声斑驳 + 新图案 `bricks / planks / grid / tiles`（世界空间米制，不依赖 UV 拉伸）。
- **性能：内置行为 Rust 原生实现**（`src/native.rs`），绕过解释器与每帧快照：塔防 3053 tick 自动通关 **15 ms**（Rhai 版 793 ms，≈53×）；打砖块 3114 tick **2 ms**（Rhai 136 ms，≈68×）；可用 `AETHER_NO_NATIVE=1` 强制走 Rhai 对比。
- **新增 4 个模板**：`breakout`（Prism Breaker 打砖块）、`flappy`（Sky Flap 横版飞行）、`physics`（Chain Reaction 物理沙盒）、`anime`（Hoshino Stage 二次元角色舞蹈：45 个程序化部件，待机/挥手/转圈/跳跃/眨眼/双马尾惯性摆动）。
- **画质升级**：全部游戏重做材质（砖路、砖墙、地砖、霓虹网格）与特效（碎片火花、冲击波环、闪光、拖尾、火把余烬、节拍粒子）。
- **HUD/文字系统**：内置 5×7 像素字体图集 + 屏幕空间 HUD 管线（虚拟 720p 画布自适应缩放），API `hud_rect / hud_text / hud_text_c / hud_bar`；塔防（金币/波次/生命/击杀/波次横幅/胜负）、打砖块、Flappy、光球类、物理沙盒、二次元舞台全部带 HUD。
- **程序化音效**（`src/audio.rs`）：Rust 内存合成 WAV（12+ 种音效：jump/coin/brick/shoot/hit/explode/win…），`ctx.sfx(name)` + 原生行为自动触发，`aether run` 实时播放，`AETHER_MUTE=1` 静音。
- **热重载**：`aether run` 轮询 `scenes/ behaviours/ assets/` 变化，改动文件后自动重建模拟并刷新场景。
- **性能剖析**：`aether profile [dir] --ticks N` 与 MCP `play_profile` 输出 ms/tick、ticks/s、实时余量、实体/脚本/粒子/接触数。
- **AI 全流程适配评测**：[docs/AI_PIPELINE_EVAL.md](docs/AI_PIPELINE_EVAL.md)（8 个阶段逐项打分 + 与 Unity/Unreal/Godot/Talos 对比 + 已补/仍缺清单）。
- **骨骼蒙皮动画（glTF skins/animations）**：节点层级、joints/weights/逆绑定矩阵、关键帧剪辑（T/R/S 线性插值）、64 骨骼 GPU 调色板、蒙皮阴影；脚本 `ctx.play_anim("Run")` / `ctx.anim_speed(x)`；确定性时钟随模拟步进。示例：`Fox.glb`（Survey/Run/Walk）、`CesiumMan.glb`（行走）、`BrainStem.glb`、`DamagedHelmet.glb`（PBR）。
- **新模板 `showcase`（Model Showcase 动画展厅）**：狐狸绕场切换三个剪辑奔跑、CesiumMan 往返行走、PBR 头盔转台、机器人/鸭子/松树、舞台灯光 + HUD —— Unity/Godot 演示级的"会动的素材"案例（`shots/showcase_*.png`）。
- **防反编译单文件导出**：`aether export` 默认把场景/脚本/资产用 **AES-256-GCM**（per-build salt + per-file nonce）加密后追加进 `Game.exe`，输出目录只有一个文件、无明文可读；运行时在内存解密（VFS），支持 `Game.exe --shot/--info/--validate`；`--plain` 保留旧明文导出仅调试用。详见 `docs/ASSETS_AND_PROTECTION.md`。

---

## 1. 五个题材各异的游戏（同一个引擎）

| 游戏 | 题材 / 视角 | 环境风格 | 玩法 | 机器人实测 |
|---|---|---|---|---|
| **Aether Garden**（`games/aether-garden`，50 KB） | 3D 平台收集 · 追尾环绕镜头 | 落日海岛：动态水面、落日天空、光晕 | 滚球收集 8 光球 → 激活终点光环 | 272 tick 通关 |
| **Neon Drift**（`games/runner`，86 KB） | 自动跑酷 · 第三人称背后镜头 | 霓虹夜景：星野、发光拱门、天际线 | 自动前进 + 左右变道，收集 8 能量球 → 终点门 | 934 tick 通关 |
| **Ember Vault**（`games/dungeon`，31 KB） | 暗黑地牢 · 俯视镜头 | 火把点光 + 深雾 + 玩家随身光 | 跳过矮墙收集 6 余烬 → 开启传送环 | 510 tick 通关 |
| **Model Garden**（`games/gallery`，204 KB） | AI 建模展示 · 日光广场 | 白天蓝天 + 大草坪 + 阴影 | 围绕 GLB/OBJ 模型收集 6 光球 → 终点环 | 314 tick 通关 |
| **Rune Siege**（`games/towerdefense`，95 KB） | **塔防 · 3/4 俯视全景** | 日间卡通棋盘：草格、砖路、水晶塔、松树 | 滚到发光建造位按空格建塔（20 金），守 5 波 30 个敌人，10 条命 | 3053 tick 通关（6 塔、30 击杀、0 漏怪） |
| **Prism Breaker**（`games/breakout`） | 打砖块 · 固定正面视角 | 暗夜霓虹网格 + 星空 + 24 块彩色砖 | 挡板反弹球清 24 砖，3 条命，球速递增 | 3114 tick 通关（脚本驱动物理 + 碎片/冲击波特效） |
| **Sky Flap**（`games/flappy`） | 横版一键飞行 · 固定侧视 | 蓝天、太阳光晕、云团、雾化远山、草地+土壤分层 | 空格扇翅穿过 10 根管道 | 1043 tick 通关（10 过管） |
| **Chain Reaction**（`games/physics`） | 物理沙盒 · 3/4 视角 | 暗夜实验室：瓷砖地、砖墙、发光保险杠 | 重球滚动跳跃，重落地触发冲击波炸飞木箱与弹力球，收集 6 光球到终点 | 156 tick 通关（2 次冲击波、7 次木箱撞击） |
| **Hoshino Stage**（`games/anime`） | 二次元偶像展示 · 正面镜头 | 梦幻黄昏舞台：粉色灯光、瓷砖圆台、发光环、漂浮星星 | 45 部件 Q 版角色：待机摇摆→挥手→360° 转圈→跳跃，带眨眼/双马尾摆动/节拍粒子 | 确定性循环演示（`--seq` 可出动作序列帧） |
| **Model Showcase**（`games/showcase`） | 模型动画展厅 · 环绕镜头 | 暗色瓷砖广场 + 发光边环 + 三灯舞台 + 紫粉黄昏 | 蒙皮狐狸绕场切换 Survey/Run/Walk 剪辑、CesiumMan 行走、PBR 头盔转台、机器人/鸭子/松树 | 确定性循环演示（骨骼动画 + HUD 显示当前剪辑） |

**塔防是怎么在引擎里搭起来的**（验证"常见视角的塔防能否快速构建"）：
- 3/4 俯视 = `camera` orbit 组件（`target: focus`、`pitch 0.86`、`distance 26.5`、`fov 46`、无 sway），一屏框住整个 26×22 棋盘。
- 波次/金币/生命/敌人血量全部走 **脚本全局黑板**（`ctx.gset/gnum/gadd`，键如 `hp:enemy-3`、`gold`、`lives`、`wave`），跨脚本共享且随状态哈希一起确定性复算。
- 30 个敌人与 6 座塔是 **对象池**：场景实体 `"active": false` 起步，`director.rhai` 按波次激活并写血量，`player.rhai` 在建造位上按空格激活塔实体。
- 项目自带 `behaviours/autoplay.rhai` 用新增的 `ctx.press(action, down)` 注入输入，`aether bot` / MCP `critic_play` 自动检测到它后直接驱动通关验证（3053 tick，216 次射击，0 脚本错误）。
- 视觉：水晶塔自发光 + 点光、敌人受击闪白并按血量缩小、土路/草格程序化图案、松树复用 `tree.obj` 模型、2048 阴影。

成品截图在 `shots/`：

| 文件 | 内容 |
|---|---|
| `garden_start.png` / `garden_win.png` | 落日海岛开局 / 收集完毕终点变青色 |
| `runner_start.png` / `runner_mid.png` | 霓虹夜跑开局 / 机器人跑到中段 |
| `dungeon_start.png` / `dungeon_win.png` | 地牢俯视（火把光池、悬浮光环）/ 解锁后光环变青色 |
| `gallery_start.png` / `gallery_ai_capture.png` | 模型广场（机器人/鸭子/贴图方块/松树）/ AI 通过 MCP 导入新模型后的画面 |
| `td_start.png` / `td_mid.png` / `td_win.png` / `td_mcp_capture.png` | 塔防开局棋盘 / 中局（5 塔已建、敌人推进）/ 通关 / MCP 会话内截帧 |
| `mcp_capture.png` | AI 通过 MCP 给海岛加了一颗蓝色光球后的截帧 |

---

## 2. 适配 AI 建模：GLB / OBJ 进引擎即实体

AI 3D 生成工具（Tripo、Meshy、Hyper3D、Blender 导出等）产出的模型可以直接进引擎：

- **支持格式**：`.glb`（glTF 2.0 二进制：节点层级/变换、多 primitive、多材质、baseColor 贴图 PNG/JPEG、自发光与 `KHR_materials_emissive_strength`）、`.obj` + `.mtl`（`Kd`/`Ke`/`Ks`/`Ns`/`map_Kd` 贴图）。自动生成 mipmap，无贴图走白纹理。
- **场景里引用**：`{ "type": "mesh", "shape": "model:assets/robot.glb" }`，其余组件（collider / rigidbody / script / light）照常叠加；`castShadow`、脚本 `ctx.set_emissive` 同样生效。
- **自动包围盒**：`aether inspect-model` 返回 `bounds.size`，`import-model` / `asset_import` 用它生成自动尺寸的 box 碰撞体。
- **一行导入**：

```bash
aether inspect-model path/to/ai_model.glb          # 看面数/材质/贴图/包围盒
aether import-model . path/to/ai_model.glb --name hero --id hero --scale 1.5 --collider static
#  -> 复制到 assets/hero.glb（OBJ 会连带复制 .mtl 与贴图），并在主场景追加实体 hero
```

- **MCP 工具**：`asset_list`、`asset_inspect`、`asset_import`（可带 `id/position/scale/collider`，校验通过才写入）。
- **实测**（`python tools/mcp_model_demo.py`，已通过）：AI 在 `Model Garden` 里 `asset_inspect robot.glb`（440 面 / 6 材质 / 包围盒 1.22×1.98×0.53）→ `asset_import tree.obj` 生成带碰撞体的新实体 → `critic_check` 通过 → 机器人仍 314 tick 通关 → 截帧里新松树材质正确。

> 内置示例模型（`samples/`，`tools/make_models.py` 生成或公开样本）：`robot.glb`（多材质角色，440 面）、`tree.obj`+`tree.mtl`（2 材质松树，132 面）、`Duck.glb`（Khronos 官方 glTF 样本，4212 面 + 512×512 贴图）、`BoxTextured.glb`（256×256 贴图）。

---

## 3. 和 Talos Engine 的正面对照

| 维度 | Talos Engine 0.8.3（2026-12 邀请制内测） | Aether Engine 0.1（本项目） |
|---|---|---|
| 获取方式 | 邀请制私有构建，需登录下载 | 源码 + 单二进制，开箱即用 |
| 品类覆盖实测 | 动作/平台/训练仿真 | 平台收集、跑酷、俯视地牢、模型展示、**塔防**（5 类全部机器人通关） |
| 安装体积 | 官网标称 174 MB（Windows 安装包，含编辑器） | **6.36 MB** 单 exe；5 个演示游戏各 31–204 KB 纯文本+模型 |
| 技术栈 | Rust + wgpu/Vulkan（闭源） | Rust 100%：wgpu 0.20 + winit 0.29 + Rhai + serde + image |
| 项目格式 | `argus.project.json` + `*.scene.json`（实体+组件） | `aether.project.json` + `*.scene.json`（同思路：实体 + 组件 + `meta` 环境） |
| 场景编辑 | `scene.patch`（RFC 6902，`@id` 寻址实体） | `scene_patch`（add/replace/remove，`@id` 寻址；**先校验再落盘**，非法即拒） |
| 资产 | 资产管线 + 编辑器 | **GLB/OBJ/MTL 导入**，`inspect-model` / `import-model` / MCP `asset_*`，自动包围盒与碰撞体 |
| 游戏脚本 | TypeScript behaviours（`@argus/api` 的 `ctx`） | Rhai behaviours（`fn tick(ctx)` / `fn start(ctx)`，`ctx.*` API，每实体持久状态） |
| AI 接口 | MCP 144 工具（默认 42） | **MCP 25 工具** + CLI 14 命令，覆盖 建→改→导入模型→验→跑→看→通关→剖析→回归 |
| 校验 | contract + 规则码 | **26 条规则码**（AE1xx 错误 / AE2xx 警告）+ `explain_rule` 自查 |
| 试玩验证 | 内置试玩机器人 `critic.play` | `critic_play` / `aether bot`：确定性机器人自动收集 + 闯关 + 卡死/无进展诊断 |
| 视觉验证 | `play.capture` 截帧给 AI 看 | `play_capture` 离屏渲染 PNG（作为 MCP image 内容返回）+ `aether shot` |
| 确定性 | 同构建+同输入=同结果，可重放 | 同构建+同输入=同结果，`state_hash` 复算，`replay_verify` / `--determinism` |
| 渲染 | 高端：GI、光追、虚拟几何体、体积云、VFX | wgpu 前向管线：4×MSAA HDR + 2048 PCF 阴影 + PBR-lite + 程序化天空/落日/星野 + 动态水面 + 8 点光 + 程序化图案 + 贴图 + Bloom + ACES + 雾 |
| 导出 | Windows/Linux，WebGPU 预览 | `aether export` → 自包含 `Game.exe`（6.36 MB）+ `Play.bat` |
| 价格 | beta 免费；2027-03 起 Professional $150/人/月 | 本原型代码归你，随便改 |

**诚实声明**：Talos 是商业团队的产品（编辑器、TS 运行时、GI/光追、联机回滚、训练仿真工具链），本项目是一个**可运行、可验证、有真东西的原型**，强在：**极小体积、零依赖、AI 闭环完整（含 AI 建模导入）、确定性可验证、多题材通用、开箱画面能打**；不吹嘘不存在的功能（见 §11 限制）。

---

## 4. 实测数据（本机 AMD RX 7900 XT / Vulkan / Windows）

| 指标 | 结果 |
|---|---|
| release 可执行文件 | **6.36 MB**（含内嵌 4 个示例模型与 PNG/JPEG 解码） |
| 冷启动 → 1920×1080 PNG（含设备初始化、阴影、MSAA、Bloom、ACES、读回） | **0.79 s**（进程总耗时） |
| 自动试玩通关 | Garden 272 · Runner 934 · Dungeon 510 · Gallery 314 · **TowerDefense 3053 tick（30 击杀 / 0 漏怪 / 216 射击）**，全部 `passed: true`、0 错误 |
| 确定性 | 两次独立模拟 600 tick 哈希一致：`771c87a33c5d3b96`；`replay_verify` 300 tick 一致 |
| MCP 工具 | 24 个；`tools/mcp_demo.py`（场景闭环）、`tools/mcp_model_demo.py`（模型导入闭环）、`tools/mcp_td_demo.py`（塔防会话内通关）全部通过 |
| 引擎代码量 | Rust ≈ 7 300 行 + WGSL 480 行 |

---

## 5. 30 秒上手

```bash
cd aether
cargo build --release
export PATH="$PWD/target/release:$PATH"

aether new my-game                       # 默认模板 garden
aether new neon --template runner        # 也可选 dungeon / gallery / towerdefense / empty
aether validate neon
aether bot neon                          # 机器人自动试玩（无需 GPU）
aether shot neon --out shot.png --width 1920 --height 1080
aether run neon                          # 窗口试玩：WASD/方向键，空格跳，R 重开，Esc 退出
aether inspect-model samples/robot.glb   # 看模型信息
aether import-model neon samples/robot.glb --name hero --id hero --scale 1.5
aether mcp neon                          # 启动 MCP 服务器给 AI 助手
aether export neon --out dist            # 导出独立可玩包
aether rules AE117                       # 查规则码
```

---

## 6. CLI 命令（13）

| 命令 | 作用 |
|---|---|
| `aether new <dir> [--template garden\|runner\|dungeon\|gallery\|towerdefense\|empty]` | 生成项目 |
| `aether validate [dir] [--scene ..] [--json]` | 规则校验，有 error 退出码 2 |
| `aether play [dir] --ticks N [--input "0+forward,120+jump"] [--determinism]` | 无窗口无 GPU 的确定性模拟 |
| `aether bot [dir] [--max-ticks N]` | 自动试玩：机器人收集所有 `orb` 并触达 `goal`，报告 tick/事件/卡死/错误/是否通过（未通过退出码 3） |
| `aether shot [dir] --out x.png [--ticks N] [--bot] [--seq 0,60,120] [--width --height]` | 离屏渲染 PNG |
| `aether run [dir]` | 交互窗口（固定 60Hz 模拟 + 实时渲染，标题显示剩余光球与帧率） |
| `aether mcp [dir]` | MCP stdio 服务器 |
| `aether inspect-model <file>` | 模型信息：面数/材质/贴图/包围盒 |
| `aether import-model [dir] <file> [--name --id --pos x,y,z --scale --collider static\|dynamic\|none]` | 导入模型到 `assets/`，可选追加实体+自动碰撞体 |
| `aether export [dir] --out dist` | 导出独立玩家包 |
| `aether doctor` / `aether info` / `aether rules [code]` | 环境 / 项目摘要 / 规则表 |

---

## 7. 项目格式

```
my-game/
  aether.project.json     # name / mainScene / tickRate / resolution
  scenes/main.scene.json  # meta(environment, render, gravity) + entities[]
  behaviours/*.rhai       # 行为脚本
  assets/*.glb|*.obj      # 导入的模型（GLB/OBJ + MTL/贴图）
```

**实体**：`id`、`tags`、`transform`、`components`、可选 `active: false`（对象池/未建造的塔，初始休眠）。**组件**：`mesh`（`shape` 为内置 8 种或 `model:assets/x.glb`，`material`，`castShadow`）、`collider`（box/sphere/capsule，`size`/`radius`）、`rigidbody`（static/dynamic/kinematic，`radius`/`gravityScale`/`bounciness`）、`script`（`module`/`props`）、`light`（`color`/`intensity`/`range`，最多 8 个激活点光）、`camera`（orbit/follow/fixed，`target`/`distance`/`yaw`/`pitch`/`fov`/`sway`/`smoothing`）。

**材质**：`color`、`roughness`、`metallic`、`emissive`、`emissiveIntensity`、`pattern`(none/checker/stripes)、`patternColor`、`patternScale`、`water`。
**环境**：`sky`(top/horizon/bottom/sunDir/sunColor/sunSize/glow/stars)、`ambient`(sky/ground/intensity)、`fog`(color/density)、`sun`(color/intensity/fromSky)；`render`：`exposure`、`bloom`、`vignette`、`fog`。
**场景补丁寻址**：`/entities/@player/transform/position`（`@id` 直接定位实体）。

---

## 8. MCP 工具（25 个）与 AI 闭环

`aether mcp <project>` 启动 stdio JSON-RPC 服务器（协议 `2024-11-05`）。

**读**：`project_info`、`scene_read`、`behaviour_list`、`behaviour_read`、`asset_list`、`asset_inspect`、`validate`、`critic_check`、`explain_rule`、`notes_read`
**写（先校验/编译/解析再落盘，失败不改文件）**：`scene_patch`、`entity_add`、`entity_remove`、`behaviour_write`、`asset_import`、`project_create`、`notes_append`
**跑与看**：`play_start`、`play_step`、`play_input`、`play_query`、`play_capture`（返回 PNG 的 MCP image 内容）、`critic_play`（自动通关验证）、`replay_verify`（确定性自检）、`play_profile`（ms/tick 与实时余量剖析）

推荐工作流：`project_info → scene_read / asset_inspect → scene_patch / entity_add / asset_import / behaviour_write → validate / critic_check → play_start → play_step / play_capture（看图）→ critic_play（通关证明）→ replay_verify`。

端到端实测摘要（`python tools/mcp_demo.py`）：

```
invalid patch rejected: True | validation failed: AE102: `orb-0.components[0]`: unknown shape `dodecahedron` — nothing was written
bad behaviour rejected: True | compile error — nothing was written
play_capture: shots/mcp_capture.png | image content: True
critic_play: {'passed': True, 'outcome': 'win', 'collected': 9, 'ticks': 306, ...}
replay_verify: {'deterministic': True, ...}
```

接入 Claude Code / Cursor：MCP 配置里加入 `{ "command": "<绝对路径>/aether.exe", "args": ["mcp", "<项目目录>"] }`。

---

## 9. 行为脚本 API（Rhai）

```rhai
fn start(ctx) { }   // 可选：首次 tick 前调用一次
fn tick(ctx) { }    // 每固定 tick 调用（按实体顺序执行，完全确定）
```

| 分类 | API |
|---|---|
| 自身 | `self_id()`, `pos_x/y/z()`, `vel_x/y/z()`, `grounded()`, `tick()`, `time()`, `dt()` |
| 改自身 | `set_pos`, `set_vel`, `set_vel_x/y/z`, `add_vel`, `set_rot`, `set_scale`, `set_emissive(r,g,b)` |
| 输入 | `input("jump")`, `input_axis("left","right")`（forward/back/left/right/jump） |
| 世界查询 | `find(key)`, `find_all(key)`, `active(key)`, `count_active(key)`, `count_total(key)`, `dist(a,b)`, `dist_to(key)`, `pos_of_x/y/z(key)` |
| 改世界 | `set_active(key,bool)`, `set_emissive_of(key,r,g,b)`, `set_rot_of(key,x,y,z)` |
| 参数与状态 | `prop_num/str/bool`；`st_num`, `st_set`, `st_add`, `st_has`（每实体持久状态） |
| 事件与日志 | `emit`, `emit_str`, `emit_num`, `log`；`rand()` 确定性随机 |
| 全局黑板 | `gnum(key, def)`, `gset(key, v)`, `gadd(key, delta)`, `ghas(key)` —— 所有脚本共享的键值表（金币、生命、波次、`hp:<id>`），随状态哈希确定性复算 |
| 自动试玩 | `press(action, down)` 注入输入（供项目自带 `behaviours/autoplay.rhai`）；`aether bot` / `critic_play` 检测到 autoplay 后直接步进并按 `outcome == "win"` 判定 |
| 其他 | `grounded_of(key)`, `to_i(x)`, `id_of(prefix, i)` |

内置事件：`orb`、`gate-open`、`win`/`lose`（写入 `outcome`）、`fell`（掉落重生）；塔防约定 `wave`、`build`、`shot`、`kill`、`leak`。脚本有操作数上限（嵌套深度上限放宽到 512/256，兼容循环+多层条件的普通玩法脚本），运行时错误被捕获进 `errors` 随报告返回，不会崩溃。

---

## 10. 校验规则码（26 条，`aether rules` 可查）

- **错误**：AE101 未知组件 · AE102 未知网格形状 · AE103 实体 id 重复 · AE104 字段缺失/类型错 · AE105 脚本不存在 · AE106 变换非法 · AE107 未知刚体类型 · AE108 颜色越界 · AE109 相机目标不存在 · AE110 脚本编译失败 · AE111 roughness/metallic 越界 · AE112 未知 pattern · AE113 未知碰撞体形状 · AE114 未知相机类型 · AE115 FOV 越界 · AE116 空场景 · **AE117 模型文件不存在** · **AE118 模型解析失败**
- **警告**：AE201 无相机 · AE202 多相机 · AE203 无网格 · AE204 太阳强度为 0 · AE205 未知顶层键 · AE206 水面用在非平面 · AE207 动态体缺碰撞体 · AE208 脚本 props 提示

---

## 11. 源码地图与限制

```
src/
  main.rs           CLI（clap）
  project.rs        清单/场景 schema 与类型化解析
  validate.rs       26 条规则码校验器
  script.rs         Rhai 引擎 + ctx API + WorldBuf
  sim.rs            确定性固定步长模拟：脚本 → 物理 → 相机 → 事件
  assets.rs         GLB(glTF2.0 二进制) / OBJ+MTL 解析、贴图解码、包围盒、缓存
  math.rs/quat_inc.rs  手写向量/矩阵/四元数（无 glam）
  mesh.rs           8 种程序化网格
  render.rs         wgpu：阴影 → HDR MSAA 主通道（天空 + 程序化/模型 + 水面）→ Bloom → ACES；PNG 离屏读回；贴图 mipmap
  shaders/          mesh / sky / shadow / blur / composite（WGSL）
  headless.rs       脚本化输入、自动试玩机器人、离屏截图、import_model
  window.rs         winit 交互窗口
  mcp.rs            MCP stdio 服务器 + JSON Patch + 24 工具
  template.rs       模板与脚本源码（garden/empty）
  templates_more.rs runner / dungeon / gallery / towerdefense 场景与脚本
docs/OPTIMIZATION.md  对比 Unreal/Unity/Godot/Talos 的差距矩阵与优化路线
samples/            robot.glb、tree.obj+mtl、Duck.glb、BoxTextured.glb
tools/              make_models.py（生成样例模型）、mcp_demo.py、mcp_model_demo.py、mcp_td_demo.py
```

**当前限制（不藏着）**：脚本是 Rhai 而非 TypeScript（内置模块为 Rust 原生）；HUD 仅矩形/文字/进度条，无按钮与鼠标拾取；无图形编辑器（定位为 AI 驱动 + 窗口试玩）；物理是球/盒/AABB 冲量法，无胶囊/触发器/CCD；骨骼动画支持 glTF 剪辑线性播放（无混合树/morph/IK），材质仅 baseColor 贴图（无法线/ORM/自发光贴图采样）；音频为 winmm 单通道程序化音效（无 BGM 混音）；无网络/联机；前向 PBR-lite，无 GI/光追/体积云；单场景；MCP 25 工具（Talos 144）；仅 Windows 实测。客户端加密保护可提高拆包/改包成本但非绝对安全（见 `docs/ASSETS_AND_PROTECTION.md` §二.4）。

**下一步路线**（详见 `docs/COMPARISON.md` §9 的 v1.0 门槛与 `docs/OPTIMIZATION.md`）：TypeScript(QuickJS) 脚本 → UI/HUD/鼠标 → 骨骼动画 → 音频 → Web 导出 → 顺序冲量物理求解器/胶囊/触发器 → 热重载/回放/剖析 → 多场景与编辑器预览。

## 13. 版本策略

- `0.2.0-preview`：当前阶段（pre-1.0）。初版公开提交（`f992eea`）是原型快照，**不算 v1.0**。
- `v1.0`：满足 `docs/COMPARISON.md` §9 的验收门槛（TS/JS 脚本或等价行为库、UI/HUD、骨骼动画、音频、物理求解器完善、Web 导出、跨平台验证、CI 全模板回归、中英文文档）后打 tag。

---

## 12. 许可与第三方资产

- 本项目代码以 **MIT License** 发布，见 [`LICENSE`](LICENSE)。
- `samples/Duck.glb`、`samples/BoxTextured.glb` 来自 [KhronosGroup/glTF-Sample-Models](https://github.com/KhronosGroup/glTF-Sample-Models)，版权与许可归其原作者所有，此处仅作示例资产使用（`robot.glb`、`tree.obj`、`tree.mtl` 由 `tools/make_models.py` 生成，随本项目一同按 MIT 发布）。
- 运行依赖均为各自开源协议：wgpu（MIT/Apache-2.0）、winit（Apache-2.0）、rhai（MIT/Apache-2.0）、serde（MIT/Apache-2.0）、image（MIT/Apache-2.0）、clap（MIT/Apache-2.0）、anyhow（MIT/Apache-2.0）。
