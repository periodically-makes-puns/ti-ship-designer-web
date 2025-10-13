use crate::MountType;
use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct Missile {
    #[serde(rename = "mount")]
    pub mount_type: MountType,
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    pub cooldown_s: f64,
    pub salvo_shots: u32,
    #[serde(rename="intraSalvoCooldown_s")]
    pub intra_salvo_cooldown_s: f64,
    pub efficiency: f64,
    pub magazine: u32,
    #[serde(rename="ammoMass_kg")]
    pub ammo_mass_kg: f64,
    #[serde(rename="muzzleVelocity_kps")]
    pub muzzle_velocity_kps: f64,
    #[serde(rename="ammoMaterials")]
    pub ammo_materials: BuildMaterials
}

pub fn load_missiles() -> Vec<Box<Missile>> {
    let ret = include_str!("../data/TIMissileTemplate.json");

    serde_json::from_str(ret).expect("Could not load missile info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for Missile {
    fn slot_type(&self) -> SlotType { SlotType::HULL }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}