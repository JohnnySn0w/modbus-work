# HMD65 Modbus Bridge configuration

Both metric and non-metric Modbus Bridge tables use one-based manual register numbers. Metric measurements start at 1; non-metric measurements start at 129. Each table contains six measurements and one device-status entry, for seven entries total. Only the non-metric profile is selectable in the application.

Registers 514–515, 518 and 519 are excluded. Device status at register 513 remains included. Slave address defaults to 1 and can be changed in Configuration.

This is a Modbus Bridge configuration convention. Manufacturer register references and direct Modbus addressing remain zero-based. Floating-point word order remains HH pending verification.

Wet-bulb temperature and enthalpy are excluded from both Modbus Bridge profiles. The direct adapter uses a separate read profile; these bridge tables do not define its polling selection. See CURRENT-STATUS.md for hardware verification status.
