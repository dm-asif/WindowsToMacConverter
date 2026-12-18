"""Generate a Cargo SBOM and notices from locally fetched lockfile sources. Requires Python 3.11+."""
from pathlib import Path
import json,os,subprocess,tomllib
root=Path(__file__).resolve().parents[2]
os.chdir(root/'rust')
metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline','--format-version','1']))
lock=tomllib.loads(Path('Cargo.lock').read_text())
checksums={(p['name'],p['version']):p['checksum'] for p in lock['package'] if 'checksum' in p}
lines=['# Cargo dependency licenses','', 'Locked inventory across all targets and tests. Includes compile-time tools and non-Apple target packages. The external Wine installation is inventoried separately in runtime/manifests. Where available, the MIT alternative and applicable additional notices are reproduced below.', '', '| Crate | Version | Declared license |', '|---|---|---|']
components=[]
notices={}
for p in sorted(metadata['packages'],key=lambda p:p['name']):
    n,v=p['name'],p['version']
    if (n,v) not in checksums:
        continue
    license=p['license'].replace('MIT/Apache-2.0','MIT OR Apache-2.0')
    url=f'pkg:cargo/{n}@{v}'
    components.append({'type':'library','name':n,'version':v,'purl':url,'bom-ref':url,
        'hashes':[{'alg':'SHA-256','content':checksums[n,v]}],'licenses':[{'expression':license}]})
    lines.append(f'| [{n}](https://crates.io/crates/{n}/{v}) | {v} | {license} |')
    folder=Path(p['manifest_path']).parent
    for f in sorted(folder.iterdir()):
        if f.name.lower() in ('license-mit','license-unicode','license','copyright','notice','authors'):
            notices.setdefault(f.read_text().strip(),[]).append(n)
assert len(components)==len(checksums)
for t,names in notices.items():
    lines.extend(['','## '+', '.join(names),'','~~~',t,'~~~'])
(root/'DEPENDENCY_LICENSES.md').write_text('\n'.join(lines)+'\n')
(root/'SBOM.cdx.json').write_text(json.dumps({'bomFormat':'CycloneDX','specVersion':'1.5','version':1,'components':components},indent=2)+'\n')
