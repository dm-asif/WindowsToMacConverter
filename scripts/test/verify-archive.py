"""Audit the original archive without extracting or executing files. Python 3.11+."""
import hashlib,json,sys,tarfile
from pathlib import Path,PurePosixPath
root=Path(__file__).resolve().parents[2]
profile=json.loads((root/'runtime/manifests/gcenx-11.23.json').read_text())
with open(sys.argv[1],'rb') as f:
    if hashlib.file_digest(f,'sha256').hexdigest()!=profile['archive_sha256']:
        sys.exit("Wrong archive checksum. Stopped before parsing.")
    f.seek(0)
    rows={}
    size=0
    with tarfile.open(fileobj=f,mode='r|xz') as t:
        for item in t:
            rel=PurePosixPath(item.name).relative_to("Wine Devel.app")
            if not rel.parts: continue
            if '..' in rel.parts or str(rel) in rows: sys.exit("Invalid inventory.")
            if item.isfile():
                size+=item.size
                value='f'+hashlib.file_digest(t.extractfile(item),'sha256').hexdigest()
            elif item.isdir(): value='d'
            elif item.issym() and not item.linkname.startswith('/'): value='s'+item.linkname
            else: sys.exit("Undeclared file type.")
            rows[str(rel)]=value
digest=hashlib.sha256()
for key,value in sorted(rows.items()):
    digest.update((key+'\0'+value+'\0').encode())
if (size,len(rows),digest.hexdigest())!=(profile['tree_bytes'],profile['entry_count'],profile['tree_sha256']):
    sys.exit("Content inventory mismatch.")
print(f"Archive and tree matched. {size} bytes in {len(rows)} entries. {digest.hexdigest()}")
