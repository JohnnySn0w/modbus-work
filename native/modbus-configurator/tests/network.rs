//! Network composition preserves addressing and encoding across repeated sensors.
use modbus_configurator::{
    catalog::{bundled, table_rows},
    network::{Device, compose, recognize},
};

#[test]
fn generic_registers_preserve_user_encoding_and_slave_in_mixed_network() {
    let profiles = bundled().unwrap();
    let mut generic = Device::generic(17);
    generic
        .custom_rows
        .insert(1, "1\t1\tInput\t1234\tS32\tLH\t0.01\tInt".into());
    let table = compose(&[Device::new(0, 3, &profiles), generic], &profiles).unwrap();
    assert!(table.contains("\t17\tInput\t1234\tS32\tLH\t0.01\tInt"));
    let restored = modbus_configurator::network::editable(&table, &profiles).unwrap();
    assert_eq!(compose(&restored, &profiles).unwrap(), table);
}

#[test]
fn invalid_or_empty_generic_drafts_cannot_be_programmed() {
    let profiles = bundled().unwrap();
    let mut device = Device::generic(1);
    for row in [
        "invalid",
        "1\t1\tHold\t65536\tU16\tHH\t1\tInt",
        "1\t1\tHold\t0\tU16\tHH\tNaN\tInt",
    ] {
        device.custom_rows.insert(1, row.into());
        assert!(compose(&[device.clone()], &profiles).is_err());
    }
    device.custom_rows.clear();
    device.points.clear();
    assert!(compose(&[device], &profiles).is_err());
}

#[test]
fn thirty_two_partial_devices_preserve_nonsequential_slave_mapping() {
    let profiles = bundled().unwrap();
    let devices: Vec<_> = (1..=32)
        .rev()
        .map(|slave| {
            let mut device = Device::new(0, slave, &profiles);
            device.points = [1].into();
            device
        })
        .collect();
    let table = compose(&devices, &profiles).unwrap();
    assert_eq!(recognize(&table, &profiles), Some(devices.clone()));
    for (row, device) in table_rows(&table).unwrap().values().zip(&devices) {
        assert_eq!(
            row.split('\t').nth(1),
            Some(device.slave.to_string().as_str())
        );
    }
    let mut excess = devices;
    excess.push(Device::new(0, 33, &profiles));
    assert!(compose(&excess, &profiles).is_err());
}

#[test]
fn four_identical_sensors_round_trip_with_unique_points_and_slaves() {
    let profiles = bundled().unwrap();
    let index = profiles
        .iter()
        .position(|p| p.info.id.contains("dpt146"))
        .unwrap();
    let devices: Vec<_> = (1..=4)
        .map(|slave| Device::new(index, slave, &profiles))
        .collect();
    let table = compose(&devices, &profiles).unwrap();
    let rows = table_rows(&table).unwrap();
    assert_eq!(rows.len(), 32);
    assert_eq!(
        rows.keys().copied().collect::<Vec<_>>(),
        (1..=32).collect::<Vec<_>>()
    );
    for (index, row) in rows.values().enumerate() {
        let original = profiles[devices[index / 8].profile]
            .rows
            .values()
            .nth(index % 8)
            .unwrap();
        assert_eq!(
            row.split('\t').nth(1).unwrap().parse::<usize>().unwrap(),
            index / 8 + 1
        );
        assert!(row.split('\t').skip(2).eq(original.split('\t').skip(2)));
    }
    assert_eq!(recognize(&table, &profiles), Some(devices));
}

#[test]
fn subsets_keep_encoding_and_reject_invalid_networks() {
    let profiles = bundled().unwrap();
    let mut devices: Vec<_> = (0..4)
        .map(|index| Device::new(index, index as u8 + 1, &profiles))
        .collect();
    for device in &mut devices {
        device.points = device.points.iter().take(2).copied().collect();
    }
    let table = compose(&devices, &profiles).unwrap();
    assert_eq!(table_rows(&table).unwrap().len(), 8);
    assert_eq!(recognize(&table, &profiles), Some(devices.clone()));
    devices[1].slave = devices[0].slave;
    assert!(compose(&devices, &profiles).is_err());
    devices[1].slave = 248;
    assert!(compose(&devices, &profiles).is_err());
    devices[1].slave = 0;
    assert!(compose(&devices, &profiles).is_err());
    devices[1].slave = 2;
    devices[1].points.clear();
    assert!(compose(&devices, &profiles).is_err());
    devices[1].points.insert(255);
    assert!(compose(&devices, &profiles).is_err());
    assert!(compose(&[], &profiles).is_err());
    devices.push(devices[0].clone());
    assert!(compose(&devices, &profiles).is_err());
}

