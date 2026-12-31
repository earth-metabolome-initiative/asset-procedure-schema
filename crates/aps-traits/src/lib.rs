//! Traits writing the containment rules of container models and the slots,
//! steps, step edges and slot bindings of procedure templates, on any Diesel
//! connection the regenerated `aps/` crates support.

#[cfg(all(test, target_os = "linux"))]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

mod can_contain;
mod procedure_template_node;
mod procedure_template_step_node;
mod slot_role;
pub mod validation;

pub use aps_public_table_kind::TableKind;
pub use can_contain::CanContain;
pub use procedure_template_node::{ProcedureTemplateNode, Publish};
pub use procedure_template_step_node::ProcedureTemplateStepNode;
pub use slot_role::SlotRole;
pub use validation::IntoValidationError;

macro_rules! table_kind_labels {
    ($($variant:ident => $label:literal),* $(,)?) => {
        /// Returns the SQL metadata label of a catalog category.
        #[must_use]
        pub const fn table_kind_label(category: TableKind) -> &'static str {
            match category {
                $(TableKind::$variant => $label,)*
            }
        }

        /// Resolves a SQL metadata label to its catalog category.
        #[must_use]
        pub fn table_kind_from_label(label: &str) -> Option<TableKind> {
            match label {
                $($label => Some(TableKind::$variant),)*
                _ => None,
            }
        }
    };
}

