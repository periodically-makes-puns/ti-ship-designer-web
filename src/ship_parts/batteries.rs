use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct Battery {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="energyCapacity_GJ")]
    pub energy_capacity_gj: f64,
    #[serde(rename="recharge_rate_gjs")]
    pub recharge_rate_gjs: f64,
}

pub fn load_batteries() -> Vec<Box<Battery>> {
    let ret = include_str!("../data/TIBatteryTemplate.json");

    serde_json::from_str(ret).expect("Could not load battery info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for Battery {
    fn slot_type(&self) -> SlotType { SlotType::UTILITY }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}