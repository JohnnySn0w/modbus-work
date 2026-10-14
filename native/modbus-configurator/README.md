# Polygon Device Configurator — Rust application

From the repository root:

```powershell
./tools/Check-Rust.ps1
./tools/Build-WindowsPackage.ps1
./tools/Test-WindowsPackage.ps1 -ZipPath artifacts/releases/<package>.zip
```

Check-Rust runs locked/offline MSVC Clippy with warnings denied and the complete instrumented test suite with a 90% line-coverage floor. See [coverage](../../docs/RUST-COVERAGE.md). Build-WindowsPackage uses target/portable-build, embeds resources, inspects imports and produces a timestamped folder/ZIP/checksum with licenses. Rust MSVC and llvm-tools-preview are development dependencies.

Launch Polygon Device Configurator.exe from the extracted package. Close previous instances first. No Python or PowerShell is needed at runtime. Hardware discovery uses USB metadata and protocol validation, not fixed COM numbers. Shared-bus direct adapter access requires the Modbus Bridge switched off.

The package smoke test runs the actual extracted executable with isolated application data and restricted PATH. --offline disables hardware; --capture-views writes real rendered views, and --exit-after-capture completes offline capture. The generated capture manifest lists the views included in that build. No sample sensor data is injected by this mode.

[Operator guide](../../docs/OPERATOR-GUIDE.md) covers configuration, history and settings. [Current support](../../CURRENT-STATUS.md) distinguishes implementations from physical acceptance. Storage is `%LOCALAPPDATA%/Polygon/Device Configurator/` (Settings.json, Selected.tsv, Backups).

## Reference data maintenance

Edit `assets/reference.json` for device descriptions, register presentation, decoding labels and radio metadata. Edit `assets/catalog.json` and the referenced CSV/TSV files for selectable device profiles. These serve different purposes; keep overlapping addresses, types and units consistent.

`assets/register-decode-cases.json` preserves 544 decoder expectations captured during migration. These fixtures do not depend on the retired Python application. Run the Rust test suite after reference changes; extend focused catalog/reference tests for new behavior.

Device PDF mappings are in `src/reference_files.rs`; extraction uses an explicit embedded-path allowlist. Never add credential-bearing transcripts to release assets. Firmware updates and native IAQ workflows remain pending.
