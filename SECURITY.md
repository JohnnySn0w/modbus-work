# Credentials and source distribution

Images, application fonts, public manuals and the combined DSP guide are included in the source distribution. Device identifiers and internal guide links are not treated as passwords. The previously excluded private Synetica firmware procedure remains excluded.

## Local files excluded by Git

- `.secrets/`: deployment keys, credential environment files and console/configuration backups. This includes `polygon-enl-mod-32-lorawan.env`, `synetica-enlink-iaq-plus.env`, `enlink-iaq-plus-console-backup.json`, `enl-mod-32-gui-apply-backup.tsv` and `enl-mod-32-pre-apply-backup.tsv`.
- `.env` and `.env.*`: local environment values.
- `*.pem`, `*.key`, `*.pfx`, `*.p12`: private keys and signing material.
- `docs/devices/synetica-firmware-integration.md`, `FirmwareUpdateProcessSynetica.pdf`, `docs/branding/` and `docs/archive/`: existing private source documents and historical copies.
- `tmp/`, `output/`, build targets, generated release/review/publish folders and the local shortcut remain ignored.

Ignoring a file does not encrypt it, erase old commits or revoke a credential. Store sensitive console captures in `.secrets/`, never in shared evidence or test fixtures. Use synthetic credentials in tests. Some device firmware derives its default console login from a public device identifier; that default is not a strong security boundary.

## Export for a new repository

Run `python tools/export_sanitized_source.py --export` after staging the intended source files. It copies tracked working files, excludes ignored paths even when previously tracked, checks known local radio keys and common credential patterns, and scans nested ZIP/DOCX contents. It creates `artifacts/publish/modbus-config-tool/` and its ZIP without `.git` or any old history. It refuses to overwrite an existing export.

Initialize the destination repository from that folder. Do not mirror, fork or push old branches/tags when the purpose is to omit historic credentials. The source repository's previous commits still contain formerly tracked credentials; rotate those keys separately. No remote history is rewritten by this export.

The scan does not perform optical character recognition or prove that arbitrary binary data is secret-free. Review new screenshots and documents before publication. This source hygiene check is separate from hardware qualification, executable signing and a production security assessment.
