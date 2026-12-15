//! Manual bridge register entry, using the same validated table format as catalog profiles.
use eframe::egui;
use modbus_configurator::network::Device;

/// Edit custom rows in place; incomplete input remains a draft until composition validates it.
pub fn show(ui: &mut egui::Ui, device: &mut Device, available: usize) {
    ui.label("Enter the address as transmitted (0–65535). The Modbus Bridge receives it without an offset.");
    ui.weak("Check the data type, word order and multiplier against the device manual. Generic entries have no model-specific checks.");
    let mut remove = None;
    egui::ScrollArea::horizontal()
        .id_salt("generic-register-scroll")
        .show(ui, |ui| {
            egui::Grid::new("generic-register-grid")
                .num_columns(7)
                .spacing([16.0, 10.0])
                .striped(true)
                .show(ui, |ui| {
                    for heading in [
                        "Entry",
                        "Address",
                        "Register type",
                        "Data type",
                        "Word order",
                        "Multiplier",
                        "",
                    ] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for (point, row) in &mut device.custom_rows {
                        let mut fields: Vec<String> = row.split('\t').map(str::to_owned).collect();
                        if fields.len() != 8 {
                            ui.label(format!("Entry {point}"));
                            ui.label("Invalid entry");
                            for _ in 0..4 {
                                ui.label("");
                            }
                            if ui.button("Remove register").clicked() {
                                remove = Some(*point);
                            }
                            ui.end_row();
                            continue;
                        }
                        let mut enabled = device.points.contains(point);
                        if ui.checkbox(&mut enabled, point.to_string()).changed() {
                            if enabled {
                                device.points.insert(*point);
                            } else {
                                device.points.remove(point);
                            }
                        }
                        ui.vertical(|ui| {
                            ui.set_width(100.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut fields[3])
                                    .id_salt((point, "address"))
                                    .desired_width(85.0),
                            );
                            if fields[3].parse::<u16>().is_err() {
                                ui.colored_label(ui.visuals().warn_fg_color, "Use 0–65535");
                            }
                        });
                        choice(
                            ui,
                            (*point, "register-type"),
                            &mut fields[2],
                            &[("Hold", "Holding register"), ("Input", "Input register")],
                            165.0,
                        );
                        choice(
                            ui,
                            (*point, "data-type"),
                            &mut fields[4],
                            &[
                                ("U16", "Unsigned 16-bit"),
                                ("S16", "Signed 16-bit"),
                                ("U32", "Unsigned 32-bit"),
                                ("S32", "Signed 32-bit"),
                                ("F32", "32-bit float"),
                            ],
                            165.0,
                        );
                        choice(
                            ui,
                            (*point, "word-order"),
                            &mut fields[5],
                            &[("HH", "HH"), ("HL", "HL"), ("LH", "LH"), ("LL", "LL")],
                            90.0,
                        );
                        ui.vertical(|ui| {
                            ui.set_width(100.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut fields[6])
                                    .id_salt((point, "multiplier"))
                                    .desired_width(85.0),
                            );
                            if !fields[6].parse::<f64>().is_ok_and(f64::is_finite) {
                                ui.colored_label(ui.visuals().warn_fg_color, "Enter a number");
                            }
                        });
                        if ui.button("Remove register").clicked() {
                            remove = Some(*point);
                        }
                        ui.end_row();
                        *row = fields.join("\t");
                    }
                });
        });
    if let Some(point) = remove {
        device.custom_rows.remove(&point);
        device.points.remove(&point);
    }
    if ui
        .add_enabled(
            device.custom_rows.len() < 32 && available > 0,
            egui::Button::new("Add register"),
        )
        .clicked()
        && let Some(point) = (1..=32).find(|p| !device.custom_rows.contains_key(p))
    {
        device.custom_rows.insert(
            point,
            format!("{point}\t{}\tHold\t0\tU16\tHH\t1\tInt", device.slave),
        );
        device.points.insert(point);
    }
}

/// Show a descriptive field while preserving the bridge's exact protocol token.
fn choice(
    ui: &mut egui::Ui,
    id: (u8, &str),
    value: &mut String,
    options: &[(&str, &str)],
    width: f32,
) {
    let selected = options
        .iter()
        .find(|(key, _)| *key == value)
        .map_or(value.as_str(), |(_, text)| *text);
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for (key, text) in options {
                ui.selectable_value(value, (*key).into(), *text);
            }
        });
}
