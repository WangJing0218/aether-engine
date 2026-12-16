# Aether Engine 优化方向分析（对比 Unreal / Unity / Godot / Talos）

> 写于 2026-12-17，基于 Aether Engine 原型（Rust + wgpu + Rhai，当前 0.2.0-preview：10.97 MB 单文件、10 个模板）的实测体验。语言：**中文** · [English](OPTIMIZATION.en.md)
> 状态标记：✅ 已实现（物理/射线/爆炸、VFX、HUD/文字、程序化音效、热重载、性能剖析、Rust 原生行为、glTF 骨骼动画、防反编译加密导出、中英文文档）；⬜ 仍待实现（TS/JS 脚本、交互 UI/鼠标、Web 导出、顺序冲量求解器/胶囊/触发器、回放与截图 diff、音频多通道、动画混合）。详见英文版逐条标注。

---

## 1. 先看清五个引擎各自强在哪

| 维度 | Unreal 5 | Unity 6 | Godot 4 | Talos（0.8 内测） | Aether 0.1（本原型） |
|---|---|---|---|---|---|
| 定位 | 3A 画质 + 蓝图/影视 | 全平台通用 + 生态 | 开源轻量全平台 | **AI Agent 原生**、Rust、确定性 | **AI 原生 + 极小 + 可验证** |
| 渲染 | Nanite/Lumen/光追/虚拟阴影 | URP/HDRP、SRP | Forward+/Mobile，GI 可选 | wgpu：GI、光追、虚拟几何体、体积云、VFX | wgpu 前向：阴影、PBR-lite、天空、水面、Bloom、ACES（无 GI/光追） |
| 脚本 | C++ / 蓝图 | C# | GDScript / C# | TypeScript behaviours（`ctx`） | Rhai behaviours（`ctx`） |
| 编辑器 | 全功能编辑器 | 全功能编辑器 | 全功能编辑器 | 内置编辑器 + Activity diff | 无（CLI + 窗口试玩 + MCP） |
| AI 接口 | 插件/MCP 生态 | MCP/插件 | 少量社区 MCP | **MCP 144 工具 + 试玩机器人 + 截帧** | **MCP 24 工具 + 试玩机器人 + 截帧 + 模型导入** |
| 资产 | 商店 + 导入管线 | Asset Store + 导入 | 导入管线 | 资产管线 + 编辑器 | GLB/OBJ/MTL + baseColor 贴图（无骨骼/法线/透明） |
| 物理 | Chaos（刚体/布娃娃/车辆） | PhysX | Jolt/GodotPhysics | 自研（含网络回滚） | 球体 vs AABB + 脚本移动 |
| 动画 | 骨骼/蒙太奇/IK | Mecanim | 骨骼/Skeleton3D | 有（animator 组件） | 无骨骼（仅脚本变换） |
| 音频 | 完整 | 完整 | 完整 | 有（audio 模块） | 无 |
| 网络 | 完整 | Netcode/Mirror | 高层多人 | **原生 rollback 网络**（5000 连接实测） | 无 |
| 平台 | 全平台 + 主机 | 全平台 + 主机 | 全平台 + Web | Windows/Linux，Web 预览 | Windows（代码跨平台，仅实测 Windows） |
| 体积/启动 | 数十 GB / 分钟级 | GB / 十秒级 | ~100 MB / 秒级 | 174 MB 安装包 | **6.36 MB / 0.8 s 出 1080p 图** |
| 获取/成本 | 免费+分成/订阅 | 订阅 | MIT | 邀请制，2027 起 $150/人/月 | 自有原型 |

**结论先行**：Aether 不该去追 Unreal/Unity/Godot 的"大而全"（编辑器、3A 渲染、全平台、商店生态——那是十年工程和商业护城河），而应把 **"AI Agent 能否独立、快速、可验证地做完一个品类游戏并交付"** 这条线做到极致，用 Talos 的赛道、但以开源/极轻/可自托管形成差异。

---

## 2. 差距矩阵（按"是否阻碍 AI 独立做完游戏"排序）

