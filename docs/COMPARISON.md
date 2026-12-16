# Aether Engine 与主流 / 其他优秀游戏引擎对比

> 写于 2026-12-17。Aether 当前版本 **0.0.1（初始修改版本；正式版 0.1.0）**：初版公开提交不算 0.1.0，0.1.0 留给功能全面后的版本。
> 语言：**中文** · [English](COMPARISON.en.md)
> 全流程 AI 开发适配性评测见 [`AI_PIPELINE_EVAL.md`](AI_PIPELINE_EVAL.md)（HUD、程序化音效、热重载、性能剖析已补齐）。
> 高质量资产（glTF 骨骼动画）与防反编译单文件导出见 [`ASSETS_AND_PROTECTION.md`](ASSETS_AND_PROTECTION.md)。
> 本文尽量客观：既写 Aether 的差异化优势，也写它和成熟引擎的真实差距。

---

## 1. 一句话结论

- **Unreal / Unity**：工业级全链路（画质、编辑器、资产生态、全平台、商业发行），Aether 现在不是、短期内也不该是它们的替代品。
- **Godot**：开源全能选手，Aether 的"轻量开源"属性与它部分重叠，但 Godot 有完整编辑器/动画/音频/导出，Aether 目前远不如它完整。
- **Bevy / Fyrox / O3DE / Stride 等 Rust/C# 开源引擎**：工程架构值得学习（ECS、编辑器、渲染管线），但都不是为 AI Agent 闭环设计的。
- **Talos / TapTap AI Native 等 AI 原生引擎**：和 Aether 同赛道。Aether 的差异点是 **6.6 MB 单文件、全开源、确定性可复算、MCP 闭环 + 截帧验证、原生 Rust 行为、零资产程序化渲染、9 个可通关模板**。
- **Aether 的正确定位**：不是"小 Unreal"，而是 **AI Agent 的原生游戏工作台 + 可验证的确定性轻量引擎**（0.0.x 原型）。

---

## 2. Aether 当前能力快照（0.0.1）

| 模块 | 现状 |
|---|---|
| 语言/构建 | Rust 100%（wgpu 0.20 + winit 0.29 + Rhai + serde + image），release 单文件 **6.60 MB** |
| 模拟 | 确定性 60 Hz 固定步长，状态哈希可复算（`replay_verify` / `--determinism`） |
| 行为 | 内置模块为 **Rust 原生实现**（`src/native.rs`，零解释器/零快照）；自定义逻辑走 Rhai 解释器（`ctx.*` API + 全局黑板 + 输入注入） |
| 物理 | 球/盒/AABB 碰撞、恢复系数、库仑摩擦、线性阻尼、动量交换、静态球体碰撞体、接触事件（`hit_speed` 等）、射线检测、半径查询、冲量、爆炸 |
| 渲染 | wgpu 前向管线：2048 阴影、4×MSAA HDR、PBR-lite、程序化天空/星野、动态水面、8 点光、程序化材质图案（砖/木板/网格/地砖/棋盘/条纹）+ 噪声细节、贴图模型、Bloom、ACES、暗角、色散、屏幕闪光、抖动去色带 |
| 特效 | GPU 粒子（发光点/冲击波环）、拖尾、爆发、闪光、火焰余烬、节拍粒子 |
| 资产 | GLB（glTF 2.0 二进制，多材质 + baseColor 贴图 + mipmap）、OBJ + MTL；`inspect-model` / `import-model` / MCP `asset_*` |
| AI 接口 | MCP 25 工具（场景读写/补丁校验、行为写入、资产导入、试玩步进、离屏截帧返回图片、自动通关、确定性自检、性能剖析、规则解释）+ 14 个 CLI 命令 |
| 校验 | 26 条规则码（AE1xx/AE2xx）+ `explain_rule` |
| 模板/样例 | **11 个可运行项目**：Aether Garden（平台收集）、Neon Drift（夜跑）、Ember Vault（俯视地牢）、Model Garden（GLB/OBJ 展示）、Rune Siege（塔防）、Prism Breaker（打砖块）、Sky Flap（横版飞行）、Chain Reaction（物理沙盒）、Hoshino Stage（二次元偶像程序化舞蹈）、Model Showcase（glTF 骨骼动画展厅） |
| 动画与导出 | glTF 骨骼蒙皮 + 剪辑线性播放（Fox Survey/Run/Walk、CesiumMan 行走、DamagedHelmet PBR 展厅）；`aether export` 单文件 **AES-256-GCM 加密 `Game.exe`**（无明文场景/脚本/资产，内存解密） |
| 性能实测 | 自动通关耗时（release，bot）：塔防 3053 tick **15 ms**（Rhai 解释器版 793 ms，**≈53×**）；打砖块 3114 tick **2 ms**（Rhai 136 ms，**≈68×**）；物理沙盒 156 tick <1 ms（Rhai 15 ms）；塔防剖析 0.006 ms/tick ≈ 17.5 万 tick/s；冷启动到 1080p 成图 ~0.8 s |

