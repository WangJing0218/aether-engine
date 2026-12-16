# AI 全流程开发游戏：Aether 适配性评测（pre-1.0 阶段）

> 评测时间：2026-12-17 · 引擎版本：0.2.0-preview · 方法：用 10 个真实模板（平台/跑酷/地牢/模型展示/塔防/打砖块/横版飞行/物理沙盒/二次元舞蹈/骨骼动画展厅）的实际构建、MCP 端到端脚本、自动通关、截帧与性能剖析作为证据，逐阶段打分（1–5）。
> 语言：**中文** · [English](AI_PIPELINE_EVAL.en.md)

---

## 1. 结论先行

| 引擎 | 全流程 AI 适配总分（10 分制） | 一句话 |
|---|---|---|
| **Aether 0.2-preview** | **8.0** | 闭环最顺（MCP→校验→试玩→截帧→通关→剖析），新增骨骼动画与加密单文件导出；交互 UI / Web 导出 / 物理求解器深度仍在补 |
| Talos（0.8 内测） | 8.0 | 工具与编辑器最完整、TS 行为 + GI/光追 + 联机，但闭源邀请制、174 MB、不可自托管 |
| Godot 4 | 5.5 | 开源全能、场景树文本化对 AI 友好，但无原生 MCP/自动试玩闭环，需 AI 自己点编辑器或写工具 |
| Unity 6 | 5.0 | 生态最大、C# 稳，但场景/预制体是二进制/复杂 YAML，AI 难直接改；验证靠人看编辑器 |
| Unreal 5 | 4.5 | 画质天花板，但蓝图/材质图/大工程对 AI 极不友好，迭代慢、体积大 |

**Aether 的核心适配性来自"可读文本工程 + 校验先于写入 + 确定性模拟 + 离屏截帧 + 自动通关 + 性能剖析"六件套**，而不是画质或功能数量。

---

## 2. 全流程逐阶段评测

| 阶段 | AI 在 Aether 里怎么做（工具） | 实测证据 | 评分 | Unity / Unreal / Godot / Talos 对比 | 短板 → 本次补强 |
|---|---|---|---|---|---|
| ① 需求 → 脚手架 | `aether new <dir> --template <10 选 1>` / MCP `project_create` | 10 个模板均 1 条命令生成并通过 `validate` | **5** | Talos 5 / Godot 4 / Unity 3 / Unreal 2 | 模板已覆盖 9 类玩法 + 二次元展示 + 骨骼动画展厅 |
| ② 场景搭建 | `scene_read` / `scene_patch`（`@id` 寻址，先校验再落盘）/ `entity_add/remove` | 非法补丁（未知形状）被 AE102 拒绝且文件不变；AI 加蓝球→校验→通关 306 tick | **5** | Talos 5 / Godot 3.5（tscn 文本）/ Unity 2 / Unreal 1.5 | 缺父子层级/prefab（P1 待补） |
| ③ 行为逻辑 | `behaviour_write`（先编译）→ 内置模块 **Rust 原生**执行，自定义走 Rhai；全局黑板/输入注入/接触事件/射线/爆炸 | 塔防 5 波 30 敌；物理沙盒冲击波；AI 写错脚本被编译错误拒绝 | **4.5** | Talos 5（TS）/ Unity 4（C#）/ Godot 4（GDScript）/ Unreal 3（蓝图对 AI 不友好） | 脚本语言仍是 Rhai 而非 TS（P0 待补）；Rhai 已放宽嵌套限制并给出精确报错 |
| ④ 资产 / AI 建模 | `asset_list/inspect/import`、`inspect-model/import-model`；GLB/OBJ+MTL+baseColor 贴图；自动包围盒与碰撞体 | `mcp_model_demo.py`：导入 tree.obj → 生成实体 → 机器人 314 tick 通关 → 截帧材质正确 | **4** | Unity 5（商店）/ Unreal 5（Fab）/ Godot 4 / Talos 4.5 | 无骨骼动画/法线贴图/纯 gltf（P0 待补）；已覆盖 AI 建模最常用的 GLB/OBJ |
| ⑤ 画面与特效 | 程序化天空/水/材质图案/噪声、粒子/冲击波/拖尾/闪光/色散、HUD 像素字体、**glTF 骨骼蒙皮模型**；`play_capture` 直接返回图片给 AI 看 | 10 个游戏 1080p 截图；展厅里狐狸/人物随剪辑变换姿态；AI 加球后截帧确认；HUD 文字可读 | **4** | Unreal 5 / Unity 4.5 / Godot 4 / Talos 4.5 | 无 GI/光追（不追）；HUD/文字、骨骼动画、冲击波特效均已补齐 |
| ⑥ 试玩验证 | `play_start/step/input/query`、`critic_play`/`aether bot`（项目自带 `*autoplay` 行为驱动）、`replay_verify` | 10 个模板校验+自动通关/确定性哈希一致；塔防 3053 tick、打砖块 3114 tick 全自动 | **5** | Talos 5 / Unity 3 / Unreal 2.5 / Godot 2.5 | 仅 orb/goal 类目标与 autoplay 两种模式（可扩展） |
| ⑦ 调优与回归 | `validate`（26 规则码）、`critic_check`、`explain_rule`、`play_profile`/`aether profile`、`--determinism` | 塔防 3000 tick 剖析：0.042 ms/tick（debug）≈ 2.4 万 tick/s；原生行为比 Rhai 快 53–68× | **4.5** | Talos 5（剖析/回放/难度报告）/ Godot 3 / Unity 3 / Unreal 3 | 缺回放文件与难度曲线报告（P1 待补）；**性能剖析本次已补**（CLI + MCP） |
| ⑧ 交付发布 | `aether shot`（PNG/序列帧）、`aether run`（热重载 + 程序化音效）、`aether export`（**单文件 AES-256-GCM 加密 `Game.exe`**） | release 10.97 MB 单文件；导出目录仅 `Game.exe`，内存解密渲染哈希与源码一致；标记明文 0 处；热重载改文件自动重建模拟 | **4** | Unity 5 / Unreal 5 / Godot 5 / Talos 4（Web 预览） | **无 Web 导出**（P1 最高优先）；音频、热重载、**防反编译单文件导出**已补 |

