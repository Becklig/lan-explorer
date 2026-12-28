import json, re, sys

if len(sys.argv) != 2 or not re.fullmatch(r"\d+\.\d+\.\d+", sys.argv[1]):
    raise SystemExit("Usage : python3 scripts/version.py 0.2.0")
version = sys.argv[1]

for path in ("package.json", "src-tauri/tauri.conf.json"):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    data["version"] = version
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)
        f.write("\n")

path = "src-tauri/Cargo.toml"
text = open(path, encoding="utf-8").read()
text = re.sub(r'(?m)^version = "[^"]*"', f'version = "{version}"', text, count=1)
open(path, "w", encoding="utf-8").write(text)
print("Version", version)
