# 游戏类别全景清单（60 类）与 Aether 覆盖表

> 版本 0.0.1（初始修改版本；正式版 0.1.0）。语言：**中文** · [English](GAME_GENRES.en.md)
> 你说得对——游戏类别远不止 8 个。下面按 **11 大族 × 60 个细分类别** 列出全部常见游戏类型，并标注 Aether 当前 Demo 的覆盖情况：
> ✅ 已有可玩/可看的 Demo 模板 ｜ ◐ 可用现有模板/小改动覆盖 ｜ ⬜ 尚未做 Demo（列入路线图）
> 当前 **11 个 Demo 模板**（`games/`）：Aether Garden、Neon Drift、Ember Vault、Model Garden、Rune Siege、Prism Breaker、Sky Flap、Chain Reaction、Hoshino Stage、Model Showcase、Iron Arena。
> 全部 Demo 的 GIF + 截图总览：`demo/index.html`。

---

## 1. 动作类 Action（10）

| 类别 | 核心机制 / 视角 | 覆盖 | 对应 Demo / 说明 |
|---|---|---|---|
| 平台跳跃 Platformer | 跳跃、重力、收集/到达终点；横版或 3D 追尾 | ✅ | **Aether Garden**（3D 平台收集） |
| 无尽跑酷 Endless Runner | 自动前进、左右变道、障碍；背后镜头 | ✅ | **Neon Drift**（夜跑 + 变道 + 能量球） |
| 横版过关 / 动作平台 | 跳跃 + 战斗组合 | ◐ | Garden 换敌人脚本即可 |
| 清版动作 / 近战格斗 Beat'em up | 近身攻击、连击、击退、受击 | ✅ | **Iron Arena**（持剑英雄挥砍 + 击退 + 镜头震动） |
| 砍杀 / 无双 Hack & Slash | 大量敌人围攻、范围攻击 | ◐ | Arena 加多波次即可 |
| 射击 FPS / TPS | 准星、射线命中、靶场/关卡 | ⬜ | 规划 `shooter`（射线 + 十字准星 HUD + 靶子模型） |
| 弹幕 / 躲避 Bullet Hell | 大量弹幕、擦弹、生存 | ⬜ | 规划（粒子系统 + 圆形碰撞已具备） |
| 潜行 Stealth | 视野锥、警戒、背刺 | ⬜ | 需视锥/巡逻 AI |
| 节奏动作 Rhythm-Action | 节拍判定、连击 | ⬜ | 规划 `rhythm`（下落音符 + 判定窗口） |
| 物理动作 / 沙盒动作 | 物理驱动、冲击波、破坏 | ✅ | **Chain Reaction**（重球冲击波炸木箱） |

## 2. 冒险类 Adventure（5）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 动作冒险 Action-Adventure | ◐ | Arena + 探索关卡 |
| 点击解谜 Point & Click | ⬜ | 需鼠标拾取（射线已具备，UI 交互待补） |
| 视觉小说 / 文字冒险 Visual Novel | ⬜ | 规划 `vn`（对话框 HUD + 分支选项，HUD 文字已具备） |
| 互动叙事 / 分支剧情 | ⬜ | 同上（全局黑板可存分支标记） |
| 密室逃脱 / 寻物 Hidden Object | ⬜ | 规划（射线拾取 + 物品池） |

## 3. 角色扮演 RPG（6）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 动作 RPG ARPG | ◐ | Arena（技能/装备扩展） |
| 回合制 RPG JRPG/CRPG | ⬜ | 规划 `cards` 同框架可扩展 |
| 战棋 / 策略 RPG SRPG | ◐ | Tower Defense 的网格 + 回合化 |
| 肉鸽 / Roguelite | ⬜ | 规划 `survivor`（波次 + 随机升级） |
| 地牢爬行 Dungeon Crawler | ◐ | **Ember Vault**（俯视地牢探索） |
| 放置 RPG Idle RPG | ⬜ | 规划 `idle`（自动收益 + 升级） |

## 4. 策略类 Strategy（7）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 塔防 Tower Defense | ✅ | **Rune Siege**（3/4 俯视，5 波 30 敌，自动通关） |
| 即时战略 RTS | ⬜ | 需单位框选/编队（远期） |
| 回合策略 4X | ⬜ | 远期 |
| 回合战术 TBT | ◐ | Tower Defense / 卡牌框架 |
| 自走棋 Auto Battler | ⬜ | 卡牌 + 自动战斗结合 |
| MOBA | ⬜ | 需联机/寻路（远期） |
| 卡牌对战 Card Battle | ⬜ | 规划 `cards`（HUD 卡牌 UI + 回合制敌人 AI） |

## 5. 模拟类 Simulation（7）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 竞速 Racing | ⬜ | 规划 `racer`（赛道滚动 + 转向 + 计时） |
| 飞行 / 滑翔 Flight | ◐ | **Sky Flap** 变体 |
| 农场 / 生活模拟 | ⬜ | 规划（放置 + 经济） |
| 城市建造 City Builder | ⬜ | 远期 |
| 经营 / 管理 Tycoon | ⬜ | 规划 `idle` 同框架 |
| 物理模拟沙盒 | ✅ | **Chain Reaction**（刚体碰撞/摩擦/弹性/爆炸） |
| 创造沙盒 Sandbox | ◐ | Gallery + Physics 组合 |

