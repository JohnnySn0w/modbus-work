# Operator guide

Use this guide for daily operation. For detailed checks, time limits and log export, see [diagnostics](DIAGNOSTICS.md). [Device support](../CURRENT-STATUS.md) distinguishes available functions from recorded hardware verification.

## Start and connect

Extract the current Windows release archive (.zip) and run Polygon Device Configurator.exe. Close other instances before starting a replacement. The app automatically discovers routes and polls supported devices; serial port numbers may change. Verify the physical model and wiring independently of any selected Modbus Bridge profile.

For direct USB adapter reads on the shared bus, switch the Modbus Bridge off using its hardware switch. External power may remain; its USB interface disappears when switched off. Adapter requests are blocked while a Modbus Bridge interface is detected. Only one Modbus master may drive the bus.

## Find devices and read values

Devices shows current or retained data. Read now requests a manual read. Last-good timestamps and stale labels identify old data after failures/disconnection; zero is retained when it is a genuine reading. The adapter detail view shows readings received through that connection. A profile match does not verify the physical sensor model. Register tables wrap long descriptions and offer unit cycling and native/display comparison where applicable. Unit changes do not rewrite sensor registers or Modbus Bridge tables.

Device details include every received register value. Live register tables highlight successful readings and show seconds since each register last succeeded; failed reads keep the prior value and increasing age. Registers without a successful reading have no age. When all entries for one slave fail, check power, wiring and serial settings as well as its register configuration.

The Devices map displays the verified configuration before a sensor scan finishes. Cards retain configured order and show slave-address badges. Reported point errors are attributed to their slave immediately; a global console timeout alone cannot identify which sensor failed. Configuration remains available after read failure, with **Check recovered console** to export the table without starting another scan. An interrupted write still requires recovery and review.

Use **Clear errors** beside **Refresh** to acknowledge displayed warnings and reset consecutive failure counts. This preserves diagnostic logs, last-good readings and safety blocks, and does not write to the instruments. New errors appear again when reported.

The Modbus Bridge card, device details and Configuration heading show its LoRa EUI after the console banner is read. **Copy EUI** copies exactly 16 uppercase hexadecimal characters, without spaces or separators. This identifier is separate from the USB serial number. It remains unavailable until the current bridge supplies a valid identifier.

Connections appear on the left and their slave devices on the right. Use **View device** on a card to open its measurements. The connection badge distinguishes ready, polling and communication failure. A ready bridge does not prove that every slave is responding.

## Interpret a custom register set

Selecting a device type for a custom register set opens the normal device summary with its image and reading cards. **Register table** opens the detailed readings for that slave. Units apply only to entries matching the selected model's register encoding.

Use **Custom profiles** to save a named interpretation for matching register sets on this computer. See [network configuration](MULTI-DEVICE-CONFIGURATION.md) for persistence and ambiguous matches.

## Configure the Modbus Bridge

Open **Configuration**. You can edit and save a table offline. Connect and switch on the Modbus Bridge before backing up or programming it.

- **Step 0 — Serial line settings**. Match the baud rate, data bits, parity and stop bits across all devices. Apply [serial settings](E5-LINE-CONFIGURATION.md) separately. Configuration files do not include them.
- **Step 1 — Choose devices and registers**. Select a model or choose **Generic** for manual entry. Set **Slave address** to match the sensor. Use **Add device** for additional sensors. The network supports up to 32 devices and 32 register entries in total. Opening a file or backup loads an editable table.
- **Step 2 — Review changes**. Check additions, removals and changed entries. Expand **Save or copy configuration** to keep a separate copy.
- **Step 3 — Program Modbus Bridge**. Programming waits for any active read. The application checks the target, backs up its current table, writes the selected entries and verifies the result.

Check for fresh readings after programming. If a write is interrupted, check the console and review the backup before restoring it. Restoration is manual.

Metric HMD65 profile selection and its metric register-reference section are hidden. Use the HMD65 non-metric profile for new configurations. Existing tables, saved backups and received readings remain readable without conversion. IAQ reference and troubleshooting sections are hidden.


The selectable HMD65 non-metric profile uses one-based manual register numbers in its bridge table. Its seven entries include device status at 513. It excludes wet-bulb temperature at 141–142, enthalpy at 143–144, error code at 514–515 and measurement status at 518–519. Reprogram an existing bridge with the updated profile to remove these entries from its reads. This convention applies to Modbus Bridge configuration files; direct Modbus requests and manufacturer reference addresses remain zero-based. Existing backups are preserved without conversion.

## Back up, load and restore

| Control | What it does |
|---|---|
| **Backup name** + **Back up Modbus Bridge** | Retrieve the current hardware point table and save a named copy. Reusing a name creates another version. |
| **Load backup** | Load a saved table for review. It does not write hardware. |
| **Program Modbus Bridge** | Apply the reviewed table, including a loaded backup. |
| **Save configuration file** / **Copy configuration table** | Save or copy the current selection, which may differ from the hardware table. |

