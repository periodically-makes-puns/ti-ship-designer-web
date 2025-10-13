use crate::PowerPlantClass;
use super::*;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum DriveCooling {
    Open, Calc
}

impl Default for DriveCooling {
    fn default() -> DriveCooling { DriveCooling::Calc }
}

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum Propellant {
    Anything, Hydrogen, Water, NobleGases, Volatiles, ReactionProducts
}

impl Default for Propellant {
    fn default() -> Propellant { Propellant::Anything }
}

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct Drive {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="thrust_N")]
    pub thrust_newtons: f64,
    #[serde(rename="EV_kps")]
    pub exhaust_velocity_kps: f64,
    pub efficiency: f64,
    #[serde(rename="thrustRating_GW", deserialize_with = "wrapped_f64")]
    pub thrust_rating_gw: f64,
    #[serde(rename="thrustCap")]
    pub combat_thrust_cap: f64,
    #[serde(rename="req power", deserialize_with = "wrapped_f64")]
    pub required_power: f64,
    #[serde(rename="requiredPowerPlant")]
    pub required_power_plant: PowerPlantClass,
    #[serde(rename="flatMass_tons")]
    pub flat_mass_tons: f64,
    pub thrusters: u16,
    #[serde(rename="perTankPropellantMaterials")]
    pub propellant_materials_per_tank: BuildMaterials
}

pub fn load_drives() -> Vec<Box<Drive>> {
    let ret = include_str!("../data/TIDriveTemplate.json");

    serde_json::from_str::<Vec<Box<Drive>>>(ret).expect("Could not load drive info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.").into_iter().filter(|drive| { drive.thrusters == 1 }).collect()
}

impl ShipModule for Drive {
    fn slot_type(&self) -> SlotType { SlotType::DRIVE }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}