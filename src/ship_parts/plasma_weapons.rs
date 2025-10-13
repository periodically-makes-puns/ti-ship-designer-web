use crate::MountType;
use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct PlasmaWeapon {
    #[serde(rename = "mount")]
    pub mount_type: MountType,
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    pub cooldown_s: f64,
    pub efficiency: f64,
    #[serde(rename="shotPower_MJ")]
    pub shot_power_mj: f64,
    pub magazine: u32,
    #[serde(rename="ammoMass_kg")]
    pub ammo_mass_kg: f64,
}

pub fn load_plasma_weapons() -> Vec<Box<PlasmaWeapon>> {
    let ret = include_str!("../data/TIPlasmaWeaponTemplate.json");

    let ret = serde_json::from_str(ret).expect("Could not load plasma weapon info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.");

    // dbg!(&ret);

    ret
}

impl ShipModule for PlasmaWeapon {
    fn slot_type(&self) -> SlotType {
        match self.mount_type {
            MountType::OneHull | MountType::TwoHullHoriz | MountType::FourHull => {
                SlotType::HULL
            },
            MountType::OneNose | MountType::TwoNoseVert | MountType::ThreeNoseAngle | MountType::FourNose => {
                SlotType::NOSE
            }
            _ => {
                SlotType::NA
            }
        }
    }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}