---

## 3. 综合维度对比（AI 适配视角）

| 维度 | Aether | Talos | Godot | Unity | Unreal |
|---|---|---|---|---|---|
| 工程可读/可直接被 AI 改 | **5**（纯 JSON + 文本脚本） | 5 | 3.5（tscn） | 2（场景 YAML/二进制） | 1.5 |
| 原生 Agent 接口（MCP） | **5**（25 工具） | **5**（144） | 2 | 2.5 | 2.5 |
| 写入前校验/拒绝非法修改 | **5**（26 规则码） | **5** | 2 | 2 | 2 |
| 确定性复现/回归测试 | **5**（状态哈希） | **5** | 3.5 | 3 | 3 |
| 视觉自检（截帧给 AI 看） | **5** | **5** | 2.5 | 2.5 | 2.5 |
| 自动试玩/通关证明 | **5** | **5** | 2 | 2.5 | 2.5 |
| 性能剖析 | 4.5（ms/tick、余量） | **5**（完整 profiler） | 3 | 3.5 | 4.5 |
| 内容上限（动画/音频/UI/画质） | 3 | 4.5 | 4 | 5 | 5 |
| 分发（Web/全平台/商店） | 2.5（Windows 单文件加密 exe） | 3 | 4.5 | 5 | 5 |
| 防反编译导出 | **4.5**（AES-256-GCM 内嵌 exe） | 3.5 | 2（`.pck` 可还原） | 2.5 | 3 |
| 上手与体量 | **5**（10.97 MB / 0.8 s） | 3 | 4 | 2.5 | 1.5 |

---

## 4. 本次补齐的短板 / 增强的长板

