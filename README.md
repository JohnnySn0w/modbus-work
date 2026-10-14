# Polygon Device Configurator

Windows desktop application for live sensor readings, Modbus Bridge point-table configuration and USB Modbus device access. Readings come from connected hardware.

Source distribution and excluded credential files: [security notes](SECURITY.md).

Start with the [operator guide](docs/OPERATOR-GUIDE.md), [current support/status](CURRENT-STATUS.md), and [goals](GOALS.md). Download/launch the current package listed in [artifacts](artifacts/README.md). Close the previous application before launching a replacement.

Supported code paths cover Modbus Bridge firmware 3.6, DPT146, HMD65, WattNode WND-M1-MB, ATI F12 and Micronics U1000MKII-HM Modbus Bridge profiles. Hardware verification differs by device. HMD65 non-metric is selectable; metric HMD65 and IAQ sections are hidden. Firmware updating is not implemented.

Development: [native application](native/modbus-configurator/README.md), [architecture](docs/ARCHITECTURE.md), [coverage](docs/RUST-COVERAGE.md). [DSP setup guide](Modbus%20Bridge%20Setup%20and%20DSP%20Configuration%20-%20Combined.docx). [Documentation index](docs/README.md) distinguishes current guides from historical evidence.
