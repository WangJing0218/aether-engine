# 高质量资产（会动的演示）与防反编译导出

> 对应两个诉求：① 资产不满意 → 做到 Unity/Godot 演示级的"素材 + 动起来"；② Godot 编译产物易被反编译 → Aether 的游戏导出必须防拆包、防读脚本、防改资源。
> 版本：0.0.1（初始修改版本；正式版 0.1.0）。语言：**中文** · [English](ASSETS_AND_PROTECTION.en.md)

---

## 一、资产：从"纯色图元"到"带骨骼动画的真实模型"

### 1. 引擎新增能力：glTF 骨骼蒙皮 + 关键帧动画播放器

| 能力 | 实现 |
|---|---|
| glTF 节点层级 | 解析 `nodes`（TRS 或 matrix 分解）、父子关系、拓扑求值顺序（`assets.rs`：`NodeDef` / `eval_order`） |
| 蒙皮 | `skins`（joints、inverseBindMatrices）、顶点 `JOINTS_0 / WEIGHTS_0`（u8/u16/f32，自动归一化）；按 glTF 规范用 `worldJoint × IBM`（忽略蒙皮网格节点自身变换） |
| 动画剪辑 | `animations` → `Clip`：通道 translation / rotation(quat nlerp) / scale，线性插值；二进制查找关键帧；默认取第 1 个剪辑，按名字切换 |
| 确定性时钟 | 剪辑时间存在模拟状态里（`sim.anim_time / anim_name / anim_speed`），随固定 60 Hz 步进，回放/哈希完全可复现 |
| 脚本 API | `ctx.play_anim("Run")`、`ctx.anim_speed(1.15)`；场景里也可写 `"animation": "Walk", "animSpeed": 1.0` |
| GPU 蒙皮 | 独立蒙皮管线（`vs_skinned`）：每实例 64 骨骼调色板（uniform 4 KB），顶点着色器加权混合 4 骨骼；阴影通道同样蒙皮 |
| 兼容性 | 无 NORMAL 的模型自动计算面积加权法线；`metallicRoughnessTexture` / `emissiveTexture` 缺失时的合理回退；>64 骨骼明确报错 |

### 2. 资产来源：CC0 官方示例 + 自生成

| 文件 | 来源 / 许可 | 内容 | 是否动 |
|---|---|---|---|
| `samples/Fox.glb`（163 KB） | Khronos glTF-Sample-Models（CC0） | 24 骨骼、3 个剪辑：Survey 3.4s / Walk 0.7s / Run 1.2s、PNG 贴图 | ✅ 蒙皮动画 |
| `samples/CesiumMan.glb`（491 KB） | Khronos（CC-BY 4.0，Cesium） | 19 骨骼、2.0s 行走循环、JPEG 贴图 | ✅ 蒙皮动画 |
| `samples/BrainStem.glb`（3.2 MB） | Khronos（CC-BY 4.0，Smithsonian） | 18 骨骼、34.9s 机器人动画、59 材质 | ✅（示例库，未内嵌模板） |
| `samples/DamagedHelmet.glb`（3.8 MB） | Khronos（CC-BY 4.0，theblueturtle_） | 15 452 面 PBR 头盔（baseColor 贴图） | 转台旋转 |
| `samples/robot.glb`、`tree.obj/.mtl` | 本项目 `tools/make_models.py` 生成（MIT） | 多材质机器人 / 2 材质松树 | — |
| `samples/Duck.glb`、`BoxTextured.glb` | Khronos（CC0/CC-BY） | 贴图样本 | — |

### 3. 演示：模板 `showcase`（`games/showcase`，`aether new x --template showcase`）

"Model Showcase" 动画展厅（11 个模板中的第 10 个）：