#[test]
fn capacity_and_custom_imports_fail_without_truncation() {
    let profiles = bundled().unwrap();
    let index = profiles.iter().position(|p| p.rows.len() > 8).unwrap();
    let devices: Vec<_> = (1..=4)
        .map(|slave| Device::new(index, slave, &profiles))
        .collect();
    assert!(compose(&devices, &profiles).unwrap_err().contains("32"));
    let table = compose(&devices[..1], &profiles).unwrap();
    let mut lines: Vec<String> = table.lines().map(str::to_owned).collect();
    let mut fields: Vec<String> = lines[1].split('\t').map(str::to_owned).collect();
    fields[6] = "2".into();
    lines[1] = fields.join("\t");
    assert!(recognize(&lines.join("\n"), &profiles).is_none());
    assert!(recognize("invalid", &profiles).is_none());
}

#[test]
fn editable_custom_rows_round_trip_alongside_known_and_repeated_models() {
    use modbus_configurator::network::editable;
    let profiles = bundled().unwrap();
    let devices = [Device::new(0, 3, &profiles), Device::new(0, 1, &profiles)];
    let original = compose(&devices, &profiles).unwrap();
    let custom = original.replacen("\t4\tF32", "\t1234\tF32", 1);
    let mut entries = editable(&custom, &profiles).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].slave, 3);
    assert!(!entries[0].custom_rows.is_empty());
    assert!(entries[1].custom_rows.is_empty());
    assert_eq!(compose(&entries, &profiles).unwrap(), custom);
    entries[0].slave = 9;
    entries[0].points.remove(&2);
    let edited = compose(&entries, &profiles).unwrap();
    assert!(edited.contains("1\t9\tHold\t1234\tF32"));
    assert_eq!(table_rows(&edited).unwrap().len(), 15);
    assert!(editable("invalid", &profiles).is_err());
}

#[test]
fn imported_items_keep_dsp_order_across_slave_and_register_edits() {
    let profiles = bundled().unwrap();
    let profile = profiles.iter().find(|p| p.info.id == "dpt146").unwrap();
    let known = |point, item| {
        let row = &profile.rows[&point];
        format!(
            "{item}\t9\t{}",
            row.split('\t').skip(2).collect::<Vec<_>>().join("\t")
        )
    };
    let original = format!(
        "Item\tID\tReg\tAddr\tData\tWord\tMult\tRead\r\n{}\r\n2\t3\tInput\t4000\tU16\tHH\t1\tInt\r\n{}\r\n4\t3\tInput\t5000\tU16\tHH\t1\tInt\r\n",
        known(2, 1),
        known(1, 3)
    );
    let mut devices = modbus_configurator::network::editable(&original, &profiles).unwrap();
    assert!(devices[0].custom_rows.is_empty());
    assert_eq!(compose(&devices, &profiles).unwrap(), original);
    devices[0].slave = 27;
    devices[1].slave = 7;
    let row = devices[1].custom_rows.get_mut(&2).unwrap();
    *row = row.replace("4000", "4010");
    let expected = original
        .replace("\t9\tHold", "\t27\tHold")
        .replace("\t3\tInput", "\t7\tInput")
        .replace("4000", "4010");
    assert_eq!(compose(&devices, &profiles).unwrap(), expected);
    devices[0].points.insert(3);
    assert!(compose(&devices, &profiles).unwrap().starts_with(&expected));
    devices[1].remove_custom_register(2);
    devices[1]
        .custom_rows
        .insert(2, "2\t7\tInput\t6000\tU16\tHH\t1\tInt".into());
    devices[1].points.insert(2);
    let edited = compose(&devices, &profiles).unwrap();
    assert!(edited.contains("3\t7\tInput\t5000"));
    assert!(edited.contains("5\t7\tInput\t6000"));
}