## 6. 益智类 Puzzle（7）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 打砖块 Breakout | ✅ | **Prism Breaker**（24 贴图箱砖块） |
| 推箱子 / 滑块 Sokoban | ⬜ | 规划 `sokoban`（网格移动 + 推动判定） |
| 三消 / 消除 Match-3 | ⬜ | 规划（网格交换 + 连锁消除） |
| 迷宫 Maze | ⬜ | 规划（网格 + 寻路） |
| 解谜平台 Puzzle Platformer | ◐ | Garden + 机关脚本 |
| 数独 / 逻辑 Logic | ⬜ | HUD 数字网格可做 |
| 音乐节奏 Rhythm | ⬜ | 规划 `rhythm` |

## 7. 休闲 / 街机 Arcade & Casual（6）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| Flappy 类一键操作 | ✅ | **Sky Flap**（小黄鸭过 10 管） |
| 街机合集 / 小游戏 | ◐ | 现有模板即合集 |
| 打地鼠 / 反应力 | ◐ | 靶场 `shooter` 同框架 |
| 放置 / 点击 Idle & Clicker | ⬜ | 规划 `idle` |
| 虚拟宠物 Tamagotchi | ⬜ | 规划（状态数值 + 喂养） |
| 聚会 / 派对 Minigames | ◐ | 多模板轮换 |

## 8. 体育 / 竞技 Sports（4）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 球类 Ball Sports | ⬜ | 规划 `hoop`（抛物线投篮 + 物理） |
| 赛车竞速 | ⬜ | 同 `racer` |
| 极限运动 | ◐ | Runner 变体 |
| 电子竞技 / 对战 | ◐ | Arena 对战框架 |

## 9. 卡牌 / 桌面 Board & Card（4）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 卡牌对战 TCG | ⬜ | 规划 `cards` |
| 卡组构筑 Deck-builder | ⬜ | 同框架 |
| 棋类 / 棋盘 | ⬜ | 网格 + 回合制 |
| 麻将 / 纸牌 | ⬜ | 远期 |

## 10. 展示 / 实验 Showcase（2）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 模型 / 骨骼动画展厅 | ✅ | **Model Showcase**（狐狸剪辑切换 + CesiumMan + PBR 头盔） |
| 二次元角色 / 虚拟偶像舞蹈 | ✅ | **Hoshino Stage**（45 部件 Q 版角色 + 原生舞蹈控制器） |
| AI 建模资产展示 | ✅ | **Model Garden**（GLB/OBJ 导入 + MCP 闭环） |

## 11. 教育 / 其它（2）

| 类别 | 覆盖 | 说明 |
|---|---|---|
| 教育 / 问答 Trivia | ⬜ | HUD 文字 + 选项即可 |
| 多人联机类（合作/对战） | ⬜ | 远期（确定性模拟 + 回滚是基础） |

---

## 覆盖统计（60 类）

| 状态 | 数量 | 说明 |
|---|---|---|
| ✅ 已有 Demo | **10 类** | 平台跳跃、无尽跑酷、清版/近战、物理沙盒动作、塔防、打砖块、Flappy、骨骼动画展厅、二次元舞蹈、AI 建模展示 |
| ◐ 可用现有模板/小改覆盖 | **12 类** | 动作冒险、ARPG、战棋、地牢爬行、回合战术、飞行、创造沙盒、解谜平台、街机合集、打地鼠、极限运动、竞技对战 |
| ⬜ 待做 Demo | **38 类** | 优先补：**FPS 射击场、节奏、推箱子、卡牌对战、竞速、肉鸽生存、放置点击、视觉小说、迷宫、投篮**（10 个新模板即可把 ✅ 提到约 20 类） |

## 关于"实物建模"的覆盖情况

各模板现在都尽量用了最好看的真实模型资产（`samples/`）：

| 游戏 | 实物模型 |
|---|---|
| Aether Garden | 玩家 = 小黄鸭 `duck.glb`（Khronos 贴图样本） |
| Neon Drift | 玩家 = 机器人 `robot.glb`（自建多材质 GLB） |
| Ember Vault | 玩家 = PBR 头盔 `damaged_helmet.glb`（15,452 面） |
| Model Garden | 机器人、鸭子、贴图方块、松树（`tree.obj+mtl`） |
| Rune Siege | 敌人 = 小黄鸭 `duck.glb`；松树 `tree.obj` |
| Prism Breaker | 砖块 = 贴图方块 `box_textured.glb` |
| Sky Flap | 玩家 = 小黄鸭 `duck.glb` |
| Chain Reaction | 玩家 = 小黄鸭 `duck.glb`（重球物理） |
| Hoshino Stage | 45 个程序化部件（二次元角色本身即程序化建模） |
| Model Showcase | 蒙皮狐狸 `Fox.glb`、`CesiumMan.glb`、`DamagedHelmet.glb`、机器人、鸭子、松树 |
| Iron Arena | 蒙皮英雄 `CesiumMan.glb` + 能量剑 `sword.glb`（骨骼挂载在右手） |

> 说明：`BrainStem.glb`、`RiggedFigure.glb` 在 `samples/` 可供自行导入；如需更精致的人物/武器资产，可用任意 AI 建模工具产出 GLB 后 `aether import-model` 一行接入（`inspect-model` 可查剪辑与骨骼名）。