| 能力 | 现状 | 对 AI 闭环的影响 | 优先级 |
|---|---|---|---|
| 脚本语言（Rhai） | 能用；但无类型检查、函数不能访问脚本常量、无闭包、表达式/语句嵌套上限易触发、错误信息一般 | **高**：AI 写复杂玩法脚本摩擦大、返工多 | **P0** |
| 物理/射线/触发器 | 球 vs AABB；无射线、无区域触发、无胶囊 | **高**：射击、点击、塔防选格、机关都缺基础原语 | **P0** |
| UI/HUD/鼠标拾取 | 无（塔防只能用"滚到建造位按空格"代替点击） | **高**：没有血条/金币/菜单/文字，游戏不像"成品" | **P0** |
| 骨骼动画 | 无（GLB 动画被忽略） | **高**：AI 建模工具产出的角色几乎都带动作 | **P0** |
| 资产贴图通道 | 仅 baseColor；无透明、法线、ORM；纯 .gltf 不支持 | 中：画面上限与素材兼容性 | P1 |
| 多场景/预制体/父子层级 | 单场景；无 prefab；无 parent | 中：大关卡与复用难 | P1 |
| 热重载/实时编辑 | 改脚本需重开 play | 中：迭代速度（AI 改→看 循环） | P1 |
| 渲染 | 单张 2048 阴影、无 SSAO/AA 抗锯齿（仅 MSAA）、无粒子、无地形 | 中：观感提升空间 | P1 |
| 音频 | 无 | 中：成品感 | P1 |
| 导出平台 | 仅 Windows 可执行 | **高（传播）**：Web 导出=一键分享 | P1 |
| 网络/多人 | 无 | 低（当前阶段） | P2 |
| 编辑器 | 无图形编辑器（可接受，定位不同） | 低（AI 驱动不需要） | P2 |
| MCP 工具广度 | 24 个（Talos 144） | 中：更多验证/剖析/录制工具 | P1 |

---

## 3. 优化方向（按优先级）

### P0-1 脚本升级：Rhai → TypeScript（QuickJS / Boa），或至少把 Rhai 补强
- **为什么**：Talos 选 TS 是对的——模型训练数据里 TS 最多，AI 写得最稳。本次做塔防就踩到 Rhai 三个坑：语句嵌套深度上限（32 层，需要手动放宽到 256）、函数内不能引用顶层常量（路径/坐标表只能每次调用重建）、错误定位弱。
- **怎么做**：
  - A：嵌入 `rquickjs`（QuickJS，编译快、体积 ~1 MB）或 `boa_engine`（纯 Rust），脚本 API 与 `ctx` 保持同名，自动生成 `.d.ts` 给 AI；支持 async/事件回调/模块化。
  - B：保留 Rhai 作轻量模式，同时把 `ctx` API 补上 `on_event` 订阅、类型标注与更好的报错。
- **验收**：塔防 `enemy.rhai`/`tower.rhai` 用 TS 重写，行数更少、AI 一次写对率更高。

### P0-2 物理与查询原语
- 胶囊角色控制器（不用再拿球凑）；盒-盒/凸体碰撞；**射线检测**（`ctx.raycast(origin, dir, maxDist)` 返回实体/点/法线）；触发器区域（`trigger` 组件 + 进入/离开事件）；`ctx.spawn(entityTemplate, pos)` 运行时实例化（塔防不用再预放 30 个对象池实体）。
- 验收：能用射线实现"鼠标点地面选塔位"、用 spawn 动态生成敌人与子弹。

### P0-3 UI / HUD / 文本 / 鼠标
- 2D 屏幕空间层：`ui` 组件（text / image / bar / button），内置字体（位图或 `ab_glyph` 光栅化，已在本地缓存），脚本 `ctx.hud.set_text("gold", ...)`；鼠标拾取（屏幕→射线→实体）。
- MCP 加 `ui.tree` / `ui.click` 让 AI 能验证 UI（Talos 有 `critic.check_ui`）。
- 验收：塔防显示金币/波次/生命/胜负横幅，鼠标点击建造位放塔。

### P0-4 骨骼蒙皮动画
- 解析 glTF `skins` / `animations`（JOINTS_0/WEIGHTS_0、逆绑定矩阵、关键帧插值），GPU 蒙皮（顶点着色器加骨骼矩阵调色板 uniform/storage buffer）；脚本 `ctx.animator.play("Run", {loop:true, blend:0.2})`。
- 验收：导入带 `Idle/Run/Jump` 的 AI 生成 GLB 角色，第三人称跑酷里能切换动画。

