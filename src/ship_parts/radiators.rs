use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct Radiator {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="specificPower_2s_KWkg")]
    pub specific_power_2s_kwkg: f64,
}

pub fn load_radiators() -> Vec<Box<Radiator>> {
    let ret = include_str!("../data/TIRadiatorTemplate.json");

    serde_json::from_str(ret).expect("Could not load radiator info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl Radiator {
    fn mass_from_gw(&self, gw: f64) -> f64 {
        1000f64 / self.specific_power_2s_kwkg * gw
    }
}

impl ShipModule for Radiator {
    fn slot_type(&self) -> SlotType { SlotType::RADIATOR }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}