table_kind_labels! {
    AliquotingProcedureTemplates => "aliquoting_procedure_templates",
    AliquotingProcedures => "aliquoting_procedures",
    AssetLifecycleFacts => "asset_lifecycle_facts",
    AssetModelAncestors => "asset_model_ancestors",
    AssetModelDrawings => "asset_model_drawings",
    AssetModels => "asset_models",
    AssetMoveKinds => "asset_move_kinds",
    AssetMoves => "asset_moves",
    AssetPropertyValues => "asset_property_values",
    AssetUses => "asset_uses",
    Assets => "assets",
    BallMillMachineModels => "ball_mill_machine_models",
    BallMillMachines => "ball_mill_machines",
    BallMillProcedureTemplates => "ball_mill_procedure_templates",
    BallMillProcedures => "ball_mill_procedures",
    BeadModels => "bead_models",
    Brands => "brands",
    CameraModels => "camera_models",
    Cameras => "cameras",
    CatalogFunctionParameters => "catalog_function_parameters",
    CentrifugeModels => "centrifuge_models",
    CentrifugeProcedureTemplates => "centrifuge_procedure_templates",
    CentrifugeProcedures => "centrifuge_procedures",
    Centrifuges => "centrifuges",
    CommercialBallMillMachineLots => "commercial_ball_mill_machine_lots",
    CommercialBallMillMachineModels => "commercial_ball_mill_machine_models",
    CommercialCameraLots => "commercial_camera_lots",
    CommercialCameraModels => "commercial_camera_models",
    CommercialCentrifugeLots => "commercial_centrifuge_lots",
    CommercialCentrifugeModels => "commercial_centrifuge_models",
    CommercialFreezeDryerLots => "commercial_freeze_dryer_lots",
    CommercialFreezeDryerModels => "commercial_freeze_dryer_models",
    CommercialFreezerLots => "commercial_freezer_lots",
    CommercialFreezerModels => "commercial_freezer_models",
    CommercialGeopositioningDeviceLots => "commercial_geopositioning_device_lots",
    CommercialGeopositioningDeviceModels => "commercial_geopositioning_device_models",
    CommercialMarkerLots => "commercial_marker_lots",
    CommercialMarkerModels => "commercial_marker_models",
    CommercialMassSpectrometerLots => "commercial_mass_spectrometer_lots",
    CommercialMassSpectrometerModels => "commercial_mass_spectrometer_models",
    CommercialPersonalProtectiveEquipmentLots => "commercial_personal_protective_equipment_lots",
    CommercialPersonalProtectiveEquipmentModels => "commercial_personal_protective_equipment_models",
    CommercialPhoneDeviceLots => "commercial_phone_device_lots",
    CommercialPhoneDeviceModels => "commercial_phone_device_models",
    CommercialPipetteTipLots => "commercial_pipette_tip_lots",
    CommercialPipetteTipModels => "commercial_pipette_tip_models",
    CommercialProductLots => "commercial_product_lots",
    CommercialProducts => "commercial_products",
    CommercialVolumeMeasuringDeviceLots => "commercial_volume_measuring_device_lots",
    CommercialVolumeMeasuringDeviceModels => "commercial_volume_measuring_device_models",
    CommercialWeighingDeviceLots => "commercial_weighing_device_lots",
    CommercialWeighingDeviceModels => "commercial_weighing_device_models",
    ContainerCompatibilityRules => "container_compatibility_rules",
    ContainerModels => "container_models",
    ContainerOccupancies => "container_occupancies",
    ContainerSealerModels => "container_sealer_models",
    ContainerSealingProcedureTemplates => "container_sealing_procedure_templates",
    ContainerSealingProcedures => "container_sealing_procedures",
    Containers => "containers",
    CoolantModels => "coolant_models",
    DigitalAssetModels => "digital_asset_models",
    DigitalAssets => "digital_assets",
    DisposalProcedureTemplates => "disposal_procedure_templates",
    DisposalProcedures => "disposal_procedures",
    Drawings => "drawings",
    FractioningProcedureTemplates => "fractioning_procedure_templates",
    FractioningProcedures => "fractioning_procedures",
    FreezeDryerModels => "freeze_dryer_models",
    FreezeDryers => "freeze_dryers",
    FreezeDryingProcedureTemplates => "freeze_drying_procedure_templates",
    FreezeDryingProcedures => "freeze_drying_procedures",
    FreezerModels => "freezer_models",
    Freezers => "freezers",
    FreezingProcedureTemplates => "freezing_procedure_templates",
    FreezingProcedures => "freezing_procedures",
    GeopositioningDeviceModels => "geopositioning_device_models",
    GeopositioningDevices => "geopositioning_devices",
    GeopositioningProcedureTemplates => "geopositioning_procedure_templates",
    GeopositioningProcedures => "geopositioning_procedures",
    HarvestingProcedureTemplates => "harvesting_procedure_templates",
    HarvestingProcedures => "harvesting_procedures",
    MarkerModels => "marker_models",
    Markers => "markers",
    MassSpectrometerModels => "mass_spectrometer_models",
    MassSpectrometers => "mass_spectrometers",
    ModelPropertyDeclarations => "model_property_declarations",
    ModelPropertyValues => "model_property_values",
    MoveExits => "move_exits",
    PackagingModels => "packaging_models",
    PackagingProcedureTemplates => "packaging_procedure_templates",
    PackagingProcedures => "packaging_procedures",
    PanelModels => "panel_models",
    Panels => "panels",
    PersonalProtectiveEquipmentModels => "personal_protective_equipment_models",
    PersonalProtectiveEquipments => "personal_protective_equipments",
    PhoneDeviceModels => "phone_device_models",
    PhoneDevices => "phone_devices",
    PhotographModels => "photograph_models",
    PhotographProcedureTemplates => "photograph_procedure_templates",
    PhotographProcedures => "photograph_procedures",
    Photographs => "photographs",
    PhysicalAssetModels => "physical_asset_models",
    PhysicalAssets => "physical_assets",
    PipetteTipModels => "pipette_tip_models",
    PipetteTips => "pipette_tips",
    PouringProcedureTemplates => "pouring_procedure_templates",
    PouringProcedures => "pouring_procedures",
    ProcedureAssets => "procedure_assets",
    ProcedureParameterValues => "procedure_parameter_values",
    ProcedureTemplateArgumentValues => "procedure_template_argument_values",
    ProcedureTemplateConstraintArgumentValues => "procedure_template_constraint_argument_values",
    ProcedureTemplateOriginConditionValues => "procedure_template_origin_condition_values",
    ProcedureTemplateParameters => "procedure_template_parameters",
    ProcedureTemplateSlotBindings => "procedure_template_slot_bindings",
    ProcedureTemplateSlots => "procedure_template_slots",
    ProcedureTemplateStepAlternatives => "procedure_template_step_alternatives",
    ProcedureTemplateStepEdges => "procedure_template_step_edges",
    ProcedureTemplateStepParameters => "procedure_template_step_parameters",
    ProcedureTemplateStepTimeLimits => "procedure_template_step_time_limits",
    ProcedureTemplateSteps => "procedure_template_steps",
    ProcedureTemplateVariables => "procedure_template_variables",
    ProcedureTemplates => "procedure_templates",
    ProcedureValues => "procedure_values",
    Procedures => "procedures",
    RetrievalProcedureTemplates => "retrieval_procedure_templates",
    RetrievalProcedures => "retrieval_procedures",
    SampleModels => "sample_models",
    SampleSourceModels => "sample_source_models",
    SampleSources => "sample_sources",
    Samples => "samples",
    StorageProcedureTemplates => "storage_procedure_templates",
    StorageProcedures => "storage_procedures",
    SupernatantProcedureTemplates => "supernatant_procedure_templates",
    SupernatantProcedures => "supernatant_procedures",
    ValueDeclarations => "value_declarations",
    Values => "values",
    VolumeMeasuringDeviceModels => "volume_measuring_device_models",
    VolumeMeasuringDevices => "volume_measuring_devices",
    VolumetricContainerModels => "volumetric_container_models",
    VolumetricContainers => "volumetric_containers",
    WeighedContainerModels => "weighed_container_models",
    WeighedVolumetricContainerModels => "weighed_volumetric_container_models",
    WeighingDeviceModels => "weighing_device_models",
    WeighingDevices => "weighing_devices",
    WeighingProcedureTemplates => "weighing_procedure_templates",
    WeighingProcedures => "weighing_procedures",
}
