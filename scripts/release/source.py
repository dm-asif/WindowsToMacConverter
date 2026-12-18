"""Produce a stable source ZIP without build products, caches, Xcode user data or credentials."""
from pathlib import Path
import sys, zipfile
root = Path(__file__).resolve().parents[2]
target = Path(sys.argv[1])
allowed = {".rs", ".toml", ".lock", ".h", ".c", ".swift", ".xcconfig", ".pbxproj",
           ".xcscheme", ".plist", ".svg", ".png", ".py", ".sh", ".md", ".json", ".yml", ".txt"}
fixtures = {f"{kind}-{arch}.exe" for kind in ("console", "windows") for arch in ("x86", "x86_64")}
sources = list(root.glob("*.md")) + [root/"rust-toolchain.toml",root/".gitignore",root/"LICENSE",root/"SBOM.cdx.json"]
for sub in ["rust","macOS","runtime","scripts","tests","docs",".github/workflows"]:
    for p in (root/sub).rglob("*"):
        if {"target","xcuserdata","__pycache__"}.intersection(p.parts) or not p.is_file():
            continue
        if p.suffix in allowed or (p.parent == root/"tests/fixtures" and p.name in fixtures):
            sources.append(p)
target.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(target, "x") as z:
    for p in sorted(sources):
        if p.is_symlink():
            raise ValueError(f"Symlink not allowed in source: {p}")
        info = zipfile.ZipInfo("WindowsToMacConverter/" + p.relative_to(root).as_posix(),(2026,1,1,0,0,0))
        info.create_system = 3
        info.external_attr = (0o100755 if p.suffix == ".sh" else 0o100644) << 16
        z.writestr(info,p.read_bytes(),zipfile.ZIP_DEFLATED,compresslevel=9)
with zipfile.ZipFile(target) as z:
    assert z.testzip() is None
    print("Verified",target.name,len(z.infolist()),"files")