---

## 3. 主流通用引擎对比

| 维度 | Aether 0.2-preview | Unreal Engine 5 | Unity 6 | Godot 4.x |
|---|---|---|---|---|
| 定位 | AI Agent 原生 / 确定性轻量 | 3A 画质 + 影视 + 蓝图 | 全平台通用 + 生态最大 | 开源全能 + 轻量 |
| 语言 | Rust（原生行为）+ Rhai（自定义脚本） | C++ / 蓝图 / Verse | C# | GDScript / C# / C++ |
| 渲染 | 前向 PBR-lite：阴影/天空/水面/材质图案/粒子/后处理 | Nanite、Lumen GI、光追、虚拟阴影、体积云、Niagara | URP/HDRP/SRP、光追、VFX Graph | Forward+/Mobile/Compatibility，GI 可选 |
| 物理 | 球/盒/AABB 刚体 + 射线 + 爆炸（自研，轻量） | Chaos（刚体/布娃娃/车辆/破碎/流体） | PhysX / Box2D（2D） | Jolt / GodotPhysics（3D），GodotPhysics（2D） |
| 动画 | glTF 骨骼蒙皮 + 剪辑播放（无混合树/morph/IK）；另有程序化部件动画 | 骨骼/蒙太奇/IK/控制绑定 | Mecanim/Animator/Timeline | Skeleton3D/AnimationTree |
| 音频 | 程序化 12+ 音效（winmm 单通道，无 BGM 混音） | 完整（MetaSounds） | 完整（FMOD/Wwise 集成） | 完整（AudioStreamPlayer） |
| UI | 像素字体 HUD（矩形/文字/进度条，无交互控件） | UMG | UGUI/UI Toolkit | Control 节点体系 |
| 编辑器 | 无（CLI + MCP + 窗口试玩） | 全功能 | 全功能 | 全功能 |
| 平台 | Windows 实测（代码跨平台） | 全平台 + 主机 | 全平台 + 主机 | 全平台 + Web |
| 体积/启动 | **6.6 MB / 0.8 s 出图** | 数十 GB / 分钟级 | GB 级 / 十秒级 | ~100 MB / 秒级 |
| 资产生态 | 仅 GLB/OBJ（无商店） | Fab 商店 + Quixel 等 | Asset Store 28 万+ | 官方 Asset Library |
| AI/Agent 适配 | **MCP 24 工具 + 自动试玩 + 截帧验证 + 确定性** | 插件生态，非原生 | MCP/插件生态，非原生 | 少量社区 MCP |
| 许可/价格 | MIT（自有原型） | 免费 + 5% 分成（超阈值）/ 订阅 | 订阅制 | MIT |

**结论**：在"画质/内容规模/平台覆盖/商业发行"上 Aether 与三者差几个数量级；在"体积极小、启动极快、Agent 可直接读写场景并验证结果"上 Aether 是另一个物种。

---

## 4. 其他优秀引擎简评（对 Aether 的参考价值）

