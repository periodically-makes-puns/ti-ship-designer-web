use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct Armor {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    pub density_kgm3: f64,
}

pub fn load_armor() -> Vec<Box<Armor>> {
    let ret = include_str!("../data/TIShipArmorTemplate.json");

    serde_json::from_str(ret).expect("Could not load armor info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for Armor {
    fn slot_type(&self) -> SlotType { SlotType::ARMOR }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}