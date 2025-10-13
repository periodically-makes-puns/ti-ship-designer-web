use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct HeatSink {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="heatCapacity_GJ")]
    pub heat_capacity_gj: f64,
}

pub fn load_heat_sinks() -> Vec<Box<HeatSink>> {
    let ret = include_str!("../data/TIHeatSinkTemplate.json");

    serde_json::from_str(ret).expect("Could not load heat sink info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for HeatSink {
    fn slot_type(&self) -> SlotType { SlotType::UTILITY }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}