use crate::{ShipModule, SlotType};

pub trait View {
    fn ui(&self, ui: &mut egui::Ui);
    fn approximate_size(&self, ctx: &egui::Context) -> egui::Vec2;
}

// #[derive(serde::Deserialize, serde::Serialize)]
pub struct ViewableModule<'a> {
    module: Box<&'a dyn ShipModule>,
    visible: bool,
    legal: bool
}

#[derive(serde::Deserialize, serde::Serialize, PartialEq, Eq, Clone, Copy)]
enum ModuleCategory {
    All, Drives, Reactors, Radiators, Utility, HullWeapons, NoseWeapons, Armor
}

impl Default for ModuleCategory {
    fn default() -> Self { ModuleCategory::All }
}

#[derive(serde::Deserialize, serde::Serialize, PartialEq, Eq, Clone, Copy)]
enum ModuleSubCategory {
    All, Guns, LaserWeapons, ParticleWeapons, Missiles, PlasmaWeapons,
    Batteries, HeatSinks, UtilityModules
}

impl Default for ModuleSubCategory {
    fn default() -> Self { ModuleSubCategory::All }
}

// We derive Deserialize/Serialize so we can persist app state on shutdown.

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct TIShipDesigner {
    armor: Vec<Box<crate::Armor>>,
    batteries: Vec<Box<crate::Battery>>,
    drives: Vec<Box<crate::Drive>>,
    heat_sinks: Vec<Box<crate::HeatSink>>,
    laser_weapons: Vec<Box<crate::LaserWeapon>>,
    magnetic_guns: Vec<Box<crate::MagneticGun>>,
    missiles: Vec<Box<crate::Missile>>,
    naval_guns: Vec<Box<crate::NavalGun>>,
    particle_weapons: Vec<Box<crate::ParticleWeapon>>,
    plasma_weapons: Vec<Box<crate::PlasmaWeapon>>,
    power_plants: Vec<Box<crate::PowerPlant>>,
    radiators: Vec<Box<crate::Radiator>>,
    utility_modules: Vec<Box<crate::UtilityModule>>,
    visible_category: ModuleCategory,
    visible_nose_weapons: ModuleSubCategory,
    visible_hull_weapons: ModuleSubCategory,
    visible_utility_modules: ModuleSubCategory
}

impl Default for TIShipDesigner {
    fn default() -> Self {
        Self {
            armor: crate::load_armor(),
            batteries: crate::load_batteries(),
            drives: crate::load_drives(),
            heat_sinks: crate::load_heat_sinks(),
            laser_weapons: crate::load_laser_weapons(),
            magnetic_guns: crate::load_magnetic_guns(),
            missiles: crate::load_missiles(),
            naval_guns: crate::load_naval_guns(),
            particle_weapons: crate::load_particle_weapons(),
            plasma_weapons: crate::load_plasma_weapons(),
            power_plants: crate::load_power_plants(),
            radiators: crate::load_radiators(),
            utility_modules: crate::load_utility_modules(),
            visible_category: ModuleCategory::All,
            visible_nose_weapons: ModuleSubCategory::All,
            visible_hull_weapons: ModuleSubCategory::All,
            visible_utility_modules: ModuleSubCategory::All
        }
    }
}

impl TIShipDesigner {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        egui_extras::install_image_loaders(&cc.egui_ctx);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        // if let Some(storage) = cc.storage {
        //     // eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        //     Default::default()
        // } else {
        //     Default::default()
        // }
        Default::default()
    }
}