| 引擎 | 类型/语言 | 强项 | 对 Aether 的借鉴 |
|---|---|---|---|
| **Bevy** | Rust ECS 引擎 | ECS 架构、插件生态、wgpu 渲染 | ECS 数据布局与调度器；我们的物理/脚本可逐步 ECS 化 |
| **Fyrox** | Rust 引擎 | Rust 里少见的完整编辑器 + 场景/动画/物理 | 编辑器内嵌试玩；场景序列化设计 |
| **O3DE** | Apache-2.0（前 Lumberyard） | 模块化渲染管线、大世界 | 渲染管线抽象与资产管线 |
| **Stride / Flax** | C# 开源引擎 | 轻量编辑器 + C# 热重载 | 热重载脚本体验 |
| **Godot** | MIT 全功能 | 场景树 + 节点 + 信号、GDScript 上手快、导出全平台 | 节点/组件模型、`@export` 式属性、导出模板机制 |
| **GameMaker** | 2D 商业 | 2D 工作流最快、GML | 2D 精灵/瓦片地图工具链 |
| **Construct 3** | 无代码 Web | 事件表式逻辑、浏览器即用 | 事件/条件-动作模型可映射到 AI 生成 |
| **Defold** | Apache-2.0 轻量 | 极小运行时、消息驱动、手游友好 | 消息传递、集合（collection）组织 |
| **Cocos Creator / LayaAir** | 国产 Web/小游戏 | 微信小游戏/小游戏平台生态 | 小游戏导出、包体控制 |
| **PlayCanvas / Babylon.js / Three.js** | Web（JS/TS） | 浏览器即开即玩、分享链路最短 | **Web 导出是 Aether 最重要的下一块拼图** |
| **MonoGame / Raylib / Love2D** | 代码优先极简框架 | API 极简、启动快、学习成本低 | 极简 API 设计与"无编辑器"路线 |
| **Talos Engine** | Rust + wgpu，AI 原生（邀请制） | MCP 144 工具、编辑器 + Activity diff、TS 行为、GI/光追/虚拟几何体、回滚联机、试玩机器人、训练仿真工具链 | 我们的直接对标：工具深度、编辑器、TS 运行时、联机回滚 |
| **TapTap AI Native** | 纯代码驱动、AI 智能体创作 | 面向 AI 操作逻辑的 2D 引擎 + 一键发布 | 面向 Agent 的 API 设计、发布链路 |
| **Rosebud / Ludo 等 AI 生成器** | 提示词生成小游戏 | 零门槛、Web 即玩 | 但不可导出工程/不可深度定制；Aether 走"可导出工程 + 可验证"路线 |

---

## 5. 分维度评分（1–5，主观但基于实测）

| 维度 | Aether | Unreal | Unity | Godot | Bevy | Talos |
|---|---|---|---|---|---|---|
| 轻量/启动速度 | **5** | 1 | 2 | 4 | 4 | 3 |
| AI/Agent 闭环（读写→验证→试玩→截帧） | **5** | 3 | 3 | 2.5 | 2 | **5** |
| 确定性/可复现测试 | **5** | 3 | 3 | 3.5 | 3 | **5** |
| 渲染画质/上限 | 3 | **5** | 4.5 | 3.5 | 3 | 4.5 |
| 物理完备度 | 2.5 | **5** | 4.5 | 4 | 3 | 3.5 |
| 动画 | 3（glTF 蒙皮+剪辑线性播放，无混合树/morph/IK） | **5** | **5** | 4 | 2.5 | 4 |
| 音频 | 2 | **5** | **5** | 4.5 | 2 | 3.5 |
| UI/HUD | 3 | **5** | **5** | 4.5 | 2 | 4 |
| 编辑器 | 1 | **5** | **5** | 4.5 | 1 | 4 |
| 平台覆盖 | 2 | **5** | **5** | 4.5 | 3 | 2.5 |
| 资产生态/社区 | 1 | **5** | **5** | 4 | 3 | 1.5 |
| 原生性能/可扩展 | 4.5 | 5 | 4 | 4 | **5** | 4.5 |
| 上手/学习成本（越高越易） | **4.5** | 1.5 | 3 | 4 | 2.5 | 3 |

---

## 6. 选型指南：什么时候用谁

| 需求 | 推荐 |
|---|---|
| 3A/主机级画质、影视级内容、大团队协作 | Unreal 5 |
| 手游/跨平台商业项目、需要商店资产与成熟招聘市场 | Unity 6 |
| 开源、全功能、中小团队、想要完整编辑器且免费商用 | Godot 4 |
| Rust 技术栈、想参与引擎生态、ECS 爱好者 | Bevy / Fyrox |
| 2D 小游戏/微信小游戏 | Godot / Cocos Creator / GameMaker / Defold |
| 网页直接分享的 3D 展示/小游戏 | PlayCanvas / Babylon.js / Three.js |
| 教学/原型/极简代码 | Raylib / Love2D / MonoGame |
| **AI Agent 自动开发 + 可复现验证 + 超轻分发 + 可读可改的工程文本** | **Aether（初始修改版本；正式版 0.1.0）** |
| 需要邀请制内测、TS 行为、GI/光追、联机回滚与训练仿真工具链 | Talos |

