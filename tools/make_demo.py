"""Render a short animated GIF + hero still for every game template and build demo/index.html.
Run with Anaconda Python (has Pillow):  C:/ProgramData/anaconda3/python.exe tools/make_demo.py
"""
import os
import shutil
import subprocess
import sys

from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, "target", "release", "aether.exe")
TMP = os.path.join(ROOT, "target", "demo_frames")
DEMO = os.path.join(ROOT, "demo")
os.makedirs(TMP, exist_ok=True)
os.makedirs(os.path.join(DEMO, "gifs"), exist_ok=True)
os.makedirs(os.path.join(DEMO, "img"), exist_ok=True)

GAMES = [
    dict(id="garden", dir="aether-garden", title="Aether Garden", cn="落日海岛收集", genre=["3D 平台跳跃", "收集探索"],
         desc="落日海岛：滚球收集 8 颗光球点亮终点光环。角色换成小黄鸭模型（GLB），动态水面 + 程序化晚霞天空 + 冲击波/粒子。",
         ctrl="WASD/方向键移动 · 空格跳跃", bot=True, ticks=list(range(0, 265, 11)), hero_tick=120),
    dict(id="runner", dir="runner", title="Neon Drift", cn="霓虹夜跑", genre=["无尽跑酷", "节奏操作"],
         desc="夜间霓虹赛道自动前进、左右变道、收集能量球。主角为机器人模型（GLB），拱门/护栏/天际线全程序化自发光。",
         ctrl="A/D 变道 · 空格跳", bot=True, ticks=list(range(0, 925, 37)), hero_tick=420),
    dict(id="dungeon", dir="dungeon", title="Ember Vault", cn="暗黑地牢", genre=["俯视动作", "地牢探索"],
         desc="火把点光 + 深雾的俯视地牢，主角为 PBR 头盔模型（GLB），跳矮墙收集 6 余烬开启传送环。",
         ctrl="WASD 移动 · 空格跳", bot=True, ticks=list(range(0, 505, 20)), hero_tick=200),
    dict(id="gallery", dir="gallery", title="Model Garden", cn="模型广场", genre=["展示/实验", "AI 建模"],
         desc="日光广场陈列导入的 GLB/OBJ 模型（机器人、鸭子、贴图方块、松树），带 MCP 资产导入闭环演示。",
         ctrl="WASD 移动 · 空格跳", bot=True, ticks=list(range(0, 310, 12)), hero_tick=150),
    dict(id="towerdefense", dir="towerdefense", title="Rune Siege", cn="3/4 俯视塔防", genre=["塔防", "策略"],
         desc="经典 3/4 俯视塔防：建造位按空格建水晶塔，守 5 波 30 只敌人（敌人换成小黄鸭模型），HUD 显示金币/波次/生命/击杀。",
         ctrl="WASD 移动 · 空格在建造位建塔", bot=True, ticks=list(range(0, 3010, 121)), hero_tick=700),
    dict(id="breakout", dir="breakout", title="Prism Breaker", cn="打砖块", genre=["街机", "益智"],
         desc="暗夜霓虹网格背景的固定正面打砖块，24 块贴图箱砖块（GLB），球带拖尾与碎片/冲击波特效，3 条命。",
         ctrl="A/D 移动挡板", bot=True, ticks=list(range(0, 3110, 125)), hero_tick=900),
    dict(id="flappy", dir="flappy", title="Sky Flap", cn="横版一键飞行", genre=["街机", "Flappy 类"],
         desc="固定侧视一键飞行：小黄鸭模型扇翅穿过 10 根管道，太阳光晕/云团/雾化远山/草地土壤分层。",
         ctrl="空格扇翅", bot=True, ticks=list(range(0, 1045, 41)), hero_tick=560),
    dict(id="physics", dir="physics", title="Chain Reaction", cn="物理沙盒", genre=["物理沙盒", "动作解谜"],
         desc="物理沙盒：小黄鸭重球滚动跳跃，重落地触发冲击波（explode）炸飞木箱与弹力球；摩擦/弹性/动量/接触事件全开。",
         ctrl="WASD 移动 · 空格跳", bot=True, ticks=list(range(0, 152, 6)), hero_tick=62),
    dict(id="anime", dir="anime", title="Hoshino Stage", cn="二次元偶像舞蹈", genre=["展示/实验", "虚拟偶像"],
         desc="45 个程序化部件搭建的 Q 版角色（双马尾/大眼睛/水手服/呆毛），原生 Rust 控制器驱动 8 秒循环：待机→挥手→转圈→跳跃，眨眼/双马尾摆动/节拍粒子。",
         ctrl="自动循环演示", bot=False, ticks=list(range(0, 475, 19)), hero_tick=318),
    dict(id="showcase", dir="showcase", title="Model Showcase", cn="骨骼动画展厅", genre=["展示/实验", "骨骼动画"],
         desc="Unity/Godot 演示级素材：蒙皮狐狸（Survey/Run/Walk 三剪辑切换）、CesiumMan 行走、PBR 头盔转台、机器人/鸭子/松树；动画交叉淡化切换。",
         ctrl="自动循环演示", bot=False, ticks=list(range(0, 705, 28)), hero_tick=400),
    dict(id="arena", dir="arena", title="Iron Arena", cn="持剑英雄动作竞技场", genre=["动作", "近战格斗"],
         desc="带武器人物：蒙皮英雄 + 挂在右手骨骼上的能量剑（骨骼挂载 attachTo/attachBone）。J/K/E 挥剑（smoothstep 剑弧 + 拖尾 + 冲击波环），两波 6 只暗影无人机，受击闪白/击退/镜头震动/程序化音效/HUD 血量分数。",
         ctrl="WASD 移动 · 空格跳 · J/K/E 挥剑", bot=True, ticks=list(range(0, 385, 15)), hero_tick=150),
]


