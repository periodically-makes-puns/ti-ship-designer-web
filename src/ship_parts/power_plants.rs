use super::*;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub enum PowerPlantClass {
    #[serde(rename="Any_General")]
    AnyGeneral,
    #[serde(rename="Fuel_Cell")]
    FuelCell,
    #[serde(rename="Solid_Core_Fission")]
    SolidCoreFission,
    #[serde(rename="Liquid_Core_Fission")]
    LiquidCoreFission,
    #[serde(rename="Molten_Salt_Core_Fission")]
    MoltenSaltCoreFission,
    #[serde(rename="Gas_Core_Fission")]
    GasCoreFission,
    #[serde(rename="Mirrored_Magnetic_Confinement_Fusion")]
    MirroredMagneticConfinementFusion,
    #[serde(rename="Electrostatic_Confinement_Fusion")]
    ElectrostaticConfinementFusion,
    #[serde(rename="Toroid_Magnetic_Confinement_Fusion")]
    ToroidMagneticConfinementFusion,
    #[serde(rename="Hybrid_Confinement_Fusion")]
    HybridConfinementFusion,
    #[serde(rename="Z_Pinch_Fusion")]
    ZPinchFusion,
    #[serde(rename="Inertial_Confinement_Fusion")]
    InertialConfinementFusion,
    #[serde(rename="Antimatter_Plasma_Core")]
    AntimatterPlasmaCore,
    #[serde(rename="Antimatter_Beam_Core")]
    AntimatterBeamCore,
}

impl Default for PowerPlantClass {
    fn default() -> Self { PowerPlantClass::FuelCell }
}

#[derive(Default, serde::Deserialize, serde::Serialize, Debug, Clone)]
#[serde(default)]
pub struct PowerPlant {
    #[serde(flatten)]
    pub attributes: CommonAttributes,
    #[serde(rename="maxOutput_GW")]
    pub max_output_gw: f64,
    #[serde(rename="specificPower_tGW")]
    pub specific_power_tgw: f64,
    pub power_plant_class: PowerPlantClass,
    pub efficiency: f64,
}

pub fn load_power_plants() -> Vec<Box<PowerPlant>> {
    let ret = include_str!("../data/TIPowerPlantTemplate.json");

    serde_json::from_str(ret).expect("Could not load power plant info. Please ensure all \
    Terra Invicta template files (found in Terra Invicta/TerraInvicta_Data/StreamingAssets/Templates) \
    are present.")
}

impl PowerPlant {
    fn mass_from_gw(&self, gw: f64) -> f64 {
        gw * self.specific_power_tgw
    }
}

impl ShipModule for PowerPlant {
    fn slot_type(&self) -> SlotType { SlotType::REACTOR }
    fn attributes(&self) -> &CommonAttributes {
        &self.attributes
    }
}