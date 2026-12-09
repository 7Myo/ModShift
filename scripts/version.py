import json
import re
import sys
from pathlib import Path

version = sys.argv[1]
assert re.fullmatch(r'\d+\.\d+\.\d+', version)
for name in ['package.json', 'package-lock.json', 'src-tauri/tauri.conf.json']:
    path = Path(name)
    data = json.loads(path.read_text())
    data['version'] = version
    if name == 'package-lock.json':
        data['packages']['']['version'] = version
    path.write_text(json.dumps(data, indent=2) + '\n')
for name in ['engine/Cargo.toml', 'src-tauri/Cargo.toml']:
    path = Path(name)
    path.write_text(re.sub(r'^version = "[^"\n]+"', f'version = "{version}"', path.read_text(), count=1, flags=re.M))
path = Path('Cargo.lock')
path.write_text(re.sub(r'(name = "modshift(?:-engine)?"\nversion = ")[^"]+', r'\g<1>'+version, path.read_text()))
path = Path('ui/index.html')
path.write_text(re.sub(r'0\.9\.\d+', version, path.read_text()))