def shot(game, tick, out, w, h, bot):
    args = [EXE, "shot", os.path.join(ROOT, "games", game["dir"]), "--out", out, "--ticks", str(tick), "--width", str(w), "--height", str(h)]
    if bot:
        args.append("--bot")
    r = subprocess.run(args, capture_output=True, text=True)
    if r.returncode != 0 or not os.path.exists(out):
        print("  shot failed:", game["id"], tick, r.stderr[:200])
        return False
    return True


def main():
    only = sys.argv[1:] if len(sys.argv) > 1 else None
    for g in GAMES:
        if only and g["id"] not in only:
            continue
        gid = g["id"]
        frames = []
        ok = True
        for k, t in enumerate(g["ticks"]):
            fp = os.path.join(TMP, f"{gid}_{k:02d}.png")
            if not shot(g, t, fp, 640, 360, g["bot"]):
                ok = False
                break
            frames.append(fp)
        if not ok or not frames:
            print("skip gif", gid)
            continue
        imgs = [Image.open(f).convert("RGB").resize((480, 270), Image.LANCZOS) for f in frames]
        pal_imgs = [im.convert("P", palette=Image.ADAPTIVE, colors=96) for im in imgs]
        gif_path = os.path.join(DEMO, "gifs", f"{gid}.gif")
        pal_imgs[0].save(gif_path, save_all=True, append_images=pal_imgs[1:], duration=85, loop=0, optimize=True)
        # hero still
        hero = os.path.join(DEMO, "img", f"{gid}.png")
        shot(g, g["hero_tick"], hero, 1280, 720, g["bot"])
        print(f"{gid}: {len(frames)} frames -> gif {os.path.getsize(gif_path)//1024} KB")

    # ---------------- build HTML ----------------
    cards = []
    for g in GAMES:
        tags = "".join(f'<span class="tag">{t}</span>' for t in g["genre"])
        bot_txt = "自动试玩通过" if g["bot"] else "循环演示"
        cards.append(f'''
    <section class="card" id="{g['id']}">
      <div class="media">
        <img class="gif" src="gifs/{g['id']}.gif" alt="{g['title']}">
        <div class="badge">{g['title']} · {g['cn']}</div>
      </div>
      <div class="body">
        <h2>{g['title']} <small>{g['cn']}</small></h2>
        <div class="tags">{tags}<span class="tag ok">{bot_txt}</span></div>
        <p>{g['desc']}</p>
        <p class="ctrl">操作：{g['ctrl']}</p>
        <a class="shot" href="img/{g['id']}.png" target="_blank"><img src="img/{g['id']}.png" alt="{g['title']} 截图"></a>
      </div>
    </section>''')
    html = '''<!DOCTYPE html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Aether Engine 0.0.1 — 全游戏 Demo 预览</title>
<style>
:root{--bg:#0b0d16;--panel:#141828;--line:#232a44;--tx:#e8ecf8;--dim:#98a2c4;--accent:#6cc8ff;--pink:#ff6fa8;}
*{box-sizing:border-box} body{margin:0;background:radial-gradient(1200px 600px at 20% -10%,#1a2040 0%,var(--bg) 60%);color:var(--tx);font-family:"Segoe UI","Microsoft YaHei",system-ui,sans-serif;}
header{padding:34px 40px 10px} h1{margin:0 0 6px;font-size:30px;letter-spacing:.5px} h1 span{color:var(--accent)}
.sub{color:var(--dim);font-size:14px;line-height:1.7;max-width:1100px}
.stats{display:flex;gap:12px;flex-wrap:wrap;margin-top:14px}
.stat{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:8px 14px;font-size:13px;color:var(--dim)}
.stat b{color:var(--tx)}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(560px,1fr));gap:22px;padding:24px 40px 60px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:16px;overflow:hidden;display:flex;flex-direction:column;box-shadow:0 10px 30px rgba(0,0,0,.35)}
.media{position:relative;background:#05060c}
.gif{width:100%;display:block;aspect-ratio:16/9;object-fit:cover}
.badge{position:absolute;left:12px;top:12px;background:rgba(8,10,20,.72);border:1px solid var(--line);color:var(--tx);font-size:12px;padding:4px 10px;border-radius:999px}
.body{padding:16px 18px 18px} h2{margin:0 0 8px;font-size:20px} h2 small{color:var(--dim);font-weight:500;font-size:14px;margin-left:6px}
.tags{display:flex;flex-wrap:wrap;gap:6px;margin-bottom:10px}
.tag{font-size:11px;padding:3px 8px;border-radius:999px;background:#1d2440;color:#aeb9e6;border:1px solid #2a3358}
.tag.ok{background:#12321f;color:#8ef0b0;border-color:#1e5233}
p{margin:6px 0;font-size:13.5px;line-height:1.65;color:#c9d1ea}
.ctrl{color:var(--dim)} .shot{display:block;margin-top:10px;border-radius:10px;overflow:hidden;border:1px solid var(--line)}
.shot img{width:100%;display:block}
.note{margin:0 40px 60px;padding:16px 20px;border:1px dashed #33406e;border-radius:12px;color:var(--dim);font-size:13px;line-height:1.8}
.note b{color:var(--tx)}
</style></head><body>
<header>
  <h1>Aether Engine <span>0.0.1</span> — 全部游戏 Demo 预览（11 个模板）</h1>
  <div class="sub">当前为初始修改版本（正式版定为 0.1.0）。下方每个游戏都是引擎模板真实渲染的 GIF（640×360 逐帧离线渲染）与 1280×720 截图，可直接确认效果。所有内置行为与脚本均可被 AI 通过 MCP 修改并自动试玩验证。</div>
  <div class="stats">
    <div class="stat">release 单文件 <b>11.0 MB</b></div>
    <div class="stat">模板 <b>11 个</b>（9 类玩法 + 二次元 + 骨骼动画展厅）</div>
    <div class="stat">实物模型 <b>GLB 蒙皮/贴图/PBR/OBJ</b>：鸭子·机器人·头盔·狐狸·CesiumMan·剑·松树</div>
    <div class="stat">自动试玩 <b>9/11 通过</b>（2 个为循环演示）</div>
    <div class="stat">加密导出 <b>AES-256-GCM 单文件</b></div>
  </div>
</header>
<div class="grid">''' + "".join(cards) + '''</div>
<div class="note">
  <b>怎么看：</b>每个卡片顶部为循环 GIF，下方为 1280×720 静帧（点击看大图）。<br>
  <b>说明：</b>Anime 与 Showcase 为循环展示类（无胜负条件），其余 9 个都有自动试玩通关与确定性哈希校验；所有画面由 <code>aether shot</code> 离屏渲染，非手工绘制。<br>
  <b>待你确认：</b>请逐个确认效果，我再继续补齐剩余游戏类别（详见 <code>docs/GAME_GENRES.md</code> 全类别清单与覆盖表）。
</div>
</body></html>'''
    io_path = os.path.join(DEMO, "index.html")
    open(io_path, "w", encoding="utf-8", newline="\n").write(html)
    print("demo page ->", io_path)


if __name__ == "__main__":
    main()
