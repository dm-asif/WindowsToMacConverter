from pathlib import Path
import sys,subprocess,json,hashlib,plistlib,xml.etree.ElementTree as ET
def call(*args,ok=True):
    p=subprocess.run([sys.argv[1],*args],stdout=subprocess.PIPE,check=False)
    answer=json.loads(p.stdout)
    assert answer["ok"]==ok and p.returncode==(0 if ok else 1),answer
    return answer.get("data",answer.get("error"))
for f in Path("tests/fixtures").glob("*.exe"):
    d=call("analyze",f)
    assert d["sha256"]==hashlib.sha256(f.read_bytes()).hexdigest()
    assert d["imports"] and d["status"]=="Analysis complete"
    assert call("estimate-storage",f,".","--dmg")["peak_additional"]>d["input_bytes"]
assert call("analyze","tests/fixtures",ok=False)["code"]=="unsupported"
assert call("inspect-runtime","tests/fixtures",ok=False)["code"]=="runtime"
assert call("diagnostics")["network"]=="offline"
with open("macOS/Resources/Info.plist","rb") as f:
    assert plistlib.load(f)["CFBundlePackageType"]=="APPL"
ET.parse("macOS/Converter.xcodeproj/xcshareddata/xcschemes/Converter.xcscheme")
print("CLI, independent hashes, metadata and negative cases passed")
