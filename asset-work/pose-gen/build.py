"""python build.py [slug...]: assemble each recipe (recipes.tsv) from the main checkout's
asset-work/pose-gen/<slug>/gen1.png, write poses/portrait + preview there, and install them
into this worktree's client/public/apostles/{poses,portraits}/<slug>.webp."""
import os, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
DATA = r"D:\Trickcalmegamahjong\asset-work\pose-gen"
PUB = os.path.join(HERE, "..", "..", "client", "public", "apostles")
want = set(sys.argv[1:])
for line in open(os.path.join(HERE, "recipes.tsv"), encoding="utf-8"):
    if line.startswith("#") or not line.strip():
        continue
    slug, env, picks = line.rstrip("\n").split("\t")[:3]
    if want and slug not in want:
        continue
    d = os.path.join(DATA, slug)
    e = dict(os.environ, **dict(kv.split("=") for kv in env.split() if kv != "-"))
    subprocess.run([sys.executable, os.path.join(HERE, "assemble.py"), os.path.join(d, "gen1.png"), "6", "4", picks,
                    os.path.join(d, "poses.webp"), os.path.join(d, "portrait.webp")], env=e, check=True)
    subprocess.run([sys.executable, os.path.join(HERE, "preview.py"), d], check=True)
    shutil.copy(os.path.join(d, "poses.webp"), os.path.join(PUB, "poses", slug + ".webp"))
    shutil.copy(os.path.join(d, "portrait.webp"), os.path.join(PUB, "portraits", slug + ".webp"))
    print("built", slug, flush=True)
