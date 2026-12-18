#!/usr/bin/env bash
# Packaging only. The launcher asks before any Windows execution.
set -euo pipefail
cd "$(dirname "$0")/../.."
source scripts/build/host.sh
export CONVERTER_APP="${1:?Supply the path to Converter.app}"
export WINE_APP="${2:?Supply the path to Wine Devel.app}"
export CHECK_DIR
CHECK_DIR=$(mktemp -d "$PWD/build/wrapper-check.XXXXXXXX")
python3 - <<'PY'
from pathlib import Path
import json,os,subprocess
tool=Path('build/rust/aarch64-apple-darwin/release/converter-dev').resolve()
resources=Path(os.environ['CONVERTER_APP']).resolve()/'Contents/Resources'
wine=Path(os.environ['WINE_APP']).resolve()
out=Path(os.environ['CHECK_DIR'])
subprocess.check_call([tool,'inspect-runtime',wine])
for kind in ('console','windows'):
    path=Path(f'tests/fixtures/{kind}-x86_64.exe').resolve()
    analysis=json.loads(subprocess.check_output([tool,'analyze',path]))['data']
    req={'input':str(path),'name':f'Hello-{kind}','runtime':str(wine),
         'output':str(out),'expected':analysis['sha256'],'mode':'shared',
         'launcher':str(resources/'LauncherTemplate'),'icon':str(resources/'AppIcon.icns')}
    cfg=out/f'{kind}.json'
    cfg.write_text(json.dumps(req))
    for op in ('build-wrapper','export-dmg'):
        subprocess.check_call([tool,op,cfg])
    subprocess.check_call(['codesign','--verify','--strict',out/f'Hello-{kind}.app'])
print('Check these personal shared-runtime wrappers manually following docs/MAC_TEST.md',out)
PY