Point-table backups exclude radio keys, serial framing, sensor calibration and firmware. Check the target and changed entries before restoring. Backup selection uses the USB connection identity; the LoRa EUI is a separate identifier.

## History and export

History contains up to 50,000 point samples from this session. Each recorded register has its own graph, labeled by slave address and source. Different register settings remain separate. Axes show native value units and elapsed seconds. Failures leave gaps. Export a comma-separated values file (.csv) before closing if the history is needed later.

For downstream measurement names and units, use the [DSP guide](../Modbus%20Bridge%20Setup%20and%20DSP%20Configuration%20-%20Combined.docx). Its tables assume one complete standard device profile per bridge.

## Appearance, units and polling

Settings: System/Light/Dark theme; System/United States/United Kingdom/Europe unit defaults; automatic polling. System units select the United States preset for that Windows region, the United Kingdom preset for that region, and the Europe preset for other or unavailable regions. The United States preset uses degrees Fahrenheit and pounds per square inch absolute where applicable. The United Kingdom preset uses degrees Celsius and bar; Europe uses degrees Celsius and kilopascals. Explicit register overrides last for the session. Polling off stops future automatic requests after the current operation finishes; it does not stop the Modbus Bridge from requesting readings on its serial bus.

Advanced communication settings control application waits, separately from the bridge serial-line settings. See [communication time limits](DIAGNOSTICS.md#adjust-application-time-limits).

## Help and saved files

References contains product information, register maps and Device manuals PDF buttons. Unavailable manuals are marked. Troubleshooting provides application guidance and device-specific material; instructions without established support show TBD. Diagnostics contains route selection, console operations, checks and log export. The compact activity list omits routine successful polling; persistent logs include background operation summaries.

Settings.json, Selected.tsv and Backups are stored beneath `%LOCALAPPDATA%/Polygon/Device Configurator/`. History itself is not persisted. Avoid sharing logs or configuration material that includes credentials.

Firmware updating is not available yet. See [firmware plan](FIRMWARE-UPDATES.md).

## SenseCAP S-CO-01A

Select **SenseCAP S-CO-01A** in Configuration. The [default table](../artifacts/bridge-config/seeed-s-co-01a-documentation-test.tsv) uses holding-register reads and the manufacturer's zero-based addresses. Factory settings are slave 1, 9600 baud, eight data bits, no parity and one stop bit. Allow at least ten minutes after power-on. Verify Celsius and CDAB float order on the instrument. The profile assumes these settings and does not read configuration registers.

| Point | Address | Reading |
| --- | --- | --- |
| 1 | 0 | Gas type ID. Code 6 means CO. |
| 2 | 4102–4103 | CO in ppm, F32 HL |
| 3 | 4104–4105 | Calibrated temperature in °C, F32 HL |
| 4 | 1 | Full scale, normally 2000 ppm |
| 5 | 2 | Decimal places for raw CO, normally 1 |
| 6 | 3 | Raw CO. Divide by 10 raised to the power of point 5. |
| 7 | 4 | Raw signed temperature. Divide by 100. |

Expand **Register entries** to add zero and span calibration references at 66 and 67. The manual lists unsigned values in section 5.2 and signed values in section 5.3. Each interpretation reads the same word separately and uses one bridge entry. Selecting all four brings the total to 11. Values below 32768 look identical under both interpretations. A higher value differs by 65536. Comparing the two cannot establish which interpretation the manufacturer intended.

Diagnostics compares the sequential raw and float readings. Repeat checks with stable readings. Raw CO of 65535 indicates a fault. Raw temperature of −1 shares the same bit pattern as the fault code. Check the float before interpreting it. Hardware verification is pending.

## Basis of the guidance

Modbus Bridge and Vaisala DPT146 instructions use recorded test results. Other device instructions are either explicitly attributed to manufacturer documentation or marked **TBD**. Documentation-based suggestions are not hardware verification. Historical notes and proposed test plans are not approved installation procedures.

See [terminology](TERMINOLOGY.md) for the distinction between an instrument register, a bridge entry, a profile and a backup.

The ATI F12 profile contains eight entries: four fault/status masks, temperature, displayed gas concentration, concentration percentage of full scale and loop output. Concentration units depend on the installed sensor; the profile does not assume a particular gas. Existing backups keep their original entries until the bridge is reprogrammed.

The WattNode bridge profile now uses 17 integer entries, including both voltage groups, non-resettable net energy and diagnostic/configuration readbacks. Values retain their native scale: 0.1 kWh or 0.1 V; current counts require the included scale and transformer ratings. See [WattNode integer profile](../artifacts/bridge-config/wattnode-wnd-m1-mb-documentation-test.md). The profile does not write current-transformer settings.
