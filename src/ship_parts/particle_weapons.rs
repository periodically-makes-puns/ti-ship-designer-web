use crate::MountType;
use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct ParticleWeapon {
    #[serde(rename = "mount")]
    pub mount_type: MountType,
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    pub cooldown_s: f64,
    pub efficiency: f64,
    #[serde(rename="shotPower_MJ")]
    pub shot_power_mj: f64,
}

pub fn load_particle_weapons() -> Vec<Box<ParticleWeapon>> {
    let ret = include_str!("../data/TIParticleWeaponTemplate.json");

    serde_json::from_str(ret).expect("Could not load particle weapon info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for ParticleWeapon {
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