### P1-1 Web 导出（WASM/WebGPU）
- wgpu/winit 本身支持 wasm32；工作项：工程文件打包进虚拟文件系统（或 base64 嵌入）、Rhai/TS 在 wasm 可用、`aether export --web` 生成单页静态站（canvas + 资源），一条命令得到可分享链接。
- 这是对 Talos（Web 仅预览）的**超车点**：AI 做完游戏直接发链接。

### P1-2 热重载 + 录制/回放/剖析
- `aether run` 监听 `scenes/`、`behaviours/`、`assets/` 变化：场景/脚本热替换（保留 sim tick 与全局状态）；`--record` 输出输入回放文件；`aether profile` 输出每系统耗时与帧时间线（Talos 有 profiler + replay）。
- MCP 加 `profile.capture`、`replay.save/load`、`screenshot.diff`（改前/改后像素差异）——让 AI 能"看差异"而不只是"看截图"。

### P1-3 渲染与音频补完
- 渲染：CSM 级联阴影、SSAO、TAA/FXAA、粒子系统（billboard + 曲线）、拖尾、地形高度图/草地实例、天空盒/HDRI、体积雾；`aether shot --gif/--mp4` 序列帧录制。
- 音频：`ctx.audio.play("sfx", {pos, volume})`、2D/3D 声源、BGM 循环、简单混音总线；`aether run` 用 rodio/cpal 输出。

### P1-4 场景工程化
- 多场景 + 切换（`ctx.load_scene("level2")`）、prefab（实体模板 + 实例化）、父子层级（transform 继承）、存档（`ctx.save`/`ctx.load` 序列化 globals）、相机切换。
- 资产：法线/ORM/透明贴图；OBJ/GLB 导出（把程序化场景导出成 GLB 供外部编辑）；模型碰撞体自动凸包/简化。

### P2 差异化与生态
- **AI 原生工具深化**（Talos 护城河所在）：把 MCP 从 24 扩到 60+：`critic.difficulty`（难度曲线/波次平衡报告）、`play.coverage`（哪些实体/脚本分支从未执行）、`explain.rule` 已具备、`asset.generate` 占位对接外部 3D 生成 API、`scene.search` 语义检索。
- 平台：Linux/macOS 构建验证（wgpu/winit 已跨平台）、Android/Termux 或移动端远期。
- 多人：基于确定性模拟 + 输入广播的 lockstep/rollback（Talos 的强项，Aether 的确定性哈希已经打好地基）。
- 渲染进阶（选择性）：延迟管线/SSR、软阴影、体积云——不追光追，保持轻量。

---

## 4. 建议的三个里程碑

| 里程碑 | 内容 | 可验收标准 |
|---|---|---|
| **M1「AI 能独立做完整小游戏」**（1–2 周量级） | P0-2 物理/射线/spawn + P0-3 UI/HUD/鼠标 + 脚本错误增强 | 塔防升级为鼠标点击放塔 + 金币/波次/血量 HUD；`aether bot` 与 MCP `critic_play` 仍通过 |
| **M2「角色与传播」** | P0-4 骨骼动画 + P1-1 Web 导出 | 导入带动作 GLB 角色做第三人称跑酷；`aether export --web` 一条命令发链接 |
| **M3「AI 原生超越点」** | P0-1 TS 脚本 + P1-2 热重载/回放/剖析/截图 diff + 音频粒子 | AI 改脚本→窗口即时刷新；MCP 可给出难度与帧耗时报告；TS 模板游戏跑通 |

---

## 5. 一句话总结

对 Unreal/Unity/Godot：**不追大而全，学它们的"成品感"要素（UI、动画、音频、粒子）并做成 AI 可直接调用的原语**。
对 Talos：**在它最核心的"Agent 闭环 + 确定性 + 截帧验证"上继续加厚（回放、剖析、截图 diff、难度报告），用开源、6 MB、零依赖、Web 一键导出打出差异**。
最优先的三件事：**① 脚本换成/兼容 TypeScript ② 射线+触发器+运行时 spawn ③ UI/HUD/文本**——这三项直接决定 AI 能不能独立把"塔防"这类游戏做到可交付的完成度。
