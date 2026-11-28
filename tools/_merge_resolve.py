from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# table.ts
p = ROOT / "client/src/ui/table.ts"
t = p.read_text(encoding="utf-8")
t = t.replace(
    'import type { Event } from "../protocol/Event";\nimport { createTableScene',
    "import { createTableScene",
)
start = t.find("<<<<<<< HEAD")
end = t.find(">>>>>>> Semel-0421/m6-ability-core")
if start == -1 or end == -1:
    raise SystemExit("table conflict markers missing")
head = t[start + len("<<<<<<< HEAD\n") : t.find("=======", start)]
ability = """  const recent = [...state.log].reverse().find(
    (e): e is Extract<Event, { AbilityUsed: unknown }> => "AbilityUsed" in e,
  );
  if (recent) {
    const cutin = document.createElement("p");
    cutin.className = "ability-cutin";
    cutin.setAttribute("role", "status");
    cutin.textContent = `${recent.AbilityUsed.apostle} 능력 발동!`;
    screen.append(cutin);
  }
"""
merged = head.rstrip() + "\n" + ability
t = t[:start] + merged + t[end + len(">>>>>>> Semel-0421/m6-ability-core\n") :]
p.write_text(t, encoding="utf-8")
print("table ok")

# 05 decisions
p = ROOT / "docs/design/05_결정기록.md"
t = p.read_text(encoding="utf-8")
start = t.find("<<<<<<< HEAD")
end = t.find(">>>>>>> Semel-0421/m6-ability-core")
if start == -1:
    raise SystemExit("05 conflict missing")
head = t[start + len("<<<<<<< HEAD\n") : t.find("=======", start)]
m6 = t[t.find("=======", start) + len("=======\n") : end]
merged = head.rstrip() + "\n" + m6.strip() + "\n"
t = t[:start] + merged + t[end + len(">>>>>>> Semel-0421/m6-ability-core\n") :]
p.write_text(t, encoding="utf-8")
print("05 ok")