**本次补齐（已提交、可复现）**
1. **HUD/文字系统**：内置 5×7 像素字体图集（`src/font.rs`）+ 屏幕空间 HUD 管线（`hud.wgsl`，虚拟 720p 画布自适应缩放）；API `hud_rect / hud_text / hud_text_c / hud_bar`（Rhai 与原生行为都可用）。塔防（金币/波次/生命/击杀 + 波次横幅 + VICTORY/DEFEAT）、打砖块（分数/生命/剩余砖块 + CLEARED!/GAME OVER）、Flappy（SCORE x/10 + CRASHED/YOU MADE IT!）、光球类（ORBS LEFT / GATE OPEN）、物理沙盒提示、二次元舞台（HOSHINO STAGE + 当前动作名）全部接入。
2. **程序化音效**（`src/audio.rs`）：Rust 内存合成 16-bit WAV（正弦/方波/三角/噪声 + 包络），`PlaySoundW` 播放，按名称限频；12 种音效（jump/coin/blip/brick/flap/shoot/hit/thud/build/gate/explode/whoosh/win/lose/wave）；脚本 `ctx.sfx(name)` + 原生行为自动触发；`aether run` 实时播放；`AETHER_MUTE=1` 静音。
3. **热重载**：`aether run` 每 0.6 s 轮询 `scenes/ behaviours/ assets/` 签名，变化即重建模拟并刷新场景（窗口标题显示 RELOADED）。
4. **性能剖析**：`aether profile [dir] --ticks N` 与 MCP `play_profile` 输出 ms/tick、ticks/s、实时余量倍数、实体/脚本/原生脚本/粒子/接触数量。
5. **骨骼蒙皮动画**：glTF skins + 剪辑（T/R/S 线性）、64 骨骼 GPU 调色板、蒙皮阴影、确定性剪辑时钟、`ctx.play_anim / anim_speed`；新模板 `showcase`（Fox Survey/Run/Walk、CesiumMan 行走、DamagedHelmet PBR）。
6. **防反编译单文件导出**：`aether export` 默认 AES-256-GCM 加密包追加进 `Game.exe`（per-build salt + per-file nonce），内存 VFS 解密，支持 `--shot/--info/--validate`；标记明文 0 处、打包渲染哈希与源码一致；`--plain` 保留旧明文导出。
7. 更早轮次：物理引擎（摩擦/弹性/动量/接触事件/射线/爆炸）、VFX（冲击波环/拖尾/闪光/色散）、材质细节（bricks/planks/grid/tiles + 噪声）、Rust 原生行为（53–68× 加速）、4 个新模板（打砖块/Flappy/物理沙盒/二次元角色）。

**仍缺（按优先级）**
- P0：TypeScript/JS 脚本运行时（QuickJS）或把更多行为做成 Rust 内置；UI 交互（按钮/鼠标拾取，射线已有）；物理求解器升级（顺序冲量、胶囊、触发器、CCD）。
- P1：Web 导出（wasm32 单页）；回放文件与截图 diff；难度曲线报告；音频多通道混音；动画混合（cross-fade/blend tree）；法线/ORM/自发光贴图。
- P2：编辑器/预览面板、多场景流转、Linux/macOS 验证、联机回滚。

---

## 5. 增强长板的下一步（AI 原生差异化）

1. **更深的"看得见"验证**：`screenshot.diff`（改前/改后像素差异 + 区域高亮）、`hud.read`（把当前 HUD 文本以结构化 JSON 返回，AI 可断言 UI 文案/数值）、录制 GIF/MP4。
2. **更强的自动试玩**：多策略 bot（躲避/建造/竞速/对话选择）、难度曲线报告（每波剩余生命/击杀时间）、随机种子扫测（100 局胜率）。
3. **更强的性能闭环**：`play_profile` 接入回归基线（改后 ms/tick 退化 >20% 报警）；热重载 + MCP `play_capture` 联动实现"改→看"秒级循环。
4. **模板即数据集**：10 个模板作为 few-shot 示例库，MCP `project_create` 支持 `--from <template> --variant`，让 AI 从"改模板"起步而不是从零写。

---

## 6. v1.0 门槛（更新）

达到以下全部条目后再打 v1.0（当前 0.2.0-preview，初版 `f992eea` 不算 v1.0）：
1. TS/JS 脚本运行时（或等价 Rust 行为库覆盖所有模板）⬜ 2. 骨骼动画 ✅（混合树 ⬜）3. 音频多通道 ⬜（基础音效 ✅）4. 顺序冲量物理 + 胶囊 + 触发器 ⬜ 5. Web 导出 ⬜ + 双平台验证 ⬜（Windows 加密单文件导出 ✅）6. 热重载 ✅ / 回放文件 ⬜ / 剖析 ✅ / 截图 diff ⬜ 7. CI 全模板回归 ⬜ 8. 中英文文档 ✅