impl eframe::App for TIShipDesigner {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Put your ship_parts into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }

                egui::widgets::global_theme_preference_buttons(ui);
            });
            let bound = ctx.content_rect();
            let max_width = bound.max.x - bound.min.x;
            let spacing = ctx.style().spacing.item_spacing.x;
            let max_height = bound.max.y - bound.min.y;

            let calculated_height = max_height *
                (match self.visible_category {
                    ModuleCategory::HullWeapons | ModuleCategory::NoseWeapons
                    | ModuleCategory::Utility => {0.2},
                    _ => {0.25}}
                );
            let mut visible: Vec<Box<&dyn ShipModule>> = vec![];
            fn display<'a, T: ShipModule>(visible: &mut Vec<Box<&'a dyn ShipModule>>,
                                          group: &'a Vec<Box<T>>) {
                visible.extend(
                    group.iter().map(|it| {Box::new(&**it as &dyn ShipModule)})
                );
            }
            fn display_if<'a, T: ShipModule>(visible: &mut Vec<Box<&'a dyn ShipModule>>,
                                             group: &'a Vec<Box<T>>,
                                             filter: fn(&&Box<T>) -> bool) {
                visible.extend(
                    group.iter().filter(filter)
                        .map(|it| {Box::new(&**it as &dyn ShipModule)})
                );
            }
            match self.visible_category {
                ModuleCategory::Armor => {
                    display(&mut visible, &self.armor);
                }
                ModuleCategory::NoseWeapons => {
                    match self.visible_nose_weapons {
                        ModuleSubCategory::Guns => {
                            display_if(&mut visible, &self.naval_guns,
                                       |it| {it.slot_type() == SlotType::NOSE});
                            display_if(&mut visible, &self.magnetic_guns,
                                       |it| {it.slot_type() == SlotType::NOSE});
                        }
                        ModuleSubCategory::LaserWeapons => {
                            display_if(&mut visible, &self.laser_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                        }
                        ModuleSubCategory::ParticleWeapons => {
                            display_if(&mut visible, &self.particle_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                        }
                        ModuleSubCategory::PlasmaWeapons => {
                            display_if(&mut visible, &self.plasma_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                        }
                        ModuleSubCategory::Missiles => { unreachable!(); }
                        ModuleSubCategory::All => {
                            display_if(&mut visible, &self.naval_guns,
                                       |it| {it.slot_type() == SlotType::NOSE});
                            display_if(&mut visible, &self.magnetic_guns,
                                       |it| {it.slot_type() == SlotType::NOSE});
                            display_if(&mut visible, &self.laser_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                            display_if(&mut visible, &self.particle_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                            display_if(&mut visible, &self.plasma_weapons,
                                       |it| {it.slot_type() == SlotType::NOSE});
                        }
                        _ => unreachable!()
                    }
                }
                ModuleCategory::HullWeapons => {
                    match self.visible_hull_weapons {
                        ModuleSubCategory::Guns => {
                            display_if(&mut visible, &self.naval_guns,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.magnetic_guns,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        ModuleSubCategory::LaserWeapons => {
                            display_if(&mut visible, &self.laser_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        ModuleSubCategory::ParticleWeapons => {
                            display_if(&mut visible, &self.particle_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        ModuleSubCategory::PlasmaWeapons => {
                            display_if(&mut visible, &self.plasma_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        ModuleSubCategory::Missiles => {
                            display_if(&mut visible, &self.missiles,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        ModuleSubCategory::All => {
                            display_if(&mut visible, &self.naval_guns,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.magnetic_guns,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.laser_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.particle_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.plasma_weapons,
                                       |it| {it.slot_type() == SlotType::HULL});
                            display_if(&mut visible, &self.missiles,
                                       |it| {it.slot_type() == SlotType::HULL});
                        }
                        _ => unreachable!()
                    }
                }
                ModuleCategory::Utility => {
                    match self.visible_utility_modules {
                        ModuleSubCategory::Batteries => {
                            display(&mut visible, &self.batteries);
                        }
                        ModuleSubCategory::HeatSinks => {
                            display(&mut visible, &self.heat_sinks);
                        }
                        ModuleSubCategory::UtilityModules => {
                            display(&mut visible, &self.utility_modules);
                        }
                        ModuleSubCategory::All => {
                            display(&mut visible, &self.batteries);
                            display(&mut visible, &self.heat_sinks);
                            display(&mut visible, &self.utility_modules);
                        }
                        _ => unreachable!()
                    }
                }
                ModuleCategory::Drives => {
                    display(&mut visible, &self.drives);
                }
                ModuleCategory::Reactors => {
                    display(&mut visible, &self.power_plants);
                }
                ModuleCategory::Radiators => {
                    display(&mut visible, &self.radiators);
                }
                ModuleCategory::All => {
                    display(&mut visible, &self.drives);
                    display(&mut visible, &self.power_plants);
                    display(&mut visible, &self.radiators);
                    display(&mut visible, &self.batteries);
                    display(&mut visible, &self.heat_sinks);
                    display(&mut visible, &self.utility_modules);
                    display(&mut visible, &self.naval_guns);
                    display(&mut visible, &self.magnetic_guns);
                    display(&mut visible, &self.laser_weapons);
                    display(&mut visible, &self.particle_weapons);
                    display(&mut visible, &self.plasma_weapons);
                    display(&mut visible, &self.missiles);
                }
            }

            let visible: Vec<Box<&dyn ShipModule>> = visible.into_iter().filter(|it| {
                !it.attributes().data_name.contains("Alien")
                    && it.attributes().icon_resource != ""
                    && it.attributes().icon_resource != "shipbuildericons/ICO_Unknown"
            }).collect();
            let mut sec = crate::scroll_else_centered::ScrollElseCentered {
                items: visible,
                forced_height: calculated_height
            };
            ui.add(&mut sec);

            {
                let width = max_width * 0.6;
                let item_count = match self.visible_category {
                    ModuleCategory::NoseWeapons => 5f32,
                    ModuleCategory::HullWeapons => 6f32,
                    ModuleCategory::Utility => 4f32,
                    _ => 0f32
                };
                let add_submenu_button =
                    |ui: &mut egui::Ui, attr: &mut ModuleSubCategory, category, name: &'static str| {
                        if ui.add(
                            egui::Button::selectable(
                                *attr == category,
                                name
                            ).min_size([(width - spacing * (item_count + 1f32)) / item_count, 0f32].into())
                        ).clicked() {
                            *attr = category;
                        };
                    };
                if item_count != 0f32 {
                    let vspace = ctx.style().spacing.item_spacing.y;
                    ui.add_sized([max_width, max_height * 0.05 - vspace], |ui: &mut egui::Ui| {
                        ui.horizontal_centered(|ui| {
                            ui.add_space(max_width * 0.2);
                            match self.visible_category {
                                ModuleCategory::HullWeapons => {
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::All, "ALL");
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::Guns, "GUNS");
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::LaserWeapons, "LASERS");
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::ParticleWeapons, "PARTICLES");
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::PlasmaWeapons, "PLASMA");
                                    add_submenu_button(ui, &mut self.visible_hull_weapons, ModuleSubCategory::Missiles, "MISSILES");
                                },
                                ModuleCategory::NoseWeapons => {
                                    add_submenu_button(ui, &mut self.visible_nose_weapons, ModuleSubCategory::All, "ALL");
                                    add_submenu_button(ui, &mut self.visible_nose_weapons, ModuleSubCategory::Guns, "GUNS");
                                    add_submenu_button(ui, &mut self.visible_nose_weapons, ModuleSubCategory::LaserWeapons, "LASERS");
                                    add_submenu_button(ui, &mut self.visible_nose_weapons, ModuleSubCategory::ParticleWeapons, "PARTICLES");
                                    add_submenu_button(ui, &mut self.visible_nose_weapons, ModuleSubCategory::PlasmaWeapons, "PLASMA");
                                },
                                ModuleCategory::Utility => {
                                    add_submenu_button(ui, &mut self.visible_utility_modules, ModuleSubCategory::All, "ALL");
                                    add_submenu_button(ui, &mut self.visible_utility_modules, ModuleSubCategory::Batteries, "BATTERIES");
                                    add_submenu_button(ui, &mut self.visible_utility_modules, ModuleSubCategory::HeatSinks, "HEAT SINKS");
                                    add_submenu_button(ui, &mut self.visible_utility_modules, ModuleSubCategory::UtilityModules, "UTILITY MODULES");
                                }
                                _ => {}
                            }
                        }).response
                    });
                }

            }

            ui.horizontal(|ui| {
                    let mut add_menu_button = |ui: &mut egui::Ui, category, name: &'static str| {
                        ui.with_layout(
                            egui::Layout::left_to_right(egui::Align::TOP).with_main_justify(true),
                            |ui| {
                            if ui.add(
                                egui::Button::selectable(
                                    self.visible_category == category,
                                    name
                                )
                            ).clicked() {
                                self.visible_category = category;
                            };
                        });
                    };
                    ui.columns_const(|[col_1, col_2, col_3, col_4, col_5, col_6, col_7, col_8]| {
                        add_menu_button(col_1, ModuleCategory::All, "ALL");
                        add_menu_button(col_2, ModuleCategory::Drives, "DRIVES");
                        add_menu_button(col_3, ModuleCategory::Reactors, "REACTORS");
                        add_menu_button(col_4, ModuleCategory::Radiators, "RADIATORS");
                        add_menu_button(col_5, ModuleCategory::Utility, "UTILITY MODULES");
                        add_menu_button(col_6, ModuleCategory::HullWeapons, "HULL WEAPONS");
                        add_menu_button(col_7, ModuleCategory::NoseWeapons, "NOSE WEAPONS");
                        add_menu_button(col_8, ModuleCategory::Armor, "ARMOR");
                    })
                }
            )
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's
            ui.heading("TI Ship Designer");


            ui.separator();

            ui.add(egui::github_link_file!(
                "https://github.com/periodically-makes-puns/ti-ship-designer-web/blob/main/",
                "(source code)"
            ));

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                credits(ui);
                egui::warn_if_debug_build(ui);
            });
        });
    }
}

fn credits(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(" | ");
        ui.label("")
    });
}
