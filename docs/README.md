# Documentation

## Current guides

- [Operator guide](OPERATOR-GUIDE.md): application setup, readings, configuration, backups and history.
- [Combined Modbus Bridge and DSP guide](../Modbus%20Bridge%20Setup%20and%20DSP%20Configuration%20-%20Combined.docx): the maintained illustrated DSP setup guide and device tables. This replaces the earlier Markdown draft.
- [Device support](../CURRENT-STATUS.md): authoritative implementation and hardware-verification status.
- [Outstanding work](../GOALS.md): remaining development and acceptance tasks.
- [Manufacturer manuals](reference/README.md): source documents, separate from application instructions.

## Configuration and diagnostics

- [Network configuration](MULTI-DEVICE-CONFIGURATION.md): slave addresses, register selection and custom profiles.
- [Serial settings](E5-LINE-CONFIGURATION.md): shared bus settings, separate from point tables.
- [Diagnostics](DIAGNOSTICS.md): communication checks, time limits and support logs.
- [Terminology](TERMINOLOGY.md).

## Development

- [Build guide](../native/modbus-configurator/README.md), [release pipeline](CI-CD.md), [build artifacts](../artifacts/README.md).
- [Architecture](ARCHITECTURE.md), [code style](CODE-STYLE.md), [coverage](RUST-COVERAGE.md).
- [Interface structure](UI-INFORMATION-ARCHITECTURE.md), [visual vocabulary](DESIGN-VOCABULARY.md), [design decisions](DESIGN-DECISIONS.md), [artwork](DEVICE-ARTWORK.md).
- [Firmware design](FIRMWARE-UPDATES.md), [register research](REMAINING-DEVICE-REGISTER-ASSESSMENT.md), [profile lifecycle](../artifacts/device-profiles/PROFILE-LIFECYCLE.md).

## Historical evidence

Files under `evidence/` and dated validation records describe specific past observations, not current device availability or instructions. Retain them for traceability; use CURRENT-STATUS.md for current support claims. Research notes under `devices/` describe source assessments rather than operating procedures.

The Python application, its launcher, migration generators and superseded guides were retired on 2026-10-14. Git history retains them. Native reference data and decoder regression fixtures remain in the Rust project. Development-only Python utilities for manual retrieval and tabular validation are not application runtimes.
