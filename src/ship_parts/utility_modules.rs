use super::*;

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct UtilityModule {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="specialModuleRules")]
    pub special_module_rules: Vec<String>,
    #[serde(rename="minConsTier")]
    pub min_cons_tier: u32,
    #[serde(rename="specialModuleValue")]
    pub special_module_value: f64
}

pub fn load_utility_modules() -> Vec<Box<UtilityModule>> {
    let ret = include_str!("../data/TIUtilityModuleTemplate.json");

    serde_json::from_str(ret).expect("Could not load utility module info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl ShipModule for UtilityModule {
    fn slot_type(&self) -> SlotType { SlotType::UTILITY }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}