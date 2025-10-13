mod batteries;
mod drives;
mod power_plants;
mod naval_guns;
mod heat_sinks;
mod magnetic_guns;
mod missiles;
mod particle_weapons;
mod laser_weapons;
mod plasma_weapons;
mod radiators;
mod armor;
mod utility_modules;

pub use batteries::*;
pub use drives::*;
pub use power_plants::*;
pub use naval_guns::*;
pub use heat_sinks::*;
pub use magnetic_guns::*;
pub use missiles::*;
pub use particle_weapons::*;
pub use laser_weapons::*;
pub use plasma_weapons::*;
pub use radiators::*;
pub use armor::*;
pub use utility_modules::*;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum MountType {
    HalfHull,
    OneHull,
    TwoHullHoriz,
    FourHull,
    HalfNose,
    OneNose,
    TwoNoseVert,
    ThreeNoseAngle,
    FourNose,
    RegionDefense,
    T1BaseDefense,
    T2BaseDefense,
    T3BaseDefense,
}
impl Default for MountType {
    fn default() -> Self { MountType::RegionDefense }
}

#[derive(Default, Debug, Copy, Clone, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct BuildMaterials {
    pub water: f64,
    pub volatiles: f64,
    pub metal: f64,
    #[serde(rename = "nobleMetals")]
    pub noble_metals: f64,
    pub fissiles: f64,
    pub antimatter: f64,
    pub exotics: f64,
}

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotType {
    DRIVE, REACTOR, RADIATOR, UTILITY, HULL, NOSE, ARMOR, NA
}

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct CommonAttributes {
    #[serde(rename = "dataName")]
    pub data_name: String,
    #[serde(rename = "friendlyName")]
    #[serde(alias = "displayName")]
    pub friendly_name: String,
    #[serde(default)]
    pub crew: u32,
    #[serde(default)]
    #[serde(alias = "baseWeaponMass_tons")]
    pub mass_tons: f64, // **excludes crew** by default
    #[serde(default)]
    #[serde(rename = "iconResource")]
    pub icon_resource: String, // Should start with shipbuildericons/
    #[serde(default)]
    #[serde(rename = "weightedBuildMaterials")]
    pub weighted_build_materials: BuildMaterials,
}

impl CommonAttributes {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn uri(&self) -> String {
        format!("file://assets/{}.png", &self.icon_resource)
    }

    #[cfg(target_arch = "wasm32")]

    pub fn uri(&self) -> String {
        format!("{}/assets/{}.png",
                std::env::var("BASE_URL")
                    .unwrap_or_else(|_err| { "http://localhost:8080/".to_string() }),
                &self.icon_resource)
    }
}

impl crate::app::View for CommonAttributes {
    fn ui(&self, ui: &mut egui::Ui) {
        let image = egui::Image::new(self.uri());
        ui.add(image.fit_to_exact_size([192.0, 96.0].into()))
            .on_hover_text(&self.friendly_name);
    }
    fn approximate_size(&self, ctx: &egui::Context) -> egui::Vec2 {
        let sz = [192.0, 96.0].into();
        let image = egui::Image::new(self.uri());
        let tlr = image.load_for_size(ctx, sz);
        image.calc_size(sz, tlr.as_ref().ok().and_then(|t| t.size()))
    }
}

pub trait ShipModule {
    fn slot_type(&self) -> SlotType;
    fn attributes(&self) -> &CommonAttributes;
}


pub trait Weapon : ShipModule {
    fn approximate_energy_use(&self, uptime: Option<f64>) -> f64;
    // after weapon efficiency
    // if uptime is None, should approximate long-term power draw assuming constant firing
}

use serde::de;
use serde::Deserialize;
use serde_json::Value;
pub fn wrapped_f64<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    Ok(match Value::deserialize(d)? {
        Value::String(s) => s.replace(",", "").parse().map_err(de::Error::custom)?,
        Value::Number(num) => num.as_f64().ok_or(de::Error::custom("Invalid number"))?,
        _ => return Err(de::Error::custom("wrong type"))
    })
}