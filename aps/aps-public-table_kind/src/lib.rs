pub mod sql_types {
    #[derive(
        Debug, Clone, Copy, ::diesel::query_builder::QueryId, ::diesel::sql_types::SqlType,
    )]
    #[diesel(postgres_type(name = "table_kind", schema = "public"))]
    #[cfg_attr(feature = "sqlite", diesel(sqlite_type(name = "Text")))]
    pub struct TableKind;
}
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::diesel::AsExpression,
    ::diesel::FromSqlRow,
)]
#[diesel(sql_type = self::sql_types::TableKind)]
pub enum TableKind {
    #[serde(rename = "aliquoting_procedure_templates")]
    AliquotingProcedureTemplates,
    #[serde(rename = "aliquoting_procedures")]
    AliquotingProcedures,
    #[serde(rename = "asset_lifecycle_facts")]
    AssetLifecycleFacts,
    #[serde(rename = "asset_model_ancestors")]
    AssetModelAncestors,
    #[serde(rename = "asset_model_drawings")]
    AssetModelDrawings,
    #[serde(rename = "asset_models")]
    AssetModels,
    #[serde(rename = "asset_move_kinds")]
    AssetMoveKinds,
    #[serde(rename = "asset_moves")]
    AssetMoves,
    #[serde(rename = "asset_property_values")]
    AssetPropertyValues,
    #[serde(rename = "asset_uses")]
    AssetUses,
    #[serde(rename = "assets")]
    Assets,
    #[serde(rename = "ball_mill_machine_models")]
    BallMillMachineModels,
    #[serde(rename = "ball_mill_machines")]
    BallMillMachines,
    #[serde(rename = "ball_mill_procedure_templates")]
    BallMillProcedureTemplates,
    #[serde(rename = "ball_mill_procedures")]
    BallMillProcedures,
    #[serde(rename = "bead_models")]
    BeadModels,
    #[serde(rename = "brands")]
    Brands,
    #[serde(rename = "camera_models")]
    CameraModels,
    #[serde(rename = "cameras")]
    Cameras,
    #[serde(rename = "catalog_function_parameters")]
    CatalogFunctionParameters,
    #[serde(rename = "centrifuge_models")]
    CentrifugeModels,
    #[serde(rename = "centrifuge_procedure_templates")]
    CentrifugeProcedureTemplates,
    #[serde(rename = "centrifuge_procedures")]
    CentrifugeProcedures,
    #[serde(rename = "centrifuges")]
    Centrifuges,
    #[serde(rename = "commercial_ball_mill_machine_lots")]
    CommercialBallMillMachineLots,
    #[serde(rename = "commercial_ball_mill_machine_models")]
    CommercialBallMillMachineModels,
    #[serde(rename = "commercial_camera_lots")]
    CommercialCameraLots,
    #[serde(rename = "commercial_camera_models")]
    CommercialCameraModels,
    #[serde(rename = "commercial_centrifuge_lots")]
    CommercialCentrifugeLots,
    #[serde(rename = "commercial_centrifuge_models")]
    CommercialCentrifugeModels,
    #[serde(rename = "commercial_freeze_dryer_lots")]
    CommercialFreezeDryerLots,
    #[serde(rename = "commercial_freeze_dryer_models")]
    CommercialFreezeDryerModels,
    #[serde(rename = "commercial_freezer_lots")]
    CommercialFreezerLots,
    #[serde(rename = "commercial_freezer_models")]
    CommercialFreezerModels,
    #[serde(rename = "commercial_geopositioning_device_lots")]
    CommercialGeopositioningDeviceLots,
    #[serde(rename = "commercial_geopositioning_device_models")]
    CommercialGeopositioningDeviceModels,
    #[serde(rename = "commercial_marker_lots")]
    CommercialMarkerLots,
    #[serde(rename = "commercial_marker_models")]
    CommercialMarkerModels,
    #[serde(rename = "commercial_mass_spectrometer_lots")]
    CommercialMassSpectrometerLots,
    #[serde(rename = "commercial_mass_spectrometer_models")]
    CommercialMassSpectrometerModels,
    #[serde(rename = "commercial_personal_protective_equipment_lots")]
    CommercialPersonalProtectiveEquipmentLots,
    #[serde(rename = "commercial_personal_protective_equipment_models")]
    CommercialPersonalProtectiveEquipmentModels,
    #[serde(rename = "commercial_phone_device_lots")]
    CommercialPhoneDeviceLots,
    #[serde(rename = "commercial_phone_device_models")]
    CommercialPhoneDeviceModels,
    #[serde(rename = "commercial_pipette_tip_lots")]
    CommercialPipetteTipLots,
    #[serde(rename = "commercial_pipette_tip_models")]
    CommercialPipetteTipModels,
    #[serde(rename = "commercial_product_lots")]
    CommercialProductLots,
    #[serde(rename = "commercial_products")]
    CommercialProducts,
    #[serde(rename = "commercial_volume_measuring_device_lots")]
    CommercialVolumeMeasuringDeviceLots,
    #[serde(rename = "commercial_volume_measuring_device_models")]
    CommercialVolumeMeasuringDeviceModels,
    #[serde(rename = "commercial_weighing_device_lots")]
    CommercialWeighingDeviceLots,
    #[serde(rename = "commercial_weighing_device_models")]
    CommercialWeighingDeviceModels,
    #[serde(rename = "container_compatibility_rules")]
    ContainerCompatibilityRules,
    #[serde(rename = "container_models")]
    ContainerModels,
    #[serde(rename = "container_occupancies")]
    ContainerOccupancies,
    #[serde(rename = "container_sealer_models")]
    ContainerSealerModels,
    #[serde(rename = "container_sealing_procedure_templates")]
    ContainerSealingProcedureTemplates,
    #[serde(rename = "container_sealing_procedures")]
    ContainerSealingProcedures,
    #[serde(rename = "containers")]
    Containers,
    #[serde(rename = "coolant_models")]
    CoolantModels,
    #[serde(rename = "digital_asset_models")]
    DigitalAssetModels,
    #[serde(rename = "digital_assets")]
    DigitalAssets,
    #[serde(rename = "disposal_procedure_templates")]
    DisposalProcedureTemplates,
    #[serde(rename = "disposal_procedures")]
    DisposalProcedures,
    #[serde(rename = "drawings")]
    Drawings,
    #[serde(rename = "fractioning_procedure_templates")]
    FractioningProcedureTemplates,
    #[serde(rename = "fractioning_procedures")]
    FractioningProcedures,
    #[serde(rename = "freeze_dryer_models")]
    FreezeDryerModels,
    #[serde(rename = "freeze_dryers")]
    FreezeDryers,
    #[serde(rename = "freeze_drying_procedure_templates")]
    FreezeDryingProcedureTemplates,
    #[serde(rename = "freeze_drying_procedures")]
    FreezeDryingProcedures,
    #[serde(rename = "freezer_models")]
    FreezerModels,
    #[serde(rename = "freezers")]
    Freezers,
    #[serde(rename = "freezing_procedure_templates")]
    FreezingProcedureTemplates,
    #[serde(rename = "freezing_procedures")]
    FreezingProcedures,
    #[serde(rename = "geopositioning_device_models")]
    GeopositioningDeviceModels,
    #[serde(rename = "geopositioning_devices")]
    GeopositioningDevices,
    #[serde(rename = "geopositioning_procedure_templates")]
    GeopositioningProcedureTemplates,
    #[serde(rename = "geopositioning_procedures")]
    GeopositioningProcedures,
    #[serde(rename = "harvesting_procedure_templates")]
    HarvestingProcedureTemplates,
    #[serde(rename = "harvesting_procedures")]
    HarvestingProcedures,
    #[serde(rename = "marker_models")]
    MarkerModels,
    #[serde(rename = "markers")]
    Markers,
    #[serde(rename = "mass_spectrometer_models")]
    MassSpectrometerModels,
    #[serde(rename = "mass_spectrometers")]
    MassSpectrometers,
    #[serde(rename = "model_property_declarations")]
    ModelPropertyDeclarations,
    #[serde(rename = "model_property_values")]
    ModelPropertyValues,
    #[serde(rename = "move_exits")]
    MoveExits,
    #[serde(rename = "packaging_models")]
    PackagingModels,
    #[serde(rename = "packaging_procedure_templates")]
    PackagingProcedureTemplates,
    #[serde(rename = "packaging_procedures")]
    PackagingProcedures,
    #[serde(rename = "panel_models")]
    PanelModels,
    #[serde(rename = "panels")]
    Panels,
    #[serde(rename = "personal_protective_equipment_models")]
    PersonalProtectiveEquipmentModels,
    #[serde(rename = "personal_protective_equipments")]
    PersonalProtectiveEquipments,
    #[serde(rename = "phone_device_models")]
    PhoneDeviceModels,
    #[serde(rename = "phone_devices")]
    PhoneDevices,
    #[serde(rename = "photograph_models")]
    PhotographModels,
    #[serde(rename = "photograph_procedure_templates")]
    PhotographProcedureTemplates,
    #[serde(rename = "photograph_procedures")]
    PhotographProcedures,
    #[serde(rename = "photographs")]
    Photographs,
    #[serde(rename = "physical_asset_models")]
    PhysicalAssetModels,
    #[serde(rename = "physical_assets")]
    PhysicalAssets,
    #[serde(rename = "pipette_tip_models")]
    PipetteTipModels,
    #[serde(rename = "pipette_tips")]
    PipetteTips,
    #[serde(rename = "pouring_procedure_templates")]
    PouringProcedureTemplates,
    #[serde(rename = "pouring_procedures")]
    PouringProcedures,
    #[serde(rename = "procedure_assets")]
    ProcedureAssets,
    #[serde(rename = "procedure_parameter_values")]
    ProcedureParameterValues,
    #[serde(rename = "procedure_template_argument_values")]
    ProcedureTemplateArgumentValues,
    #[serde(rename = "procedure_template_constraint_argument_values")]
    ProcedureTemplateConstraintArgumentValues,
    #[serde(rename = "procedure_template_origin_condition_values")]
    ProcedureTemplateOriginConditionValues,
    #[serde(rename = "procedure_template_parameters")]
    ProcedureTemplateParameters,
    #[serde(rename = "procedure_template_slot_bindings")]
    ProcedureTemplateSlotBindings,
    #[serde(rename = "procedure_template_slots")]
    ProcedureTemplateSlots,
    #[serde(rename = "procedure_template_step_alternatives")]
    ProcedureTemplateStepAlternatives,
    #[serde(rename = "procedure_template_step_edges")]
    ProcedureTemplateStepEdges,
    #[serde(rename = "procedure_template_step_parameters")]
    ProcedureTemplateStepParameters,
    #[serde(rename = "procedure_template_step_time_limits")]
    ProcedureTemplateStepTimeLimits,
    #[serde(rename = "procedure_template_steps")]
    ProcedureTemplateSteps,
    #[serde(rename = "procedure_template_variables")]
    ProcedureTemplateVariables,
    #[serde(rename = "procedure_templates")]
    ProcedureTemplates,
    #[serde(rename = "procedure_values")]
    ProcedureValues,
    #[serde(rename = "procedures")]
    Procedures,
    #[serde(rename = "retrieval_procedure_templates")]
    RetrievalProcedureTemplates,
    #[serde(rename = "retrieval_procedures")]
    RetrievalProcedures,
    #[serde(rename = "sample_models")]
    SampleModels,
    #[serde(rename = "sample_source_models")]
    SampleSourceModels,
    #[serde(rename = "sample_sources")]
    SampleSources,
    #[serde(rename = "samples")]
    Samples,
    #[serde(rename = "storage_procedure_templates")]
    StorageProcedureTemplates,
    #[serde(rename = "storage_procedures")]
    StorageProcedures,
    #[serde(rename = "supernatant_procedure_templates")]
    SupernatantProcedureTemplates,
    #[serde(rename = "supernatant_procedures")]
    SupernatantProcedures,
    #[serde(rename = "value_declarations")]
    ValueDeclarations,
    #[serde(rename = "values")]
    Values,
    #[serde(rename = "volume_measuring_device_models")]
    VolumeMeasuringDeviceModels,
    #[serde(rename = "volume_measuring_devices")]
    VolumeMeasuringDevices,
    #[serde(rename = "volumetric_container_models")]
    VolumetricContainerModels,
    #[serde(rename = "volumetric_containers")]
    VolumetricContainers,
    #[serde(rename = "weighed_container_models")]
    WeighedContainerModels,
    #[serde(rename = "weighed_volumetric_container_models")]
    WeighedVolumetricContainerModels,
    #[serde(rename = "weighing_device_models")]
    WeighingDeviceModels,
    #[serde(rename = "weighing_devices")]
    WeighingDevices,
    #[serde(rename = "weighing_procedure_templates")]
    WeighingProcedureTemplates,
    #[serde(rename = "weighing_procedures")]
    WeighingProcedures,
}
impl ::diesel::serialize::ToSql<self::sql_types::TableKind, ::diesel::pg::Pg> for TableKind {
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>,
    ) -> ::diesel::serialize::Result {
        let label: &[u8] = match *self {
            Self::AliquotingProcedureTemplates => b"aliquoting_procedure_templates",
            Self::AliquotingProcedures => b"aliquoting_procedures",
            Self::AssetLifecycleFacts => b"asset_lifecycle_facts",
            Self::AssetModelAncestors => b"asset_model_ancestors",
            Self::AssetModelDrawings => b"asset_model_drawings",
            Self::AssetModels => b"asset_models",
            Self::AssetMoveKinds => b"asset_move_kinds",
            Self::AssetMoves => b"asset_moves",
            Self::AssetPropertyValues => b"asset_property_values",
            Self::AssetUses => b"asset_uses",
            Self::Assets => b"assets",
            Self::BallMillMachineModels => b"ball_mill_machine_models",
            Self::BallMillMachines => b"ball_mill_machines",
            Self::BallMillProcedureTemplates => b"ball_mill_procedure_templates",
            Self::BallMillProcedures => b"ball_mill_procedures",
            Self::BeadModels => b"bead_models",
            Self::Brands => b"brands",
            Self::CameraModels => b"camera_models",
            Self::Cameras => b"cameras",
            Self::CatalogFunctionParameters => b"catalog_function_parameters",
            Self::CentrifugeModels => b"centrifuge_models",
            Self::CentrifugeProcedureTemplates => b"centrifuge_procedure_templates",
            Self::CentrifugeProcedures => b"centrifuge_procedures",
            Self::Centrifuges => b"centrifuges",
            Self::CommercialBallMillMachineLots => b"commercial_ball_mill_machine_lots",
            Self::CommercialBallMillMachineModels => b"commercial_ball_mill_machine_models",
            Self::CommercialCameraLots => b"commercial_camera_lots",
            Self::CommercialCameraModels => b"commercial_camera_models",
            Self::CommercialCentrifugeLots => b"commercial_centrifuge_lots",
            Self::CommercialCentrifugeModels => b"commercial_centrifuge_models",
            Self::CommercialFreezeDryerLots => b"commercial_freeze_dryer_lots",
            Self::CommercialFreezeDryerModels => b"commercial_freeze_dryer_models",
            Self::CommercialFreezerLots => b"commercial_freezer_lots",
            Self::CommercialFreezerModels => b"commercial_freezer_models",
            Self::CommercialGeopositioningDeviceLots => b"commercial_geopositioning_device_lots",
            Self::CommercialGeopositioningDeviceModels => {
                b"commercial_geopositioning_device_models"
            }
            Self::CommercialMarkerLots => b"commercial_marker_lots",
            Self::CommercialMarkerModels => b"commercial_marker_models",
            Self::CommercialMassSpectrometerLots => b"commercial_mass_spectrometer_lots",
            Self::CommercialMassSpectrometerModels => b"commercial_mass_spectrometer_models",
            Self::CommercialPersonalProtectiveEquipmentLots => {
                b"commercial_personal_protective_equipment_lots"
            }
            Self::CommercialPersonalProtectiveEquipmentModels => {
                b"commercial_personal_protective_equipment_models"
            }
            Self::CommercialPhoneDeviceLots => b"commercial_phone_device_lots",
            Self::CommercialPhoneDeviceModels => b"commercial_phone_device_models",
            Self::CommercialPipetteTipLots => b"commercial_pipette_tip_lots",
            Self::CommercialPipetteTipModels => b"commercial_pipette_tip_models",
            Self::CommercialProductLots => b"commercial_product_lots",
            Self::CommercialProducts => b"commercial_products",
            Self::CommercialVolumeMeasuringDeviceLots => b"commercial_volume_measuring_device_lots",
            Self::CommercialVolumeMeasuringDeviceModels => {
                b"commercial_volume_measuring_device_models"
            }
            Self::CommercialWeighingDeviceLots => b"commercial_weighing_device_lots",
            Self::CommercialWeighingDeviceModels => b"commercial_weighing_device_models",
            Self::ContainerCompatibilityRules => b"container_compatibility_rules",
            Self::ContainerModels => b"container_models",
            Self::ContainerOccupancies => b"container_occupancies",
            Self::ContainerSealerModels => b"container_sealer_models",
            Self::ContainerSealingProcedureTemplates => b"container_sealing_procedure_templates",
            Self::ContainerSealingProcedures => b"container_sealing_procedures",
            Self::Containers => b"containers",
            Self::CoolantModels => b"coolant_models",
            Self::DigitalAssetModels => b"digital_asset_models",
            Self::DigitalAssets => b"digital_assets",
            Self::DisposalProcedureTemplates => b"disposal_procedure_templates",
            Self::DisposalProcedures => b"disposal_procedures",
            Self::Drawings => b"drawings",
            Self::FractioningProcedureTemplates => b"fractioning_procedure_templates",
            Self::FractioningProcedures => b"fractioning_procedures",
            Self::FreezeDryerModels => b"freeze_dryer_models",
            Self::FreezeDryers => b"freeze_dryers",
            Self::FreezeDryingProcedureTemplates => b"freeze_drying_procedure_templates",
            Self::FreezeDryingProcedures => b"freeze_drying_procedures",
            Self::FreezerModels => b"freezer_models",
            Self::Freezers => b"freezers",
            Self::FreezingProcedureTemplates => b"freezing_procedure_templates",
            Self::FreezingProcedures => b"freezing_procedures",
            Self::GeopositioningDeviceModels => b"geopositioning_device_models",
            Self::GeopositioningDevices => b"geopositioning_devices",
            Self::GeopositioningProcedureTemplates => b"geopositioning_procedure_templates",
            Self::GeopositioningProcedures => b"geopositioning_procedures",
            Self::HarvestingProcedureTemplates => b"harvesting_procedure_templates",
            Self::HarvestingProcedures => b"harvesting_procedures",
            Self::MarkerModels => b"marker_models",
            Self::Markers => b"markers",
            Self::MassSpectrometerModels => b"mass_spectrometer_models",
            Self::MassSpectrometers => b"mass_spectrometers",
            Self::ModelPropertyDeclarations => b"model_property_declarations",
            Self::ModelPropertyValues => b"model_property_values",
            Self::MoveExits => b"move_exits",
            Self::PackagingModels => b"packaging_models",
            Self::PackagingProcedureTemplates => b"packaging_procedure_templates",
            Self::PackagingProcedures => b"packaging_procedures",
            Self::PanelModels => b"panel_models",
            Self::Panels => b"panels",
            Self::PersonalProtectiveEquipmentModels => b"personal_protective_equipment_models",
            Self::PersonalProtectiveEquipments => b"personal_protective_equipments",
            Self::PhoneDeviceModels => b"phone_device_models",
            Self::PhoneDevices => b"phone_devices",
            Self::PhotographModels => b"photograph_models",
            Self::PhotographProcedureTemplates => b"photograph_procedure_templates",
            Self::PhotographProcedures => b"photograph_procedures",
            Self::Photographs => b"photographs",
            Self::PhysicalAssetModels => b"physical_asset_models",
            Self::PhysicalAssets => b"physical_assets",
            Self::PipetteTipModels => b"pipette_tip_models",
            Self::PipetteTips => b"pipette_tips",
            Self::PouringProcedureTemplates => b"pouring_procedure_templates",
            Self::PouringProcedures => b"pouring_procedures",
            Self::ProcedureAssets => b"procedure_assets",
            Self::ProcedureParameterValues => b"procedure_parameter_values",
            Self::ProcedureTemplateArgumentValues => b"procedure_template_argument_values",
            Self::ProcedureTemplateConstraintArgumentValues => {
                b"procedure_template_constraint_argument_values"
            }
            Self::ProcedureTemplateOriginConditionValues => {
                b"procedure_template_origin_condition_values"
            }
            Self::ProcedureTemplateParameters => b"procedure_template_parameters",
            Self::ProcedureTemplateSlotBindings => b"procedure_template_slot_bindings",
            Self::ProcedureTemplateSlots => b"procedure_template_slots",
            Self::ProcedureTemplateStepAlternatives => b"procedure_template_step_alternatives",
            Self::ProcedureTemplateStepEdges => b"procedure_template_step_edges",
            Self::ProcedureTemplateStepParameters => b"procedure_template_step_parameters",
            Self::ProcedureTemplateStepTimeLimits => b"procedure_template_step_time_limits",
            Self::ProcedureTemplateSteps => b"procedure_template_steps",
            Self::ProcedureTemplateVariables => b"procedure_template_variables",
            Self::ProcedureTemplates => b"procedure_templates",
            Self::ProcedureValues => b"procedure_values",
            Self::Procedures => b"procedures",
            Self::RetrievalProcedureTemplates => b"retrieval_procedure_templates",
            Self::RetrievalProcedures => b"retrieval_procedures",
            Self::SampleModels => b"sample_models",
            Self::SampleSourceModels => b"sample_source_models",
            Self::SampleSources => b"sample_sources",
            Self::Samples => b"samples",
            Self::StorageProcedureTemplates => b"storage_procedure_templates",
            Self::StorageProcedures => b"storage_procedures",
            Self::SupernatantProcedureTemplates => b"supernatant_procedure_templates",
            Self::SupernatantProcedures => b"supernatant_procedures",
            Self::ValueDeclarations => b"value_declarations",
            Self::Values => b"values",
            Self::VolumeMeasuringDeviceModels => b"volume_measuring_device_models",
            Self::VolumeMeasuringDevices => b"volume_measuring_devices",
            Self::VolumetricContainerModels => b"volumetric_container_models",
            Self::VolumetricContainers => b"volumetric_containers",
            Self::WeighedContainerModels => b"weighed_container_models",
            Self::WeighedVolumetricContainerModels => b"weighed_volumetric_container_models",
            Self::WeighingDeviceModels => b"weighing_device_models",
            Self::WeighingDevices => b"weighing_devices",
            Self::WeighingProcedureTemplates => b"weighing_procedure_templates",
            Self::WeighingProcedures => b"weighing_procedures",
        };
        ::std::io::Write::write_all(out, label)?;
        Ok(::diesel::serialize::IsNull::No)
    }
}
impl ::diesel::deserialize::FromSql<self::sql_types::TableKind, ::diesel::pg::Pg> for TableKind {
    fn from_sql(value: ::diesel::pg::PgValue<'_>) -> ::diesel::deserialize::Result<Self> {
        match value.as_bytes() {
            b"aliquoting_procedure_templates" => Ok(Self::AliquotingProcedureTemplates),
            b"aliquoting_procedures" => Ok(Self::AliquotingProcedures),
            b"asset_lifecycle_facts" => Ok(Self::AssetLifecycleFacts),
            b"asset_model_ancestors" => Ok(Self::AssetModelAncestors),
            b"asset_model_drawings" => Ok(Self::AssetModelDrawings),
            b"asset_models" => Ok(Self::AssetModels),
            b"asset_move_kinds" => Ok(Self::AssetMoveKinds),
            b"asset_moves" => Ok(Self::AssetMoves),
            b"asset_property_values" => Ok(Self::AssetPropertyValues),
            b"asset_uses" => Ok(Self::AssetUses),
            b"assets" => Ok(Self::Assets),
            b"ball_mill_machine_models" => Ok(Self::BallMillMachineModels),
            b"ball_mill_machines" => Ok(Self::BallMillMachines),
            b"ball_mill_procedure_templates" => Ok(Self::BallMillProcedureTemplates),
            b"ball_mill_procedures" => Ok(Self::BallMillProcedures),
            b"bead_models" => Ok(Self::BeadModels),
            b"brands" => Ok(Self::Brands),
            b"camera_models" => Ok(Self::CameraModels),
            b"cameras" => Ok(Self::Cameras),
            b"catalog_function_parameters" => Ok(Self::CatalogFunctionParameters),
            b"centrifuge_models" => Ok(Self::CentrifugeModels),
            b"centrifuge_procedure_templates" => Ok(Self::CentrifugeProcedureTemplates),
            b"centrifuge_procedures" => Ok(Self::CentrifugeProcedures),
            b"centrifuges" => Ok(Self::Centrifuges),
            b"commercial_ball_mill_machine_lots" => Ok(Self::CommercialBallMillMachineLots),
            b"commercial_ball_mill_machine_models" => Ok(Self::CommercialBallMillMachineModels),
            b"commercial_camera_lots" => Ok(Self::CommercialCameraLots),
            b"commercial_camera_models" => Ok(Self::CommercialCameraModels),
            b"commercial_centrifuge_lots" => Ok(Self::CommercialCentrifugeLots),
            b"commercial_centrifuge_models" => Ok(Self::CommercialCentrifugeModels),
            b"commercial_freeze_dryer_lots" => Ok(Self::CommercialFreezeDryerLots),
            b"commercial_freeze_dryer_models" => Ok(Self::CommercialFreezeDryerModels),
            b"commercial_freezer_lots" => Ok(Self::CommercialFreezerLots),
            b"commercial_freezer_models" => Ok(Self::CommercialFreezerModels),
            b"commercial_geopositioning_device_lots" => {
                Ok(Self::CommercialGeopositioningDeviceLots)
            }
            b"commercial_geopositioning_device_models" => {
                Ok(Self::CommercialGeopositioningDeviceModels)
            }
            b"commercial_marker_lots" => Ok(Self::CommercialMarkerLots),
            b"commercial_marker_models" => Ok(Self::CommercialMarkerModels),
            b"commercial_mass_spectrometer_lots" => Ok(Self::CommercialMassSpectrometerLots),
            b"commercial_mass_spectrometer_models" => Ok(Self::CommercialMassSpectrometerModels),
            b"commercial_personal_protective_equipment_lots" => {
                Ok(Self::CommercialPersonalProtectiveEquipmentLots)
            }
            b"commercial_personal_protective_equipment_models" => {
                Ok(Self::CommercialPersonalProtectiveEquipmentModels)
            }
            b"commercial_phone_device_lots" => Ok(Self::CommercialPhoneDeviceLots),
            b"commercial_phone_device_models" => Ok(Self::CommercialPhoneDeviceModels),
            b"commercial_pipette_tip_lots" => Ok(Self::CommercialPipetteTipLots),
            b"commercial_pipette_tip_models" => Ok(Self::CommercialPipetteTipModels),
            b"commercial_product_lots" => Ok(Self::CommercialProductLots),
            b"commercial_products" => Ok(Self::CommercialProducts),
            b"commercial_volume_measuring_device_lots" => {
                Ok(Self::CommercialVolumeMeasuringDeviceLots)
            }
            b"commercial_volume_measuring_device_models" => {
                Ok(Self::CommercialVolumeMeasuringDeviceModels)
            }
            b"commercial_weighing_device_lots" => Ok(Self::CommercialWeighingDeviceLots),
            b"commercial_weighing_device_models" => Ok(Self::CommercialWeighingDeviceModels),
            b"container_compatibility_rules" => Ok(Self::ContainerCompatibilityRules),
            b"container_models" => Ok(Self::ContainerModels),
            b"container_occupancies" => Ok(Self::ContainerOccupancies),
            b"container_sealer_models" => Ok(Self::ContainerSealerModels),
            b"container_sealing_procedure_templates" => {
                Ok(Self::ContainerSealingProcedureTemplates)
            }
            b"container_sealing_procedures" => Ok(Self::ContainerSealingProcedures),
            b"containers" => Ok(Self::Containers),
            b"coolant_models" => Ok(Self::CoolantModels),
            b"digital_asset_models" => Ok(Self::DigitalAssetModels),
            b"digital_assets" => Ok(Self::DigitalAssets),
            b"disposal_procedure_templates" => Ok(Self::DisposalProcedureTemplates),
            b"disposal_procedures" => Ok(Self::DisposalProcedures),
            b"drawings" => Ok(Self::Drawings),
            b"fractioning_procedure_templates" => Ok(Self::FractioningProcedureTemplates),
            b"fractioning_procedures" => Ok(Self::FractioningProcedures),
            b"freeze_dryer_models" => Ok(Self::FreezeDryerModels),
            b"freeze_dryers" => Ok(Self::FreezeDryers),
            b"freeze_drying_procedure_templates" => Ok(Self::FreezeDryingProcedureTemplates),
            b"freeze_drying_procedures" => Ok(Self::FreezeDryingProcedures),
            b"freezer_models" => Ok(Self::FreezerModels),
            b"freezers" => Ok(Self::Freezers),
            b"freezing_procedure_templates" => Ok(Self::FreezingProcedureTemplates),
            b"freezing_procedures" => Ok(Self::FreezingProcedures),
            b"geopositioning_device_models" => Ok(Self::GeopositioningDeviceModels),
            b"geopositioning_devices" => Ok(Self::GeopositioningDevices),
            b"geopositioning_procedure_templates" => Ok(Self::GeopositioningProcedureTemplates),
            b"geopositioning_procedures" => Ok(Self::GeopositioningProcedures),
            b"harvesting_procedure_templates" => Ok(Self::HarvestingProcedureTemplates),
            b"harvesting_procedures" => Ok(Self::HarvestingProcedures),
            b"marker_models" => Ok(Self::MarkerModels),
            b"markers" => Ok(Self::Markers),
            b"mass_spectrometer_models" => Ok(Self::MassSpectrometerModels),
            b"mass_spectrometers" => Ok(Self::MassSpectrometers),
            b"model_property_declarations" => Ok(Self::ModelPropertyDeclarations),
            b"model_property_values" => Ok(Self::ModelPropertyValues),
            b"move_exits" => Ok(Self::MoveExits),
            b"packaging_models" => Ok(Self::PackagingModels),
            b"packaging_procedure_templates" => Ok(Self::PackagingProcedureTemplates),
            b"packaging_procedures" => Ok(Self::PackagingProcedures),
            b"panel_models" => Ok(Self::PanelModels),
            b"panels" => Ok(Self::Panels),
            b"personal_protective_equipment_models" => Ok(Self::PersonalProtectiveEquipmentModels),
            b"personal_protective_equipments" => Ok(Self::PersonalProtectiveEquipments),
            b"phone_device_models" => Ok(Self::PhoneDeviceModels),
            b"phone_devices" => Ok(Self::PhoneDevices),
            b"photograph_models" => Ok(Self::PhotographModels),
            b"photograph_procedure_templates" => Ok(Self::PhotographProcedureTemplates),
            b"photograph_procedures" => Ok(Self::PhotographProcedures),
            b"photographs" => Ok(Self::Photographs),
            b"physical_asset_models" => Ok(Self::PhysicalAssetModels),
            b"physical_assets" => Ok(Self::PhysicalAssets),
            b"pipette_tip_models" => Ok(Self::PipetteTipModels),
            b"pipette_tips" => Ok(Self::PipetteTips),
            b"pouring_procedure_templates" => Ok(Self::PouringProcedureTemplates),
            b"pouring_procedures" => Ok(Self::PouringProcedures),
            b"procedure_assets" => Ok(Self::ProcedureAssets),
            b"procedure_parameter_values" => Ok(Self::ProcedureParameterValues),
            b"procedure_template_argument_values" => Ok(Self::ProcedureTemplateArgumentValues),
            b"procedure_template_constraint_argument_values" => {
                Ok(Self::ProcedureTemplateConstraintArgumentValues)
            }
            b"procedure_template_origin_condition_values" => {
                Ok(Self::ProcedureTemplateOriginConditionValues)
            }
            b"procedure_template_parameters" => Ok(Self::ProcedureTemplateParameters),
            b"procedure_template_slot_bindings" => Ok(Self::ProcedureTemplateSlotBindings),
            b"procedure_template_slots" => Ok(Self::ProcedureTemplateSlots),
            b"procedure_template_step_alternatives" => Ok(Self::ProcedureTemplateStepAlternatives),
            b"procedure_template_step_edges" => Ok(Self::ProcedureTemplateStepEdges),
            b"procedure_template_step_parameters" => Ok(Self::ProcedureTemplateStepParameters),
            b"procedure_template_step_time_limits" => Ok(Self::ProcedureTemplateStepTimeLimits),
            b"procedure_template_steps" => Ok(Self::ProcedureTemplateSteps),
            b"procedure_template_variables" => Ok(Self::ProcedureTemplateVariables),
            b"procedure_templates" => Ok(Self::ProcedureTemplates),
            b"procedure_values" => Ok(Self::ProcedureValues),
            b"procedures" => Ok(Self::Procedures),
            b"retrieval_procedure_templates" => Ok(Self::RetrievalProcedureTemplates),
            b"retrieval_procedures" => Ok(Self::RetrievalProcedures),
            b"sample_models" => Ok(Self::SampleModels),
            b"sample_source_models" => Ok(Self::SampleSourceModels),
            b"sample_sources" => Ok(Self::SampleSources),
            b"samples" => Ok(Self::Samples),
            b"storage_procedure_templates" => Ok(Self::StorageProcedureTemplates),
            b"storage_procedures" => Ok(Self::StorageProcedures),
            b"supernatant_procedure_templates" => Ok(Self::SupernatantProcedureTemplates),
            b"supernatant_procedures" => Ok(Self::SupernatantProcedures),
            b"value_declarations" => Ok(Self::ValueDeclarations),
            b"values" => Ok(Self::Values),
            b"volume_measuring_device_models" => Ok(Self::VolumeMeasuringDeviceModels),
            b"volume_measuring_devices" => Ok(Self::VolumeMeasuringDevices),
            b"volumetric_container_models" => Ok(Self::VolumetricContainerModels),
            b"volumetric_containers" => Ok(Self::VolumetricContainers),
            b"weighed_container_models" => Ok(Self::WeighedContainerModels),
            b"weighed_volumetric_container_models" => Ok(Self::WeighedVolumetricContainerModels),
            b"weighing_device_models" => Ok(Self::WeighingDeviceModels),
            b"weighing_devices" => Ok(Self::WeighingDevices),
            b"weighing_procedure_templates" => Ok(Self::WeighingProcedureTemplates),
            b"weighing_procedures" => Ok(Self::WeighingProcedures),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {}",
                    "public.table_kind",
                    String::from_utf8_lossy(unknown)
                )
                .into())
            }
        }
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::serialize::ToSql<self::sql_types::TableKind, ::diesel::sqlite::Sqlite>
    for TableKind
{
    fn to_sql<'b>(
        &'b self,
        out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::sqlite::Sqlite>,
    ) -> ::diesel::serialize::Result {
        out.set_value(match *self {
            Self::AliquotingProcedureTemplates => "aliquoting_procedure_templates",
            Self::AliquotingProcedures => "aliquoting_procedures",
            Self::AssetLifecycleFacts => "asset_lifecycle_facts",
            Self::AssetModelAncestors => "asset_model_ancestors",
            Self::AssetModelDrawings => "asset_model_drawings",
            Self::AssetModels => "asset_models",
            Self::AssetMoveKinds => "asset_move_kinds",
            Self::AssetMoves => "asset_moves",
            Self::AssetPropertyValues => "asset_property_values",
            Self::AssetUses => "asset_uses",
            Self::Assets => "assets",
            Self::BallMillMachineModels => "ball_mill_machine_models",
            Self::BallMillMachines => "ball_mill_machines",
            Self::BallMillProcedureTemplates => "ball_mill_procedure_templates",
            Self::BallMillProcedures => "ball_mill_procedures",
            Self::BeadModels => "bead_models",
            Self::Brands => "brands",
            Self::CameraModels => "camera_models",
            Self::Cameras => "cameras",
            Self::CatalogFunctionParameters => "catalog_function_parameters",
            Self::CentrifugeModels => "centrifuge_models",
            Self::CentrifugeProcedureTemplates => "centrifuge_procedure_templates",
            Self::CentrifugeProcedures => "centrifuge_procedures",
            Self::Centrifuges => "centrifuges",
            Self::CommercialBallMillMachineLots => "commercial_ball_mill_machine_lots",
            Self::CommercialBallMillMachineModels => "commercial_ball_mill_machine_models",
            Self::CommercialCameraLots => "commercial_camera_lots",
            Self::CommercialCameraModels => "commercial_camera_models",
            Self::CommercialCentrifugeLots => "commercial_centrifuge_lots",
            Self::CommercialCentrifugeModels => "commercial_centrifuge_models",
            Self::CommercialFreezeDryerLots => "commercial_freeze_dryer_lots",
            Self::CommercialFreezeDryerModels => "commercial_freeze_dryer_models",
            Self::CommercialFreezerLots => "commercial_freezer_lots",
            Self::CommercialFreezerModels => "commercial_freezer_models",
            Self::CommercialGeopositioningDeviceLots => "commercial_geopositioning_device_lots",
            Self::CommercialGeopositioningDeviceModels => "commercial_geopositioning_device_models",
            Self::CommercialMarkerLots => "commercial_marker_lots",
            Self::CommercialMarkerModels => "commercial_marker_models",
            Self::CommercialMassSpectrometerLots => "commercial_mass_spectrometer_lots",
            Self::CommercialMassSpectrometerModels => "commercial_mass_spectrometer_models",
            Self::CommercialPersonalProtectiveEquipmentLots => {
                "commercial_personal_protective_equipment_lots"
            }
            Self::CommercialPersonalProtectiveEquipmentModels => {
                "commercial_personal_protective_equipment_models"
            }
            Self::CommercialPhoneDeviceLots => "commercial_phone_device_lots",
            Self::CommercialPhoneDeviceModels => "commercial_phone_device_models",
            Self::CommercialPipetteTipLots => "commercial_pipette_tip_lots",
            Self::CommercialPipetteTipModels => "commercial_pipette_tip_models",
            Self::CommercialProductLots => "commercial_product_lots",
            Self::CommercialProducts => "commercial_products",
            Self::CommercialVolumeMeasuringDeviceLots => "commercial_volume_measuring_device_lots",
            Self::CommercialVolumeMeasuringDeviceModels => {
                "commercial_volume_measuring_device_models"
            }
            Self::CommercialWeighingDeviceLots => "commercial_weighing_device_lots",
            Self::CommercialWeighingDeviceModels => "commercial_weighing_device_models",
            Self::ContainerCompatibilityRules => "container_compatibility_rules",
            Self::ContainerModels => "container_models",
            Self::ContainerOccupancies => "container_occupancies",
            Self::ContainerSealerModels => "container_sealer_models",
            Self::ContainerSealingProcedureTemplates => "container_sealing_procedure_templates",
            Self::ContainerSealingProcedures => "container_sealing_procedures",
            Self::Containers => "containers",
            Self::CoolantModels => "coolant_models",
            Self::DigitalAssetModels => "digital_asset_models",
            Self::DigitalAssets => "digital_assets",
            Self::DisposalProcedureTemplates => "disposal_procedure_templates",
            Self::DisposalProcedures => "disposal_procedures",
            Self::Drawings => "drawings",
            Self::FractioningProcedureTemplates => "fractioning_procedure_templates",
            Self::FractioningProcedures => "fractioning_procedures",
            Self::FreezeDryerModels => "freeze_dryer_models",
            Self::FreezeDryers => "freeze_dryers",
            Self::FreezeDryingProcedureTemplates => "freeze_drying_procedure_templates",
            Self::FreezeDryingProcedures => "freeze_drying_procedures",
            Self::FreezerModels => "freezer_models",
            Self::Freezers => "freezers",
            Self::FreezingProcedureTemplates => "freezing_procedure_templates",
            Self::FreezingProcedures => "freezing_procedures",
            Self::GeopositioningDeviceModels => "geopositioning_device_models",
            Self::GeopositioningDevices => "geopositioning_devices",
            Self::GeopositioningProcedureTemplates => "geopositioning_procedure_templates",
            Self::GeopositioningProcedures => "geopositioning_procedures",
            Self::HarvestingProcedureTemplates => "harvesting_procedure_templates",
            Self::HarvestingProcedures => "harvesting_procedures",
            Self::MarkerModels => "marker_models",
            Self::Markers => "markers",
            Self::MassSpectrometerModels => "mass_spectrometer_models",
            Self::MassSpectrometers => "mass_spectrometers",
            Self::ModelPropertyDeclarations => "model_property_declarations",
            Self::ModelPropertyValues => "model_property_values",
            Self::MoveExits => "move_exits",
            Self::PackagingModels => "packaging_models",
            Self::PackagingProcedureTemplates => "packaging_procedure_templates",
            Self::PackagingProcedures => "packaging_procedures",
            Self::PanelModels => "panel_models",
            Self::Panels => "panels",
            Self::PersonalProtectiveEquipmentModels => "personal_protective_equipment_models",
            Self::PersonalProtectiveEquipments => "personal_protective_equipments",
            Self::PhoneDeviceModels => "phone_device_models",
            Self::PhoneDevices => "phone_devices",
            Self::PhotographModels => "photograph_models",
            Self::PhotographProcedureTemplates => "photograph_procedure_templates",
            Self::PhotographProcedures => "photograph_procedures",
            Self::Photographs => "photographs",
            Self::PhysicalAssetModels => "physical_asset_models",
            Self::PhysicalAssets => "physical_assets",
            Self::PipetteTipModels => "pipette_tip_models",
            Self::PipetteTips => "pipette_tips",
            Self::PouringProcedureTemplates => "pouring_procedure_templates",
            Self::PouringProcedures => "pouring_procedures",
            Self::ProcedureAssets => "procedure_assets",
            Self::ProcedureParameterValues => "procedure_parameter_values",
            Self::ProcedureTemplateArgumentValues => "procedure_template_argument_values",
            Self::ProcedureTemplateConstraintArgumentValues => {
                "procedure_template_constraint_argument_values"
            }
            Self::ProcedureTemplateOriginConditionValues => {
                "procedure_template_origin_condition_values"
            }
            Self::ProcedureTemplateParameters => "procedure_template_parameters",
            Self::ProcedureTemplateSlotBindings => "procedure_template_slot_bindings",
            Self::ProcedureTemplateSlots => "procedure_template_slots",
            Self::ProcedureTemplateStepAlternatives => "procedure_template_step_alternatives",
            Self::ProcedureTemplateStepEdges => "procedure_template_step_edges",
            Self::ProcedureTemplateStepParameters => "procedure_template_step_parameters",
            Self::ProcedureTemplateStepTimeLimits => "procedure_template_step_time_limits",
            Self::ProcedureTemplateSteps => "procedure_template_steps",
            Self::ProcedureTemplateVariables => "procedure_template_variables",
            Self::ProcedureTemplates => "procedure_templates",
            Self::ProcedureValues => "procedure_values",
            Self::Procedures => "procedures",
            Self::RetrievalProcedureTemplates => "retrieval_procedure_templates",
            Self::RetrievalProcedures => "retrieval_procedures",
            Self::SampleModels => "sample_models",
            Self::SampleSourceModels => "sample_source_models",
            Self::SampleSources => "sample_sources",
            Self::Samples => "samples",
            Self::StorageProcedureTemplates => "storage_procedure_templates",
            Self::StorageProcedures => "storage_procedures",
            Self::SupernatantProcedureTemplates => "supernatant_procedure_templates",
            Self::SupernatantProcedures => "supernatant_procedures",
            Self::ValueDeclarations => "value_declarations",
            Self::Values => "values",
            Self::VolumeMeasuringDeviceModels => "volume_measuring_device_models",
            Self::VolumeMeasuringDevices => "volume_measuring_devices",
            Self::VolumetricContainerModels => "volumetric_container_models",
            Self::VolumetricContainers => "volumetric_containers",
            Self::WeighedContainerModels => "weighed_container_models",
            Self::WeighedVolumetricContainerModels => "weighed_volumetric_container_models",
            Self::WeighingDeviceModels => "weighing_device_models",
            Self::WeighingDevices => "weighing_devices",
            Self::WeighingProcedureTemplates => "weighing_procedure_templates",
            Self::WeighingProcedures => "weighing_procedures",
        });
        Ok(::diesel::serialize::IsNull::No)
    }
}
#[cfg(feature = "sqlite")]
impl ::diesel::deserialize::FromSql<self::sql_types::TableKind, ::diesel::sqlite::Sqlite>
    for TableKind
{
    fn from_sql(
        mut value: ::diesel::sqlite::SqliteValue<'_, '_, '_>,
    ) -> ::diesel::deserialize::Result<Self> {
        match value.read_text() {
            "aliquoting_procedure_templates" => Ok(Self::AliquotingProcedureTemplates),
            "aliquoting_procedures" => Ok(Self::AliquotingProcedures),
            "asset_lifecycle_facts" => Ok(Self::AssetLifecycleFacts),
            "asset_model_ancestors" => Ok(Self::AssetModelAncestors),
            "asset_model_drawings" => Ok(Self::AssetModelDrawings),
            "asset_models" => Ok(Self::AssetModels),
            "asset_move_kinds" => Ok(Self::AssetMoveKinds),
            "asset_moves" => Ok(Self::AssetMoves),
            "asset_property_values" => Ok(Self::AssetPropertyValues),
            "asset_uses" => Ok(Self::AssetUses),
            "assets" => Ok(Self::Assets),
            "ball_mill_machine_models" => Ok(Self::BallMillMachineModels),
            "ball_mill_machines" => Ok(Self::BallMillMachines),
            "ball_mill_procedure_templates" => Ok(Self::BallMillProcedureTemplates),
            "ball_mill_procedures" => Ok(Self::BallMillProcedures),
            "bead_models" => Ok(Self::BeadModels),
            "brands" => Ok(Self::Brands),
            "camera_models" => Ok(Self::CameraModels),
            "cameras" => Ok(Self::Cameras),
            "catalog_function_parameters" => Ok(Self::CatalogFunctionParameters),
            "centrifuge_models" => Ok(Self::CentrifugeModels),
            "centrifuge_procedure_templates" => Ok(Self::CentrifugeProcedureTemplates),
            "centrifuge_procedures" => Ok(Self::CentrifugeProcedures),
            "centrifuges" => Ok(Self::Centrifuges),
            "commercial_ball_mill_machine_lots" => Ok(Self::CommercialBallMillMachineLots),
            "commercial_ball_mill_machine_models" => Ok(Self::CommercialBallMillMachineModels),
            "commercial_camera_lots" => Ok(Self::CommercialCameraLots),
            "commercial_camera_models" => Ok(Self::CommercialCameraModels),
            "commercial_centrifuge_lots" => Ok(Self::CommercialCentrifugeLots),
            "commercial_centrifuge_models" => Ok(Self::CommercialCentrifugeModels),
            "commercial_freeze_dryer_lots" => Ok(Self::CommercialFreezeDryerLots),
            "commercial_freeze_dryer_models" => Ok(Self::CommercialFreezeDryerModels),
            "commercial_freezer_lots" => Ok(Self::CommercialFreezerLots),
            "commercial_freezer_models" => Ok(Self::CommercialFreezerModels),
            "commercial_geopositioning_device_lots" => Ok(Self::CommercialGeopositioningDeviceLots),
            "commercial_geopositioning_device_models" => {
                Ok(Self::CommercialGeopositioningDeviceModels)
            }
            "commercial_marker_lots" => Ok(Self::CommercialMarkerLots),
            "commercial_marker_models" => Ok(Self::CommercialMarkerModels),
            "commercial_mass_spectrometer_lots" => Ok(Self::CommercialMassSpectrometerLots),
            "commercial_mass_spectrometer_models" => Ok(Self::CommercialMassSpectrometerModels),
            "commercial_personal_protective_equipment_lots" => {
                Ok(Self::CommercialPersonalProtectiveEquipmentLots)
            }
            "commercial_personal_protective_equipment_models" => {
                Ok(Self::CommercialPersonalProtectiveEquipmentModels)
            }
            "commercial_phone_device_lots" => Ok(Self::CommercialPhoneDeviceLots),
            "commercial_phone_device_models" => Ok(Self::CommercialPhoneDeviceModels),
            "commercial_pipette_tip_lots" => Ok(Self::CommercialPipetteTipLots),
            "commercial_pipette_tip_models" => Ok(Self::CommercialPipetteTipModels),
            "commercial_product_lots" => Ok(Self::CommercialProductLots),
            "commercial_products" => Ok(Self::CommercialProducts),
            "commercial_volume_measuring_device_lots" => {
                Ok(Self::CommercialVolumeMeasuringDeviceLots)
            }
            "commercial_volume_measuring_device_models" => {
                Ok(Self::CommercialVolumeMeasuringDeviceModels)
            }
            "commercial_weighing_device_lots" => Ok(Self::CommercialWeighingDeviceLots),
            "commercial_weighing_device_models" => Ok(Self::CommercialWeighingDeviceModels),
            "container_compatibility_rules" => Ok(Self::ContainerCompatibilityRules),
            "container_models" => Ok(Self::ContainerModels),
            "container_occupancies" => Ok(Self::ContainerOccupancies),
            "container_sealer_models" => Ok(Self::ContainerSealerModels),
            "container_sealing_procedure_templates" => Ok(Self::ContainerSealingProcedureTemplates),
            "container_sealing_procedures" => Ok(Self::ContainerSealingProcedures),
            "containers" => Ok(Self::Containers),
            "coolant_models" => Ok(Self::CoolantModels),
            "digital_asset_models" => Ok(Self::DigitalAssetModels),
            "digital_assets" => Ok(Self::DigitalAssets),
            "disposal_procedure_templates" => Ok(Self::DisposalProcedureTemplates),
            "disposal_procedures" => Ok(Self::DisposalProcedures),
            "drawings" => Ok(Self::Drawings),
            "fractioning_procedure_templates" => Ok(Self::FractioningProcedureTemplates),
            "fractioning_procedures" => Ok(Self::FractioningProcedures),
            "freeze_dryer_models" => Ok(Self::FreezeDryerModels),
            "freeze_dryers" => Ok(Self::FreezeDryers),
            "freeze_drying_procedure_templates" => Ok(Self::FreezeDryingProcedureTemplates),
            "freeze_drying_procedures" => Ok(Self::FreezeDryingProcedures),
            "freezer_models" => Ok(Self::FreezerModels),
            "freezers" => Ok(Self::Freezers),
            "freezing_procedure_templates" => Ok(Self::FreezingProcedureTemplates),
            "freezing_procedures" => Ok(Self::FreezingProcedures),
            "geopositioning_device_models" => Ok(Self::GeopositioningDeviceModels),
            "geopositioning_devices" => Ok(Self::GeopositioningDevices),
            "geopositioning_procedure_templates" => Ok(Self::GeopositioningProcedureTemplates),
            "geopositioning_procedures" => Ok(Self::GeopositioningProcedures),
            "harvesting_procedure_templates" => Ok(Self::HarvestingProcedureTemplates),
            "harvesting_procedures" => Ok(Self::HarvestingProcedures),
            "marker_models" => Ok(Self::MarkerModels),
            "markers" => Ok(Self::Markers),
            "mass_spectrometer_models" => Ok(Self::MassSpectrometerModels),
            "mass_spectrometers" => Ok(Self::MassSpectrometers),
            "model_property_declarations" => Ok(Self::ModelPropertyDeclarations),
            "model_property_values" => Ok(Self::ModelPropertyValues),
            "move_exits" => Ok(Self::MoveExits),
            "packaging_models" => Ok(Self::PackagingModels),
            "packaging_procedure_templates" => Ok(Self::PackagingProcedureTemplates),
            "packaging_procedures" => Ok(Self::PackagingProcedures),
            "panel_models" => Ok(Self::PanelModels),
            "panels" => Ok(Self::Panels),
            "personal_protective_equipment_models" => Ok(Self::PersonalProtectiveEquipmentModels),
            "personal_protective_equipments" => Ok(Self::PersonalProtectiveEquipments),
            "phone_device_models" => Ok(Self::PhoneDeviceModels),
            "phone_devices" => Ok(Self::PhoneDevices),
            "photograph_models" => Ok(Self::PhotographModels),
            "photograph_procedure_templates" => Ok(Self::PhotographProcedureTemplates),
            "photograph_procedures" => Ok(Self::PhotographProcedures),
            "photographs" => Ok(Self::Photographs),
            "physical_asset_models" => Ok(Self::PhysicalAssetModels),
            "physical_assets" => Ok(Self::PhysicalAssets),
            "pipette_tip_models" => Ok(Self::PipetteTipModels),
            "pipette_tips" => Ok(Self::PipetteTips),
            "pouring_procedure_templates" => Ok(Self::PouringProcedureTemplates),
            "pouring_procedures" => Ok(Self::PouringProcedures),
            "procedure_assets" => Ok(Self::ProcedureAssets),
            "procedure_parameter_values" => Ok(Self::ProcedureParameterValues),
            "procedure_template_argument_values" => Ok(Self::ProcedureTemplateArgumentValues),
            "procedure_template_constraint_argument_values" => {
                Ok(Self::ProcedureTemplateConstraintArgumentValues)
            }
            "procedure_template_origin_condition_values" => {
                Ok(Self::ProcedureTemplateOriginConditionValues)
            }
            "procedure_template_parameters" => Ok(Self::ProcedureTemplateParameters),
            "procedure_template_slot_bindings" => Ok(Self::ProcedureTemplateSlotBindings),
            "procedure_template_slots" => Ok(Self::ProcedureTemplateSlots),
            "procedure_template_step_alternatives" => Ok(Self::ProcedureTemplateStepAlternatives),
            "procedure_template_step_edges" => Ok(Self::ProcedureTemplateStepEdges),
            "procedure_template_step_parameters" => Ok(Self::ProcedureTemplateStepParameters),
            "procedure_template_step_time_limits" => Ok(Self::ProcedureTemplateStepTimeLimits),
            "procedure_template_steps" => Ok(Self::ProcedureTemplateSteps),
            "procedure_template_variables" => Ok(Self::ProcedureTemplateVariables),
            "procedure_templates" => Ok(Self::ProcedureTemplates),
            "procedure_values" => Ok(Self::ProcedureValues),
            "procedures" => Ok(Self::Procedures),
            "retrieval_procedure_templates" => Ok(Self::RetrievalProcedureTemplates),
            "retrieval_procedures" => Ok(Self::RetrievalProcedures),
            "sample_models" => Ok(Self::SampleModels),
            "sample_source_models" => Ok(Self::SampleSourceModels),
            "sample_sources" => Ok(Self::SampleSources),
            "samples" => Ok(Self::Samples),
            "storage_procedure_templates" => Ok(Self::StorageProcedureTemplates),
            "storage_procedures" => Ok(Self::StorageProcedures),
            "supernatant_procedure_templates" => Ok(Self::SupernatantProcedureTemplates),
            "supernatant_procedures" => Ok(Self::SupernatantProcedures),
            "value_declarations" => Ok(Self::ValueDeclarations),
            "values" => Ok(Self::Values),
            "volume_measuring_device_models" => Ok(Self::VolumeMeasuringDeviceModels),
            "volume_measuring_devices" => Ok(Self::VolumeMeasuringDevices),
            "volumetric_container_models" => Ok(Self::VolumetricContainerModels),
            "volumetric_containers" => Ok(Self::VolumetricContainers),
            "weighed_container_models" => Ok(Self::WeighedContainerModels),
            "weighed_volumetric_container_models" => Ok(Self::WeighedVolumetricContainerModels),
            "weighing_device_models" => Ok(Self::WeighingDeviceModels),
            "weighing_devices" => Ok(Self::WeighingDevices),
            "weighing_procedure_templates" => Ok(Self::WeighingProcedureTemplates),
            "weighing_procedures" => Ok(Self::WeighingProcedures),
            unknown => {
                Err(format!(
                    "Unrecognized label of the `{}` enum type: {unknown}",
                    "public.table_kind"
                )
                .into())
            }
        }
    }
}
