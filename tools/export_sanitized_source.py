"""Export tracked working files without ignored paths or Git history; scan for keys."""
from __future__ import annotations

import argparse
import io
import pathlib
import re
import shutil
import subprocess
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
PRIVATE_KEY = re.compile(rb'-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----')
TOKEN = re.compile(rb'\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,})\b')
LORA_KEY = re.compile(rb'(?i)(?:app[_ -]?key|nwk[_ -]?key|appskey|nwkskey)["\s:=]+([0-9a-f-]{32,47})\b')


def findings(data: bytes, label: str, known: set[bytes]) -> list[str]:
    """Return paths and categories, never matched credentials; inspect ZIP members."""
    hits = []
    lower = data.lower()
    if any(value in lower for value in known):
        hits.append(f'{label}: known local key')
    if PRIVATE_KEY.search(data) or TOKEN.search(data):
        hits.append(f'{label}: private key or access token')
    if any(len(set(m.replace(b'-', b''))) > 2 for m in LORA_KEY.findall(data)):
        hits.append(f'{label}: populated radio key')
    if zipfile.is_zipfile(io.BytesIO(data)):
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            for member in archive.infolist():
                if not member.is_dir():
                    hits.extend(findings(archive.read(member), f'{label}::{member.filename}', known))
    return hits


def source_paths() -> list[str]:
    """Select indexed files but exclude ignored files even if previously tracked."""
    tracked = subprocess.check_output(['git', 'ls-files', '-z'], cwd=ROOT)
    ignored = subprocess.run(
        ['git', 'check-ignore', '--no-index', '--stdin', '-z'],
        input=tracked, cwd=ROOT, capture_output=True, check=False,
    )
    if ignored.returncode not in (0, 1):
        raise RuntimeError('Could not evaluate Git ignore rules.')
    excluded = set(ignored.stdout.split(b'\0'))
    return [p.decode('utf-8') for p in tracked.split(b'\0') if p and p not in excluded]


def main() -> None:
    """Validate the export set, then optionally create a fresh folder and ZIP."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--export', action='store_true', help='Create artifacts/publish/modbus-config-tool and ZIP.')
    args = parser.parse_args()
    known = set()
    for path in (ROOT / '.secrets').rglob('*'):
        if path.is_file():
            data = path.read_bytes().lower()
            known.update(m for m in re.findall(rb'\b[0-9a-f]{32}\b', data) if len(set(m)) > 2)
            for value in LORA_KEY.findall(data):
                compact = value.replace(b'-', b'')
                if len(set(compact)) > 2:
                    known.update((value, compact))
    paths = source_paths()
    hits = []
    for name in paths:
        path = ROOT / name
        if path.is_symlink() or not path.resolve().is_relative_to(ROOT):
            raise RuntimeError(f'Unsafe export path: {name}')
        hits.extend(findings(path.read_bytes(), name, known))
    if hits:
        raise SystemExit('Export blocked:\n' + '\n'.join(hits))
    print(f'Checked {len(paths)} files and nested ZIP/DOCX contents. No scanned credential patterns found.')
    if not args.export:
        return
    destination = ROOT / 'artifacts/publish/modbus-config-tool'
    archive_path = destination.with_suffix('.zip')
    if destination.exists() or archive_path.exists():
        raise SystemExit('Export already exists; move it aside before exporting again.')
    destination.mkdir(parents=True)
    with zipfile.ZipFile(archive_path, 'w', zipfile.ZIP_DEFLATED) as archive:
        for name in paths:
            output = destination / name
            output.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, output)
            archive.write(output, arcname='modbus-config-tool/' + name)
    print(f'Source folder: {destination}\nZIP: {archive_path}\nNo .git directory or history included.')


if __name__ == '__main__':
    main()