---

## 7. Aether vs Talos：已经做到 / 还差什么

**Aether 已做出差异的点**
- 开源 MIT、6.6 MB 单文件、零依赖、无需邀请码；Talos 闭源邀请制、174 MB 安装包。
- 确定性状态哈希 + `replay_verify` + 自动试玩 + 截帧返回图像，形成"改→验→跑→看→通关"闭环（`mcp_demo.py` 等脚本可复现）。
- Rust 原生内置行为（比脚本解释器快 50–70×）+ 脚本可随时接管自定义逻辑。
- 程序化材质/粒子/物理/二次元角色，零外部资产也能出画面。
- 9 个可通关/可展示模板覆盖 8 种品类与视角。

**Aether 还差 Talos 的地方**
- 工具数量与深度（24 vs 144；缺 UI 树、剖析、回放文件、难度曲线、语义检索）。
- 编辑器与 Activity diff（人类协作体验）。
- TypeScript 行为运行时（AI 最熟的语言）。
- 渲染上限（无 GI/光追/虚拟几何体/体积云）、骨骼动画、音频、UI/HUD、联机回滚。
- 平台（仅 Windows 实测）、社区/文档/测试覆盖。

---

## 8. 其他引擎关键实现 → Aether 的借鉴优先级

| 来源引擎/技术 | 关键实现 | Aether 对应计划 |
|---|---|---|
| Unity | Prefab / 组件式 Inspector / Addressables | 实体模板 + 运行时 `spawn`；资产引用表 |
| Unreal | 蓝图/材质图 → 节点化脚本；GAS；Niagara | 数据驱动行为图、粒子发射器模块化 |
| Godot | 场景树/信号、导出模板、@export | 父子层级（parent）、事件订阅、导出模板 |
| Bevy | ECS、系统调度、插件 | 物理/脚本 ECS 化、按阶段调度 |
| Fyrox / Godot | 内嵌编辑器 + 热重载 | egui 简易 Inspector、文件监听热重载 |
| Rapier / Box2D / PhysX | 迭代求解器、接触流形、CCD | 从冲量法升级到顺序冲量求解器 + 接触持久化 |
| Three.js / PlayCanvas | Web 分发 | wasm32 + WebGPU 单页导出 |
| Talos | MCP 144 工具、回放/剖析、TS 行为 | 工具扩充、回放文件、TS/QuickJS 脚本 |
| Defold / Cocos | 极小运行时 / 小游戏导出 | 更小体积、Web 分享链接 |

---

## 9. 结论与 0.0.x → 0.1.0 门槛

Aether 目前是**独特但尚不完整**的引擎：在"AI 原生闭环 + 确定性 + 轻量"上是第一梯队思路，在"引擎完整性"上仍是早期原型（动画/音频/UI/编辑器/平台/生态均缺）。它不应该去和 Unreal/Unity 比画质与内容规模，而应把"**Agent 能否独立、快速、可验证地做完一个游戏并交付**"做成护城河。

建议 **0.1.0 验收门槛**（达到后再打 0.1.0 tag；✅ 已完成，⬜ 待完成）：
1. 脚本：TypeScript/JS（QuickJS）或 Rust 行为库覆盖全部模板 ⬜；脚本错误行列精确定位 ⬜（内置模块已全部 Rust 原生 ✅）。
2. 交互：HUD/文字 ✅ + 鼠标拾取与交互控件 ⬜（射线已具备）。
3. 内容：骨骼动画 ✅（glTF skins/animations，线性剪辑；混合树/morph/IK ⬜）、音频 ✅ 基础程序化音效（多通道混音/BGM ⬜）、粒子发射器可配置 ⬜。
4. 物理：✅ 球/盒/AABB 冲量法 + 摩擦/弹性/动量/射线/爆炸；⬜ 顺序冲量求解器、胶囊体、触发器、碰撞层/掩码、CCD。
5. 分发：✅ 单文件 AES-256-GCM 加密 `Game.exe`；⬜ `aether export --web` 单页；⬜ Windows 之外至少再一平台验证。
6. 工程化：✅ 热重载、✅ 剖析报告、✅ 加密导出；⬜ 回放文件、截图 diff、CI 覆盖全部模板、编辑器/预览面板。
7. 文档：✅ 中英文 README + 4 篇双语文档；⬜ 指南/示例库扩充；⬜ MCP 工具 ≥ 40（当前 25）。
