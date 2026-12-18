"""Optional local integrity test against an extracted copy of Wine. Does not execute Wine."""
from pathlib import Path
import json,os,subprocess,sys,tempfile,shutil
cli=Path(sys.argv[1]).resolve()
app=Path(sys.argv[2]).resolve()
def inspect(p):
    r=subprocess.run([cli,"inspect-runtime",p],stdout=subprocess.PIPE)
    return json.loads(r.stdout)
assert inspect(app)["data"]["integrity"]=="matched"
with tempfile.TemporaryDirectory() as temp:
    check=Path(temp)/"Wine Devel.app"
    shutil.copytree(app,check,symlinks=True)
    victim=check/"Contents/Resources/wine/bin/wine"
    with victim.open("r+b") as f:
        f.seek(-1,os.SEEK_END)
        b=f.read(1)[0]
        f.seek(-1,os.SEEK_END)
        f.write(bytes([b ^ 1]))
    response=inspect(check)
    assert response["error"]["code"]=="runtime" and "checksum" in response["error"]["message"]
    print("Full runtime matched and a same-size one-byte edit to a separate copy was rejected.")