- **Fox**：沿半径 3.9 m 的圆形路线绕场，14 秒循环切换剪辑 **Survey（原地嗅探）→ Run（奔跑，带火花拖尾）→ Walk（慢走）**，朝向随切线变化；HUD 实时显示 `FOX CLIP: SURVEY/RUN/WALK`。
- **CesiumMan**：在舞台前左右往返行走（`walker.rhai`），身体随行走循环摆动。
- **DamagedHelmet**：PBR 贴图头盔在基座转台上缓慢旋转 + 浮动。
- **robot.glb / duck.glb / tree.obj**：自有模型与贴图、MTL 材质。
- 场景：暗色瓷砖广场 + 发光边缘环 + 3 盏舞台灯（暖主光/粉补光/蓝轮廓光）+ 黄昏紫粉天空；HUD 面板。
- 截图：`shots/showcase_000.png`（tick 150，SURVEY）、`showcase_001.png`（tick 300，RUN）、`showcase_002.png`（tick 400，RUN 另一位置）；同一场景不同 tick 姿态不同 = 动画确实在播放。

### 4. 怎么继续换更好的素材

1. 任意来源的 `.glb`（Blender 导出、Tripo/Meshy/Hyper3D 生成带骨骼角色、Sketchfab CC0）放进项目：
   `aether inspect-model x.glb`（看 clips / joints / 包围盒）→ `aether import-model . x.glb --name hero --id hero --scale 1.0`。
2. 在场景里给该实体 mesh 组件加 `"animation": "ClipName"`，或在自定义 Rhai 里 `ctx.play_anim("ClipName")`。
3. 当前限制：无动画混合树/过渡（`play_anim` 立即切换）、无 morph target/表情、无 IK；材质只用 baseColor 贴图 + 因子（法线/ORM/自发光贴图未采样）。

---

## 二、防反编译：加密单文件导出（`aether export`）

### 1. 现状问题

| 引擎 | 导出形态 | 被反编译/拆包难度 |
|---|---|---|
| Godot | `.pck` 包（场景/脚本/资源明文或可被 gdsdecomp 等工具一键还原） | **低**：开源工具可还原场景树、GDScript、贴图 |
| Unity | 资源包（AssetStudio/il2cpp dump 生态成熟） | 低–中：需第三方工具但工具很多 |
| Unreal | `.pak`（AES 可选，密钥常随包分发）+ 蓝图字节码 | 中：需逆向，但社区工具多 |
| **Aether（本次）** | **单文件 `Game.exe`：引擎 + 加密包一体** | **中高**：无明文场景/脚本/资产，无独立包可拆 |

### 2. 实现（`src/pack.rs` + VFS）

- **导出**：`aether export <project> --out dist`（默认受保护；`--plain` 保留旧的明文目录导出仅用于调试）。
  - 收集 `aether.project.json`、`scenes/**`、`behaviours/**`、`assets/**`；
  - 密钥：`SHA-256("aether-pack-v1" ‖ 混淆种子 ‖ per-build salt)`，salt 由项目内容哈希派生（每次改动/每次构建密钥都不同）；
  - 每个文件独立 nonce（`SHA-256("aether-nonce" ‖ salt ‖ 文件名)` 前 12 字节）+ **AES-256-GCM** 认证加密（篡改任一字节解密即失败）；
  - 打包体 `AEPK1` 追加到当前 `aether.exe` 末尾，再写 20 字节定位尾（长度 + `AEPKEND1` + 偏移）→ 输出目录里**只有 `Game.exe` 一个文件**。
- **运行**：`Game.exe` 启动时读自身尾部 → 校验魔数 → 在内存中解密全部条目 → 构造 `Project { pack: Some(...) }`：
  - 场景 JSON、Rhai 脚本、GLB/OBJ/MTL 贴图全部从内存 `Pack` 读取（`Project::read_bytes / read_text / list_dir_files`，磁盘/内存统一 VFS）；
  - 支持 `Game.exe --shot out.png --ticks N`、`--info`、`--validate`（便于 CI/无头验证），无参数则直接开窗游玩；
  - 热重载仅在源码目录模式启用（加密包不可热改）。
