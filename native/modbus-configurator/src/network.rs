//! Compose sensor selections into one Modbus Bridge table without changing wire addresses.
use crate::catalog::{Profile, table_rows};
use std::collections::{BTreeMap, BTreeSet};

/// One physical sensor, including repeated models at different slave addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub profile: usize,
    pub slave: u8,
    pub points: BTreeSet<u8>,
    /// Original rows for an imported device without an unambiguous catalog match.
    pub custom_rows: BTreeMap<u8, String>,
    /// Local register key to original bridge item, independent of slave address.
    imported_items: BTreeMap<u8, u8>,
}

impl Device {
    /// A new register may reuse a deleted key but must not inherit its DSP position.
    pub fn remove_custom_register(&mut self, point: u8) {
        self.custom_rows.remove(&point);
        self.points.remove(&point);
        self.imported_items.remove(&point);
    }

    /// Start a manually defined sensor without assigning a catalog identity.
    pub fn generic(slave: u8) -> Self {
        Self {
            profile: usize::MAX,
            slave,
            points: [1].into(),
            imported_items: BTreeMap::new(),
            custom_rows: [(1, format!("1\t{slave}\tHold\t0\tU16\tHH\t1\tInt"))].into(),
        }
    }

    /// Select the reviewed entries for a model; callers may deselect individual entries.
    pub fn new(profile: usize, slave: u8, profiles: &[Profile]) -> Self {
        Self {
            profile,
            slave,
            points: profiles[profile].rows.keys().copied().collect(),
            imported_items: BTreeMap::new(),
            custom_rows: BTreeMap::new(),
        }
    }
}

/// Validate the entire network before assigning unique bridge point numbers.
pub fn compose(devices: &[Device], profiles: &[Profile]) -> Result<String, String> {
    if devices.is_empty() || devices.len() > 32 {
        return Err("Add between one and 32 devices.".into());
    }
    let mut slaves = BTreeSet::new();
    let mut rows = Vec::new();
    for device in devices {
        if !(1..=247).contains(&device.slave) || !slaves.insert(device.slave) {
            return Err("Each device needs a different slave address from 1 to 247.".into());
        }
        let source_rows = if device.custom_rows.is_empty() && device.profile != usize::MAX {
            profiles
                .get(device.profile)
                .ok_or("Unknown sensor model.")?
                .selectable_rows()
        } else {
            &device.custom_rows
        };
        if device.points.is_empty() {
            return Err("Select at least one register entry for each device.".into());
        }
        for point in &device.points {
            let row = source_rows.get(point).ok_or("Unknown register entry.")?;
            let mut fields: Vec<String> = row.split('\t').map(str::to_owned).collect();
            if fields.len() != 8 {
                return Err("Each register entry requires eight fields.".into());
            }
            fields[1] = device.slave.to_string();
            rows.push((
                device.imported_items.get(point).copied().unwrap_or(u8::MAX),
                fields,
            ));
        }
    }
    if rows.len() > 32 {
        return Err(format!(
            "{} of 32 entries selected. Deselect {} to continue.",
            rows.len(),
            rows.len() - 32
        ));
    }
    // Stable sorting keeps new entries in editor order after the retained rows.
    rows.sort_by_key(|(item, _)| *item);
    let rows: Vec<_> = rows
        .into_iter()
        .enumerate()
        .map(|(index, (_, mut fields))| {
            fields[0] = (index + 1).to_string();
            fields.join("\t")
        })
        .collect();
    let table = format!(
        "Item\tID\tReg\tAddr\tData\tWord\tMult\tRead\r\n{}\r\n",
        rows.join("\r\n")
    );
    table_rows(&table)?;
    Ok(table)
}

/// Recover an editable selection only when every row has one unambiguous model match.
/// Unknown/custom rows are never silently dropped or assigned a guessed model.
pub fn recognize(table: &str, profiles: &[Profile]) -> Option<Vec<Device>> {
    let rows = table_rows(table).ok()?;
    let slaves: Vec<u8> = rows
        .values()
        .filter_map(|r| r.split('\t').nth(1)?.parse().ok())
        .fold(Vec::new(), |mut ids, id| {
            if !ids.contains(&id) {
                ids.push(id);
            }
            ids
        });
    if slaves.is_empty() || slaves.len() > 32 {
        return None;
    }
    let mut devices = Vec::new();
    for slave in slaves {
        let actual: Vec<_> = rows
            .values()
            .filter(|r| r.split('\t').nth(1) == Some(&slave.to_string()))
            .collect();
        let candidates: Vec<_> = profiles
            .iter()
            .enumerate()
            .filter_map(|(index, profile)| {
                let mut points = BTreeSet::new();
                for row in &actual {
                    let matches: Vec<_> = profile
                        .selectable_rows()
                        .iter()
                        .filter(|(_, candidate)| {
                            candidate.split('\t').skip(2).eq(row.split('\t').skip(2))
                        })
                        .collect();
                    if matches.len() != 1 || !points.insert(*matches[0].0) {
                        return None;
                    }
                }
                Some(Device {
                    profile: index,
                    slave,
                    points,
                    imported_items: BTreeMap::new(),
                    custom_rows: BTreeMap::new(),
                })
            })
            .collect();
        if candidates.len() != 1 {
            return None;
        }
        devices.push(candidates.into_iter().next()?);
    }
    Some(devices)
}

/// Load every slave as an editable entry without guessing a model or discarding custom rows.
pub fn editable(table: &str, profiles: &[Profile]) -> Result<Vec<Device>, String> {
    let rows = table_rows(table)?;
    let mut groups: Vec<(u8, BTreeMap<u8, String>)> = Vec::new();
    for (item, row) in rows {
        let slave = row
            .split('\t')
            .nth(1)
            .and_then(|s| s.parse::<u8>().ok())
            .ok_or("Invalid slave address")?;
        if let Some((_, entries)) = groups.iter_mut().find(|(id, _)| *id == slave) {
            entries.insert(item, row);
        } else {
            groups.push((slave, BTreeMap::from([(item, row)])));
        }
    }
    groups
        .into_iter()
        .map(|(slave, rows)| {
            let subset = format!(
                "Item\tID\tReg\tAddr\tData\tWord\tMult\tRead\r\n{}\r\n",
                rows.values().cloned().collect::<Vec<_>>().join("\r\n")
            );
            if let Some(mut device) = recognize(&subset, profiles).and_then(|mut list| list.pop()) {
                // Catalog keys may differ from both the incoming order and the bridge items.
                let catalog = profiles[device.profile].selectable_rows();
                for (&item, row) in &rows {
                    let point = device
                        .points
                        .iter()
                        .find(|point| {
                            catalog[point]
                                .split('\t')
                                .skip(2)
                                .eq(row.split('\t').skip(2))
                        })
                        .ok_or("Imported register does not match the selected profile.")?;
                    device.imported_items.insert(*point, item);
                }
                Ok(device)
            } else {
                Ok(Device {
                    profile: usize::MAX,
                    slave,
                    points: rows.keys().copied().collect(),
                    imported_items: rows.keys().map(|&item| (item, item)).collect(),
                    custom_rows: rows,
                })
            }
        })
        .collect()
}