- **实测（`tools/test_pack.py`）**：
  - 导出塔防（带唯一标记 `secret-marker-xyz` / `SECRET_RHAI_MARKER_123` / `SECRET_PROP_789`）：输出目录仅 `Game.exe`；**三个标记在 exe 中出现次数均为 0**；
  - 打包 exe 独立运行：`--info` 列出 11 个条目、`--validate ok=true`、`--shot` 渲染成功且状态哈希 `a29129c1de47ad99` 与源码渲染**完全一致**；
  - 导出 showcase（含 3 个 GLB + OBJ/MTL + 贴图，12 个文件、4.6 MB 资产）：单文件 `Game.exe` 15.37 MB，渲染出的展厅画面与源码版哈希一致（蒙皮/贴图/MTL 全部从加密包内存加载）；
  - 塔防单文件 `Game.exe` 11.06 MB（release 引擎 10.97 MB + 加密包 0.1 MB）。

### 3. 与 Godot 的直观对比

| 项目 | Godot 4 导出 | Aether 0.2 导出 |
|---|---|---|
| 输出 | `.exe` + `.pck`（或内嵌 pck） | 单个 `Game.exe`（引擎+加密包） |
| 场景/节点数据 | 明文二进制，社区工具可还原 | AES-256-GCM 密文，不可读 |
| 脚本 | GDScript 可被反编译还原（C# 可被 ILSpy） | Rhai 源码加密；内置行为为 Rust 原生机器码（无脚本可还原） |
| 资产 | 贴图/模型可被提取 | GLB/OBJ/PNG/JPEG 均为密文 |
| 改包/作弊 | 改 pck 或内存即可 | 改包导致 GCM 校验失败；内存修改仍需逆向 |

### 4. 诚实的安全边界与后续加强

- 客户端保护**不可能绝对**：密钥必须存在于二进制中，有能力的逆向者可以定位密钥并解密。本方案的目标是**把成本从"下载现成工具点一下"提高到"专业逆向 + 逐个版本对抗"**，并让资源窃取/脚本篡改/直接改存档式作弊不再可行。
- 后续可选加强（按投入排序）：
  1. **完整性自检**：启动时对 exe 代码段做哈希，被 patch（如跳过校验/改逻辑）则拒绝运行；
  2. **按需分块解密**：资产不一次性全解密，按场景/关卡惰性解密并在使用后清零内存；
  3. **反调试/反 dump**：检测常见调试器与内存 dump 工具（只提高门槛）；
  4. **关键逻辑服务端化**：竞技/内购类游戏把数值与判定放服务端（最根本的防作弊）；
  5. **代码虚拟化/控制流平坦化**（可选编译特性）：对校验与关键函数做混淆；
  6. 发布构建去掉符号与路径信息（已 `strip` + `panic=abort` + LTO）。
- 明确声明：以上为原型级保护，**不承诺对抗国家级/专业破解团队**；正式商业发行前建议做第三方安全审计。

---

## 三、本次相关代码位置

- `src/assets.rs`：glTF 节点/蒙皮/动画解析、法线补算、缓存
- `src/render.rs`：`pose_worlds` / `sample_channel` 关键帧求值、蒙皮管线与骨骼调色板、阴影蒙皮
- `src/shaders/mesh.wgsl`、`shadow.wgsl`：`vs_skinned`
- `src/pack.rs`：AES-256-GCM 打包/解密/定位尾
- `src/project.rs`：`Project` 的 pack/磁盘双 VFS
- `src/main.rs`：`run_packed` 播放器入口、`export`（默认加密 / `--plain`）
- `src/templates_more.rs`：`showcase` 模板（展厅场景 + `showcase.rhai` / `walker.rhai`）
- `tools/test_pack.py`：防泄漏 + 打包 exe 独立运行测试
